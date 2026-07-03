# Reusable kits: what outlives this game (2026-07-03)

Chris: egui+godot controls mapping, menu/theming, map building, and netcode
(rollback or authoritative) are all wanted again in future games ("i never really
want to solve any of that again"). Geometry should become a maintained kit, not
ours. Question answered here: what survives state management + UI between 2D and
3D games.

## Survival map (2D -> 3D)

| Layer | Survives | Note |
|---|---|---|
| redux reducer + net crate (prediction, snapshots, checksums, asset xfer, lobby FSM) | whole | dimension-blind; genericize over `State: Copy + Serialize + PartialEq`, `Input` as bytes |
| authoritative-world tier (event log, PG/sqlx, content-addressed blobs) | whole | docs/game-architecture; no geometry in it |
| egui menu stack (memory-router Mutable<Location>, Screen trait, route+dialog, theming) | whole | egui is screen-space regardless of game dimension |
| controls mapping (device->action, P1 named/P2 raw, pad+kb, mouse-as-cstick) | whole | plans/controls-as-crate.md already scopes the extraction |
| Soup/Randall bus, za_warudo FSM, ink strokes, map building | no | 2D sweeps/ECB/seg-class; concepts port, code does not. Persistence seam (WorldEvent, blobs) is the shared part |

## Extraction candidates, readiness order

1. **netcode kit**: smash_net is close; the reducer abstraction (redux) is the seam
   that keeps it game-agnostic. Rollback and authoritative are the two documented
   modes; both already designed.
2. **controls kit**: plans/controls-as-crate.md. Device->action tables, remap UI
   (egui), per-player device paths. Universal remap lands here.
3. **menu/ui kit**: router + Screen trait + theme out of shell/src/ui. Depends on
   nothing sim-side today (verify at extraction).
4. **map building**: stays per-game. Only the persist seam (event log +
   rehydrate) is kit material.

## Geometry: buy, don't build (next game)

| Kit | Covers | Determinism |
|---|---|---|
| glam | vec/mat/quat | `libm` feature = cross-platform transcendentals; default SIMD is NOT bit-stable across arches |
| parry2d/3d | shapes, raycast, sweep/TOI, BVH | no guarantee standalone |
| rapier2d/3d | physics on parry | `enhanced-determinism` = explicit cross-platform bit guarantee |
| kurbo | 2D path/curve/stroke math (overlaps ink) | f64; transcendentals unaudited |

The hand-rolled geom exists BECAUSE rollback needs bit-identical floats and our
rule (no runtime trig, piecewise only) is stricter than any kit promise except
rapier `enhanced-determinism`. Options:
(a) rapier/parry + enhanced-determinism as the whole collision layer -- the
    "never maintain geometry again" answer, works in 3D; a rewrite for THIS game.
(b) glam+libm, relax "no trig" to "libm trig only".
(c) kits in shell/tools only, hand-rolled sim geom stays -- free now.
Call: (c) for this game, (a) for the next one.

## Status
Direction notes only, nothing dispatched. First concrete mover: controls-as-crate
(already planned, has a user-facing driver in universal remap).
