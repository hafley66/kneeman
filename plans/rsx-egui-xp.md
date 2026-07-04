# rsx-egui Lab 3: XP/Luna look — box-shadow bevels + gradients (2026-07-04)

Extend labs/rsx-egui-mvp to prove the XP (Luna) / 98 look renders in egui through the
compile-time CSS dialect. Survey result (this session): nothing in the egui ecosystem covers
the two property families that make the look — multi-layer `box-shadow` (incl. `inset` bevel
stacks) and `linear-gradient` backgrounds. egui_css (runtime, 5 commits, WIP) doesn't do
either; theme crates are palettes only. This lab is the novelty claim, so evidence quality
matters: screenshots + pixel asserts, same as Labs 1-2.

## Read first (the intermediaries matter)

- plans/rsx-egui-mvp.md — Labs 1-2 spec + Status appendices (what already works).
- labs/rsx-egui-mvp/README.md, macro/src/lib.rs (property lowering starts ~line 551),
  demo/ + its styles.css, expanded.rs, the screenshot harness used for 01-05.
- Reference CSS: /Users/chrishafley/projects/instant/node_modules/xp.css/gui/*.scss
  (readable source: _buttons.scss, _window.scss, _variables.scss) and dist/XP.css
  (lowered values). Read-only; copy values out, never edit there.

## Scope: two new properties, zero regressions

1. **`box-shadow`** — parse the comma-separated layer list; each layer is
   `[inset] <x> <y> [blur] [spread] <color>`.
   - inset, blur 0 (the XP/98 bevel case: stacked 1-2px insets, light top/left + dark
     bottom/right): lower to 1px edge rects painted INSIDE the widget rect after
     allocation, in declaration order (first layer paints last / innermost, matching CSS).
   - non-inset, blur 0: rects painted behind/outside the widget rect.
   - blur > 0: out of scope — emit as an inert comment binding with a reason, like the
     Lab 2 unsupported-property convention.
2. **`background: linear-gradient(<angle>, <stop>, <stop>[, ...])`** — egui `Mesh` quad
   with per-vertex colors. Vertical + horizontal angles only; multi-stop = stacked quads.
   Luna title bar is a vertical multi-stop blue — that's the target.
3. The existing 6 properties (background-color, color, border, border-radius, padding,
   font-size) and all Lab 1-2 tests/screenshots keep passing untouched.

## Deliverable demo scene: an XP window

One rsx scene styled by an `xp.css`-derived stylesheet in the demo crate:

- title bar: Luna blue vertical gradient + white bold title text
- a raised button (bevel via inset shadow stack) with `:hover` and `:active` states
  (pressed = inverted bevel, exactly how 98.css does it)
- a groupbox/fieldset with the etched 2-tone border

Take values from xp.css where they map; hand-lower where they don't. Every rule in the
demo stylesheet gets a comment naming the xp.css selector it came from, so the translation
is auditable line by line.

## Acceptance

1. `cargo test` green in the lab workspace; Labs 1-2 tests and screenshots unchanged.
2. New screenshots via the existing harness: `06-xp-window.png`, `07-xp-hover.png`,
   `08-xp-pressed.png` in labs/rsx-egui-mvp/screenshots/.
3. Pixel asserts: bevel edge pixels (light at top-left edge, dark at bottom-right;
   inverted when pressed) and title-bar gradient (top pixel vs bottom pixel colors).
4. expanded.rs regenerated so the macro output stays inspectable.
5. Status appendix appended to THIS file: which xp.css declarations mapped mechanically,
   which needed hand-lowering and why, and a verdict on "could a generator translate
   xp.css's button/window rules without a human in the loop".

## Stretch (only if all of the above is green first)

Data-URI SVG → texture: rasterize one xp.css SVG glyph (e.g. the checkbox check) at macro
or build time (resvg/usvg) into an egui texture. If it drags, skip and note it in Status.

## Fences

Writable: labs/rsx-egui-mvp/**, this file (Status appendix only). Everything else
read-only. Do NOT touch rust-sim/** — the game tree has unrelated in-flight work. The lab
is its own cargo workspace; keep it that way (don't add it to rust-sim's members).

## Gotchas (paid for previously — don't re-derive)

- egui pinned 0.33.3 (match the lab's existing pin; rust-sim resolves the same). A `Frame`
  has ONE shadow and one stroke — that's exactly why box-shadow lowering is painter calls
  (`ui.painter().rect_filled` / `Mesh`) around/inside the allocated rect, not Frame fields.
- Paint-behind: grab `ui.painter()` and a rect before/after `allocate_exact_size`, or use
  `painter_at`; shape order within one layer is submission order.
- Proc-macro output cannot carry comments — Lab 1's convention is an inert `let` binding;
  reuse it for unsupported declarations.
- simplecss 0.2.2 does selector MATCHING only; property values are parsed by our own code
  in the macro crate. The box-shadow and gradient value parsers live next to the existing
  6 (macro/src/lib.rs ~551).
- Screenshot harness already exists (produced 01-05); reuse it, don't invent a second one.

## Status (2026-07-04) — SHIPPED, green

`cargo test` green in the lab: 3 render tests (`rsx_egui_pipeline_renders_and_reacts`,
`styled_view_bakes_css`, new `xp_window_scene`), zero warnings. Lab 1-2 screenshots 01-05
regenerate byte-identical (git shows only 06/07/08 added, 01-05 unmodified). No new dependencies;
no files touched outside `labs/rsx-egui-mvp/**` and this appendix.

Two properties added to the macro (`macro/src/lib.rs`), same compile-time cascade as Lab 2 (every
value a baked literal, `simplecss` for selector matching only, values parsed by our own code):

- **`box-shadow`** — layer list `[inset] <ox> <oy> [blur] [spread] <color>` (`parse_box_shadow`,
  paren-aware comma split). inset+blur0 → `ui.painter().rect_filled` 1-2px edge bands INSIDE the
  allocated rect, submitted in **reverse** declaration order (CSS paints first-declared on top;
  egui last-submitted on top). Non-inset+blur0 on a container → solid rects offset outside, drawn
  into a reserved `Shape::Noop` slot behind the frame. blur>0 / spread≠0 / outset-on-button /
  gradient-on-button → inert `let _egui_rsx_unsupported_N = "<reason>";` bindings (Lab 1 convention).
- **`background: linear-gradient(<dir>, <stop>%, …)`** — `parse_linear_gradient` → an `egui::Mesh`
  of per-vertex-colored quads (`colored_vertex`+`add_triangle`, one quad per stop pair) set into a
  reserved behind-slot. Vertical + horizontal only; off-axis angles snap to the nearest axis;
  auto-position stops default endpoints to 0/1 and interpolate interior gaps.

### Evidence

- `screenshots/06-xp-window.png` — Luna blue vertical-gradient title bar, raised bevel `OK` button,
  etched groupbox, `#ece9d8` window with a 2-tone bevel.
- `screenshots/07-xp-hover.png` — `OK` hovered (fill `#dfdfdf` → `#e8e8e0`).
- `screenshots/08-xp-pressed.png` — `OK` held down (raw `PointerButton{pressed:true}`, no release);
  the bevel inverts (sunken).
- Pixel asserts in `xp_window_scene`: **bevel edges** — raised button top+left edge-band mean
  luminance > bottom+right by ≥40 (06); inverted (bottom+right > top+left by ≥40) when pressed (08).
  **Gradient endpoints** — topmost blue pixel of the title bar (`#0997ff`, g=151) greener than the
  bottommost (`#003dd7`, g=61) by ≥40. Asserts test *direction* (light↔dark, green delta) so AA on
  the edges can't flake them.
- `expanded.rs` regenerated: `view_styled` (Lab 2 baked literals) then `view_xp` (Lab 3) appended —
  shows the reserved `Shape::Noop` slot, the gradient `Mesh` `colored_vertex` quads, and the
  per-state `rect_filled` bevel bands selected by `is_pointer_button_down_on()`/`hovered()`.

### xp.css → demo/xp.css: mechanical vs hand-lowered

| demo rule | source | mechanical? |
|---|---|---|
| `.window` background `#ece9d8`, padding `3px` | XP.css `.window` | mechanical (values copied) |
| `.window` box-shadow (4-layer grey bevel) | gui/_variables.scss `--border-window-outer/inner` expanded | mechanical (var expansion by hand) |
| `.title-bar` `linear-gradient(180deg, …)` | XP.css `.title-bar` | mechanical (stops copied; dropped one duplicate `#06f` anchor) |
| `.title-text` white, `13px` | gui/_window.scss `.title-bar-text` + XP.css | mechanical |
| `button` box-shadow (raised bevel) | gui/_buttons.scss `--border-raised-outer/inner` expanded | mechanical |
| `button:active` box-shadow (sunken bevel) | gui/_buttons.scss `&:active` `--border-sunken-*` | mechanical |
| `button` background `#dfdfdf` | `--button-face` | mechanical |
| `.groupbox` etched 2-tone border | **hand-lowered**: xp.css `fieldset` uses `border-image: svg-load(groupbox-border.svg)` (an SVG, no box-shadow) — substituted `--border-sunken-outer` groove | hand |
| `button:hover` fill lift | **hand-lowered**: 98/Luna buttons have no hover rule; added so 07 differs | hand (demo-only) |
| `button` = 98 bevel stack (not the Luna gradient button) | **choice**: XP.css Luna `button` is `linear-gradient(180deg,#fff,#ecebe5 86%,#d8d0c4)` + 1px border, NOT a bevel. The plan explicitly targets the inset bevel + inverted-pressed case ("exactly how 98.css does it"), so the demo button is the 98 bevel, and the gradient goes on the title bar. | choice |
| `.window` = 4-layer grey (not XP.css's 6-layer blue) | **choice**: XP.css `.window` is a 6-layer blue inset stack; our N-layer parser handles it, but the 4-layer grey `--border-window-*` reads cleaner. | choice |

### Generator-feasibility verdict

For the two families this lab added — **inset box-shadow bevel stacks and the title-bar
linear-gradient** — a generator could translate xp.css's `button` and `.window`/`.title-bar` rules
with **no human in the loop**, given one preprocessing pass: a `var(--*)` resolver that inlines the
`:root` custom properties (xp.css writes bevels as `box-shadow: var(--border-raised-outer),
var(--border-raised-inner)`; we expanded those to hex by hand, but that expansion is a pure lookup).
After var-expansion the values are exactly what `parse_box_shadow` / `parse_linear_gradient` already
consume, and the edge-band / mesh lowering is deterministic. The mapping "inset offset+sign → which
edge, color → band fill" needs no judgment.

What blocks a *fully hands-off* generator on the rest of xp.css is **outside** box-shadow/gradient:
`border-image: svg-load(...)` on `fieldset` (needs SVG raster, the skipped stretch item); `calc()`
in radio/checkbox spacing; `::before`/`::after` pseudo-elements for checkmarks and title-bar-control
glyphs; `display:flex`/`justify-content` layout; `outline`/`text-shadow`/`letter-spacing`. None of
those are box-shadow or gradient. So: **button + window bevel/gradient rules → yes, generatable
unattended; the full widget set → no, blocked by SVG border-image, calc, pseudo-elements, and flex.**

### Plan-vs-reality corrections

- **egui pin is 0.35.0, not 0.33.3.** The plan's Gotchas say "egui pinned 0.33.3 (match the lab's
  existing pin)", but the lab (and Lab 1-2 Status) already pin `egui`/`egui_kittest` `=0.35.0`. I
  matched the real 0.35 API: `CornerRadius::ZERO`, `Stroke::NONE`, `Mesh::colored_vertex`,
  `Shape::Mesh(Arc<Mesh>)` via `Mesh: Into<Shape>`, `Response::is_pointer_button_down_on()`. The
  plan's core claim ("a `Frame` has ONE shadow and one stroke → lower box-shadow to painter calls")
  is correct and is exactly what shipped.
- **Title bar doesn't span the full window width.** Nested egui `Frame`s size to content, so the
  gradient bar is as wide as its text + padding, not the whole window. Width/flex layout is the
  taffy lab (already out of scope per Lab 2); the gradient still renders with correct vertical
  endpoints, which is what the assert checks.
- **Stretch (SVG glyph → texture) skipped.** All of 1-4 landed green first, but the fieldset
  border-image is the same SVG-raster problem and the checkbox glyph would need resvg/usvg wired
  into the build. Left out to keep the lab dependency-free; noted as the standing blocker above.

Files: `labs/rsx-egui-mvp/{macro/src/lib.rs, demo/src/lib.rs, demo/xp.css (new), demo/tests/render.rs,
expanded.rs, README.md, screenshots/{06-xp-window,07-xp-hover,08-xp-pressed}.png (new)}`.

## Status — Lab 5 (xp.css surface: `var()` + `calc()`, `svg-load()`, `::before`/`::after`) — SHIPPED, green

Lab 3's generator-feasibility verdict named three blockers for unattended xp.css translation
outside box-shadow/gradient: `border-image: svg-load(...)`, `calc()` in radio/checkbox spacing,
and `::before`/`::after` pseudo-elements for checkmarks/title-bar-control glyphs. Lab 5 closes
the value-level + asset-pipeline + pseudo-element halves. All three flatten in a proc-macro
**pre-pass** before `simplecss` sees the stylesheet, so every declaration value still reaches the
property parsers as a concrete literal. The baked-identifier invariant holds.

Three slices, three commits (slice 2's got absorbed into parallel agents' bundled commits; the
stray debug file got a cleanup commit; slice 3 landed cleanly):

### Slice 1 — `var()` + `calc()` resolver
Text pre-pass tokenizes the stylesheet brace-by-brace (comment- and at-rule-aware), extracts
`:root{--x:y;}` blocks into a `Vars` map, peels `::before`/`::after` rules into a typed
`PseudoRule` list, resolves var chains via a depth-limited fixpoint, and evaluates every
`calc(<expr>)` to a concrete `<number><unit?>` (precedence + parens + sign flips + nested
`calc(calc(x) op y)` flattened via string replace). `simplecss` 0.2.2 has no `:root` pseudo-class
and no pseudo-element support (selector.rs:317-320 warns and drops the rule), so both MUST be
text-extracted before parse. `demo/xp.css` rewrites the button's outer bevel as
`inset calc(var(--bevel) * -1) calc(var(--bevel) * -1) var(--window-frame)` — resolves to the
pre-Lab-5 literal `inset -1px -1px #0a0a0a`, and screenshots 06/07/08 + `expanded.rs` are
byte-identical to their pre-Lab-5 committed versions.

### Slice 2 — `svg-load()` raster pipeline
The macro reads `demo/*.svg`, rasterizes via resvg 0.47 + usvg 0.47 + tiny-skia 0.12 (all
pure-Rust, no native deps), bakes the RGBA bytes as a `&[u8]` literal, and the runtime uploads
once via `ctx.load_texture(name, ColorImage::from_rgba_unmultiplied, TextureOptions::LINEAR)`
cached per-call-site by an `OnceLock<TextureHandle>` static. resvg lives ONLY in the proc-macro
crate; the demo binary (and any future wasm target via the gdext shell) never links it. This is
categorically different from the matchbox/ggrs/js-sys wasm pain in AGENTS.md — proc-macros build
for the HOST triple, never the target. The render test asserts >100 pure-black pixels for the
rasterized 7×7 checkmark at 4x scale → 28×28 cell.

### Slice 3 — `::before` / `::after` pseudo-elements
The slice-1 `PseudoRule` list is finally consumed. Per element, the cascade re-parses each
pseudo's `base` selector via `simplecss::Selector::parse`, matches it, and folds matching decls
into `ElemStyles.before`/`after` slots (independent of base/hover/active). `emit_element` calls
the new `emit_pseudo` helper before/after the children (block-flow stacking — CSS `position:
absolute` is out of scope). `emit_pseudo` reuses the Lab 3 + Lab 5 paint machinery (gradient/
outset mesh, bg-image texture, inset bevels) inside a Frame sized via `ui.set_min_size`.
`demo/xp.css` adds `.checkbox::before` (13×13 etched box, the `--border-field` bevel stack) and
`.checkbox::after` (14×14 checkmark via svg-load); the render test asserts both via color-
specific pixel counts (`#000000` for the check, `#0a0a0a` for the box's inner bevel).

### Generator-feasibility verdict (revised)

The Lab 3 verdict said: "button + window bevel/gradient rules → yes, generatable unattended;
the full widget set → no, blocked by SVG border-image, calc, pseudo-elements, and flex."
Lab 5 closed three of those four blockers (calc, SVG via svg-load, pseudo-elements; flex was
already Lab 4). Remaining blocker for a fully hands-off xp.css generator:

- **`border-image: svg-load(groupbox-border.svg)`** on fieldset — 9-slice border imaging, not
  glyph raster. Different raster path than the one we built (would need 9 regions, edge repeat,
  center fill). Substituted with the hand-lowered etched groove in Lab 3.
- **CSS `position: absolute`** for overlaying pseudo-elements (the real XP checkbox pattern is
  `::before`+`::after` positioned over the label, not block-flow stacked). Out of MVP scope.
- **`:checked`, `:focus`, `:disabled`** pseudo-classes — simplecss 0.2.2 silently drops rules
  using them, so the cascade misses any rule keyed off input state. A richer matcher or
  special-case handling would unblock the full form-widget set.

Files: `labs/rsx-egui-mvp/{macro/{Cargo.toml (+resvg/usvg/tiny-skia), src/lib.rs},
demo/{xp.css, src/lib.rs, tests/render.rs, checkmark.svg (new)}, expanded.rs, README.md,
screenshots/{10-xp-glyph, 11-xp-pseudo}.png (new)}`.
