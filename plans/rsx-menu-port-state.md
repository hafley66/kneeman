# rsx-menu-port worktree state

Branch `rsx-menu-port` in this worktree. Status: 7 of 8 menu modules ported to egui-rsx; the
eighth (`menu/mod.rs`, the dispatcher) deliberately deferred. `cargo check` clean. Not run in
the Godot editor from this worktree -- the visual verification is the user's call when merging.

## What's ported

| file | LOC | approach |
|---|---|---|
| `menu/feel.rs` | 22 | full rsx: `.groupbox` chrome + labels via string interpolation |
| `menu/background.rs` | 19 | full rsx: chrome + label + single button (onclick closure) |
| `menu/rules.rs` | 35 | rsx chrome + raw-expr body for `selectable_label` (not in rsx grammar) |
| `menu/items/mod.rs` | 36 | rsx chrome + native `for` loop with label string interp; raw-expr for loop-body click handlers (closure-capture reborrow limit) |
| `menu/controls.rs` | 91 | rsx chrome (`.groupbox` + `.legend`); raw-expr body for `egui::Grid` + RichText styling |
| `menu/characters/mod.rs` | 161 | rsx chrome; raw-expr for Grid + multi-click sequence |
| `menu/network.rs` | 186 | rsx chrome; raw-expr for status chip + Grid + multi-click |
| `menu/mod.rs` | 484 | **NOT PORTED** (dispatcher + chrome -- see below) |

## What's deferred

`menu/mod.rs` -- the dispatcher -- wraps all screens in `theme.window(ctx, title, |ui, body_max|
...)`. That window helper (`themes/xp.rs:107-200` `frame_window`) does:

1. `egui::Area::new(...).anchor(Align2::CENTER_CENTER, ...).constrain_to(screen).show(...)` --
   centered, viewport-clamped floating layer.
2. `ui.set_max_width(max_outer.x); ui.set_max_height(max_outer.y);` -- clamps content to a
   fraction of viewport + hard cap + margin floor.
3. A custom `egui::Frame::NONE` with stroke/fill/corner_radius for the window border.
4. A separate inner area for the title bar (gradient blue in XP theme).
5. A ScrollArea inside the body, sized by the `body_max` argument the closure receives.

None of those have rsx grammar. They're structural Rust. A "port" would either:

- Add `Area`/`Anchor`/`set_max_width` to the rsx grammar (large; not worth it for one site).
- Replace `theme.window(...)` with a non-theme `xp_window_frame(ctx, title, ...)` helper that
  keeps the structural Rust but uses CSS-computed values for the frame stroke/fill. Drops the
  Theme trait indirection without rewriting the dispatcher logic.
- Leave the dispatcher alone (current state). The screens still get the rsx chrome; the
  outer window chrome stays theme-driven.

The third option is what the worktree currently does. The Theme trait (`themes/mod.rs:9-27`)
stays in place; the dispatcher's chrome (`window`, `dialog`, `nav_item`, `button`) keeps using
it. The 7 ported screens ignore the `theme` arg (named `_theme` in their signatures) because
the trait signature still threads it through.

## Closure-capture limit (the main grammar pain point)

Multiple `theme.button(ui, "X").clicked()` calls in sequence can't be rewritten as rsx
`button { onclick: move || out.push(...), "X" }` literals when `out: &mut Vec<Intent>`. Each
`move ||` would consume `out` (a `&mut T` is moved, not reborrowed, into a `move` closure), and
the second closure errors with `use of moved value: out`.

This is a real ergonomic limit of the rsx grammar for Rust's ownership model. Three ways out:

1. **Raw-expr escape hatch** (used here): write the click handling imperatively as
   `{ if ui.button("X").clicked() { out.push(...) } }`. Loses rsx ergonomics for the button row
   but keeps the chrome in rsx. Used in: rules, items, characters, network.
2. **Intent-channel primitive** (Solid's `createSignal` analog): the macro emits a
   `Sender<Intent>` per `egui_rsx!` block; onclick closures capture the sender (clone-able).
   Bigger grammar change; a real research item.
3. **RefCell wrap**: wrap `out` in `Rc<RefCell<Vec<Intent>>>` per call. Works but adds noise at
   every call site.

Option 1 is what shipped here. Option 2 is the future-facing fix; lands in the macro lab, not
in the shell port.

## Theme trait fate

Still alive (`themes/mod.rs`). The dispatcher uses it; `themes/xp.rs` and `themes/dark.rs`
still impl it. The 7 ported screens no longer call theme methods directly, but the trait
remains for:

- `window()` / `dialog()` -- the chrome layer the dispatcher uses.
- `install()` -- global egui Visuals setup (once per ctx).
- `button()` / `nav_item()` -- still called from `top_bar`, `rail`, `breadcrumb`,
  `menu_root_page`, `dialog_layer` in `menu/mod.rs`.

A full Theme removal would port those five helpers too. Not done here because the helpers
are tightly coupled to egui::Area + viewport math, not to CSS-driven chrome.

## Build verification

- `cargo check -p smash_sim` clean (45 preexisting warnings, none introduced).
- `cargo check` in `rust-sim/` (workspace) clean.
- **NOT** verified: `cargo build -p smash_sim --target wasm32-unknown-emscripten` (the web
  path). Adding `egui-rsx-macro` as a path dep shouldn't affect wasm (proc-macros build for
  host), but the rsx-literal CSS bytes are baked into the cdylib; size impact unmeasured.
- **NOT** verified: `just godot-wasm` (the full godot web export). Needs emsdk + Godot 4.5
  templates; long pole. User should run this before merging.

## Files added/changed in this worktree (relative to main)

```
plans/solid-redux-stack.md            (new, 347 lines -- architecture plan)
plans/rsx-egui-integration.md         (carried over from main)
rust-sim/shell/Cargo.toml             (+2: egui-rsx-macro path dep)
rust-sim/shell/xp.css                 (new, copied from labs/rsx-egui-mvp/demo/xp.css)
rust-sim/shell/checkmark.svg          (new, copied from labs/rsx-egui-mvp/demo/checkmark.svg)
rust-sim/shell/src/ui/menu/feel.rs       (ported)
rust-sim/shell/src/ui/menu/background.rs (ported)
rust-sim/shell/src/ui/menu/rules.rs      (ported)
rust-sim/shell/src/ui/menu/items/mod.rs  (ported)
rust-sim/shell/src/ui/menu/controls.rs   (ported)
rust-sim/shell/src/ui/menu/characters/mod.rs (ported)
rust-sim/shell/src/ui/menu/network.rs    (ported)
rust-sim/shell/src/ui/menu/mod.rs        (UNCHANGED -- dispatcher chrome still uses Theme)
```

## Commits on this branch

```
ec9c364 feat(shell): port menu characters + network to egui-rsx
eeb7ef2 feat(shell): port menu items + controls to egui-rsx
afc2c16 feat(shell): port menu rules/feel/background to egui-rsx
ec05694 docs(plans): Solid+Redux stack
98a878e (main) feat(shell): mobile touch c-stick + reconnect no longer swaps the players
```

## Merge checklist (when the user decides to land this)

1. Run `just rust` from the main checkout -- confirm `target/debug/libsmash_sim.dylib` builds.
2. Run `just check 120` -- confirm the Godot editor loads the extension without SCRIPT ERROR.
3. Run `just godot-wasm` -- confirm the web build still produces a working wasm (the rsx-literal
   bytes are baked into the cdylib; size delta should be small, but verify).
4. Decide the Theme trait fate: keep (chrome helpers used by dispatcher), or port those too
   (large -- the viewport-clamp + Area logic has no rsx grammar equivalent).
5. Decide the closure-capture limit: live with raw-expr escape (current state), or build the
   intent-channel primitive in the macro lab and re-port the affected screens.

## Recommended next steps (in priority order)

1. **Visual verification in Godot.** Open the editor against this branch, click through the 7
   ported screens, confirm the `.groupbox` + `.legend` chrome matches the inlined XP theme look
   from main. The CSS uses the same bevel/gradient values as `themes/xp.rs`, but the Frame
   construction path is different -- could have visual regressions.
2. **If visual matches**: merge. If not: tune `rust-sim/shell/xp.css` until it does, or revert
   specific screens. The screens ported independently so revert is per-file.
3. **Architecture pass (separate worktree)**: implement the SimAction + Store wiring from
   `plans/solid-redux-stack.md`. The menu port doesn't depend on it, but the rsx screens become
   more valuable when they can read `Mutable<SimState>` via the Store subscriber (Lab 7 pattern).
4. **Dispatcher port (large, separate)**: only if dropping the Theme trait becomes a real goal.
   The dispatcher's chrome is structural Rust (Area + viewport clamp); not a great rsx fit.
