# rsx → egui MVP lab (2026-07-04)

Prove the pipeline `dioxus-rsx grammar → custom proc-macro emitter → egui immediate-mode calls`
with a tiny standalone crate and headless screenshot proof. Context: the menu wants Solid/rsx-shaped
notation over egui today, with a paved migration to dioxus-native/Blitz if that engine matures
(pre-alpha as of 2026-07). Writing components in ACTUAL rsx grammar makes that migration "swap the
macro import", not a rewrite. Parser is `dioxus-rsx` (dioxus ships it as a library crate with a
public AST precisely for external tooling: hot-reload and `dioxus fmt` consume it).

## Layout (everything under labs/rsx-egui-mvp/, own workspace, NOT part of rust-sim)

```
labs/rsx-egui-mvp/
  Cargo.toml          # workspace: members = ["macro", "demo"]
  macro/              # proc-macro crate: dioxus-rsx (pinned exact), syn, quote, proc-macro2
  demo/               # egui + egui_kittest (wgpu, snapshot features) + the macro
  screenshots/        # committed PNGs — the proof
  expanded.rs         # cargo-expand (or equivalent) output of the demo view — the intermediary
  README.md           # pipeline walkthrough + gotchas found while building
```

## Macro surface (MVP)

```rust
egui_rsx! {
    div { class: "panel",
        label { "count: {state.count}" }
        button { onclick: || out.push(Msg::Inc), "increment" }
        for name in &state.rows {
            label { "{name}" }
        }
        if state.count > 2 { label { "high" } }
    }
}
```

Expands against ambient `ui: &mut egui::Ui`; event handlers and holes close over whatever the
call site has in scope (`state`, `out`). No runtime crate needed for MVP — expansion is plain
egui calls.

## Signatures

```rust
// macro/src/lib.rs
#[proc_macro]
pub fn egui_rsx(input: TokenStream) -> TokenStream;
// parse with dioxus_rsx::CallBody (syn::parse), then fold:
fn emit_body(body: &CallBody) -> TokenStream2;
fn emit_node(node: &BodyNode) -> TokenStream2;
// BodyNode arms to support: Element, Text, ForLoop, IfChain, RawExpr.
// Component: out of scope (stretch goal only if trivial).
```

Element → egui mapping (MVP table, hardcoded in the emitter):

| rsx | egui emission |
|---|---|
| `div { ... }` | `egui::Frame::group(ui.style()).show(ui, \|ui\| { ...children... })` |
| `button { onclick: h, "text" }` | `if ui.button("text").clicked() { (h)(); }` |
| `label { "..." }` / bare text | `ui.label(format!(...))` — rsx text is an IfmtInput; translate its segments to `format!` args (MVP: support `{expr}` splices, skip format specs) |
| `for pat in expr { ... }` | literal `for` loop |
| `if cond { ... } else { ... }` | literal `if`/`else` |
| `class:` attr | recorded as a `// class: ...` comment in expansion (styling is a later lab) |

## Demo

```rust
struct AppState { count: i32, rows: Vec<String> }
enum Msg { Inc }
// view(ui, &state, &mut out) — body is one egui_rsx! block
// update: drain Vec<Msg> AFTER the ui pass (the intent-dam pattern from the game menu)
```

## Proof harness

`egui_kittest` (the official egui test harness; wgpu + snapshot features render headless — Metal
on this mac — and write PNGs):

1. `Harness::new_ui(|ui| view(ui, &state, &mut out))`, snapshot → `01-initial`
2. `harness.get_by_label("increment").click()`, step, drain msgs into state, snapshot → `02-after-click`
3. assert `state.count == 1` AND the rendered label text changed; snapshot the >2 branch → `03-if-branch`
4. copy the snapshot PNGs into `screenshots/` under those stable names.

If kittest fights the sandbox/GPU, fallback: `eframe` window + `ViewportCommand::Screenshot`,
saving PNGs manually. Screenshot-in-filesystem is the acceptance bar either way.

## Acceptance

1. `cargo test` green inside labs/rsx-egui-mvp.
2. ≥ 3 PNGs in screenshots/ demonstrating the click actually changed rendered output.
3. expanded.rs checked in showing the real expansion of the demo view.
4. README.md documents the pipeline and every gotcha hit (dioxus-rsx API surprises especially).
5. Zero edits outside labs/rsx-egui-mvp/ (other agents are working in rust-sim/), except appending
   a `## Status` section to THIS file when done.

## Risks / notes

- `dioxus-rsx` tracks dioxus internals and churns; pin an exact version, read its docs.rs/source
  for the AST shape rather than assuming. If `CallBody` parsing needs dioxus-core context in the
  pinned version, drop to the lowest-level parse entry that works standalone.
- rsx text interpolation (`"count: {state.count}"`) has its own formatting AST; MVP supports plain
  expression splices only.
- Keep futures-signals OUT of the MVP: plain `&mut state` + drained `Vec<Msg>`. Signal holes are
  the next lab, not this one.
- This lab intentionally proves notation only — no theming, no CSS, no focus handling.

## Status (2026-07-04) — SHIPPED, green

Built at `labs/rsx-egui-mvp/` as a standalone two-crate workspace (`macro/` + `demo/`). No parent
workspace exists at repo root and `rust-sim/` uses explicit members, so the lab is fully isolated.
`cargo test` passes; the render test writes three PNGs that visibly differ.

Pinned: `dioxus-rsx =0.6.2`, `syn =2.0.118`, `quote =1.0.46`, `proc-macro2 =1.0.106`,
`prettyplease =0.2.37` (macro); `egui =0.35.0`, `egui_kittest =0.35.0` (wgpu+snapshot),
`image =0.25.10` (demo).

Key finding on the main risk: **dioxus-rsx 0.6.2's AST parses fully standalone**. `CallBody` and
every node type implement `syn::parse::Parse` with no dioxus_core context at parse time; the only
place `dioxus_core` appears is the AST's own `ToTokens`, which we never call. `syn::parse_macro_input!(input as CallBody)` then `call_body.body.roots` gives the `Vec<BodyNode>` we fold into egui.

Deviations from plan:
- **`class:` is emitted as an inert `let _egui_rsx_class = "..";` binding, not a `//` comment.**
  Proc-macro token streams cannot carry `//` comments. The binding is visible in `expanded.rs`,
  never warns, and is dead (no styling this lab). Documented in README gotcha 4.
- **`expanded.rs` produced by a debug dump baked into the macro** (`EGUI_RSX_DUMP=<path>` env),
  not `cargo expand` (not installed). The plan explicitly allowed either. Real expansion, pretty-
  printed via prettyplease.
- **Screenshots use `harness.render()` + `image::save`, not `harness.snapshot()`.** `snapshot()`
  diffs a committed baseline and panics on first run without `UPDATE_SNAPSHOTS=1`; `render()+save`
  is unconditional and we assert pixel inequality directly. Both need the `wgpu` feature + builder
  (`new_ui` alone has no renderer). README gotcha 6.

Screenshots (all 300x220, distinct md5s):
- `labs/rsx-egui-mvp/screenshots/01-initial.png` — `count: 0`, increment, alpha, beta
- `labs/rsx-egui-mvp/screenshots/02-after-click.png` — `count: 1` after click + drain
- `labs/rsx-egui-mvp/screenshots/03-if-branch.png` — `count: 3` + `high` (if-branch revealed)

Files: `labs/rsx-egui-mvp/{Cargo.toml, README.md, expanded.rs, macro/{Cargo.toml,src/lib.rs},
demo/{Cargo.toml,src/lib.rs,tests/render.rs}, screenshots/*.png}`.

## Lab 2: CSS-ish styling (2026-07-04)

Extend the same lab so `class:` attrs resolve against a real `.css` file — the "CSS at build
time, egui at runtime" route. The dialect stays maximally jsx-y: rsx bodies keep plain
`class: "panel"`, styling lives in `demo/styles.css`, nothing style-shaped appears in the view code.

### The trick that makes this cheap

The macro sees the WHOLE element tree at expansion time (tags, classes, ancestry), so selector
matching for static selectors happens AT COMPILE TIME: the emitter resolves each element's
matching rules and bakes the computed values straight into the egui calls. No shadow tree, no
runtime cascade, no stylo. `:hover`/`:active` need no frame-lag tricks either — egui already has
per-state widget visuals (`visuals.widgets.{inactive,hovered,active}`), so pseudo-class rules map
statically onto those slots inside a scoped visuals override.

### Stylesheet subset (demo/styles.css)

```css
.panel  { background-color: #ece9d8; border: 1px solid #0054e3; border-radius: 4px; padding: 8px; }
.title  { color: #ffffff; background-color: #0054e3; font-size: 14px; }
label   { color: #333333; }
button  { background-color: #f0f0ea; color: #222222; border-radius: 3px; }
button:hover { background-color: #fff7e0; }
```

Properties (only these): `background-color`, `color`, `border` (width+color shorthand),
`border-radius`, `padding`, `font-size`. Selectors: element, `.class`, `element.class`,
descendant (`.panel button`), `:hover`/`:active` on button. Specificity: class > element,
later wins on ties (document whatever the chosen parser provides).

### Mechanics

- Macro input grows an optional header: `egui_rsx! { stylesheet: "styles.css", div { ... } }`;
  path resolves against `CARGO_MANIFEST_DIR` of the caller. Missing file = compile_error!.
- CSS parsing inside the proc macro: `simplecss` (lightweight CSS2 parser with selector matching
  + specificity, used by resvg) or a hand-rolled subset parser — implementer's pick, justify in
  README. lightningcss is overkill here.
- Property → egui mapping: `background-color`/`border`/`border-radius`/`padding` on containers →
  `egui::Frame { fill, stroke, corner_radius, inner_margin }`; `color`/`font-size` on label/button
  text → `RichText`; button colors → scoped `ui.visuals_mut()` override
  (`widgets.inactive.weak_bg_fill`, `widgets.hovered.*` for `:hover`, etc.). Document what egui
  cannot express (e.g. multiple box-shadows) as it comes up.
- `Style` values live in the expansion as literals — check expanded.rs shows real baked colors.

### Acceptance (adds to Lab 1's)

1. `cargo test` green; existing 3 PNGs regenerate unchanged in look for the unstyled view (keep
   an unstyled view variant so lab 1's proof stays alive).
2. New PNGs: `04-styled.png` (XP-flavored colors visibly applied) and, if egui_kittest can
   simulate pointer hover, `05-styled-hover.png` (stretch — drop with a README note if kittest
   can't hover).
3. A pixel-color assert: sample a panel-interior pixel and assert it equals the CSS
   `background-color` (proves the value survived the whole pipeline, not just "something drew").
4. expanded.rs regenerated showing baked style literals.
5. README: dialect reference table (selector/property support matrix) + gotchas.
6. Same fence: labs/rsx-egui-mvp/ only, plus a `## Status (Lab 2)` appendix here.

### Out of scope (still)

Layout properties (width/flex/margin-collapsing — taffy is a later lab), inheritance beyond
color/font-size direct application, `!important`, media queries, runtime restyle.

## Status (Lab 2) (2026-07-04) — SHIPPED, green

`class:` attrs now resolve against `demo/styles.css` at macro-expansion time. The view code stays
jsx-y (`class: "panel"` only); the macro matches selectors against the static element tree and
bakes computed values into the egui calls as literals. `cargo test` passes (2 tests). Both the
unstyled `view` (Lab 1) and the new `view_styled` are exercised.

Parser: **`simplecss =0.2.2`** (resvg/usvg's CSS2 parser). It hands over `StyleSheet::parse`,
`Rule{selector,declarations}`, `Selector::{specificity,matches}`, and an `Element` trait we
implement over a flattened arena view of the rsx tree (`MatchNode{arena,idx,hover,active}`).
lightningcss rejected as overkill (browser-grade CSS3, large dep tree in a proc macro).

`stylesheet:` header: peeled off the token stream **before** `CallBody::parse` via a `RsxInput:
Parse` that peeks `ident :` (top-level rsx nodes are always `tag {`, so `ident :` unambiguously
flags the header), consumes `stylesheet : "lit" ,`, hands the rest to CallBody. Path resolves
against the caller crate's `CARGO_MANIFEST_DIR`; missing file → `compile_error!`.

Compile-time cascade: per element we bake three `ComputedStyle`s (base/hover/active) — the same
specificity-ordered fold with the pseudo-class flag flipped in `pseudo_class_matches`. No runtime
cascade. `:hover`/`:active` land in scoped `ui.visuals_mut().widgets.{inactive,hovered,active}`,
restored after the button call.

Support matrix (selectors): element, `.class`, `element.class`, descendant, `:hover`/`:active` on
button. Properties: `background-color`, `color`, `border` (width+color), `border-radius`, `padding`
(single value), `font-size`. Property→egui: container `background-color`/`border`/`border-radius`/
`padding` → `Frame{fill,stroke,corner_radius,inner_margin}`; text `color`/`font-size`/
`background-color` → `RichText`; button fill → `weak_bg_fill` (NOT `bg_fill`; buttons are
optional-fill widgets).

Acceptance:
1. `cargo test` green; unstyled `view` takes the byte-identical Lab 1 emission path (gated on
   `StyleCtx::styles.is_some()`), so 01/02/03 regenerate unchanged in look.
2. `04-styled.png` (XP colors visibly applied) + `05-styled-hover.png` — egui_kittest CAN hover
   (`Node::hover()` sends `PointerMoved`), so 05 shipped (not dropped).
3. Pixel-color assert present + passing: counts pixels exactly `#ece9d8` (`.panel` bg) and requires
   > 1000; also asserts `#f0f0ea` (button inactive) and `#fff7e0` (hover) reach pixels.
4. `expanded.rs` regenerated — shows baked `Color32::from_rgba_unmultiplied(236,233,216,255)` etc.
5. README: selector/property matrix + parser justification + header-parsing note + 7 new gotchas.

Deviations / egui limits:
- **expanded.rs now dumps the STYLED view** (`EGUI_RSX_DUMP` gated on `styles.is_some()`), since
  that is where the baked literals live. A header comment notes the unstyled variant still expands
  as Lab 1.
- **egui could not express:** box-shadow (subset omits it), per-side border/padding (`Margin::same`
  + single `Stroke` only), and label `background-color` tints only the text run via `RichText`
  (not a full-width block bar).
- **Per-element styles keyed by `*const Element`** (AST-pointer identity) since `BodyNode` has no
  id; the parsed `body` is immutable so pointers are stable across the match-build and emit walks.

Files: `labs/rsx-egui-mvp/{demo/styles.css (new), macro/{Cargo.toml,src/lib.rs}, demo/{src/lib.rs,
tests/render.rs}, expanded.rs, README.md, screenshots/04-styled.png, screenshots/05-styled-hover.png}`.
