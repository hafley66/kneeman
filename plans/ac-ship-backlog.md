# AC + ship backlog (2026-07-02, from playtest)

Feature/bug batch from a playtest session. Core-sim items are QUEUED behind C1
(CharSpec threading, in flight) — they touch za_warudo/lib/item files C1 owns right now.
Shell items dispatched immediately (mech PNG, R2 attack).

## Queued core tasks (run after C1 lands)

1. **AC gas**: the AcCore badge gets a fuel meter. 10 seconds of wear, badge clears on
   expiry AND on respawn (today nothing ever clears a badge; respawn copies `old.badges`
   at lib.rs:861 — that line is the respawn seam). This doubles as "how do I get out of
   the armored core", which currently has no answer. Fixed-size field on Fighter (rollback:
   Copy, no heap). Probably `ac_gas: i32` frames alongside `arm`/`arm_cd`.
2. **Ship-top teleport bug**: walking over the ship hull's top teleports the fighter from
   the edge into the ship's bottom, then to the opposite ledge. Suspect: the closed
   SHIP_SLOT ink stroke's collision resolution in integrate_collide / the stage ink floor
   sweep projects the fighter across the hull instead of letting it fall in. Wanted
   behavior: fall inside the hull with normal physics.
3. **Ship much bigger**: STAGE0.ship_r / ship_home / rim scale (stage/mod.rs, now data via
   StageSpec — S1a landed, so this is a numbers edit + collision sanity).
4. **Ship item consoles (stations)**: interactables on the ship that STOP fighter movement
   while in use (a movement lock lane), generic so different consoles do different things.
   NOTE: per plans/turnkey-extension.md fork resolution 3, the first station triggers R3
   (lane claimants as ordered slice lists). Schedule R3 + this together.

## Dispatched shell tasks (running)

- **Mech PNG**: literal texture for the AC mech body, const path `res://assets/ac/mech.png`
  (repo `assets/ac/mech.png`, user supplies the file), fallback to the painted mech when
  the texture is missing. Crusty is fine.
- **R2 = attack on gamepad**: aiming holds the right thumb on the c-stick, so the right
  trigger must fire attack for both pads (P1 named-action path + P2 raw path).

## Minor fixes queue (2026-07-02 late, Sonnet-sized, not yet dispatched)

5. **Grab-hold throw input**: while holding an opponent (GrabHold), a single directional
   input picks the throw — direction alone, no direction+attack chord. Check
   moves/throw.rs's hold-maintenance arm for where the throw currently reads its inputs.
6. **True dash stop**: a real dash-stop state/behavior (currently missing; dash presumably
   bleeds through turn/run). Melee reference: i:melee-decomp-movement skill has the
   MS_* motion-state material if needed.

## Plan-level (not scheduled)

- **Universal remap**: in-game rebinding for keyboard + pad. Belongs to
  plans/controls-as-crate.md scope; design there before coding. R2-attack above is the
  hardcoded stopgap.
