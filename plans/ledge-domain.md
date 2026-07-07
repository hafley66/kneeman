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
| ledge points | 2 stage lips + player ink lips + the solid hull | `body::lips::LipSoup` (derived per frame) | stage lips fold into ink once stage-as-ink lands |
| `ledge_grab_r` | 66 px | Tune row (panel-tunable) | UNUSED by the catch since 2026-07-06 (kept for a future corner-round) |
| `hand_reach_x` | 35 px | Tune row (panel-tunable) | UNUSED since 2026-07-06 (`hand_anchor` has no live caller; kept as the future sampled-bone seam) |
| `hand_rise` | 35 px | Tune row (panel-tunable) | UNUSED since 2026-07-06, same reason |
| `ledge_fall_eps` | 150 px/s | Tune row (panel-tunable) | stays |
| `ledge_ceil` | 8 px | Tune row (panel-tunable) | stays -- max feet-above-lip that still catches |
| `ledge_reach_down` | 90 px | Tune row (panel-tunable) | stays -- zone depth below the lip |
| `ledge_reach_x` | 35 px | Tune row (panel-tunable) | stays -- outboard zone width |
| `ledge_lip_bite` | 12 px | Tune row (panel-tunable) | stays -- inboard tolerance (turn-back-onto-edge) |
| `ledge_min_len` | 60 px | Tune row (panel-tunable) | stays -- min ink segment length to emit a lip |
| `LEDGE_HANG_DY` | 44 px | stage/mod.rs const | derived from hand anchor |
| `ledge_intang` | 30 f | Tune (panel-tunable) | stays |
| `ledgejump_v`, `climb_frames`, `ledge_attack` | -- | Tune | stays |
| regrab lock | frames | Fighter.regrab_lock + Tune | stays |

2026-07-06 correction (plans/ledge-ship-fixes.md #1): the hand-anchor circle above is GONE,
replaced by a Melee-shaped BOX hanging below+outboard of the lip, tested against the fighter's
FEET position directly (`n.pos`), not the hand anchor -- `hand_anchor`/`hand_reach_x`/`hand_rise`
have no live caller as of this change (kept as the seam a future sampled hand bone slots into for
the VISUAL hand, never read by the catch test itself). The box: outboard distance
`dx = (lip.point.x - n.pos.x) * lip.face` (positive = outboard, given `lip.face` points INWARD)
must fall in `[-ledge_lip_bite, ledge_reach_x]`; vertical `dy = n.pos.y - lip.point.y` (+y is DOWN,
so positive = below the lip) must fall in `[-ledge_ceil, ledge_reach_down]`. A body above the lip
past `ledge_ceil` is OUT of the zone regardless of x -- the turbo-glue fix (ledge-ship-fixes.md
§0). Hang position + the moving-lip re-pin still key off `Fighter.ledge_ink` / `ledge_node`
(appended at the struct's END, positional bincode; spawn inits -1/0).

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
   SUPERSEDED 2026-07-06 for the catch TEST itself: the circle turned out to have no Y
   gate (the turbo-glue bug), so the catch is now the below+outboard BOX on the feet
   position directly (see the knobs table note above); `hand_anchor` survives only as a
   dormant seam for the visual hand, not read by the mechanical catch.
4. **Moving ledges ride**: a hang on the flying hull re-pins to the lip each frame via
   `path_surface_vel` (the moving-body trap: no absolute-space freezes -- same fix class
   as the wall cling and grounded ride).

## Changelog (newest first)

- 2026-07-07: fast-diagonal ship-hull clip fixed (playtest: "I clip through the ship hull").
  `sweep_ink_containment`'s tangential span check (`body/solid_ink.rs`, landed 83085cd) read only
  the box's FINAL position (`cur_center`) at the frame's end, padded by its own tangential
  radius, against a Solid-ink segment's bounded span. A fast diagonal (hitstun) launch can cross
  squarely through a segment's real interior mid-frame and still end up well past that segment's
  far endpoint by the time the frame ends -- an end-position-only sample reads that as "clear of
  the span" and the fighter sails through the hull rim, even though the swept path plainly
  crossed it. Pinned repro FIRST: `body::solid_ink::tests::fast_diagonal_launch_past_the_walls_
  far_endpoint_still_blocks` (single Wall-kind Ink segment, corner crossing mid-span, final
  position >half-height past the far endpoint) and its closed-hull sibling `fast_diagonal_
  through_a_closed_two_segment_joint_still_blocks` (two adjoining Wall segments, same shape);
  both confirmed failing (miss/leak) pre-fix.
  Fixed by wiring the previously-dead `geo::Geometry`/`geo::NaiveGeom::cast_shapes` swept TOI
  (`geo.rs`, until now called only from its own tests) into the tangent check: cast the fighter's
  ECB `Shape::Cuboid` from `prev_center` to `cur_center` against the segment's real, bounded
  `Shape::Segment`, `max_toi = 1.0`. A straight swap of the old end-position span test for the
  cast alone regressed THREE existing policy tests (`solid_ink::tests::blocks_a_slow_approach_
  into_a_solid_ink_wall`, `ship_contain_tests::slow_rise_from_inside_never_leaks_through_the_
  overhead_rim`, `wall_corner_tests::walking_at_walk_speed_into_a_short_wall_joint_stays_blocked`)
  -- root cause: a body already resting flush against a segment and continuing to press in has
  its relevant corner ALREADY past the segment's exact zero-width line before the frame even
  starts, so a pure time-of-impact cast (whose "first contact" search only fires on a genuinely
  NEW crossing) finds nothing, even though the fighter must keep reading as blocked every frame
  (the `CONTACT_SLOP` "sustained push re-catches" behavior). Reconciled by keeping the original
  end-position span test verbatim as one arm and OR-ing the swept cast in as the second: either
  the box already overlaps the span at rest, or the sweep found a fresh crossing -- so the old
  hand-rolled tangent math was NOT deleted (a straight "replace the bespoke test with the cast"
  is not policy-safe here), it was supplemented. Net effect: `geo::Geometry` now has one live,
  non-test caller. The normal-axis crossing test (`entry`/`cur`/`CONTACT_SLOP`) is untouched --
  it was never tunneling-prone on its own, since a single axis's final-position read is exact by
  construction; only the tangential axis needed a swept backstop. Full scoped suite green across
  every binary in `-p smash_core -p smash_net` (388 tests total, up from 386 pre-fix -- the 2
  new repros), `smash_net::synctest_runs_deterministic` (both the single- and 4-player variants)
  byte-identical pre/post, `dl --check` 0.

- 2026-07-07: main-stage side-wall tunneling fixed (playtest: "a strong hit launched me INTO the
  stage and I fell through the bottom"). Root cause: `sweep_walls` (body/mod.rs) -- the ONE fn
  Platform-owned rows still ride, since 83085cd routed Ink rows through `sweep_ink_containment`
  instead -- sampled a Wall segment's own bounded y-span at a SINGLE height (`cy = pos.y -
  ECB_HALF_H`), not the ECB's full feet-to-head extent. The main stage's side faces
  (`Soup::collect`'s `FLOOR_LEFT`/`FLOOR_RIGHT` rows) span exactly `GROUND_Y..STAGE_BOTTOM`
  (140px, the ECB's own height): a body whose FEET sit just below the lip has `cy` ABOVE the
  wall's top, missed on every frame however hard it's hit; `combat.rs` sets the full launch
  velocity in one shot, so the next tick's one large step lands the body past the wall's face
  with no floor to catch it either -- straight through the stage to the blast zone. Extends the
  79ebb5f ship-hull pattern (an OR of a static-overlap arm and a `geo::NaiveGeom::cast_shapes`
  swept arm) onto `sweep_walls`: the static arm stays hand-rolled (widened to the ECB's full
  extent, STRICT on the bottom edge -- `ecb_bot > s.a.y`, not `>=`, so a body resting flush at
  `GROUND_Y` exactly, or walking the platform's edge, never engages the wall gate at all, same as
  before this fix); `geo::Geometry::contact` was tried and rejected for this arm (closest-point
  queries have no memory of which side `prev_x` approached from, and `WallHit`'s `x`/`nx` output
  is directional). The swept arm genuinely routes through `geo::NaiveGeom::cast_shapes`, backstop
  for a future sloped/segmented Platform wall (today's two rows are vertical and constant-x, so
  the static arm alone already covers the reported bug; the swept arm is architectural parity
  with `sweep_ink_containment`, not load-bearing for this specific repro).
  Pinned repro FIRST (`wall_corner_tests::strong_launch_into_the_{left,right}_stage_wall_below_
  the_lip_stays_blocked`): feet 30px below the lip, ~4500 px/s inward launch, hitstun+tumble;
  confirmed failing pre-fix (tunnels into the stage interior with no block at all), confirmed
  both variants land flush outside the wall post-fix. LEDGE WRINKLE: widening the extent gate
  also caught the stage's own side wall during ledge getup (the `LedgeRoll`/`LedgeAttack`/
  `LedgeClimb`-into-`Stand` one-off `climb_onto_stage` teleport plants the fighter just inside
  the lip, stale `prev_pos`) -- regressed `ledge_ink_tests::stage_lip_snaps_hangs_and_climbs` +
  both `foundations_tests` ledge-getup tests. Fixed by widening `climbed_onto_stage_this_frame`
  (za_warudo.rs) to also recognize the `LedgeClimb -> Stand` transition (needs the pre-transition
  state now, threaded into `integrate_collide` as a new `prev_state` param) and applying the same
  exclusion to the `sweep_walls` call site that `apply_ink_containment` already had. Full scoped
  suite green (304 smash_core lib tests, up from 302, + 58 integration unchanged), both
  `smash_net::synctest_runs_deterministic` variants pass on this worktree's base and stay green
  post-fix, `dl --check` clean.

- 2026-07-06: walk-speed joint tunneling fixed (playtest: "holding a direction into ink, the
  fighter slips straight through purple ink strokes and through the ship hull... nothing kept me
  in the ship hull while I held left into and out of it," at WALK speed, not just fast
  diagonals). Root cause: `sweep_walls` (body/mod.rs) samples a Wall segment's own bounded
  y-span at exactly ONE height per frame -- the ECB center, `pos.y - ECB_HALF_H` (70px above the
  feet). A GROUNDED WALK holds that sampled height essentially constant while it approaches a
  Floor-to-Wall JOINT (`ground_ink`'s own floor branch walks off the end of a Floor segment onto
  ground with no spanning Floor/Wall at the new x, falls back to Air); if the Wall segment right
  at that joint is shorter than ECB_HALF_H -- an entirely plausible shape for a hand-drawn zigzag
  stroke (`min_seg` only floors segments at 10px) -- the sampled height never lands inside it, on
  ANY frame, however slowly the body approaches. A DIFFERENT gap from the already-fixed
  fast-diagonal dome-tunneling bug (`body::sweep_solid_ink_crossing`, §4 above): that backstop is
  gated off below a body-width of displacement and so never engages at walk speed regardless.
  Pinned repro FIRST (`wall_corner_tests::walking_at_walk_speed_into_a_short_wall_joint_stays_blocked`):
  a fighter walking (real `dir` input, WALK_THRESH < mag < DASH_THRESH, through real `step`) into
  a 40px-tall Wall segment joined to a Floor; confirmed failing pre-fix (sails through to x=687,
  15px+ past the wall), confirmed passing post-fix (held at x<=642, the ECB-half-width-flush
  resting spot). Also added `ship_contain_tests::walking_at_walk_speed_inside_the_bowl_stays_contained`
  as a same-shape regression test against the REAL hull rim (passes both pre- and post-fix at the
  hull's current 20-gon discretization -- its ~95px chords are all taller than ECB_HALF_H at the
  tested approach, so it doesn't itself discriminate the bug, but the fix's `SurfOwner::Ink`-any,
  Solid-or-Soft-gate scope covers the hull the same as any player stroke going forward).
  Fixed by a new ungated (any-speed) capsule sweep, `body::solid_ink::sweep_wall_joints` +
  `apply_wall_joints`, folded into `apply_lateral_backstops` as the third backstop: sweeps every
  Wall-kind, `SurfOwner::Ink`-owned, fully-blocking (`Solid` OR `Soft` -- both always block per
  `contact::gate_admits`, matching that an ordinary purple stroke is `Soft`-gated by default, not
  `Solid`, and deserves the same joint coverage the hull's forced-`Solid` rim gets) segment's
  endpoint discs, independent of `cy`. Two guards keep this from double-processing or
  false-firing (both found via the full scoped suite, not guessed up front): (1) skips any
  segment whose bounded y-span already contains this frame's `cy` sample -- `sweep_walls` already
  owns that segment with its OWN richer reflect (tumble-kick/wall_bounce), and re-processing it
  here with the plain surf-restitution reflect zeroed out a correct bounce
  (`geo_wiring_tests::tumbling_body_bounces_off_wall`); (2) only runs when the fighter was
  actually riding `ground_ink` at the frame's START (a new `was_ground_ink` snapshot threaded
  through both za_warudo.rs call sites, taken before their FSM branches can flip it) -- without
  this, an ordinary airborne body falling toward a ledge from well above, or climbing off a ledge
  hang onto the main stage, could pass within a body-width of some Wall segment's endpoint and
  false-positive (`foundations_tests`' ledge-climb/-roll and `ledge_ink_tests`' turbo-glue
  regression all start from a non-ink-grounded state; all four caught this during the fix and are
  green again). Full scoped suite (299 core + 58 net) green, `dl --check` 0.

- 2026-07-06: row 4 (rider-follow re-pin) rewired onto the new `anchor` primitive
  (plans/architecture-debt.md #1, plans/move-language.md "the third noun"). `step::repin_ink_riders`
  used to inline its own real-delta/stale-carry/correction math; that math is now
  `body::anchor::anchor_pin(rider_pos, AnchorHost { pos_snapshot, pos_now, active, traveling },
  carry_applied) -> Vector2`, a pure function taking the host's frame-start-snapshot and
  end-of-tick position plus how much of the host's motion the caller already baked into the
  rider this tick, returning the rider's corrected position (or the rider unchanged if the
  stale-ref scrub -- `active`/`traveling` -- finds nothing true to correct toward). The two
  ride mechanics' axis-selective carry (wall cling nets the full stale carry on both axes;
  grounded-on-ink only ever carried x, y is re-derived from `ink_floor_y_near` every tick) stays
  a per-site `carry_applied` vector built at the call site -- `anchor_pin` itself is one vector
  subtract, no per-component branch. Behavior-preserving: `rider_follow_tests.rs` (both cases)
  and the full scoped suite (294+58 core, 18 net) are unchanged; the pre-existing single-player
  `synctest_runs_deterministic` wall-tech failure (body/mod.rs, "y moved 85.6px" continuity
  bound) is byte-identical pre/post (A-B via a stashed-vs-branch run, same "85.59943" value, line
  number shifted only by the 8 doc-comment lines the new module added to body/mod.rs), 4-player
  synctest green. Only this ONE site migrated -- grab-hold (throw.rs), station-mount
  (station.rs), and ledge-hang (`ledge_ride`) are unchanged, deliberately left as follow-up
  (architecture-debt.md #1 tracks them). New module `body/anchor.rs` (not squeezed into
  `step.rs`/`body/mod.rs`: neither file is ratchet-capped today -- 409 and 705 lines respectively,
  both under the 900-line default -- but the primitive is a cross-cutting geometric concern the
  other three follow-up sites will also reach for, so it gets its own sibling file from the
  start rather than living inside the one phase that happens to be its first caller).

- 2026-07-06: hull-vs-stage-ink layering fixed (plans/ship-containment.md row 5/commit 5/5, the
  LAST row -- ship plan now COMPLETE). Root: `Soup::collect` (body/mod.rs) concatenated the hull's
  own rim ink with every OTHER drawn/baked ink path into one flat array with NO owner precedence;
  `sweep_walls`/`sweep_floors` return the FIRST matching row scanning that array in index order, so
  a foreign ink stroke (an ordinary settled player stroke, stage decoration) sitting inside the
  hull's bounding volume could catch a contained body before its own container's rim ever got a
  say. Pinned repro FIRST (`ship_contain_tests::contained_body_passes_a_foreign_ink_wall_and_still_meets_the_true_hull_rim`):
  a foreign owner-0 Wall stroke placed well inside the hull's bounding circle catches a
  hitstun-slide body that should sail past it to the hull's own equator rim; confirmed failing
  pre-fix via `git stash` of the fix files (peak x capped at the foreign wall, ~2px past start),
  confirmed passing post-fix (peak x clears the foreign wall by 30+px). Direction A landed ("a
  contained body sweeps only its container's surfs + platforms") over direction B (a collision
  layer field): a code-map pass found containment already has a de facto id (`stage::SHIP_SLOT`,
  the hull's fixed path slot) and no `layer`/`group` concept exists anywhere on `InkPath`/
  `StrokeProps` -- B would have meant a brand-new field threaded through `classify`/`surfs()`/
  `Surf` for the same fix A gets from existing owner tags. "Contained" is deliberately GEOMETRIC
  (`body::hull_contains`: `pos` inside the hull's own `bound_circle()`), not `ground_ink ==
  SHIP_SLOT` (row 3's `booster_blast` predicate) -- that field only reflects last frame's LANDED
  surface and misses exactly the case this scope exists for, a body mid-launch bouncing around
  INSIDE the bowl with `ground_ink == -1` the whole time (every existing dome-tunneling test in
  ship_contain_tests.rs sets it that way, and the repro does too). No new Fighter field either way.
  `Soup::collect` gained a `contain: Option<u8>` param (Ink paths other than the given slot are
  skipped; Platforms + the main stage's own faces are never filtered, per the plan's "+
  platforms"); a new `Soup::collect_scoped(paths, pos)` wrapper derives the scope from
  `hull_contains` so both za_warudo.rs call sites (`hitstun_slide`, `integrate_collide`) stayed
  one-line edits with net-zero growth in that 1670-line ratchet-capped file. `item.rs` and
  `teleport_tests.rs` call sites pass `None` (byte-identical, unscoped) -- item containment scoping
  is an acknowledged gap, out of scope for this row (items sweep as a shared batch, not per-body).
  FILE-BUDGET: `body/mod.rs` was AT its 900-line default with zero headroom; bought ~230 lines by
  extracting its inline `#[cfg(test)] mod tests { .. }` block into a sibling file, `body/tests.rs`
  (same pattern `gate_tests.rs` already used), keeping the module NAME `tests` so `gate_tests.rs`'s
  existing `use super::tests::{floor, wall, gated}` needed no change. Full suite: `smash_core`
  290/290, `smash_net` 17/18 (the pre-existing `synctest_runs_deterministic` wall-tech failure,
  confirmed byte-identical to clean main via `git stash` -- same panic message, same float value,
  line number only shifted by this row's own additions above it -- untouched);
  `synctest_runs_deterministic_for_4_players` green. Directed.
- 2026-07-06: rider-follow re-pin landed (plans/ship-containment.md row 4/commit 4/5). Root cause:
  step order runs every fighter's FSM (including the ground/wall ride-carry, za_warudo.rs's
  `integrate_collide`) BEFORE `integrate_ink` + `resolve_ink_billiard` move the ridden ink path
  THIS SAME TICK -- the carry reads a frame-start snapshot that's already one tick stale by the
  time the path finishes moving. `repin_mounted` fixed exactly this lag for the mounted CONSOLE
  item; riders got no equivalent. POST-MERGE SEAM CORRECTION: the rx refactor (core-rx-refactor.md)
  dissolved the old inline `lib.rs` step pipeline into `core/src/step.rs`'s `Ink` phase (a ZST
  `Slice`) before this row landed -- the plan's `lib.rs:326` line ref is stale; the actual seam is
  `step.rs`'s `Ink` phase, right after `station::repin_mounted`. Two directions, both required:
  (A) a new `step::repin_ink_riders` pass, reusing the `Ink` phase's own pre-integration `snap`
  local, correcting each rider by `real_delta - stale_carry` (wall-cling, both axes -- matches
  `n.pos += wall_ride`'s direct add) or, for the grounded-ink branch, `real_delta.x - stale_carry.x`
  on x but the FULL `real_delta.y` on y with no subtraction (the branch's y is always RE-DERIVED
  from stale geometry, never additive, so subtracting a carry that was never actually applied
  would overcorrect -- found via an empirical diagnostic step-by-step trace, not derivable from
  the doc comments alone). Also gated OFF a kinematic fixture (the mover: `mass == 0`, its `pos`
  written straight from `SimState.tick` in the `Tick` phase, before the FSM even reads it -- no
  staleness there, and the naive correction actively cancelled its legitimate carry, caught by
  `mover_tests::idle_fighter_rides_the_mover_for_a_full_period` regressing). Gate:
  `snap[slot].traveling()`, the same `mass > 0 && vel != 0` predicate `integrate_ink` itself uses.
  (B) `za_warudo.rs`'s grounded-on-ink branch was x-only; now folds `carried_y = prev_y + ride.y`
  into its own continuity gate (`INK_STEP_MAX`) and the fall-to-Air resting y, so a fast vertical
  hull move reads as a ride, not a discontinuity. `wall_ink`-reset question (flagged unresolved
  in the design note) resolved: never reset on landing (fighter.rs's own doc: "meaningful while
  `wall_touch > 0`; stale otherwise") -- the re-pin gates wall correction on
  `airborne(state) && wall_touch > 0`, current state rather than the raw field, so a grounded
  fighter carrying a stale wall-slot index never double-applies a leftover correction alongside
  the (mutually exclusive) ground-ink correction. FILE-BUDGET: `za_warudo.rs` (1670 ratchet cap)
  and `ship_tests.rs` (900-line/30-fn defaults) were both at zero headroom; `za_warudo.rs` held
  its line count via terser comments, `ship_tests.rs` bought headroom by moving the two new row-4
  tests into a new sibling module, `rider_follow_tests.rs`. New tests (all confirmed failing
  pre-fix by temporarily disabling the `repin_ink_riders` call, passing with it):
  `rider_follow_tests::standing_crew_catches_up_to_the_hulls_hard_bounce_off_the_top_blast_wall`,
  `rider_follow_tests::standing_crew_stays_planted_through_sustained_vertical_hull_drive`,
  `surf_vel_tests::clinging_fighter_catches_up_to_a_walls_hard_bounce_off_the_top_blast_wall`. Full
  suite: `smash_core` 289/289, `smash_net` 17/18 (the pre-existing `synctest_runs_deterministic`
  wall-tech failure at `body/mod.rs:629`, confirmed byte-identical to clean main via `git stash`,
  untouched); `synctest_runs_deterministic_for_4_players` green. Directed.
- 2026-07-06: entry force-field fixed (plans/ship-containment.md commit 3/5). REPRO'd all four §2
  candidates before touching code (a scratch test module, deleted after): (a) container-lip
  ledge-snap -- already fixed by commit 1/5's directional grab zone, confirmed no regression;
  (b) a plain fall-in with IDLE input only ever changes velocity via the intended solid-hull
  bounce (commit 2/5), never an unexplained snap; (c) `station::occupy_intent` -- a normal ATTACK
  press near the helm (whose anchor sits exactly where a crew member lands after dropping through
  the hatch) hijacked into `Act::Occupy`, hard-zeroing velocity and freezing the FSM every frame
  after (`stationed_step`) -- CONFIRMED via repro (attack near an at-rest fighter flipped
  `station` from -1 to 0); (d) `ship::booster_blast` -- a body already CONTAINED by the hull
  (`ground_ink == SHIP_SLOT`) got instantly launched by another rider's thrust with zero input of
  its own -- CONFIRMED via repro (a stationary contained fighter was hit for the full
  `booster_kb` on the very first exposed frame). Two real culprits, both fixed: `occupy_intent`
  now requires GRAB specifically (attack stays an ordinary jab everywhere, including standing on
  the anchor) -- `seated()`'s test fixture and the three tests that mounted via attack directly
  (`occupying_locks_pos_to_the_anchor`, `jump_releases_the_station_and_restores_movement`,
  `a_second_fighter_cannot_take_an_occupied_station`) now use grab. `booster_blast` excludes
  `ground_ink == SHIP_SLOT` bodies and the seated pilot from its victim loop -- an APPROACHING
  body still outside the hull remains a legitimate hazard (`booster_blasts_down_the_exhaust`
  unchanged, still passes). No new Fighter/SimState fields. New tests:
  `entering_with_momentum_preserves_velocity_until_a_helm_mount_input_fires` (the plan's required
  entry-momentum pin), `attack_near_the_station_never_occupies_it`,
  `contained_crew_exempt_from_the_ships_own_exhaust`. Full suite: `smash_core` 283/283, `smash_net`
  17/18 (pre-existing baseline failure, untouched). Directed.
- 2026-07-06: hull purple walls SOLID both ways + bounce (plans/ship-containment.md commit 2/5;
  this doc rather than a hull-specific one, per the task's single-changelog convention). SUPERSEDES
  97d11f5's one-way-purple call: the user's spec is "once your ECB crosses me from my back, you
  cannot come through this direction, at all" -- a solid bouncy container, exit ONLY via the hatch
  gap, "we should multi bounce in the ball." `body/mod.rs`'s `InkPath::surfs`: a baked solid
  fixture's (`owner < 0 && props.solid`, the hull) Wall rows drop the `OneWay { forward: false }`
  override and read plain `Solid`, same as its Floor rows -- one gate for the whole stroke again,
  no owner special-case. VERIFIED (not widened): `sweep_solid_ink_crossing`'s fast-diagonal backstop
  (body/solid_ink.rs) already filters on `SurfOwner::Ink(_)` for ANY array slot, baked or
  player-drawn -- the hull's Wall rows were always emitted under that owner kind, so once they read
  `Solid` the backstop covers them with no code change; only verified via the fastfall-diagonal
  tests, not assumed. Bounce: a new `Surf.restitution` field (transient, lowered from
  `props.bounce`, zero for platforms/stage walls) flows through `WallHit`/`GatedFloorHit` into every
  reflect call site (`za_warudo.rs` integrate_collide + hitstun_slide, `body::apply_gated_floor_lateral`,
  `body::solid_ink::apply_solid_ink_crossing`) -- `e = w.restitution.max(if tumble { wall_bounce }
  else { 0.0 })`, so a solid ink wall's own bounce row governs a casual hit while a launched/tumbling
  body keeps its universal tumble kick as the floor. No new Fighter/SimState fields (Surf is a stack
  temporary, not serialized). Three tests pinned the OLD one-way-escape invariant and were rewritten
  to the new solid-both-ways one: `hull_gate_tests::inside_launch_blocked_and_bounced_by_the_solid_equator`
  (was `..._escapes_out...`), `ship_contain_tests::inside_launch_blocked_by_the_blue_shoulder_and_the_solid_equator_bounces`
  (was `..._then_exits_the_one_way_equator`), `ship_tests::walking_up_the_bowl_follows_the_curve_then_stalls_at_the_solid_equator`
  (was `..._then_exits_the_one_way_side`) -- each now asserts containment PLUS (where applicable) a
  velocity-sign bounce. New: `hull_gate_tests::rising_up_through_the_hatch_gap_passes_never_blocked`
  (the gap itself carries no surf; only the rim sealed). Full suite: `smash_core` 280/280,
  `smash_net` 17/18 (pre-existing baseline failure, untouched); SyncTest session
  (`synctest_runs_deterministic_for_4_players`, a real 1200-frame ggrs `SyncTestSession` over
  randomized seeded input) green. Directed.
- 2026-07-06: directional grab zone + hatch exit fixed (plans/ledge-ship-fixes.md rows 1-4,
  ship-containment.md commit 1/5). Root cause (root-cause turbo-glue, ledge-domain root
  playtest): the hand-anchor circle had NO Y gate at all, so a body ABOVE a lip, outboard,
  falling fast, caught instantly. Replaced with a Melee-shaped box hanging below+outboard of
  the lip, tested on the fighter's FEET position (`n.pos`), not `hand_anchor` -- see the knobs
  table's 2026-07-06 note for the exact dx/dy formulas and sign convention (outboard is
  POSITIVE, a deliberate flip from the old inboard-positive gate at the same call site, chosen
  so the sign matches the `ledge_reach_x`/`ledge_lip_bite` knob names directly).
  `hand_anchor`/`hand_reach_x`/`hand_rise` are now dead weight in the mechanical catch (kept,
  `#[allow(dead_code)]`, as the seam a future sampled hand bone slots into for the VISUAL hand
  only). Five new Tune rows, appended at the struct end (`ledge_ceil`, `ledge_reach_down`,
  `ledge_reach_x`, `ledge_lip_bite`, `ledge_min_len`), defaults chosen so STAGE0's two lips keep
  their old feel. `emit_path_lips` gates on `ledge_min_len` (a segment shorter than this emits no
  lip at all, either endpoint) -- `LipSoup::collect` now takes `&Tune` for it (one call site).
  `Lip.container` and `try_ledge_snap`'s `allow_container` bool are DELETED: a hull hatch lip now
  flows through the SAME directional test as any other lip, so entry (falling in from ABOVE, dy
  past `-ledge_ceil`) and exit (rising up from inside, already below/beside the lip) separate on
  geometry alone -- fixes "i dont get ledge grab out of the ship" without any launch-state
  special case. Deliberate-drop opt-out (`physics::ledge_drop_opt_out`, no new Fighter fields):
  `n.fast_falling && i.down_pressed` skips one frame's snap attempt; combined with the fast-fall
  speed already being much faster than one catch-band crossing, a release+repress while already
  fast-falling reliably sails a body past a ledge it would otherwise have caught, while holding
  down through the apex (no fresh edge) still grabs normally. Tests: `hull_gate_tests` (rewrote
  the two hatch-lip fixtures -- entry must start genuinely ABOVE the lip now, exit starts
  below/beside it, since geometry rather than hitstun state decides) + 5 new `ledge_ink_tests`
  (turbo-glue regression, short/long segment lip gate, held-down-still-grabs,
  repress-skips-the-grab). Full suite: `smash_core` 279/279, `smash_net` 17/18 (the pre-existing
  `synctest_runs_deterministic` wall-tech failure, confirmed identical on clean main, untouched).
  Directed.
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
