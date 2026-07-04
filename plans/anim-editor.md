# Anim/tune editor: create mode has no rollback, so everything is a slider (2026-07-04)

Directed: "we don't need rollback in create mode, so if everything is tunable, we can
tune... anything. world is big yes but that's fine for now."

## The observation

The rollback constraints (Copy `SimState`, fixed arrays, cross-platform determinism)
bind the SIM, not the CONFIG. `step()` already takes `&Tune` per frame and every
gameplay number is a data row behind it: `AttackData` (startup/recovery/boxes),
`ThrowData` (damage/kb_base/kb_scale/kb_angle), `SpecialMove`, the scalar Tune fields.
In create mode (local, no peers) nothing stops the shell mutating those rows between
frames and the sim just reads the new values next step. Live tuning is free; only
NETPLAY needs both sides to agree on Tune (it already syncs at match start).

Motivating example: today's fthrow/bthrow angle raise (42/44 -> 48/50) was a two-line
const edit + recompile for what should be a slider while a training dummy gets thrown
on repeat.

## Shape (not spec'd yet, capture only)

- Create-mode overlay (egui -- the rsx dialect's first in-game customer?) that walks the
  Tune/character-spec tables and renders sliders/steppers per field; sim keeps running,
  changes apply next frame.
- Scrub controls: pause, frame-step, replay-last-N of a LOCAL sim ring (the rollback
  ring already stores snapshots; reuse it as a scrubber when there are no peers).
- Anim editing proper = authoring the plans/moveset-core.md timeline rows (Move /
  Window / WindowFx) once those land; this editor is their authoring surface. Pose refs
  already live in tools/pose-capture/ref/.
- Persist: edited spec serializes out (ThrowData/AttackData already derive Serialize) --
  a character override file, or the WorldStore asset channel once specs are world data.
- Hitbox/hurtbox visualization is a prerequisite for tuning by eye; debug draw exists,
  extend to show the row being edited.

## Timeline editor + the combinatorics answer (captured 2026-07-04)

- The move editor is video-editor shaped: tracks = fx lanes, clips = `Window` rows.
  PSA/Project Smash Attacks precedent: Brawl/PM moves were event lists on frame
  timelines over a FIXED opcode vocabulary, and that fixed set generated a decade of
  PM content. Finite vocab, combinatorial space: moves = windows x fx variants x their
  payload fields; growth = appending parameterized variants (bincode positional,
  append-only).
- Two editor outputs, both free because rows derive Serialize:
  1. data: rows saved as a world asset (`WorldStore::put_asset`), loadable live;
  2. code: pretty-print the struct as a Rust `const` literal (the expanded.rs trick),
     for promoting a tuned move into the shipped kit.
- Interrupts stay OUT of move data: the FSM owns exits (interrupt -> Launched;
  `attack_for(Launched)` is None so remaining windows never fire). A move is a passive
  program; the machine decides when the tape stops being read.
- Statuses/debuffs/typed attacks are the same shape one level up: `StatusId` enum +
  `Status { id, stacks, timer }` rows in a fixed per-fighter array; effects compose
  through a small set of COMMUTATIVE fold points (mul damage, add speed, scale
  gravity) at named read sites; a new status declares which folds it feeds. Typed
  attacks = a `DamageType` field on Hitbox + a const MATCHUP matrix (the type chart is
  a table the editor renders as a grid). Refuse pairwise status x status special
  cases; a needed interaction becomes its own fold point.

## Constraints to respect

- No `Tune` mutation path in netplay mode; the editor mounts only in create/local.
- Keep Tune the single source: the editor edits the same struct the sim reads, no
  shadow copy that can drift.
- "World is big" (SimState now ~15 KiB at MAX_ITEMS=128) is accepted for now; the local
  scrub ring sizes off the same snapshots rollback already takes.
