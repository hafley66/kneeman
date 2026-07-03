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

## v2: stations, the ship-as-fighter, and the meteor (design captured 2026-07-02, not started)

Constraint from the top: don't make the code a mess. Every piece below maps to a primitive
that already exists; the additions are rows and one new field each, not new systems.

### The shape

- Bigger hull (SHIP_R up, still one baked stroke), 4 STATION anchors at fixed hull-local
  points (helm, turret, shield, engine — final set TBD).
- A station is an ITEM socketed at that anchor (`Item.mount: i8` = ship anchor index, -1 =
  free). Mounted items render in place, never fall, never despawn, and the pickup tooltip
  popover applies unchanged — a station is discoverable exactly like a ground item.
- Interacting (attack/grab in pickup range — `nearest_pickup` already matches held-tool
  rules) OCCUPIES the station instead of pocketing it: the fighter is locked to the anchor
  (pos follows the ship's body each frame, like Grabbed follows the grabber) and the
  station kind intercepts input lanes (the AC/helm pattern: c-stick to the turret, stick to
  the engine, shield button to the arc). Jump/escape releases.
- The ship becomes a BODY like everyone else: the hull stroke already carries pos/vel/rot/
  omega/mass/hp (`InkPath` rigid-body fields) and already exchanges impulses through
  `body::collide` + `resolve_ink_billiard`. Unparking = density > 0 at bake. Its "ECB
  grade" is `StrokeProps.bounce` (restitution) — meteors bounce off the hull the same way
  fighters bounce off walls, one solver.
- Riders lock to the RIGID body (anchor rotates with `rot`), and free-standing crew inherit
  motion via `Surf.vel` (the dormant rider-inherit hook).
- The METEOR is an enemy body with health: a big circle stroke with density > 0 and `hp`,
  spawned traveling. Strikeable (fighters punch it — strokes are already punchable bodies),
  bounces (billiard solver), hurts on contact (`ink_hits_fighters` — a flying piece is
  already a live hazard), and DIES when hp runs out (today over-hp strokes get launched;
  the meteor row instead despawns + Explosion fx). A huge one bouncing around INSIDE the
  bowl is the same physics, no special case.
- Ship destruction: hull hp + segment chipping already exist (`strike_ink`); a dead hull
  stroke despawns like drawn ink. Stations on a dead ship unmount to free items.

### Rotation button (captured 2026-07-02, not started)

A button INSIDE the hull that arms nothing — pressing it (the station interact, or a
plain touch pad on the bowl floor) spins the OUTER wall: `paths[SHIP_SLOT].omega != 0`,
so the hatch opening travels around the rim. Entry/exit becomes a timing read.

- Geometry is already rotation-ready: `world_seg`/`world_pt` apply `rot`, and the soup
  is re-collected every frame, so a spinning hull collides correctly with zero new
  collision code. The one rule to relax: `rot` is currently "nonzero ONLY in flight;
  settle bakes it" — the hull needs a standing exemption (owner -1 keeps rot/omega).
- Riders on a rotating floor need the tangential surface velocity: `Surf.vel =
  omega × r` at the segment (the same rider-inherit hook the flying ship needs; one
  implementation serves both).
- The button itself is the station primitive's degenerate case: a mount whose
  "occupy" is instantaneous (a toggle, no lock, no lane claim). Build it as the FIRST
  station so the mount/interact/tooltip path is proven before the complicated ones.

### Type deltas (signatures first)

```rust
// item.rs
pub struct Item { /* existing */ pub mount: i8 }       // ship anchor index, -1 = free
pub enum StationKind { Helm, Turret, ShieldArc, Engine } // data row per kind, like ItemLogic

// lib.rs
pub struct Fighter { /* existing */ pub station: i8 }   // occupied mount, -1 = none
// occupy/release = the pickup/drop act pair with a mount target; lock = pos follows
// anchor in the same place Grabbed follows grab_link.

// stage/mod.rs — anchors as hull-local unit offsets, like SHIP_RIM
pub const SHIP_STATIONS: [Vector2; 4];
```

Sequencing: AFTER the AC overlay lands (same intercept pattern, proves the seam), then
mount+occupy+lock, then unpark (density + reaction impulse), then meteor row. Each step
ships alone and keeps every existing test green.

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
