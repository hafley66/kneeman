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
