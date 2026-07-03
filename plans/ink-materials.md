# Ink material ladder: destructible -> blocky -> bendy

Chris 2026-07-03: "battlefield 3 did it sorta, destructible ink is on my radar, or
ink that is blocky and more efficient, and then one day bendy ink which is obviously
not as efficient/more complex since its rigid body kinematic sim."

BF3/Frostbite prior art, one lesson worth keeping: their multiplayer destruction
shipped as EVENTS over precomputed damage states (geometry swaps replicated as
flags), not free-form sim. Destruction-as-events is what scaled in 2011 and it is
exactly the shape our WorldEvent/stroke lifecycle already has.

## 1. Destructible ink (cheap, near-term)

Strokes already die whole (hit-out, decay, prune) -- destructibility exists at
stroke granularity today. The upgrade is SEGMENT granularity: a strong hit severs a
stroke at the struck segment into two shorter strokes.

- Seam: InkPath pts are a fixed array; split = truncate the original + spawn a new
  InkPath with the tail pts. MAX_DRAWN occupancy is the cost (a split doubles slot
  use; overwrite-oldest policy applies).
- Determinism: trivial (index math).
- Combat feel: billiards knock for weak hits, sever for strong -- a `sever_thresh`
  per StrokeProps row (registry cascade already carries per-material knobs).

## 2. Blocky ink (the efficiency play)

A bounded tile grid in SimState (bitset or u8 material per cell, e.g. 96x48 cells
over the blast frame): fixed-size Copy state, memcpy snapshots, bincode-stable,
O(1) collision lookup, destruction = clearing cells (BF3-style events for free:
one WorldEvent per cell change).

- The architectural piece: a SECOND terrain representation next to the Soup. Keep
  the body bus honest with a Randall adapter that emits only the cell faces NEAR
  each body (bounded surf count per collect, no MAX_SURFS blowup). Bodies never
  learn about the grid; they still see Surfs.
- This is also the pressure-relief valve for stroke-slot exhaustion: dense terrain
  wants cells, not polylines. Terraria-direction, but bounded, so it stays inside
  the rollback snapshot rules (the unbounded version belongs to the authoritative
  world tier per docs/game-architecture).

## 3. Bendy ink (expensive, one day)

Soft strokes: per-vertex physics on the existing pts array (verlet/PBD chain --
position-based dynamics, fixed iteration count).

- State: pts already in SimState; add per-point prev-pos or vel (fixed arrays,
  Copy). A `bendy` StrokeProps flag arms a per-tick relax step.
- Determinism: fine in principle (mul/add/sqrt are IEEE-exact), but constraint
  solve ORDER must be fixed and iteration counts constant -- no adaptive solvers.
- Cost: per-vertex per-iteration per-stroke, plus chain-vs-body collision both
  ways. Cap bendy strokes hard (2-3 live).
- Payoff: ropes, vines, cloth-ish platforms, whips.

## Ordering

destructible (segment split) < blocky (grid + Randall adapter) < bendy (PBD).
Each is a StrokeProps material class riding the existing registry cascade; none
change the Soup contract for bodies.

## Status
Roadmap capture, nothing designed or dispatched. Related: plans/platform-gun.md
(mass-0 class), plans/expanding-circle-gun.md (driven-geometry class), the ink
survey in the 2026-07-03 session log.
