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
| ledge points | 2 stage lips + player ink lips | `body::lips::LipSoup` (derived per frame) | + baked fixtures once per-fixture opt-in lands |
| `ledge_grab_r` | 66 px | Tune row (panel-tunable) | stays |
| `hand_reach_x` | 35 px | Tune row (panel-tunable) | stays (source becomes a sampled bone) |
| `hand_rise` | 35 px | Tune row (panel-tunable) | stays (source becomes a sampled bone) |
| `ledge_fall_eps` | 150 px/s | Tune row (panel-tunable) | stays |
| `LEDGE_HANG_DY` | 44 px | stage/mod.rs const | derived from hand anchor |
| `ledge_intang` | 30 f | Tune (panel-tunable) | stays |
| `ledgejump_v`, `climb_frames`, `ledge_attack` | -- | Tune | stays |
| regrab lock | frames | Fighter.regrab_lock + Tune | stays |

The old `LEDGE_REACH_X` const + the `-20..+90` snap y-window are GONE: the catch is now
`|hand_anchor(fighter, lip.face) - lip_point| <= ledge_grab_r`, where `hand_anchor` is a
constant up-forward offset (`hand_reach_x`, `hand_rise`) from the feet. The stage-lip defaults
(reach 35 + rise 35 center the hand in the former window; radius 66 covers its corners) keep
the old feel. Hang position + the moving-lip re-pin both key off `Fighter.ledge_ink` /
`ledge_node` (appended at the struct's END, positional bincode; spawn inits -1/0).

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

- 2026-07-05: ship-hull playtest round -- YELLOW hatch lips grabbable + PURPLE equator one-way.
  (1) The deferred per-fixture lip opt-in landed: `LipSoup::collect` now emits lips for the
  container hull (the only SOLID baked stroke -- pillar/mover are soft, so `owner < 0 && props.solid`
  selects it with no slot check) and tags them `Lip.container`. The hull's two hatch-flank Ledge
  tips (open ends, world ~(-95,229)/(-285,229)) were rendering yellow but ungrabbable. They can't
  be spatially/input-separated from crew DROPPING IN (their grab face points into the hatch throat,
  the entry lane -- naive enable regressed all 16 crew tests), so the catch is gated on the RECOVERY
  path: `try_ledge_snap` takes `allow_container`, true only from `hitstun_slide` (a launched body
  grabs the rim -- "the catch IS the recovery"), false from the plain-Air `integrate_collide`
  (crew fall straight through). The hang rides the flying hull for free (`Lip.owner` = live
  SHIP_SLOT). (2) The hull's purple equator (segs 3/4/13/14, Wall-classified) became ONE-WAY OUT:
  `body/mod.rs` `wall_gate` for a solid baked stroke is now `OneWay { forward: false }` (gate_normal
  points inward on the closed loop, so forward:false = pass outward, block inward). An inside launch
  / walk escapes through purple ("how do I get out"); an outside body is still blocked (the equator
  control holds). CONSEQUENCE (directed, flag for review): the hull is now permeable outward, so an
  angled entry arc can pass on through the far equator -- the sealed-container tests
  (`hitstun_launch_from_inside...`, the fastfall-diagonal pair, the walking-bowl/rim trio) were
  updated to the new invariant (BLUE floor/shoulders still contain both ways; only the narrow purple
  band leaks outward). Tests: `hull_gate_tests` (4). Directed.
- 2026-07-05: FIRST implementation of "ledges are ink command grabs". Lip points now DERIVE per
  frame (`body::lips::LipSoup`, zero stored bytes -- same doctrine as the Surf soup): every
  Ledge-classed Floor tip of a player-drawn stroke, PLUS the two hardcoded stage lips (emitted as
  `owner -1` so one consumer serves both). The lip node of a Ledge segment is its OUTBOARD tip --
  an endpoint no walkable segment continues past (an open end, or the drop-off corner where the
  floor meets a wall); classify's corner puts the sharp turn at node `seg+1`, its open ends at the
  free node. Catch is a command grab: `try_ledge_snap` tests `hand_anchor(fighter, lip.face)`
  against `ledge_grab_r` over the lip projection (constant up-forward offset today; the signature
  is the seam a sampled bone slots into later). Hangs RIDE: `Fighter.ledge_ink`/`ledge_node`
  (appended, positional bincode) let `physics::ledge_ride` re-pin to the lip's CURRENT `world_pt`
  each frame, so a moving/zero-g stroke carries the hang (the moving-body trap); a severed/expired
  lip (path dead, node decayed, class no longer Ledge) drops to Air with coyote grace. Drop /
  ledgejump / climb / attack / roll all generalize to ink for free (climb + attack + roll route
  through `physics::ledge_climb`, which plants feet on the lip node grounded on the stroke).
  Rendering: a Ledge segment draws two-half with a YELLOW top (outward) half, composing with the
  purple-inside rule (solid ledge = yellow top + purple inner). Knobs `ledge_grab_r` /
  `ledge_fall_eps` / `hand_reach_x` / `hand_rise` promoted to Tune rows (`LEDGE_REACH_X` +
  `LEDGE_FALL_EPS` consts retired). SCOPE DEFERRED: BAKED fixtures (`owner < 0`: the hull, mover,
  pillar) do NOT emit lips yet -- the hull is a CONTAINER whose hatch open-ends would intercept
  crew falling through (regressed every ship-crew test), so lips are fenced to `owner >= 0` +
  stage until a per-fixture opt-in exists. Also out of scope: ledge occupancy/steal,
  stage-as-ink migration. Tests: `ledge_ink_tests` (5). Directed.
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
