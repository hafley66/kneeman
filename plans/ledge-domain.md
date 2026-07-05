# Ledge domain: how it works, its knobs, and its changelog

The domain doc pattern (first instance): one file per mechanical domain holding (1) the
actual mechanism, (2) every knob and where it lives, (3) a running changelog of issues
and directed changes. Quick tuning goes through the knobs table; history goes in the log.

## How ledges actually work today

Ledges are NOT emitted by terrain and nothing impls anything. There are exactly TWO in
the game, hardcoded as the main stage's lips:

- The ledge points are `(FLOOR_LEFT, GROUND_Y)` and `(FLOOR_RIGHT, GROUND_Y)`
  (stage/mod.rs consts off STAGE0).
- `physics.rs::try_ledge_snap` is the whole mechanic: falling faster than
  `LEDGE_FALL_EPS` (150 px/s), `regrab_lock == 0`, body y within `[GROUND_Y-20,
  GROUND_Y+90]`, body x within `LEDGE_REACH_X` (70 px) outboard of the lip, stick not
  held away -> `grab_ledge` teleports to `(edge_x, GROUND_Y + LEDGE_HANG_DY)` (44 px
  below the lip), zeroes vel, faces the stage, `touch_refresh`, `CharState::LedgeHold`.
- Two callers in za_warudo: the plain Air fall, and the hitstun slide (the "catch is the
  recovery" rule -- hitstun does NOT gate the catch, directed 2026-07-04, 634cb4b).
- `LedgeHold` intangibility: `frame < t.ledge_intang`. Options out: climb, ledge attack,
  ledge roll, ledgejump (`t.ledgejump_v`), drop.

Consequence: ink strokes, the hull, the pillar, platforms -- none of them have ledges.
The `Randall` soup emits only `SurfKind::{Floor, Wall}`; there is no lip concept in
terrain.

## Knobs (current home -> intended home)

| Knob | Value | Lives in | Should live in |
|---|---|---|---|
| ledge points | 2 stage lips | stage consts | derived from the Surf soup (see below) |
| `LEDGE_REACH_X` | 70 px | stage/mod.rs const | Tune row (panel-tunable) |
| `LEDGE_HANG_DY` | 44 px | stage/mod.rs const | derived from hand anchor |
| `LEDGE_FALL_EPS` | 150 px/s | physics.rs const | Tune row |
| snap y-window | -20..+90 | physics.rs literals | replaced by hand-anchor radius |
| `ledge_intang` | 30 f | Tune (panel-tunable) | stays |
| `ledgejump_v`, `climb_frames`, `ledge_attack` | -- | Tune | stays |
| regrab lock | frames | Fighter.regrab_lock + Tune | stays |

## Planned direction (directed 2026-07-05: "ledges are ink command grabs")

Ink is THE geometric primitive (stage-strokes-migration.md is the sanctioned endpoint:
stage becomes ink; strokes are one big path or jointed segments that fracture on
impulse/damage per body-unify step 7). Ledges become an ink property, and the catch is
a command grab the INK owns -- the same catch ritual as a fighter grab, the grabber is
the stroke:

1. **Ledgeable is a row/segment property**: `StrokeProps.ledge` (or a `SegClass`
   refinement for per-segment control). Yellow is its color: the ledge-able face renders
   with the two-half-stroke styling (from the solid-ink purple-inside work) with the TOP
   half yellow. Any segment can carry n state colors this way -- the half-stroke renderer
   is the general mechanism, purple/yellow are its first two rows.
2. **Ledge points derive from the geometry**: a lip = a ledgeable Floor segment endpoint
   with no adjoining floor continuing outward and no wall rising above it, computed from
   the same `Surf` soup the sweeps read. Ink, hull, and platform ledges fall out with
   zero per-owner code; STAGE0's two hardcoded lips become the derivation's first
   regression test (kept working via a ledgeable stage row until the stage-as-ink
   migration lands).
3. **The catch is a command grab**: `hand_anchor(fighter, toward) -> Vector2` (constant
   up-forward offset today, a sampled bone later -- the seam survives, only the source
   changes) tested against the lip point's grab radius. Hang pin derives from the same
   anchor so the visual hand and the mechanical grab cannot disagree. ECB stays the
   terrain collision body (Smash's own split: ECB for terrain, grab boxes for ledges).
4. **Moving ledges ride**: a hang on the flying hull re-pins to the lip each frame via
   `path_surface_vel` (the moving-body trap: no absolute-space freezes -- same fix class
   as the wall cling and grounded ride).

## Changelog (newest first)

- 2026-07-05: ledges become an INK property -- "ledges are ink command grabs": ledgeable
  as a stroke row, yellow top half-stroke as its tell, lip points derived from geometry,
  catch via hand anchor, hangs ride moving strokes. Directed.
- 2026-07-05: grab point must match where the hand visually is (hand-anchor design;
  this doc; knobs to Tune rows for quick iteration). Directed.
- 2026-07-05: domain-doc pattern established, ledge is the first instance. Directed.
- 2026-07-04: ledge catch during hitstun -- launched past the lip still grabs it; the
  catch consumes stun/tumble ("mechanic disposes"). 634cb4b.
- earlier: buffered airdodge out of hitstun interacts with the catch window (2c6e282);
  regrab lock added to stop instant re-snap loops.
