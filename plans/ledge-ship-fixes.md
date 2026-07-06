# Ledge + ship-containment fixes

Plan (2026-07-06), grounded in a full inventory of the ledge system after e5c6a1d +
97d11f5. Executor: the `sim-mechanic` agent (reads `smash-sim-mechanic` skill, pins a
test first), pulling the `melee-decomp-movement` skill for cliff-catch geometry (the
directional grab zone is universal across Melee/PM/Ultimate, so the reference holds; the
broader feel target is PM+Ultimate, see moveset-core.md "Feel target"). Every directed
change records in `plans/ledge-domain.md`'s changelog.

Six playtest complaints, one root cause under most of them.

## 0. Root cause (the one gate that is missing)

`try_ledge_snap` (physics.rs:123-155) gates on: falling speed (`vel.y > ledge_fall_eps`
= 150), regrab lock, stick-not-away, and outboard in **X only** (physics.rs:146:
`(n.pos.x - lip.point.x) * lip.face > 0.0`). The catch itself is a **circle** of radius
`ledge_grab_r = 66` around the hand anchor (feet + 35 forward + 35 up). There is **no Y
gate** — a body above the lip, outboard in X, falling fast, catches. That is the "turbo
glue."

Melee/PM/Ultimate: the cliff-catch zone hangs BELOW and outboard of the lip. You grab
coming up from under the stage or falling past the edge from beside it — never from
above. (melee-decomp-movement: cliff-catch box is below+outboard; a body above the
ledge is out of the zone.) Fixing this one gate fixes complaints 1, 3, and half of 5.

## 1. Hungry ledges -> directional grab zone (the root fix)

Replace the circle-around-hand with a Melee-shaped box hanging below+outboard of the lip.

```rust
// physics.rs, inside try_ledge_snap's per-lip loop, replacing the X-only gate (146)
// + the circle test (149). +y is DOWN (jump vel negates), so "below" = larger y.
//
//   let dx = (n.pos.x - lip.point.x) * lip.face;   // outboard distance (feet vs lip)
//   let dy = n.pos.y - lip.point.y;                // +ve = feet below the lip
//   // zone: outboard within reach, feet at-or-below the lip within hang depth
//   if dx < -t.ledge_lip_bite || dx > t.ledge_reach_x { continue }  // beside/outboard band
//   if dy < -t.ledge_ceil || dy > t.ledge_reach_down { continue }   // NOT above the lip
//   -> grab
```

- `ledge_ceil` (small, ~8px): how far a rising body's feet may be above the lip and still
  catch (the coming-up-from-under case; Melee allows a sliver, not a full body height).
- `ledge_reach_down` (~90px): how far below the lip the zone extends (the hang depth).
- `ledge_reach_x` (already a Tune row, was `hand_reach_x`-ish): outboard width.
- `ledge_lip_bite` (small, ~12px): how far INBOARD of the lip still catches (so walking off
  the edge and turning back grabs; 0 = only strictly outboard).

Knobs land as Tune rows (panel-tunable, the domain-doc pattern). `ledge_grab_r`/the circle
retire, or `ledge_grab_r` is repurposed as a corner-round on the box if the box reads too
square in play.

Pinned tests (`ledge_ink_tests` / a new `ledge_direction_tests`):
- body ABOVE the lip, outboard, falling fast -> NO grab (the turbo-glue regression).
- body below+outboard, falling -> grab (baseline preserved).
- STAGE0's two lips keep the old feel (the standing regression from ledge-domain.md).

## 2. Radius busted on ink / yellow too hungry -> length gate + box sizing

Two levers, both wanted by the user ("only when enough length"):

1. **Min-length lip gate**: `emit_path_lips` (body/lips.rs:110) emits a lip for EVERY
   `SegClass::Ledge` outboard tip. Add: a segment only yields a lip if its length
   >= `t.ledge_min_len`. Short scribbles stop being grab magnets; only real edges are
   ledges. (This is also the hook for complaint 6's "only when enough length.")
2. **Box sizing from #1** already shrinks the effective zone vs the 66px circle. Tune the
   box down for ink; the stage lips keep their own feel via the same rows (defaults chosen
   so STAGE0 is unchanged).

Pinned test: a short ink segment emits no lip; a long one does.

## 3. Grab out of the ship -> delete the `allow_container` hack

Once #1 lands, the container hack is dead weight and WRONG for the exit case. Today
(97d11f5): hull hatch lips grab only via `allow_container = true`, passed only from
`hitstun_slide` (physics.rs:471), false from plain-Air (physics.rs:1240). Consequence:
a fighter INSIDE the ship jumping up the hatch on the normal path can't grab the exit
ledges — the user's exact complaint ("i dont get ledge grab out of the ship").

The directional gate separates the two cases geometrically, no flag needed:
- crew DROPPING IN approach the hatch lips from ABOVE -> zone rejects (dy < -ceil). Fall through.
- a body RISING from inside toward the hatch approaches from BELOW/beside -> zone admits. Grab.

So: remove the `container` field's gating role and the `allow_container` param; let
`Lip.container` lips flow through the same directional test as every other lip. The
hatch throat is at the TOP of the bowl, crew are below it when leaving and above it when
entering — exactly what the dy gate keys on.

Pinned tests (update `hull_gate_tests`):
- rising from inside toward the hatch -> grabs the yellow hatch lip (the exit).
- plain crew drop from above -> falls through, never grabs (preserved).
- delete the `allow_container` plumbing; both call sites lose the bool.

## 4. Deliberate ledge-drop -> down-edge-after-fastfall opt-out

User's spec, precisely: fast-fall must be AVAILABLE (past apex, descending, aim_y past
threshold) AND the down must be INITIATED after that (a fresh press, not held through the
apex). Model with zero new Fighter fields:

```rust
// at the try_ledge_snap call site (integrate_collide, ~za_warudo.rs:1240):
//   let ignore_ledge = n.fast_falling && i.down_pressed;   // fresh down while already ff
//   if ignore_ledge { /* skip the snap this frame */ } else { try_ledge_snap(...) }
```

Why this is exactly the spec:
- Holding down through the apex sets `fast_falling` (body/mod.rs:597) but produces NO
  `down_pressed` edge afterward -> ledges still grab (holding down alone doesn't opt out).
- Releasing and re-pressing down while fast-falling IS a fresh `down_pressed` edge and
  `fast_falling` is already true -> opt out. The edge requires a release+repress, which is
  "initiate the down after fast-fall is available."
- No latch field: `fast_falling` is the "available" state, `down_pressed` is the "initiated
  after" edge. `regrab_lock` stays for the hang-drop case (za_warudo.rs:1007 already uses
  `down_pressed` to drop OFF a hang; this is its symmetric partner on the APPROACH).

Pinned tests:
- hold down through apex, fall past a ledge -> STILL grabs (held-down is not opt-out).
- fast-fall, then re-press down before the lip -> falls past, no grab.

## 5. Ship must hold people inside

Two distinct bugs; the second is an investigation, not a one-liner.

### 5a. Stage lip grabs you out of the ship

A contained fighter within 66px of a foreign lip (the stage edge, when the flying hull
passes near/over it) gets yanked out. #1's dy gate helps but does not fully occlude a lip
on the far side of the hull. Deterministic fix without a raycast: a fighter grounded on /
contained by a container stroke ignores lips owned by anything else.

```rust
// try_ledge_snap: skip a lip when the fighter is riding a container and the lip is foreign
//   if n.ground_ink >= 0 && paths[n.ground_ink].is_container() && lip.owner != n.ground_ink {
//       continue;
//   }
// (is_container = owner < 0 && props.solid, the same predicate lips.rs:83/86 already uses)
```

Covers "the stage ledge can grab me out of the ship." Generalizes to any container.

Pinned test: fighter grounded inside the hull, a stage lip within radius -> no grab.

### 5b. Hull passing through stage ink "gets weird" (investigation)

All active paths collect into ONE `Soup` (za_warudo.rs:1227) swept equally; there is NO
precedence between the hull and stage strokes (confirmed: no hull-vs-stroke ordering in
`sweep_floors`/`sweep_walls`/`sweep_gated_floor_lateral`). When the hull overlaps stage
strokes, a contained body sees both surface sets and can snap to the wrong one.

This is a collision-layering question, heavier than the ledge gates. Scope as its own
task; candidate directions to evaluate (pick after a repro):
- a contained body sweeps only its container's surfs + platforms (mask out foreign ink
  while `ground_ink`/containment says inside), OR
- the hull carries a collision layer and stage strokes another; the Soup filters by the
  swept body's layer.
Do NOT fold into the ledge commits; it wants its own repro + pinned test + soak.

## 6. Breakable ink (tetris blocks) — experiment fork, not a bug

The user is torn; treat as a separate experiment, downstream of body-unify step 7 (strokes
fracture on impulse/damage). Decisions to make BEFORE code, not now:

- **Tetris lines stay yellow/grabbable** (keep). Tetris BLOCKS become the first breakable-ink
  trial: an HP'd stroke that fractures on enough impulse/damage.
- **Yellow-gated-on-broken**: a structure is NOT ledge-grabbable (no yellow, no lips) until
  broken — or only once a segment reaches `ledge_min_len` (#2's gate is the mechanism for
  the length variant). This is a `StrokeProps` state (`ledge` gated on `hp`/broken), it rides
  the half-stroke renderer already planned in ledge-domain.md direction #1.
- Sequence: land #1-#4 (the real bugs) first; #6 is a design conversation + its own plan
  once breakable strokes exist. `ledge_min_len` from #2 is the shared hook.

## 7. Sequencing (each: pinned test green, one commit, changelog entry)

| # | commit | fixes | gate |
|---|---|---|---|
| 1 | directional grab zone (below+outboard box, retire the circle) + Tune rows | hungry ledges (1) | ledge_ink + new direction tests + STAGE0 regression |
| 2 | min-length lip gate | busted yellow radius (2) | short-seg-no-lip test |
| 3 | delete `allow_container`; container lips flow through the directional gate | grab out of ship (3) | hull_gate_tests updated (rise-grabs / drop-falls) |
| 4 | down-edge-after-fastfall ledge ignore | deliberate drop (4) | held-down-still-grabs / repress-drops |
| 5a | contained body ignores foreign lips | stage-grabs-you-out (5a) | inside-hull-no-foreign-grab |
| 5b | hull/stage collision layering | ship-through-ink weird (5b) | OWN plan after repro |
| 6 | breakable ink / yellow-on-broken | ink fork (6) | OWN plan, design conversation first |

Rows 1-4 are the core fix and share `try_ledge_snap` + `emit_path_lips` — one agent, one
file-set, sequential commits (they touch the same function, cannot parallelize). 5a is a
small addition to the same function. 5b and 6 are separate plans.

## 8. Knobs added (all Tune rows, panel-tunable)

| knob | ~value | role |
|---|---|---|
| `ledge_ceil` | 8 | max feet-above-lip that still catches (rising-from-under sliver) |
| `ledge_reach_down` | 90 | zone depth below the lip |
| `ledge_reach_x` | 35 | outboard zone width (was hand_reach_x's role) |
| `ledge_lip_bite` | 12 | inboard tolerance (turn-back-onto-edge) |
| `ledge_min_len` | ~60 | min segment length to emit a lip |

`ledge_grab_r` (66) either retires or becomes a box corner-round. `ledge_fall_eps` (150),
`ledge_intang` (30), `regrab_lock`, `ledgejump_v`, `climb_frames` all unchanged.

## 9. Determinism / house rules

- All gates are pure arithmetic on existing state (`pos`, `vel`, `ground_ink`, input edges);
  no new Fighter fields, no float trig, no schema bump. Checksums unaffected.
- `down_pressed` is an existing input edge; `fast_falling` an existing bool. #4 adds no state.
- New Tune rows append (bincode positional); `Tune` grows at the end, `Seed`/canon absorb it.
- SyncTest is the gate for every row that touches the sweep/snap path.
