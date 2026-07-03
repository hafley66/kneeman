# Menu: responsive egui + editable intent->key tables (2026-07-03)

Chris (with screenshot of the Controls page filling the screen): "the menu is too
gigantic, responsive design the egui. 2nd player mapping is an arrow or something
somewhere, or we do nested egui grid tables with row nesting and inline editable
tables of intent -> key. queue that too. dont overbind the egui stuff to kneeman."

Screenshot note: it shows build faaf7bb's stale "Player 2 (keyboard)" panel --
e26ed0f already rewrote both panels (P1 twin-stick, P2 = 2nd gamepad). That part
is fixed pending deploy; the below is what remains.

## 1. Why it's gigantic

`project.godot`: `window/stretch/mode="canvas_items"`, design size 1600x900.
The WHOLE canvas scales with the OS window, egui included -- 12px UI text renders
at window_px/1600 times its design size. The XP window itself is content-sized up
to near-fullscreen (`frame_window`, ui/themes/xp.rs:89) so wide pages fill the
screen at any scale.

Fix direction (design pick at dispatch): egui counter-scales by the stretch
factor -- read the real window size vs the 1600x900 design size and divide the
egui layer's scale (pixels_per_point or a size multiplier through the Theme) so
UI text stays a physical size while the game world keeps stretching. Then a real
max width on `frame_window` in UI-space (e.g. min(0.6 * viewport, hard cap))
instead of "viewport minus margin". The compact-mode machinery (COMPACT_WIDTH
460 / COMPACT_HEIGHT 560, menu/mod.rs:118) already handles small layouts; today
it just never triggers because everything scales together.

## 2. Editable intent->key tables

Replace the static `P1_MANUAL`/P2 chips (menu/controls.rs) with per-player
nested grid tables: outer grid = player sections (row nesting / collapsible),
inner rows = intent -> binding, each binding cell click-to-rebind (capture next
key/pad event) or inline-editable. Backing store: the `[input]` actions in
project.godot are the current source of truth; a runtime remap layer needs
InputMap writes + persistence (localStorage/user://) -- the controls-as-crate
lane from plans/reusable-kits.md, arriving early.

## 3. Don't overbind egui to KneeMan

Current coupling is already narrow -- keep it that way as 1+2 land:
- `ui/menu/**` emits `Intent`s and reads `MenuCtx`; no KneeMan references except
  the Intent enum consumer.
- The ONLY KneeMan touchpoints are ui/debug.rs (intercepts Intents, calls
  fighter methods) and menu/router.rs (Intent definitions).
- Rule for the slices above: rebind/scale logic lives in ui/ (or a controls
  module) behind new Intents/ctx fields; debug.rs stays the single adapter.
  No `Gd<KneeMan>` in menu code.

## Status
Captured, not dispatched. Shell-only fence (ui/**, controls/, project.godot):
can run parallel to the core queue (plans/queue-2026-07-03.md). Suggested order:
scale fix first (small, playtest-visible), then the remap tables.
