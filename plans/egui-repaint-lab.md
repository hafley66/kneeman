# egui repaint lab (2026-07-04)

Verify the assumptions behind the proposed menu pass-gate BEFORE wiring it (see conversation
context: gate = skip the egui begin/end pass when no input / no dirty cells / egui didn't ask,
letting Godot's retained canvas items display the last pass). Goal is evidence, not the fix.

## Assumptions to verify

- **A1** — gdext-egui (rust-sim/vendor/gdext-egui) runs a full egui pass every `process()` frame
  regardless of input. Verify with a console log in the vendored bridge: per-second summary of
  `passes / input events / tessellated shapes / pass ms`. Expect ~60 passes/s with 0 inputs.
- **A2** — an idle egui Context ASKS not to be repainted: after a pass with no input and no
  animations, the pass output's `repaint_delay` is effectively infinite. And the known finite
  cases behave as documented: a focused `TextEdit` requests ~caret-blink cadence; a hover
  fade requests immediate repaints briefly, then goes quiet. Headless lab, no Godot.
- **A4** — what an idle pass costs: μs per pass for a menu-like UI (window + ~30 widgets),
  broken into run-closure vs tessellation, logged over ~300 idle passes. Headless.
- **A3** (skipped pass leaves the last canvas items visible — Godot retained-mode claim) is NOT
  this lab: it's only observable by actually gating in the game, so it gets verified when the
  gate is wired behind a debug toggle. Note it in Status as deferred.

## Part 1: headless lab at labs/egui-repaint-lab/

Standalone crate (own workspace, NOT rust-sim, NOT the rsx lab). Raw `egui::Context::run`
(no eframe needed): build a menu-ish UI, run N passes with zero input events, collect per-pass
`FullOutput`:

- log `repaint_delay` (from viewport output), shape count, `run()` wall time, tessellation time
- test 1: idle passes → `repaint_delay` infinite (or u64::MAX-ish) after the first frames settle
- test 2: focused TextEdit → finite repaint_delay near caret-blink cadence
- test 3: synthetic pointer-hover event over a button → immediate repaint requested, then decay
  back to infinite once the hover animation finishes
- print a small table of timings to stdout AND write it to labs/egui-repaint-lab/RESULTS.md

## Part 2: instrument the vendored bridge (evidence in the real game)

- rust-sim/vendor/gdext-egui: add an env-gated (`EGUI_PASS_LOG=1`) per-second `godot_print!`
  summary: passes, raw input events seen, shapes tessellated, cumulative pass ms. ZERO behavior
  change when the env var is unset; additive lines only, no refactors.
- Try to run the game natively for ~10-15 s with no input to capture the log (check justfile /
  README / the project run skill for the launch command). If launching isn't possible in the
  agent environment, deliver the patch plus the exact command and expected output shape, and say
  so plainly in Status.

## Acceptance

1. `cargo test` green in labs/egui-repaint-lab/; RESULTS.md has the numbers table.
2. A2 answered with the actual repaint_delay semantics for the pinned egui version (name the
   field + type — the API has moved between versions; read the real one).
3. Vendor patch compiles (`cargo check -p gdext-egui` or whatever the member name is), inert
   without the env var.
4. A1 either confirmed with a captured game log, or the patch + run instructions delivered.
5. Status appendix on THIS file: verdict per assumption, numbers, and whether the gate design
   survives contact (especially: does anything request repaints while the menu idles?).

## Fences

Writable: labs/egui-repaint-lab/**, rust-sim/vendor/gdext-egui/** (additive + env-gated only),
this file (Status appendix). Everything else read-only — rust-sim/core and shell/src hold other
agents' uncommitted work; labs/rsx-egui-mvp is a concurrent agent's directory.

## Status (2026-07-04)

Everything below measured against egui 0.33.3 exactly (the version both the lab pins and
rust-sim/Cargo.lock resolves for the vendored bridge). API names verified by reading
`~/.cargo/registry/src/index.crates.io-*/egui-0.33.3/src/` — not docs.rs, not memory.

### The API, as it actually is in 0.33.3

- `egui::FullOutput.viewport_output: OrderedViewportIdMap<ViewportOutput>` (src/data/output.rs:35).
- `egui::ViewportOutput.repaint_delay: std::time::Duration` (src/viewport.rs:1216). The idle
  sentinel is `Duration::MAX`; zero means "repaint now". There is no bool.
- Set in `ContextImpl::begin_pass_repaint_logic` (src/context.rs:99): each pass STARTS at
  `Duration::MAX` and only widget/animation calls lower it. One zero-delay `request_repaint()`
  forces exactly TWO consecutive zero-delay passes (`repaint.outstanding = 1` grace,
  src/context.rs:131-148; in-source comment: "Each request results in two repaints").
- `Context::set_request_repaint_callback(RequestRepaintInfo { viewport_id, delay,
  current_cumulative_pass_nr })` (src/context.rs:51) is the push-side twin; the vendored
  bridge already uses it (`SharedContext::repaint` -> `viewport.repaint_at`).
- `FullOutput::append` folds `repaint_delay` with `.min()` across appended viewport outputs —
  a noisy sub-viewport can hold the whole accumulated output's delay at zero.

### Verdicts

- **A1 — CONFIRMED structurally; in-game log pending below.** shell/src/ui/debug.rs:196 calls
  `bridge.bind().current_frame()` unconditionally every `process()` frame; that runs
  `try_start_frame` -> `begin_pass`, and `EguiBridge::process` `finish_frame`s it. One full
  pass per frame, input or not, menu or not, ~60/s at vsync.
- **A2 — CONFIRMED.** Idle menu UI settles to `repaint_delay == Duration::MAX` at pass 7 of a
  300-pass run (passes 0-6 are the `Window` open fade-in; `Style::animation_time` = 0.1s
  default). Focused TextEdit: finite delay every pass, walking down 300ms -> 0 and resetting
  to ~483ms — the 0.5s/0.5s caret-blink cycle (`TextCursorStyle::{on,off}_duration`). Hover:
  two zero-delay passes (the grace), quiet again ~6 passes later. Tests:
  labs/egui-repaint-lab/tests/repaint_delay.rs, 3/3 green.
- **A4 — MEASURED (debug build, M2 Pro, shared machine).** Menu-like UI (window + ~30
  widgets, 79 shapes/pass): `Context::run` median 407μs (min 350, mean 795 — outliers to
  14.7ms are scheduler noise), `Context::tessellate` median 292μs. ~0.7ms/frame pure CPU for
  an idle menu, before the bridge's canvas-item upload on top. Tables:
  labs/egui-repaint-lab/RESULTS.md.
- **A3 — DEFERRED** as planned: only observable with the gate wired in Godot behind a debug
  toggle.

### Does the gate design survive?

Yes, with three cautions:

1. The signal is trustworthy: idle egui asks not to be repainted (`Duration::MAX`), and
   everything that animates asks explicitly. A gate keyed on "input events OR repaint due OR
   dirty cells" matches egui's own contract.
2. Respect the two-pass grace: after any input or `request_repaint()`, run at least two
   ungated passes, or hover fades / focus glows freeze mid-ramp.
3. What requests repaints while the menu idles: caret blink in a focused TextEdit (~2
   wakes/s — honor it, it's cheap); `ctx.animate_bool*` during 0.1s collapse/fade ramps; the
   painter's "resized" signal (sends `RequestRepaint` via the bg channel); and any
   Image/spinner widget would request per-frame. None hold the menu hot permanently;
   steady-state idle is genuinely quiet.

### Part 2 instrumentation

- Patch: rust-sim/vendor/gdext-egui/src/context.rs — `pass_log_enabled()` (OnceLock env
  check), `PassLogCounters` on `SharedContext`, counts in `viewport_start_frame` (passes +
  input events, ROOT only) and `viewport_end_frame` (shapes + tessellate ns + per-second
  `godot_print!`). Additive only; with `EGUI_PASS_LOG` unset the only added work is one
  cached-bool read per pass. `cargo check -p gdext-egui` and the full `smash_sim` build are
  clean.
- Mid-session hazard, resolved: a concurrent agent's merge stashed the vendor patch (stash
  "repaint-lab agent partial vendor instrumentation") — first game run captured nothing
  because the freshly built dylib predated the pop. Stash popped, rebuilt, verified via
  `strings libsmash_sim.dylib | grep EGUI_PASS_LOG`.
- Run command: `cd /Users/chrishafley/projects/games/smash && EGUI_PASS_LOG=1
  /opt/homebrew/bin/godot --path . 2>&1 | tee /tmp/egui_pass_run.log`. Expected once per
  second: `[EGUI_PASS_LOG] passes/s=60 input_events=0 shapes=N tessellate_ms=X.XXX`. Esc
  opens the pause menu (sim freezes; gif-bg/HUD Godot nodes keep animating behind it) —
  capture menu-closed and menu-open phases.
- Game-run result — **A1 CONFIRMED in vivo** (native run, M2 Pro at 120Hz ProMotion; two
  captures: /tmp/egui_pass_run.log baseline-only, /tmp/egui_pass_menu.log with the pause menu
  opened by a human Escape press — synthetic keys are impossible on this box, System Events
  returns -1743 and no cliclick/CGEvent path compiles):

  | phase | lines | passes/s | shapes/s | shapes/pass | tessellate |
  |---|---|---|---|---|---|
  | menu CLOSED, zero input | 399 | 118.1 | 0 | 0 | 0.70 ms/s (~6 μs/pass, empty) |
  | menu OPEN, hands off | 14 | 111.1 | 5220 | 47.0 | 15.9 ms/s (~143 μs/pass) |

  The critical line: `passes/s=120 input_events=0 shapes=5640 tessellate_ms=18.406` — pause
  menu idle, ZERO input, and the bridge still runs ~120 full begin/end passes plus full
  tessellation plus full canvas-item re-upload per second, while the headless lab shows the
  same egui version reporting `repaint_delay = Duration::MAX` for exactly this state. That
  delta is the pass-gate's entire win: ~16 ms/s of tessellation alone (plus the un-timed UI
  closure and surface.rs mesh upload) spent re-rendering a menu egui itself says doesn't need
  repainting. Godot nodes (gif bg, HUD) kept animating behind the open menu throughout — the
  Godot-side scene is unaffected by egui's pass volume, consistent with the A3
  retained-canvas expectation (still to be proven by actually skipping passes).

  Note passes/s runs ~120 not ~60 (ProMotion vsync), doubling the idle waste vs the plan's
  60/s assumption. passes/s also dipped to ~111 with the menu open — the frame loop is
  already shedding frames under the extra egui load.

  Web-export variant of this capture (follow-up request): `EGUI_PASS_LOG` is read via
  `std::env::var_os`, which the emscripten export can't set from the browser — a web capture
  needs the flag forced on at compile time (one-line change in `pass_log_enabled`) plus a
  trunk/export build reading the browser console. Not done this session; the native evidence
  answers the same A1 question for the identical bridge code.
