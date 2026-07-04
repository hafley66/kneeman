# rsx-egui integration into rust-sim/shell

Status: deferred. Labs 1-7 (in `labs/rsx-egui-mvp/`) prove the macro end-to-end against headless
egui_kittest; the next phase ports it into the game's shell. This doc captures what we found when
we looked at the gap, and the three candidate pilot surfaces ranked by risk.

## Where the lab stands (committed)

| lab | shipped | commit |
|---|---|---|
| 1-3 | div/button/label, `if`/`for`, CSS literal baking, XP bevel + gradient | `f33c6f4`, `f5a92ab` |
| 4 | `display: flex` via egui_flex | `76d1c82` |
| 5 slice 1 | `var()` + `calc()` resolver via macro pre-pass | `0a60704` |
| 5 slice 2 | `background-image: svg-load()` via resvg/usvg/tiny-skia (proc-macro-only) | `93fc71b` / `cd39a8f` |
| 5 slice 3 | `::before`/`::after` pseudo-elements via pre-pass + cascade matching | `3086864` |
| 6 slice 1 | Component invocation (`<PascalCase />` -> snake_case fn call) | `af43934` |
| 6 slice 2 | `#[component]` attribute (autogen Props struct + Default + wrapper) | `0117fd7` |
| 7 | `Mutable<T>` reactivity (immediate-mode; external `.set()` visible next frame) | `ab612af` |

Tests: 8 render + 19 unit green; screenshots 01-15 committed.

## What the integration would require

### 1. Path dependency across workspaces

`rust-sim/Cargo.toml` is a workspace; `labs/rsx-egui-mvp/` is a separate workspace. A path dep
from `shell/Cargo.toml` works:

```toml
egui-rsx-macro = { path = "../../labs/rsx-egui-mvp/macro" }
```

Verified path. The macro crate's own deps (resvg/usvg/tiny-skia/simplecss) compile for the HOST
triple only -- they never appear in the cdylib's link line, native or wasm. Build time cost:
~5-10s one-time on first build (cached after).

### 2. egui version alignment (already satisfied)

- shell: `egui = "0.33"` (`rust-sim/shell/Cargo.toml:21`)
- macro demo: `egui = "=0.33.3"` (`labs/rsx-egui-mvp/demo/Cargo.toml:8`)
- vendored gdext-egui 0.4.1: pinned to egui 0.33

The macro emits standard egui 0.33 APIs (`Frame::show`, `ui.label`, `ui.painter().rect_filled`,
`Color32::from_rgba_unmultiplied`, `ColorImage::from_rgba_unmultiplied`). All work under
gdext-egui, which just hands the macro an `&mut egui::Ui` to draw into. No API drift.

### 3. The theme-abstraction mismatch (the real blocker)

`rust-sim/shell/src/ui/themes/mod.rs:9-27` defines `Theme` as a trait the menu is generic over:

```rust
pub trait Theme {
    fn install(&self, _ctx: &egui::Context) {}
    fn window(&self, ctx: &egui::Context, title: &str, add: impl FnOnce(&mut egui::Ui, egui::Vec2));
    fn dialog(&self, ctx: &egui::Context, title: &str, add: impl FnOnce(&mut egui::Ui));
    fn button(&self, ui: &mut egui::Ui, label: &str) -> egui::Response;
    fn nav_item(&self, ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response;
}
```

Two impls: `dark::Dark` (debug panel) and `xp::Xp` (menu). Screens are written as
`fn view<T: Theme>(&self, ui, theme: &T, cx, out)` and call `theme.button(ui, "...")` etc.

The rsx grammar has no notion of "call a method on a trait object passed by reference." Every
rsx tag lowers to a fixed egui call (`button { ... }` -> `ui.button(...)`); there's no
parameterization. Three ways to bridge:

| option | cost | tradeoff |
|---|---|---|
| A. Add a `theme` namespace to rsx (`theme.button { ... }` -> `theme.button(ui, ...)`) | medium: macro needs a new emit arm + a way to reference the in-scope `theme` ident | closes the gap generally, but only the menu has a `theme` in scope |
| B. Use raw-expr escape hatch (`{ theme.button(ui, "...").clicked() }`) everywhere | zero macro work | rsx value-add drops to near-zero -- you're writing egui inside braces |
| C. Don't use rsx for theme-bound screens; use it only for theme-free surfaces | zero macro work | keeps the lab output isolated to new code |

Option C is what the pilot recommendations below assume.

### 4. Widget gaps (smaller blocker)

The menu uses these egui widgets that aren't in the rsx grammar:

```
ui.add_space         -- 9 call sites in menu/
ui.horizontal        -- 7
ui.selectable_label  -- 6
ui.vertical          -- 4
ui.separator         -- 1
```

(`grep -hoE "ui\.(selectable_label|horizontal|vertical|checkbox|radio_value|slider|add_space|separator|scope|menu_button|toggle_value)" rust-sim/shell/src/ui/menu/*.rs | sort | uniq -c`)

Each maps to a new emit arm:
- `add_space` -> `{ ui.add_space(N); }` (or a spacing control element)
- `horizontal`/`vertical` -> new container tags (`HBox { ... }` / `VBox { ... }`), or reuse
  `display: flex; flex-direction: row/column` from Lab 4 via egui_flex
- `selectable_label` -> `<Selectable selected={mode==m} label={m} onclick={...} />` as a component
- `separator` -> a div with `border-top: 1px solid var(--button-shadow)` (already in the lab's
  CSS vocabulary)

The horizontal/vertical mapping is the highest-value add (flex from Lab 4 covers it); the others
are small.

### 5. Reactivity is already there

`rust-sim/shell/src/ui/menu/router.rs:243-247` -- `MenuCtx` already holds:

```rust
pub state: &'a Mutable<SimState>,
pub tune: &'a Mutable<Tune>,
pub charsel: &'a Mutable<[i64; 2]>,
pub net: &'a Mutable<NetDebug>,
pub identity: &'a Mutable<Identity>,
```

The Lab 7 pattern (`.get()` inside the rsx block; the shell wires `signal -> request_repaint`
externally) maps 1:1. No new reactivity layer to build -- this is the integration point's
strongest asset.

## Pilot candidates (ranked)

### A. New "About" screen (lowest risk, lowest value)

Add a 7th route `Route::About` + a ZST `About` screen rendered entirely via `egui_rsx!{}`.
Content: version, build hash, link to the project, credits. No theme dependency (uses the lab's
xp.css directly); no Mutable reads beyond `identity`.

| | |
|---|---|
| scope | new file `rust-sim/shell/src/ui/menu/about.rs` (60-80 LOC); one entry added to `NAV` in `mod.rs:21`; new variant in `Route` enum |
| risk | minimal -- additive only, no existing code touched |
| bar | `cargo check` in rust-sim/; visual verification requires running the Godot editor |
| value | proves the macro + path dep + cdylib build all work end-to-end; gives a visible artifact in the running game |
| downside | doesn't exercise real menu plumbing (intent push, theme, Mutable reads) -- purely demonstrative |

### B. Debug panel port (highest value, highest risk)

`rust-sim/shell/src/ui/debug.rs` is the largest non-menu egui surface (~1000+ LOC). It has dozens
of sliders + many `Mutable<T>` reads -- exactly the use case rsx was designed for. A port would:

- Replace the manual `egui::Frame::group` + label + slider repetitions with `egui_rsx!{}` blocks
  parameterized over the Mutable cells.
- Eliminate the bulk of the manual layout code.
- Exercise the Lab 7 reactivity pattern at scale.

| | |
|---|---|
| scope | wholesale rewrite of `debug.rs`; touches every debug slider in the game |
| risk | high -- debug panel is the only way to tune `Tune` mid-match; breaking it stalls the dev loop |
| bar | `cargo check`; runtime verification requires running the game, clicking through every slider, confirming the sim still responds |
| value | largest LOC reduction; proves rsx scales past toy examples |
| downside | high blast radius; not reversible without git revert |

### C. Character-select grid (medium risk, medium value)

`rust-sim/shell/src/ui/menu/characters/` -- a grid of fighter portraits with selection state in
`Mutable<[i64; 2]>`. Natural rsx + Lab 4 flexbox fit (grid = nested flex). Each cell is a
component (`CharButton { index, portrait, selected }`).

| | |
|---|---|
| scope | rewrite of `characters/*.rs` (~few hundred LOC); uses `Mutable<[i64; 2]>` from MenuCtx |
| risk | medium -- character select is player-visible; visual regressions are obvious but gameplay impact is low (selection is just an index) |
| bar | `cargo check`; visual verification via Godot editor |
| value | demonstrates flex + components + Mutable reads in one place |
| downside | touches theme code (portraits use theme styling); porting this requires resolving the theme mismatch (section 3 above) first |

## Recommended sequence (when this lands)

1. **Option A first (About screen).** Validates the path dep + cdylib build with minimal blast
   radius. Single-commit; rollback is trivial.
2. **Then widget-gap work in the lab.** Add `HBox`/`VBox` (or push flex via Lab 4 grammar) +
   `selectable_label` as a component. Lab-only; no shell changes.
3. **Then Option C (character select).** Real-world port that exercises the gap work. Resolves
   the theme mismatch (section 3) along the way -- probably via Option A's "theme namespace in
   rsx" since by then the value justifies the macro work.
4. **Defer Option B (debug panel) until the rsx grammar is stable.** The debug panel changes
   often; rewriting it then churning it would be wasted work. Port it last, when the grammar has
   settled.

## Things this plan does NOT do

- Add new rsx grammar (HBox/VBox, theme namespace). Those are lab-side decisions and live in
  `labs/rsx-egui-mvp/` -- they don't need rust-sim/ scope expansion.
- Touch the web build. The lab's macro is host-triple-only for its heavy deps; the path dep
  shouldn't affect emscripten. But the godot web export is the most-likely place for a regression
  to land (per the AGENTS.md notes about threaded wasm + gdext-egui + `open` crate). Any
  integration commit needs a `just godot-wasm` cycle as a separate verification step.
- Address the `open` crate. Already solved by the vendored gdext-egui patch
  (`rust-sim/vendor/gdext-egui/`); the macro path dep doesn't reintroduce it.

## Files

- `labs/rsx-egui-mvp/` -- the macro + demo (Labs 1-7)
- `rust-sim/shell/Cargo.toml` -- where the path dep lands
- `rust-sim/shell/src/ui/menu/{mod.rs, router.rs, rules.rs, characters/}` -- integration targets
- `rust-sim/shell/src/ui/themes/mod.rs` -- the Theme trait (the macro/grammar gap)
- `rust-sim/shell/src/ui/debug.rs` -- the largest non-menu egui surface (pilot candidate B)
