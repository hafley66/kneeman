# rsx → egui MVP lab

Proves one thing: **dioxus-rsx grammar can drive egui** through a custom proc-macro that folds
the parsed dioxus AST into plain immediate-mode egui calls. Writing views in *actual* rsx grammar
means a future migration to dioxus-native/Blitz is "swap the macro import", not a rewrite.

Standalone two-crate workspace. Not part of `rust-sim/`.

```
labs/rsx-egui-mvp/
  Cargo.toml        # workspace root: members = ["macro", "demo"]
  macro/            # proc-macro: parses egui_rsx!{...} with dioxus-rsx's public AST, emits egui
  demo/             # counter+list view using the macro + headless render test
  screenshots/      # committed proof PNGs
  expanded.rs       # real macro expansion of the demo view
  README.md
```

## Pipeline

```
egui_rsx! { div { ... } }                      source (dioxus rsx grammar)
        │  syn::parse_macro_input as CallBody   dioxus_rsx::CallBody: Parse
        ▼
   CallBody { body: TemplateBody { roots: Vec<BodyNode>, .. } }   parsed AST (READ ONLY)
        │  emit_roots / emit_node  (our fold; we never call the AST's own ToTokens)
        ▼
   plain egui calls against ambient `ui: &mut egui::Ui`           TokenStream2
        │  rustc
        ▼
   egui_kittest Harness + wgpu(Metal) headless render → PNGs      proof
```

The macro reads the dioxus AST and emits egui. It **never** invokes dioxus-rsx's `ToTokens`
impls — those emit `dioxus_core::Template`/`VNode`/`DynamicNode` code that needs the whole dioxus
runtime. We only walk the parsed tree.

### Mapping (MVP)

| rsx | egui emission |
|---|---|
| `div { .. }` | `egui::Frame::group(ui.style()).show(ui, \|ui\| { ..children.. });` |
| `button { onclick: h, "text" }` | `if ui.button("text").clicked() { (h)(); }` |
| `label { ".." }` / bare text | `ui.label(<ifmt>);` |
| `for pat in expr { .. }` | literal `for pat in expr { .. }` |
| `if cond { .. } else { .. }` | literal `if`/`else if`/`else` |
| `class: ".."` | resolved against the stylesheet at expansion time (Lab 2); inert `let _egui_rsx_class = "..";` marker still emitted (see gotcha 4) |
| `Component { }` | `compile_error!` — out of scope |

`state`, `out`, and event handler bodies are copied verbatim from the parsed tokens, so they close
over whatever the call site has in scope. State model is the intent-dam: the view only reads
`&AppState` and pushes `Msg`s into `out: &mut Vec<Msg>`; the caller drains `out` after the ui pass.

## Lab 2 — CSS-ish styling ("CSS at build time, egui at runtime")

`class:` attrs resolve against a real `.css` file **at macro-expansion time**. The view code stays
maximally jsx-y — `class: "panel"` only, no style-shaped syntax in the rsx. Styling lives in
`demo/styles.css`. The macro sees the whole static element tree (tags, classes, ancestry), so
selector matching + the cascade run inside the proc macro and the computed values are baked into
the egui calls as literals. No shadow tree, no runtime cascade, no stylo.

```rust
egui_rsx! {
    stylesheet: "styles.css",          // path resolves against the CALLER crate's CARGO_MANIFEST_DIR
    div { class: "panel", label { class: "title", "hi" } button { onclick: h, "go" } }
}
```

### Selector / property support matrix

| selector | supported | how |
|---|---|---|
| `element` (`label`, `button`, `div`) | yes | `has_local_name` |
| `.class` | yes | simplecss lowers to `[class~=name]` → `attribute_matches("class", Contains)` |
| `element.class` | yes | compound of the two above |
| descendant `.panel button` | yes | `parent_element` walk over the flattened tree |
| `:hover` / `:active` (on button) | yes | re-run the cascade with that pseudo-class asserted; bake into egui widget-state slots |
| `+` / `~` siblings, `:first-child` | parsed but unused | `prev_sibling_element` is wired; demo has no such rule |
| `#id`, `*`, attribute selectors | not used | simplecss supports them; no demo rule exercises them |

| property | egui target |
|---|---|
| `background-color` (container) | `Frame::fill` |
| `border: <w>px <style> <color>` | `Frame::stroke` (`Stroke::new(w, color)`; `<style>` ignored) |
| `border-radius: <r>px` | `Frame::corner_radius(CornerRadius::same(r as u8))` / button `WidgetVisuals::corner_radius` |
| `padding: <p>px` | `Frame::inner_margin(Margin::same(p as i8))` (single value only) |
| `color` (label/button text) | `RichText::color` |
| `font-size: <s>px` | `RichText::size` |
| `background-color` (label text) | `RichText::background_color` |
| `background-color` (button) | scoped `ui.visuals_mut().widgets.{inactive,hovered,active}.weak_bg_fill` (+ `bg_fill`) |

Color forms: `#rgb`, `#rrggbb`, `#rrggbbaa`. Specificity + later-wins ties come from simplecss
(`Selector::specificity() -> [id, class, type]`); rules are applied low→high so the winner is
applied last. Example: `.title` (class) beats `label` (element) for `color`, so the title label is
white, not `#333`.

### Why simplecss (=0.2.2)

Hand-rolling a selector matcher with correct specificity is the fiddly part, and `simplecss` (the
CSS2 parser resvg/usvg use) hands it over for free: `StyleSheet::parse`, `Rule { selector,
declarations }`, `Selector::{specificity, matches}`, and an `Element` trait you implement over your
own node type. We implement `simplecss::Element` for a flattened view of the rsx tree
(`MatchNode { arena, idx, hover, active }`); `parent_element`/`prev_sibling_element` index into the
arena, `attribute_matches("class", ..)` reads the baked class string, and `pseudo_class_matches`
returns our `hover`/`active` flag so a `:hover` selector only matches in the hover pass.
`lightningcss` would be overkill (full CSS3, browser-grade) and pulls a large dep tree into a proc
macro; a bespoke parser would re-derive specificity by hand. `simplecss` is ~1 small crate, no
transitive deps.

### `stylesheet:` header parsing (without breaking CallBody)

`dioxus_rsx::CallBody::parse` expects the token stream to be rsx nodes; `stylesheet: "..",` is not a
valid top-level node. So we peel the header off **first**: `RsxInput: Parse` peeks for `ident :`
(a top-level rsx node is always `tag { .. }`, i.e. an ident followed by a *brace*, so `ident :`
unambiguously flags the header), consumes `stylesheet : "literal" ,` if the ident is `stylesheet`,
then hands the *remaining* stream to `CallBody::parse`. CallBody never sees the header. The path
resolves against the **caller** crate's `CARGO_MANIFEST_DIR` (cargo sets it on the rustc process
running the proc macro, so `"styles.css"` → `demo/styles.css`); a missing file is a `compile_error!`
aimed at the header span.

The unstyled `view` (no header) takes the exact Lab 1 emission path (`Frame::group` + plain
`ui.label`), so screenshots 01/02/03 stay byte-identical — the styled path is gated on
`StyleCtx::styles.is_some()`.

## Lab 3 — XP/Luna look (`box-shadow` bevels + `linear-gradient`)

Two new properties, lowered to painter calls (egui `Frame` has one shadow + one stroke, so the
XP/98 multi-layer bevels can't be Frame fields). Same compile-time cascade as Lab 2 — every value
is a baked literal. Driven by `demo/xp.css`; the scene is `demo/src/lib.rs::view_xp`.

| property | lowering |
|---|---|
| `box-shadow: [inset] <ox> <oy> [blur] [spread] <color>, ...` (inset, blur 0) | `ui.painter().rect_filled` 1-2px edge bands INSIDE the allocated rect, submitted in **reverse** declaration order (CSS paints first-declared on top; egui paints last-submitted on top) |
| `box-shadow` (non-inset, blur 0) on a container | solid rects offset outside the rect, drawn into a reserved paint slot BEHIND the frame |
| `box-shadow` blur > 0, spread ≠ 0, outset-on-button, gradient-on-button | unsupported → inert `let _egui_rsx_unsupported_N = "<reason>";` binding (Lab 1 convention) |
| `background: linear-gradient(<dir>, <stop>%, ...)` (vertical/horizontal) | an `egui::Mesh` of per-vertex-colored quads (one quad per stop pair) set into a reserved slot behind the frame |

Bevel edge direction: `inset 1px 1px` exposes a band on the **top+left** edges; `inset -1px -1px`
on **bottom+right**. A raised button is light top-left / dark bottom-right; `:active` swaps the
colors (sunken). The button picks its bevel stack from the egui `Response` at render time
(`is_pointer_button_down_on()` → `:active`, `hovered()` → `:hover`, else base), since the compile-
time cascade already baked a distinct stack into each of `s.base`/`s.hover`/`s.active`.

Gradient direction: `180deg`/`to bottom` → top-to-bottom, `0deg`/`to top`, `90deg`/`to right`,
`270deg`/`to left`; any other angle snaps to the nearest axis (vertical/horizontal only). Stops with
`%` positions honored; auto positions default endpoints to 0/1 and interpolate interior gaps.

Every rule in `demo/xp.css` carries a comment naming the xp.css selector (and expanded CSS variable)
it came from, so the translation is auditable line by line.

### Gotchas hit in Lab 3

16. **`Frame` can't carry the XP look, so box-shadow is painter calls around the allocated rect.**
    egui `Frame` has exactly one shadow and one stroke. The 98/XP bevel is a 4-layer inset stack.
    Lowering: `Frame::show` returns `InnerResponse`; take `.response.rect` and paint 1-2px edge
    bands with `ui.painter().rect_filled(..)` after the frame returns (inside/on top for insets).
17. **Paint-behind needs a reserved index.** A gradient background must sit *under* the content, but
    egui paints in submission order and you don't know the rect until after `Frame::show`. Reserve a
    slot with `let __bg = ui.painter().add(egui::Shape::Noop);` BEFORE the frame, then
    `ui.painter().set(__bg, mesh)` after — the same trick `Frame` uses internally for its own fill.
18. **CSS shadow z-order is reverse of egui's.** CSS renders the first-declared box-shadow layer on
    top; egui renders the last-submitted shape on top. So bevel layers are submitted in reverse
    declaration order — the outer 1px layer lands on top of the inner 2px layer, giving the correct
    2-tone edge.
19. **Gradient = `Mesh` with `colored_vertex`.** `epaint::Mesh::colored_vertex(pos, color)` +
    `add_triangle` builds per-vertex-colored quads (uv defaults to `WHITE_UV`, so no texture). One
    quad per consecutive stop pair; `Shape::Mesh(Arc<Mesh>)` and `Mesh: Into<Shape>` so
    `painter().set(idx, mesh)` just works.
20. **Suppress egui's own button frame before painting a bevel.** A styled button with box-shadow
    zeroes `widgets.{inactive,hovered,active}.{bg_stroke, corner_radius, expansion}` in the scoped
    visuals override, so only the hand-painted bevel shows and the rect doesn't grow on hover
    (`expansion`) and misalign the bands.
21. **Held-press screenshot needs raw pointer events.** `Node::click()` sends down+up in one call,
    so it never leaves the button `:active`. For `08-xp-pressed.png` the test sends
    `PointerMoved(center)` + `PointerButton { pressed: true }` (no release) and renders that frame,
    where `is_pointer_button_down_on()` is true and the sunken bevel paints.

## Lab 4 — flexbox layout (`display: flex` → `egui_flex`)

CSS flexbox via [`egui_flex`](https://crates.io/crates/egui_flex) (taffy under the hood). A `div`
whose computed style has `display: flex` lowers to an `egui_flex::Flex` instead of a plain `Frame`;
non-flex `div`s keep the Lab 1-3 `Frame` path byte-identical. The container's visual `Frame`
(background/border/padding + Lab 3 gradient/shadow) wraps the `Flex`; each child becomes one flex
item. Layout is runtime-resolved by egui_flex against the available rect, so unlike colors/strokes
it is NOT baked as a literal — the baked part is the `Flex`/`FlexItem` builder configuration.

Driven by `demo/flex.css`; the scene is `demo/src/lib.rs::view_flex`.

| property | lowering |
|---|---|
| `display: flex` | the trigger; the `div` lowers to `egui_flex::Flex` instead of `Frame::group` |
| `flex-direction: row \| column` (default `row`) | `Flex::direction(FlexDirection::{Horizontal,Vertical})` |
| `gap: <px>` | `Flex::gap(vec2(px, px))` (one value → both axes) |
| `width` / `height: <px> \| <%> \| auto` | `Flex::width/height(Size::Points/Percent)`. **Unset width defaults to `w_full()`** (fill available) to match CSS `display: flex → width: auto = fill`, and to give `flex-grow` slack (egui_flex defaults to `w_auto`/content-sized, which would leave no slack) |
| `flex-grow: <n>` | `FlexItem::grow(n)` on the child item |
| `flex: <grow> [<shrink> [<basis>]]` | shorthand; only `grow` is consumed (shrink/basis parsed but unused) |
| `justify-content: flex-start/center/flex-end/space-between/space-around/space-evenly` | `Flex::justify(FlexJustify::..)` |
| `align-items: flex-start/center/flex-end/stretch` (default `stretch`) | `Flex::align_items(FlexAlign::..)` |

A flex-child `div`'s visual `Frame` goes on the `FlexItem::frame(...)` so egui_flex draws it AT
the cell rect (which stretches with `align-items: stretch`). Wrapping the Frame INSIDE the
`add_ui` closure would shrink to content and defeat the stretch. A flex-child `div` that is itself
`display: flex` recurses via `Flex::add_flex` so its own layout runs (nested flex).

### Gotchas hit in Lab 4

22. **egui_flex 0.5.0 is the egui 0.33 line.** egui_flex tracks egui releases: 0.5.0→0.33,
    0.6.0→0.34, 0.7.0→0.35. Pin `=0.5.0` for the lab's egui 0.33.3.
23. **egui_flex defaults to `w_auto` (content-sized), not CSS's fill-available.** CSS `display: flex`
    defaults `width: auto` to fill the containing block; egui_flex defaults to content-size, which
    leaves `row.total_grow > 0` but `row.extra_space == 0`, so `flex-grow` distributes nothing. Fix:
    default unset width to `w_full()` (`Size::Percent(1.0)`) in the macro; explicit `width` wins.
24. **A flex child's `Frame` belongs on the item, not in the closure.** egui_flex draws
    `FlexItem::frame(Frame)` at the cell rect (lib.rs:999 `let frame = item.frame.unwrap_or_default()`).
    Putting the Frame inside `add_ui(.., |ui| Frame::show(ui, ..))` makes the Frame shrink to content
    within the cell — the cell stretches but the child's background doesn't follow. Pass the Frame
    via `item.frame(..)` and let the div's children draw inside the cell's content rect.
25. **Nested flex recurses through `add_flex`.** A flex-child `div` that is itself `display: flex`
    must lower via `Flex::add_flex(item.frame(..), inner_flex, |flex| { .. })`, NOT `add_ui` —
    otherwise the child's own flex layout never runs and its grow/justify are silently dropped.
26. **egui_flex stores item sizes across frames.** A layout with nested flex needs a few frames to
    converge (measure frame N, lay out frame N+1, at each depth). The render test runs 8 frames
    before the proof screenshot; a single `harness.run()` would show a half-laid-out frame.
27. **MVP limits (documented).** A flex-child div's `box-shadow`/`gradient` (Lab 3) is dropped —
    those paint passes need the `emit_element` Frame wrapper; only the flex *container* keeps them.
    `flex-shrink`/`flex-basis` parse but are unused. `for`/`if` bodies become a single flex item
    (the whole run draws into one cell); per-iteration items land in a later lab. `flex-wrap` and
    multi-line layout are out of scope.

## Lab 5 — xp.css surface (`var()` + `calc()`, `svg-load()`, `::before`/`::after`)

Closes the three gaps the Lab 3 generator-feasibility verdict called out as blocking unattended
xp.css translation: CSS custom properties + `calc()`, the `svg-load()` glyph pipeline, and
pseudo-elements. All three flatten in a proc-macro **pre-pass** before `simplecss` sees the
stylesheet, so every declaration value still reaches the property parsers as a concrete literal.
The baked-identifier invariant (no runtime cascade) holds.

Slice 1 (`var()` + `calc()`) is shipped. Slice 2 (`svg-load`) and slice 3 (`::before`/`::after`)
land in the same lab, appended below.

### Slice 1 — `var()` + `calc()` resolver (shipped)

`simplecss` 0.2.2 has no `:root` pseudo-class and no pseudo-element support (selector.rs:317-320:
unknown pseudo-classes log a warning and the rule is dropped wholesale). So `:root { --x: y; }`
blocks and `::before`/`::after` rules would silently vanish before reaching the cascade. Lab 5
runs its own text pre-pass (`preprocess_stylesheet`) that tokenizes the stylesheet brace-by-brace
(ignoring comments and at-rules), extracts `:root` declarations into a `Vars` map, peels
`::before`/`::after` rules into a `pseudo` list, and resolves `var()` + `calc()` in every
remaining declaration value before re-emitting the cleaned text for `simplecss`.

| value shape | resolution |
|---|---|
| `var(--x)` | looked up in the `:root` map; left verbatim if unresolved (visible failure) |
| `var(--x, fallback)` | fallback used when `--x` is unset; recursively substituted |
| `calc(<expr>)` | evaluated to a concrete `<number><unit?>`; first non-empty operand unit wins |
| nested `calc(calc(x) op y)` | flattened: inner `calc(` rewritten to `(` before tokenizing |
| custom prop referencing another prop | resolved by a fixpoint (depth-limited at 8 iterations) |

calc grammar: standard precedence (`* /` over `+ -`), parens, leading sign on numbers,
`(<unit>? number | number <unit>)`. Division by zero fails the calc (matches CSS: the whole
declaration is invalid). Malformed expressions (unbalanced parens, dangling operators) also fail.

`demo/xp.css` exercises the resolver end-to-end: the `:root` block defines `--button-face`,
`--window-frame`, `--button-highlight`, `--button-shadow`, `--bevel: 1px`, and the `button` rule's
outer bevel is rewritten as `inset calc(var(--bevel) * -1) calc(var(--bevel) * -1) var(--window-frame)`.
The cleaned text reaches the property parsers as `inset -1px -1px #0a0a0a` — byte-identical to the
pre-Lab-5 literal. Screenshots 06/07/08 and `expanded.rs` are byte-identical to their pre-Lab-5
committed versions (the strongest proof the resolver is value-preserving).

### Gotchas hit in Lab 5 (slice 1)

28. **`simplecss` 0.2.2 silently drops `:root` and `::before`/`::after` rules.** selector.rs:317-320
    logs `':root' is not supported. Selector skipped.` and returns `None`; the rule body is parsed
    (declarations consumed) but discarded. So the pre-pass MUST extract both before handing the
    rest to `simplecss` — there's no way to recover them from `StyleSheet::rules` after parsing.

29. **The pre-pass tokenizes the stylesheet brace-by-brace at the byte level.** It is ASCII-only
    (pushes `bytes[i] as char` into a `String`), which is fine for `xp.css` and the demo CSS
    (verified: no non-ASCII bytes in either). A non-ASCII stylesheet would need char_indices
    walking; deferred until it actually bites.

30. **calc div-by-zero fails the whole calc (returns `None`), matching CSS semantics.** The value
    resolver then leaves the literal `calc(...)` in the cleaned text so the failure is visible
    downstream (the property parser will reject it). Earlier draft silently produced `0`; that hid
    the bug.

31. **Nested `calc(calc(x) op y)` flattens by string-replacing inner `calc(` with `(` before
    tokenizing.** CSS treats `calc(calc(x))` as equivalent to `calc((x))`, so flattening to nested
    parens is semantically exact for the arithmetic subset supported here. Saves the tokenizer
    from needing a `calc` keyword token.

32. **Custom properties can reference other custom properties** (`--radio-total-width:
    calc(var(--radio-total-width-precalc))`, where precalc itself is `var(--a) + var(--b)`).
    Resolved by a depth-limited fixpoint (8 iterations). The fixpoint runs over the `Vars` map
    *before* `var()` substitution in declaration values, so by the time declaration values are
    resolved, every var chain has already bottomed out at concrete literals (or its own `calc()`
    string, which `resolve_value` then evaluates).

33. **`-1px + 1px` must produce `0`, not `-0`.** `format_number` normalizes negative zero to `"0"`
    so two resolution paths to the same value produce identical baked literals — important for
    `expanded.rs` determinism. Without this, `var(--zero)` where `--zero: calc(1px - 1px)` would
    bake as `-0px` and break byte-stability of the expansion.

### Slice 2 — `svg-load()` raster pipeline (shipped)

The Lab 3 verdict named `border-image: svg-load(...)` and the `::before`/`::after` glyph pipeline
as the second blocker for unattended xp.css translation. Slice 2 closes the asset-pipeline half:
the macro rasterizes the SVG at compile time and bakes the RGBA bytes as a literal, and the
runtime uploads once via `ctx.load_texture` (cached per-call-site via an `OnceLock<TextureHandle>`
static). resvg + usvg + tiny-skia live ONLY in the proc-macro crate; the lab demo binary (and any
future wasm target) never links them — proc-macros build for the HOST triple, not `--target`.

| layer | what runs there | deps |
|---|---|---|
| proc-macro crate (`macro/`) | compile-time rasterize via resvg | resvg + usvg + tiny-skia (pure-Rust, no native deps) |
| expansion output | baked `&[u8]` literal + `OnceLock<TextureHandle>` static + `Mesh::with_texture` paint | none |
| target binary (`demo/`, future wasm) | runtime `ctx.load_texture` (one upload per call site) + `Mesh::add_rect_with_uv` | egui only |

`demo/xp.css` exercises the path with `.check { width: 28px; height: 28px; background-image:
svg-load("checkmark.svg", 4); }`. The 7x7 source SVG rasterizes at 4x to 28x28; the bytes are
baked; `view_xp_glyph` renders the cell. The render test asserts >100 pure-black pixels in the
scene (the checkmark is the only pure-black source) and <25% of the image (sanity check against
the texture-stretching failure mode).

### Gotchas hit in Lab 5 (slice 2)

34. **resvg + usvg + tiny-skia live in the PROC-MACRO crate, never the target binary.** Proc-macros
    build for the HOST triple regardless of `--target`, so when the demo (or a future wasm shell)
    consumes `egui_rsx_macro`, the resvg code runs ONLY at compile time on the developer's machine.
    The wasm binary contains the rasterized bytes (a few KB) and zero resvg code. This is
    categorically different from runtime deps that pull wasm-hostile code into the target.

35. **egui 0.33's `Context::load_texture` takes 3 args (name, image, `TextureOptions`); 0.34+
    changed to 2.** Pin to 0.33.3 and pass `TextureOptions::LINEAR`. The macro emits the 3-arg
    form baked as a literal call.

36. **`ColorImage::from_rgba_unmultiplied` takes `[usize; 2]`, not `[u32; 2]`.** The macro casts
    raster dims to `usize` before baking. The `&[u8]` payload is the raw `tiny_skia::Pixmap::data()`
    output (RGBA premultiplied); for opaque-or-transparent SVGs (XP's checkmark/radio-dot) the
    premultiplied and unpremultiplied representations are identical, so the byte-passthrough is
    exact. For partial-alpha SVGs you'd want `ColorImage::from_rgba_premultiplied` instead.

37. **The texture is cached per-call-site via a `static OnceLock<TextureHandle>`.** First frame:
    construct ColorImage from the baked bytes, upload via `ctx.load_texture`, store the handle.
    Later frames: hit the `OnceLock`, no allocation. The handle lives for the process lifetime
    (the static never drops), which is fine for UI textures. Each call site gets a unique static
    name via a module-level `AtomicUsize` counter; the texture-manager string id
    (`"egui_rsx_svg_N"`) is also unique per call site.

38. **egui_flex 0.5 has `Flex::width/height` but NOT `FlexItem::width/height`.** A flex CHILD div
    cannot size itself directly: setting `width: 28px; height: 28px` on a flex child is silently
    dropped by egui_flex (it sees no basis/grow and sizes to content, which is 0x0 for an empty
    div). Workarounds: (a) make the child `display: flex` so it routes through `emit_flex` which
    honors width/height via `Flex::width/height`; (b) keep the child non-flex and add
    `ui::set_min_size` to force a sized Frame (the path the demo takes). The macro now does (b)
    automatically — `emit_element` honors explicit width/height via `ui.set_min_size` on the
    Frame's inner ui.

39. **A plain (non-flex) div sizes to content; an empty one is 0x0.** Without `ui.set_min_size`,
    a `div` with only `background-image` and `width`/`height` would paint nothing — the Frame is
    sized to its (empty) content, the rect is degenerate, the textured mesh covers zero pixels.
    `emit_element` now emits `ui.set_min_size(vec2(w, h))` inside the Frame::show closure when
    width and/or height are explicit (Points only; Percent has no referent for a non-flex div).

40. **Texture z-ordering requires a reserved slot, same as the gradient mesh.** Reserve
    `__img_slot = painter().add(Shape::Noop)` BEFORE `Frame::show`, then `painter().set(__img_slot,
    mesh)` AFTER the frame returns. The slot sits at the right paint-list index: under the
    children (which submit later) but over the gradient/outset mesh (which is in a separate
    `__bg` slot reserved before `__img_slot`). Without the reservation the texture paint would
    submit AFTER the children and render on top of them.

### Slice 3 — `::before` / `::after` pseudo-elements (shipped)

Closes the third gap from the Lab 3 generator-feasibility verdict. The macro pre-pass (slice 1)
already extracted `::before`/`::after` rules into a typed `PseudoRule { base, pseudo, decls }`
list; slice 3 wires that list into the cascade and emits each pseudo as a virtual child div.

| step | what happens |
|---|---|
| preprocess | peel `::before`/`::after` rules (slice 1); resolve var/calc in their decls |
| cascade | per element, parse each pseudo's `base` selector, match via simplecss, fold matching decls into `ElemStyles.before`/`after` slots |
| emit | `emit_element` calls `emit_pseudo` for each non-empty slot, before/after the children (block-flow stacking) |
| paint | `emit_pseudo` reuses the Lab 3 + Lab 5 machinery (gradient/outset mesh, bg-image texture, inset bevels) inside a Frame sized via `ui.set_min_size` |

`demo/xp.css` exercises both: `.checkbox::before` paints the etched 13x13 checkbox square
(white fill + 4-layer inset bevel = the `--border-field` stack from `_variables.scss`);
`.checkbox::after` paints a 14x14 checkmark glyph via `svg-load("checkmark.svg", 2)`. The render
test asserts >30 pure-black pixels (the ::after checkmark) AND >10 `#0a0a0a` pixels
(`var(--window-frame)`, which only the ::before bevel produces) — proves both pseudos painted.

### Gotchas hit in Lab 5 (slice 3)

41. **simplecss 0.2.2 has no `:root` AND no `::before`/`::after`.** Both get warned-and-dropped
    at selector.rs:317-320. The slice 1 pre-pass extracts `:root` for vars; slice 3 finally
    consumes the pseudo-element rules it also extracted (the `PseudoRule` list was carried unused
    through slices 1+2). Both extractions MUST be text-level: once simplecss parses, the rules
    are gone.

42. **Pseudo-element matching re-parses the base selector per element per rule.** `Selector::parse`
    returns Option; unknown pseudo-classes in the base (e.g. `input:checked + label` for the
    xp.css checkbox pattern) cause simplecss to silently drop the selector, so the pseudo never
    matches. The demo works around this by using a plain class selector (`.checkbox`). Real
    `:checked` support would need either a richer parser or a special-case matcher.

43. **Block-flow stacking only.** `::before` paints at the top of the parent's content area,
    `::after` at the bottom — Rust's default top-down layout. CSS `position: absolute` with
    `top`/`left` (the xp.css pattern for overlaying the checkmark on the box) is out of scope.
    The demo therefore stacks: box, label, check — visually not a real checkbox, but it proves
    the pseudo-element pipeline end-to-end.

44. **`content: "..."` is parsed but the literal text is dropped.** MVP pseudos render only the
    styled box (Frame + bg-image + bevels); no text inside the pseudo's Frame. Adding a label
    inside emit_pseudo is a small extension but deferred — xp.css's pseudos use `content: ""`
    (empty) anyway, so no demo rule exercises it.

45. **Cargo doesn't track files proc-macros read at expansion time.** Editing `demo/xp.css`
    alone does NOT trigger a rebuild of the demo crate — the macro reads the file during
    expansion, but cargo has no way to know. You must `touch demo/src/lib.rs` to force
    re-expansion. (Same applies to any svg-load path change.) This bit me during slice 3
    debugging: a CSS edit appeared to do nothing until I touched the source.

46. **Pseudo slots default to None and emit nothing.** If no `::before`/`::after` rule matches,
    `ElemStyles.before`/`after` stay `Option<ComputedStyle>::None`, and `emit_pseudo` short-
    circuits on the empty ComputedStyle. So adding pseudo support to `emit_element` doesn't
    change the output for elements without pseudo rules — screenshots 01-09 stay byte-identical.

## Lab 6 — components (`<PascalCase />` invocation)

Closes the `compile_error!` from Labs 1-5. dioxus-rsx parses an UppercaseIdent path followed by
`{ ... }` as a `BodyNode::Component`; Lab 6 finally lowers it. A component is a plain function
following a fixed naming convention so the macro can emit a call without any runtime crate
(no `Properties` trait, no `VComponent`, no virtual-dom reconciliation).

### Convention

```
    DEFINITION                          INVOCATION (rsx)
    ----------                          ----------------
    #[derive(Default)]                  egui_rsx! {
    struct XpButtonProps {                stylesheet: "xp.css",
        pub label: &'static str,          XpWindow { title: "Demo",
    }                                       XpGroupBox { legend: "Buttons",
    fn xp_button(                              XpButton { label: "OK" }
        ui: &mut egui::Ui,                  }
        props: XpButtonProps,             }
        _children: impl FnOnce(&mut egui::Ui),
    ) { ... }                           }
```

| step | what the macro emits |
|---|---|
| name | `<PascalCase>` → snake_case fn (`XpButton` → `xp_button`) + `<PascalCase>Props` type |
| fields | `name: value` pairs become struct-literal initializers; values pass through verbatim (no `.into()`) |
| spread | `..expr` (the dioxus spread syntax) replaces `..Default::default()` for pre-built props |
| default | absent fields get `..Default::default()` so `Props` MUST impl Default |
| children | trailing `\|ui: &mut egui::Ui\| { ...children stmts... }` closure |
| empty children | same closure shape, body is `{}` |
| `key:` | reserved (dioxus reconciliation hook); silently dropped since egui-rsx has no runtime vdom |
| quoted names (`"data-x": ...`) | `compile_error!` — can't map a string to a Rust field name |

Inside a component's own egui_rsx! block, splice children with a raw expr `{ children(ui) }` —
the macro lowers that to a single `children(ui);` statement inside whatever Frame closure wraps
it. Edition-2021 disjoint captures mean the closure consumes `children` by move (FnOnce), and the
parent Frame's `FnOnce` receiver accepts that.

### Demo

`view_components` (screenshot 12) composes the three `Xp*` components defined in `demo/src/lib.rs`:

```rust
XpWindow { title: "Component scene",
    XpGroupBox { legend: "Buttons",
        XpButton { label: "OK" }
        XpButton { label: "Cancel" }
    }
}
```

The render test asserts: (1) the Luna-gradient title bar paints a blue band (proves `XpWindow`
ran and applied `.title-bar`), (2) the title text is white, (3) the egui widget tree contains
labels "OK", "Cancel", and "Buttons" (kittest widget query, robust to anti-aliasing). 01-11 stay
byte-identical; 12 is new.

### Gotchas hit in Lab 6

47. **dioxus-rsx uses BRACE syntax for components, not JSX angle brackets.** `<XpButton />` is
    a parse error. Component invocation is `XpButton { ... }` (uppercase ident + brace). The
    angle-bracket form is JSX/TS, not rsx. Wasted a build cycle writing `<XpWindow>...</XpWindow>`
    before reading `node.rs:87-95`.

48. **Snake-case conversion is per-uppercase-letter.** `XpGroupBox` → `xp_group_box`, NOT
    `xp_groupbox`. The convention splits on every uppercase letter, so `GroupBox` becomes
    `group_box`. Acronyms get per-letter splits too: `HTMLParser` → `h_t_m_l_parser`. Acceptable
    for the lab; component names tend to be CamelCase. The fn MUST be named to match or you get
    `cannot find function xp_group_box in this scope` at the call site.

49. **Children closure parameter MUST be named `ui`.** The macro emits children stmts against
    the ambient `ui`. If the closure parameter is `_ui` or `_`, the children capture the OUTER
    `ui` and you hit `cannot borrow value as mutable more than once at a time` because the
    `name(ui, ...)` call owns the same `&mut`. Naming the param `ui` shadows; the children bind
    to the parameter; the closure captures nothing from outside.

50. **`Props` field types must match the literal form, no `.into()`.** The macro never injects
    `.into()` — `label: "OK"` (a `&'static str` literal in rsx) requires `label: &'static str`
    in the Props struct. For owned `String`, the user writes `label: { "OK".to_string() }`
    explicitly via the `{expr}` raw-expr form. The lab demo uses `&'static str` for all string
    props to avoid per-frame allocation.

51. **`key:` is silently dropped.** dioxus uses `key` for virtual-dom reconciliation; egui-rsx
    has no runtime vdom, so the macro skips it. Writing `key: "my-key"` on a component doesn't
    error, but doesn't do anything either. The unit test `component_emits_function_call` checks
    that the key's value doesn't leak into the Props initializer.

52. **`Custom(...)` quoted attribute names error.** `"data-x": "foo"` (with the quoted name) is
    valid rsx for HTML elements, but for components it's a `compile_error!` — there's no Rust
    field name to map a quoted string to. The user must use plain identifiers.

53. **Pixel-exact color asserts fail on small anti-aliased text.** The groupbox legend "Buttons"
    is 12px in `#003c74`; pure `(0, 60, 116)` has 0 hits in the rendered image because every
    glyph pixel is AA-shifted. The render test uses a kittest widget query (`get_by_label`) to
    check the label exists instead of pixel-counting. Pixel asserts are reliable for solid fills
    (backgrounds, bevels) but unreliable for thin text strokes.

### Slice 2 — `#[component]` attribute (shipped)

Slice 1 left per-component boilerplate: a manual `#[derive(Default)] struct NameProps { ... }`
plus a wrapper fn that destructures props and forwards. Slice 2 kills both. The user writes a
single fn with positional args; the macro generates the Props struct + Default + wrapper.

```
    DEFINITION (slice 2)                        EXPANDS TO (slice 1 shape)
    ----------                                  -------------------------
    #[component]                                fn xp_button_def(ui, label, _children) {
    fn xp_button(                                   // user's body, renamed
        ui: &mut egui::Ui,                          egui_rsx! { ... button { "{label}" } }
        label: &'static str,                    }
        _children: impl FnOnce(&mut egui::Ui),  #[derive(Default, Clone, Debug)]
    ) {                                          struct XpButtonProps { pub label: &'static str }
        egui_rsx! { ... }                       fn xp_button(
    }                                                ui: &mut egui::Ui,
                                                     props: XpButtonProps,
                                                     children: impl FnOnce(&mut egui::Ui),
                                                 ) { xp_button_def(ui, props.label, children) }
```

Convention (rigid, positional — names don't matter, position does):

| arg position | role | generated treatment |
|---|---|---|
| first | `ui: &mut egui::Ui` | pass-through to the user's body |
| middle (zero or more) | props | each becomes a `Props` struct field + the wrapper reads `props.<field>` |
| last | `children: impl FnOnce(&mut egui::Ui)` | pass-through; the user accepts it as `children` or `_children` |

The Props struct gets `#[derive(Default, Clone, Debug)]` so missing fields fall back to
`Default::default()` and the struct is cheaply cloneable for snapshots / testing. With zero
middle args the struct is a unit struct (`struct FooProps;`).

The user's fn body is renamed to `<name>_def` so the wrapper can take the original name and
match the slice-1 invocation convention exactly. The wrapper forwards `props.<field>` per
middle arg in source order, so the user's body sees the same positional args it declared.

### Gotchas hit in Lab 6 (slice 2)

54. **The user's fn is renamed, not replaced.** `#[component] fn xp_button(...)` becomes
    `fn xp_button_def(...)` in the output (the user's body) PLUS a generated `fn xp_button(...)`
    wrapper. Don't write a separate `xp_button` — that conflicts with the generated one. The
    user only writes the body once.

55. **`#[component]` requires `impl FnOnce(&mut egui::Ui)` as the LAST arg.** The macro detects
    "children" by POSITION (last arg), not by name or type. If the last arg is missing or isn't
    typed `impl FnOnce(...)`, the wrapper signature still expects children at the call site, but
    the user's body won't get it. Always include the children param even if unused (name it
    `_children`).

56. **The wrapper preserves the user's `vis`, `generics`, and `where_clause`.** A `pub async fn`
    with generics becomes a `pub async fn` wrapper with the same generics. The wrapper's body is
    a single call to `<name>_def`, so async/generics propagate naturally. (Async is mostly
    pointless in immediate-mode egui, but the macro doesn't police it.)

57. **`expand_component` is unit-tested without invoking the proc-macro machinery.** The test
    `component_attribute_generates_wrapper` parses a fn via `syn::parse2`, calls
    `expand_component` directly, and asserts on the token-stream contents. This avoids the
    circular-dependency problem of testing a proc-macro from its own crate.

## Lab 7 — reactivity (`Mutable<T>` drives rsx)

egui-rsx is immediate-mode: the macro emits code that runs every frame against the ambient
`ui`. So `Mutable<T>::get()` inside an rsx block reads the latest value with zero wiring — the
"reactivity" is just egui's existing per-frame re-execution. The ONE thing egui doesn't do
automatically is wake up when idle: if no input is pending, egui sleeps. To make external
mutations visible, the application (not the macro) wires `Mutable::signal` to
`ctx.request_repaint()`. The lab test sidesteps this by driving frames manually via the kittest
harness; the production wiring is documented below.

This mirrors the game's existing architecture: `rust-sim/shell/src/kneeman.rs` holds the sim
state in `Mutable<SimState>` (BehaviorSubject-style). The eventual godot-rsx bridge renders
`egui_rsx!` blocks against that cell — rsx reads `.get()`, the shell's existing signal
subscription repaints on sim step. No new reactivity layer to build.

### Demo

```rust
pub fn view_reactive(ui: &mut egui::Ui, counter: &Mutable<i32>) {
    let count = counter.get();
    egui_rsx! {
        stylesheet: "xp.css",
        div { class: "window",
            div { class: "title-bar", label { class: "title-text", "Reactive counter" } }
            div { class: "window-body",
                label { "count: {count}" }
                button { onclick: move || counter.set(count + 1), "increment" }
            }
        }
    }
}
```

The render test (screenshots 13/14/15) exercises three reactivity paths:

| frame | trigger | assertion |
|---|---|---|
| 13 | initial `Mutable::new(0)` | label `count: 0` in the egui tree |
| 14 | `counter.set(7)` between frames (external mutation) | label `count: 7` appears, `count: 0` gone, pixels differ |
| 15 | `increment` button click (in-rsx handler) | label `count: 8`, pixels differ from 14 |

The frame-14 path is the production case: an outside-of-egui mutation (a network message, a
fixed-step sim tick, a timer) is visible to the rsx block on the next frame. The frame-15 path
is the user-driven case: the button onclick closure mutates the same Mutable, and the rsx block
re-reads it on the next egui pass.

### Production wiring (signal → request_repaint)

The test drives frames manually because kittest's `harness.run()` is on demand. In a real app
(egui's eframe/eflow wrapper), egui sleeps when idle — external `Mutable::set` wouldn't trigger
a repaint by itself. The shell wires a one-time subscription alongside the Mutable:

```rust
let ctx = egui::Context::clone();
let stop = counter.signal().for_each(move |_| {
    ctx.request_repaint();
    async {}
});
// hold `stop` for the lifetime of the Mutable / window
```

This is outside the macro's scope: rsx is a render technology, not a runtime. The shell owns
the Mutable + the signal subscription + the repaint trigger. The macro just makes sure the rsx
block reads `.get()` and renders the current value when the next frame runs.

### Gotchas hit in Lab 7

58. **`Mutable<T>::get()` requires `T: Copy`.** For `i32`, `f32`, `bool`, structs of Copy fields
    — works directly. For non-Copy payloads (`String`, `Vec`, the game's `SimState`), use
    `.get_cloned()` (returns a `T` via `Clone`) or `.signal_ref()` (yields `&T` references). The
    AGENTS.md note for `kneeman.rs` calls this out: identity holds a `String`, so it uses
    `.get_cloned()`. The lab's `Mutable<i32>` sidesteps the issue.

59. **The onclick closure captures `count` by value, not the Mutable by reference.** Writing
    `onclick: move || counter.set(counter.get() + 1)` reads the FRESH value of `counter` at
    click-time. Writing `onclick: move || counter.set(count + 1)` (with `count` snapshotted at
    frame start) reads the STALE value. Both are correct in different contexts; the lab uses the
    snapshot form so the click handler is independent of when the closure runs vs when the frame
    captured state. (For high-frequency state this matters; for a counter it's immaterial.)

60. **No `try_get_by_label` — kittest's non-panicking API is `query_by_label`.** Returns
    `Option<Node>` instead of panicking. The macro doesn't care; this is a test-side gotcha.
    Useful for asserting a label is GONE after a state change (Lab 7 frame 14: old `count: 0`
    must not linger after the counter moved).

61. **`futures-signals` pulls in `serde` + `gensym` + a couple pin-project deps.** Adds ~6 deps
    to the demo's lockfile. Acceptable for the lab; the game's `rust-sim/shell/Cargo.toml`
    already has the same pin so there's no version drift. The dep is on the DEMO only, not the
    macro crate — the macro itself stays free of runtime dependencies (its job is compile-time
    expansion only).

## Running

```
cd labs/rsx-egui-mvp
cargo test                 # builds macro + demo, runs both render tests, writes screenshots/*.png
```

Regenerate `expanded.rs` (debug dump baked into the macro, no cargo-expand needed). The dump fires
only for the STYLED invocation (`stylesheet:` present), so `expanded.rs` shows the baked CSS
literals:

```
touch demo/src/lib.rs
EGUI_RSX_DUMP="$PWD/expanded.rs" cargo build -p egui-rsx-demo
```

## Screenshots (the proof)

Rendered headless via `egui_kittest` with the wgpu feature (Metal on this mac). The test clicks
the button, drains the intent into state, and asserts both `state.count` and the rendered pixels
changed.

| file | shows |
|---|---|
| `screenshots/01-initial.png` | `count: 0`, `[increment]`, `alpha`, `beta` — inside the div group border |
| `screenshots/02-after-click.png` | `count: 1` after one click + drain |
| `screenshots/03-if-branch.png` | `count: 3`, plus the `high` label from the `if count > 2` branch |
| `screenshots/04-styled.png` | Lab 2 styled view: `#ece9d8` panel, `#0054e3` border, white-on-blue `.title`, `#333` labels, `#f0f0ea` button |
| `screenshots/05-styled-hover.png` | button hovered → fill repaints `#f0f0ea` → `#fff7e0` (egui_kittest `Node::hover()` works) |
| `screenshots/06-xp-window.png` | Lab 3 XP window: Luna blue vertical-gradient title bar, raised bevel `OK` button, etched groupbox |
| `screenshots/07-xp-hover.png` | `OK` button hovered (fill lifts `#dfdfdf` → `#e8e8e0`) |
| `screenshots/08-xp-pressed.png` | `OK` button held down → bevel inverts (sunken): light now bottom-right, dark top-left |
| `screenshots/09-flex-layout.png` | Lab 4 flexbox: column-flex root, full-width header (stretch), row-flex toolbar, content-row with `.fixed` (100px) beside `.grow` (`flex-grow:1` fills the remainder) |
| `screenshots/10-xp-glyph.png` | Lab 5 slice 2: `background-image: svg-load("checkmark.svg", 4)` rasterized at macro time, baked bytes uploaded once via `ctx.load_texture`, painted as a textured mesh. The 7x7 source checkmark hits a 28x28 cell |
| `screenshots/11-xp-pseudo.png` | Lab 5 slice 3: `.checkbox::before` paints the etched 13x13 box (white fill + 4-layer inset bevel); `.checkbox::after` paints the 14x14 checkmark via svg-load. Block-flow stacking (box, label, check); CSS absolute positioning out of scope |
| `screenshots/12-components.png` | Lab 6: `XpWindow { ... XpGroupBox { ... XpButton { ... } } }` composed via component invocation. Each `<PascalCase />` lowers to a plain function call (`xp_window(ui, XpWindowProps { .. }, \|ui\| { ... })`); same visual shape as 06-xp-window but factored into reusable components |
| `screenshots/13-reactive-zero.png` | Lab 7: `Mutable<i32>` as state. Initial render reads `counter.get()` → 0. Immediate-mode reactivity: no signal wiring inside the view, no use_state, no diffing |
| `screenshots/14-reactive-seven.png` | Lab 7: external mutation. `counter.set(7)` called BETWEEN frames (outside the rsx block); the next frame's rsx reads the new value. Pixels differ from 13 |
| `screenshots/15-reactive-clicked.png` | Lab 7: in-rsx handler. The `increment` button's onclick closure mutates the same Mutable; next frame shows `count: 8`. Proves the closure path and the read path share the cell |

`04`/`05` come from `styled_view_bakes_css`, which also runs the pixel-color assert: it counts
pixels exactly equal to `#ece9d8` (the `.panel` background-color) and requires > 1000, proving the
CSS value survived parse → cascade → baked literal → `Frame::fill` → wgpu render, plus that the
inactive button fill `#f0f0ea` and the hover fill `#fff7e0` reach real pixels.

## Dependency pins

Exact-pinned because dioxus-rsx tracks dioxus internals and its AST churns between releases.

| crate | version | why this one |
|---|---|---|
| `dioxus-rsx` | `=0.6.2` | last 0.6.x; AST parses standalone (see below) |
| `syn` | `=2.0.118` | `full` for Expr/Pat inside for/if |
| `quote` | `=1.0.46` | |
| `proc-macro2` | `=1.0.106` | dioxus-rsx also wants `span-locations`; cargo unifies |
| `prettyplease` | `=0.2.37` | only for the `EGUI_RSX_DUMP` debug path |
| `simplecss` | `=0.2.2` | CSS2 parse + selector matching + specificity (Lab 2); resvg/usvg's parser |
| `egui` | `=0.33.3` | matches the game's shipped egui (vendored gdext-egui pins it); the macro's emitted APIs (`CornerRadius::ZERO`, `Stroke::NONE`, `Mesh::colored_vertex`, `is_pointer_button_down_on`) all exist in 0.33.3 |
| `egui_kittest` | `=0.33.3` | features `wgpu` + `snapshot`; tracks the egui line |
| `egui_flex` | `=0.5.0` | flexbox layout (Lab 4); 0.5.0 is the egui 0.33 line (0.6→0.34, 0.7→0.35) |
| `resvg` | `=0.47.0` | Lab 5 SVG raster orchestrator (proc-macro only; pure-Rust, no native deps) |
| `usvg` | `=0.47.0` | Lab 5 SVG parser (resvg companion; same version line) |
| `tiny-skia` | `=0.12.0` | Lab 5 rasterizer (resvg companion; pure-Rust Skia subset) |
| `image` | `=0.25.10` | save `RgbaImage` from `harness.render()` |

## Gotchas hit while building

1. **dioxus-rsx AST parses standalone — no dioxus_core context needed at parse time.**
   `CallBody`, `BodyNode`, `Element`, `Attribute`, etc. all implement `syn::parse::Parse`, and
   parsing pulls in zero dioxus runtime. `dioxus_core` only shows up in the AST's `ToTokens`
   impls, which we don't call. So `syn::parse_macro_input!(input as CallBody)` Just Works with
   the library crate alone. This is the whole reason the lab is viable; it was the main risk in
   the plan and it did not bite.

2. **The AST is deeper than docs.rs shows.** docs.rs renders the type list but not field types
   (33% doc coverage on 0.6.2). Had to read the crate source to learn the real shapes:
   - `CallBody { body: TemplateBody, .. }`, `TemplateBody { roots: Vec<BodyNode>, .. }` — the
     node list you want is `call_body.body.roots`, not a field on CallBody directly.
   - `BodyNode` variants: `Element`, `Component`, `Text(TextNode)`, `RawExpr(ExprNode)`,
     `ForLoop(ForLoop)`, `IfChain(IfChain)`.
   - `Element { name: ElementName, raw_attributes: Vec<Attribute>, children: Vec<BodyNode>, .. }`.
     Use `raw_attributes` (lossless, pre-merge); `merged_attributes` is for dioxus's own codegen.
   - `ForLoop { pat: syn::Pat, expr: Box<syn::Expr>, body: TemplateBody, .. }`.
   - `IfChain { cond: Box<Expr>, then_branch: TemplateBody, else_if_branch: Option<Box<IfChain>>,
     else_branch: Option<TemplateBody>, .. }` — else-if is a nested `IfChain`, recurse on it.

3. **rsx text is an `IfmtInput`, and its own `ToTokens` is exactly what egui wants.**
   `TextNode { input: HotReloadFormattedSegment, .. }` and `HotReloadFormattedSegment.formatted_input`
   is an `IfmtInput`. `IfmtInput::to_tokens` emits a bare `&str` literal for a static string, or
   `::std::format!(..)` when it has splices — no dioxus types. So `label { "count: {state.count}" }`
   becomes `ui.label(::std::format!("count: {0:}", state.count))` for free by reusing that impl,
   rather than re-deriving format args. `{state.count}` is a field access (not a bare ident) so it
   goes positional (`{0:}`); a bare `{name}` stays `format!("{name}")`.

4. **A proc-macro cannot emit `//` comments.** The plan wanted `class:` "recorded as a comment".
   Token streams carry no comments (they are whitespace, stripped by the lexer). So the emitter
   records the class as an inert `let _egui_rsx_class = "panel";` binding — visible in `expanded.rs`,
   underscore-prefixed so it never warns, and dead (egui has no styling here; that is a later lab).

5. **`onclick` closures are `PartialClosure`, not `syn::ExprClosure`.** dioxus wraps event handlers
   in its own `PartialClosure` type (for partial-expansion autocomplete). It still `ToTokens` back
   to a normal closure, so `(#handler)()` works. The demo uses a zero-arg `|| out.push(Msg::Inc)`
   to match the plan's `(h)()` call shape; a real event handler taking `|e|` would need an argument.

6. **`egui_kittest` needs the builder + `wgpu` feature to render; `new_ui` alone can't.**
   `Harness::new_ui(..)` uses a `LazyRenderer` whose `render()` errors. Use
   `Harness::builder().wgpu().build_ui(..)`; then `harness.render()` returns `image::RgbaImage`.
   We save that directly instead of `harness.snapshot(name)` — `snapshot()` diffs against a
   committed baseline and panics on first run unless `UPDATE_SNAPSHOTS=1`, whereas `render()+save`
   gives the PNG unconditionally and we assert pixel inequality ourselves.

7. **Interior mutability for the harness closure.** `build_ui` holds the view closure for the
   harness lifetime, so it captures `state`/`out` by shared reference. To also mutate them between
   `run()`s (the drain step), both are `RefCell`; the closure borrows at frame time, the test
   borrows between frames, no aliasing conflict.

8. **`render()` paints a mouse-cursor overlay** at the last hover position. After a click the
   cursor sits on the button, which would clutter the PNG. `harness.remove_cursor(); harness.run();`
   before rendering drops it, so the screenshots show only the UI.

## Gotchas hit in Lab 2 (styling)

9. **`class:` value extraction needs `IfmtInput::to_static`.** `class: "panel"` parses to
   `AttributeValue::AttrLiteral(HotLiteral::Fmted(seg))` where `seg.formatted_input` is an
   `IfmtInput`. `IfmtInput::to_static() -> Option<String>` returns `Some` only when every segment
   is a literal (no `{expr}` splice), which is exactly the static-class case selectors can match.
   `HotLiteral` is re-exported from the crate root (`dioxus_rsx::HotLiteral`).

10. **simplecss lowers `.class` to an attribute selector.** There is no dedicated class token in the
    `Element` trait — `.panel` becomes `attribute_matches("class", AttributeOperator::Contains("panel"))`
    (`~=` semantics: whitespace-separated word match). Implement that arm or class selectors silently
    never match. `#id` similarly lowers to `attribute_matches("id", Matches(..))`.

11. **Compile-time cascade = re-run matching per interaction state.** egui has no runtime cascade to
    lean on, so `:hover`/`:active` are baked as three separate `ComputedStyle`s (base/hover/active).
    Each is the same specificity-ordered fold with the pseudo-class flag flipped in the
    `Element` impl's `pseudo_class_matches`. A `button:hover` rule (specificity `[0,1,1]`) overlays
    the plain `button` rule (`[0,0,1]`) only in the hover pass. The result lands in
    `ui.visuals_mut().widgets.{inactive,hovered,active}`, scoped and restored after the button call.

12. **Button fill is `weak_bg_fill`, not `bg_fill`.** egui buttons are "optional-fill" widgets: their
    background comes from `WidgetVisuals::weak_bg_fill`. Setting only `bg_fill` does nothing visible
    for a button. We set both to be safe, but `weak_bg_fill` is the one that paints.

13. **egui_kittest CAN hover.** `Node::hover()` sends `Event::PointerMoved(rect.center())`, enough to
    put the button in its `hovered` visuals slot for the next frame — so `05-styled-hover.png` is
    real, not a stretch drop. Caveat: do **not** call `remove_cursor()` before rendering the hover
    frame; it sends `PointerGone`, which drops the pointer and un-hovers the button. The cursor
    overlay therefore shows in `05` (expected — it is why the button is hovered).

14. **AST-pointer identity keys the per-element styles.** The macro walks the tree twice (once to
    build the match arena + cascade, once to emit), and `BodyNode` has no id. We key the computed
    styles by `el as *const Element`; the parsed `body` is immutable for the macro's lifetime, so the
    pointers are stable across both walks. `BodyNode::Element(Element)` is inline (not boxed), which
    is fine as long as the owning `Vec` never reallocates — it does not, `body` is read-only.

15. **What egui could not express.** No box-shadow (the `.title` blue bar has no drop shadow; egui
    `Frame` has shadows but the subset omits the property). No per-side border/padding (`Margin::same`
    / a single `Stroke` only). Label `background-color` via `RichText` tints only the text run's
    background, not a full-width bar — acceptable for the `.title` demo but not true block backgrounds.
    (Lab 4 lifts the layout-width limit for `display: flex` containers via egui_flex; plain `div`s
    still size to content.)

## Out of scope (next labs)

Components, focus handling, futures-signals holes, `flex-wrap`/multi-line + per-iteration flex
items for `for` loops, a flex-child div's Lab 3 box-shadow/gradient (needs the emit_element Frame
wrapper), inheritance beyond direct color/font-size, `!important`, media queries, runtime restyle.
