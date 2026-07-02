# Lovers in a Dangerous Spacetime → this codebase (the rosetta stone)

Lovers' core loop: 1-4 players inside one shared ship, more stations than hands, frantic
role-swapping. Every one of its mechanics maps onto a seam this sim already has — stations
are input reroutes gated on WHERE you stand, and the ship is terrain that moves.

| Lovers mechanic | Existing seam | Status |
|---|---|---|
| shared vehicle body all players ride | hull = baked ink stroke (`paths[SHIP_SLOT]`); strokes are already terrain + strikeable bodies + checksummed + rendered | SHIPPED (parked) |
| stations that change what your inputs do | gate on `ground_ink == SHIP_SLOT`: rider's c-stick reroutes from Strong lane to the helm | SHIPPED (helm) |
| engine/thrust | `Helm { aim, thrust }` in SimState; exhaust = knockback volume (`booster_blast`) — thrust IS the knockback system | SHIPPED (exhaust only) |
| ship actually flies | give the hull stroke mass + apply the exhaust's reaction impulse to its `BodyBits`; riders inherit motion via `Surf.vel` (body-bus rider-inherit, dormant + documented, waiting for exactly this) | next |
| rotating arc shield | a station that parks a `Guard::Shield` arc on the rim; strike ritual already routes every hit through Guard | later |
| turrets | aiming items (`aims` flag) already turn the c-stick into a sight; mount = an item socketed to a rim point | later |
| pick-up-and-slot gems/pets | item pickup + badge attach path (`ItemKind::badge()`) | seam exists |
| interior platforming | hollow hull = classify inner ring walkable (a second concentric stroke, soft) | later |

## v1 (shipped): the parked circle + booster

- `stage/mod.rs`: `SHIP_SLOT` (= MAX_DRAWN-1, reserved by occupancy — slot is never EMPTY so
  the free-slot scan skips it), `SHIP_R` 170, `SHIP_HOME` (-80, 560) off-stage left,
  `SHIP_RIM` unit 20-gon as literals (no runtime trig in the sim, cos/sin aren't
  cross-platform bit-identical), `Helm` (aim = unit Vector2, thrust 0..1), `bake_ship()`
  (PEN props, density 0 → immovable/unstrikeable/zone-exempt via existing baked-stage gates).
- `lib.rs`: `SimState.helm`; steer pass at the top of `step()` (lowest-index rider with
  c-stick deflected ≥ 0.4 pilots; aim sticky, thrust zeroed each frame); `booster_blast`
  after combat (annulus [rim, rim+booster_len] ∩ sector cos ≥ booster_cos around −aim →
  `Launched`, vel = −aim · booster_kb · thrust, hitstun = booster_stun as pulse cadence).
- `za_warudo.rs`: Strong-lane gate — at the helm the c-flick is steering, not a smash.
  Station tradeoff: crew keep tilts/jabs/specials, trade smashes for the engine.
- Tune: `booster_len` 150, `booster_cos` 0.86 (±30°), `booster_kb` vel(2.6),
  `booster_stun` 20.
- Checksum: helm folds in `net::checksum`; hull rides the existing paths fold.
- Shell: hull renders free (ink pass); nozzle rails + throttle-scaled plume fan in
  `kneeman/mod.rs` mirror the sim's blast sector.
- Tests: `core/src/ship_tests.rs` (5) — hull is terrain, helm steers not smashes,
  groundling c-stick still smashes and never steers, exhaust launches down −aim,
  idle engine is safe.

## Unparking (the one real next step)

The engine is already "just knockback"; flight is its reaction force:
1. `bake_ship` with density > 0 → the hull has mass; keep `owner: -1` so it never expires.
2. In `booster_blast`, also apply `+aim · thrust · k / mass` to the hull stroke's vel
   (or route both sides through `body::collide` for the full impulse exchange).
3. Riders: `Randall for InkPath` emits `Surf.vel = path.vel` instead of ZERO — the
   documented rider-inherit hook. Landing/standing bodies pick up hull motion for free.
4. Blast zones: hull needs a home-return or a tether so the station can't be flown out
   of the world (or it can, and that's a mode).

Stage-as-data (plans/open-source-extraction.md step 4) makes the ship a stage element
like any other; in-map char-switch + home-room vision both want the same "stage is
state" move.
