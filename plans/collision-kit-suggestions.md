# Collision-kit suggestions

Grounded in the 2026-07-05 fast-diagonal dome tunneling task and the leftovers of the
stalled prior attempt (uncommitted `sweep_gated_lateral` rework: `CLAMP_MARGIN_EPS`, a
`fast_falling` re-arm, a dead `MAX_GATED_LATERAL_PASSES = 1` loop, and panic-`dump` scan
tests). Only friction actually encountered is listed.

## Refactorings (max 3)

1. **One lateral-crossing seam, so collision fixes never edit capped za_warudo.rs.**
   `za_warudo.rs` is AT its 1670 ratchet cap; adding two lines per call site (511, 1427)
   for a second sweep blew the cap by 4 and forced this task to fold both sweeps behind
   `body::apply_lateral_backstops` just to stay net-zero. Make that seam the standing
   contract: every lateral guard registers there, call sites stay one line forever.
   Files: `core/src/body/solid_ink.rs`, `core/src/za_warudo.rs:511,1427`.

2. **Split the collision-actuation block out of za_warudo.rs (the R5 offender).**
   `integrate_collide` + `hitstun_slide` are the recurring shared fence: every collision
   fix must touch them, and they live in the one file with zero headroom. Pull them into
   `core/src/body/actuate.rs` so sweep work stops fighting the line budget.
   Files: `core/src/za_warudo.rs` -> new `core/src/body/actuate.rs`.

3. **A per-frame-displacement test fixture builder.**
   The prior agent's scratch repro set `vel = (air_speed, fastfall)` in RAW units/frame
   (~1.6, ~4.2) and never reproduced; the real magnitudes are px/s (`vel(u) = u * 420`,
   `physics.rs:35`), and a tunnel needs per-frame displacement > `ECB_HALF_W = 38`. A
   helper that rigs a fighter from a px/frame displacement vector would make tunneling
   repros state the one number that matters instead of hand-converting units.
   Files: `core/src/ship_contain_tests.rs` (+ a shared `#[cfg(test)]` helper in `body/`).

## Skill outline (max 2)

1. **`swept-collision-fixes`** — the per-axis-sweep-tunnels playbook.
   - Symptom: a fast diagonal clears a short segment's span on one axis the same frame it
     crosses on the other; `sweep_walls` samples only THIS frame's ECB height, the gated
     floor sweep covers Floor-kind only. Fix by adding ONE whole-displacement swept test
     (`ray_vs_capsule`, radius `body_r`), not by widening a per-axis sweep.
   - Trap that sank the prior attempt: a clearance band (`prev_pos.offset < body_r ->
     skip`) plus a FLUSH clamp defeats itself under sustained velocity -- next frame's
     `prev_pos` sits on the line, reads as "just released", sails through. Clamp a full
     `body_r` back on the entry side instead; the epsilon/`fast_falling` band-aids in the
     leftovers were all downstream of the flush clamp.
   - Keep the slow path byte-identical: gate the new test on displacement > `body_r`.
   - No retro-teleport: detect the crossing from a CLEAR `prev_pos` via the capsule hit;
     a body already past a surface and moving away produces no hit, so it is never yanked
     back.

2. **`sim-repro-units`** (lighter) — the unit ladder for building repros:
   units/frame -> px/s is `* 420` (`FPS 60 * PX_PER_UNIT 7`), px/s -> px/frame is `/ 60`,
   `ECB_HALF_W = 38`, and "does it tunnel?" reduces to per-frame displacement vs `body_r`.
   Pair with the SKILL's spawn-area map so a fixture starts in clear airspace.
