//! Whole-displacement swept crossing test for SOLID INK segments -- the fast-diagonal dome
//! tunneling fix (2026-07-05 playtest). Split out of `body/mod.rs` to stay under its file budget
//! (`.dl/lint-file-budget.dl`), alongside the per-axis sweeps it backstops.

use super::contact::SideGate;
use super::{apply_gated_floor_lateral, touch_refresh, GatedFloorHit, Surf, SurfKind, SurfOwner};
use crate::{geo, Fighter, Tune, Vector2};

/// Sweep the fighter's FULL one-frame displacement (`prev_pos -> pos`) as a capsule of radius
/// `body_r` against every Solid ink-owned segment, Floor- AND Wall-kind alike, and clamp the
/// earliest crossing. This is the backstop the per-axis sweeps miss on a fast diagonal: `sweep_walls`
/// samples a Wall segment's span only at THIS frame's ECB center height, so a body descending faster
/// than a short segment's y-span crosses in x during a frame it has already fallen past the sample
/// band; `sweep_gated_floor_lateral` covers only FLOOR-kind rows. One true swept test of the whole
/// displacement catches both.
///
/// GATE (byte-identical slow path): fires only when the displacement exceeds `body_r`. Ordinary
/// walking/drifting motion moves well under a body-width per frame, never reaches the loop, and so
/// stays on the exact per-axis path it rode before this test existed. Only `Solid` ink-owned rows
/// are swept -- the hull rim, a player's solid stroke; `OneWay` gates and `Soft`/`Platform` rows keep
/// their existing sweeps untouched.
///
/// NO RETRO-TELEPORT (the directed rule): the clamp rests the body `body_r` off the segment line on
/// the side it approached FROM (`entry_offset`'s sign). A body already sitting fully past a surface
/// and moving away produces no capsule hit from `prev_pos`, so it is never yanked back across; only a
/// crossing this frame's displacement actually enters clamps, and it clamps to the entry side, never
/// through to the far side.
pub fn sweep_solid_ink_crossing(
    prev_pos: Vector2,
    pos: Vector2,
    body_r: f32,
    surfs: &[Surf],
) -> Option<GatedFloorHit> {
    let disp = pos - prev_pos;
    if disp.length_squared() <= body_r * body_r {
        return None; // slow motion: leave it entirely to the per-axis sweeps (byte-identical)
    }
    // Earliest solid-ink segment the swept capsule reaches this frame (endpoint discs included, so a
    // diagonal cutting the ~18-degree corner between two adjacent rim segments is caught at the
    // shared vertex, not slipped through).
    let mut best: Option<(f32, &Surf)> = None;
    for surf in surfs {
        if !matches!(surf.gate, SideGate::Solid) || !matches!(surf.owner, SurfOwner::Ink(_)) {
            continue;
        }
        let Some(hit_t) = geo::ray_vs_capsule(prev_pos, disp, surf.a, surf.b, body_r, 1.0) else {
            continue;
        };
        if best.map_or(true, |(best_t, _)| hit_t < best_t) {
            best = Some((hit_t, surf));
        }
    }
    let (_, surf) = best?;
    // Rest a full body-width off the line on the entry side. A flush clamp (offset 0) would leave
    // next frame's `prev_pos` sitting on the line, and any continuing press would read as already
    // touching and sail through; a body-width of clearance keeps a sustained push caught every frame.
    let entry_offset = (prev_pos - surf.a).dot(surf.gate_normal);
    let target = entry_offset.signum() * body_r;
    let cur = (pos - surf.a).dot(surf.gate_normal);
    Some(GatedFloorHit {
        pos: pos - surf.gate_normal * (cur - target),
        normal: surf.gate_normal,
        owner: surf.owner,
        restitution: surf.restitution,
    })
}

/// Call-site wrapper: writes back pos/vel and refreshes air resources on a blocked crossing, no-op
/// otherwise. Runs AFTER the per-axis sweeps and `apply_gated_floor_lateral` at both za_warudo.rs
/// call sites -- the displacement gate means it only ever acts on the fast motion those miss (if an
/// earlier sweep already clamped, the shortened displacement falls under the gate and this no-ops).
/// Skipped while pinned to an ink floor, same as its sibling wrapper: that walk tracks the surface
/// itself and this straight-line sweep false-positives at a vertex right after `ground_ink` releases.
pub fn apply_solid_ink_crossing(
    prev_pos: Vector2,
    fighter: &mut Fighter,
    tune: &Tune,
    body_r: f32,
    surfs: &[Surf],
) {
    if fighter.ground_ink < 0 {
        if let Some(hit) = sweep_solid_ink_crossing(prev_pos, fighter.pos, body_r, surfs) {
            fighter.pos = hit.pos;
            fighter.vel = geo::reflect(fighter.vel, hit.normal, hit.restitution);
            touch_refresh(fighter, tune);
        }
    }
}

/// Joint/corner backstop for WALL-kind, fully-blocking segments (`Solid` -- the hull's forced
/// row -- or `Soft` -- an ORDINARY purple stroke, the default pen preset's `solid: false` row;
/// both always block, per `contact::gate_admits`, only `OneWay` ever admits a crossing).
///
/// 2026-07-06 playtest: "holding a direction into ink, the fighter slips straight through
/// purple ink strokes and through the ship hull... nothing kept me in the ship hull while I
/// held left into and out of it." At WALK speed, not just fast diagonals. Root cause:
/// `sweep_walls` (body/mod.rs) samples a Wall segment's own bounded y-span at exactly ONE
/// height per frame -- the ECB center, `pos.y - ECB_HALF_H` (70px above the feet). A GROUNDED
/// WALK holds that sampled height essentially constant as it approaches a segment JOIN (a
/// Floor-to-Wall transition, or two adjacent Wall segments); a Wall segment shorter than
/// ECB_HALF_H right at that join is never sampled, on ANY frame, however slowly the body
/// approaches -- a geometric gap at the joint itself, not a fast-motion artifact. This is a
/// DIFFERENT gap from the one `sweep_solid_ink_crossing` backstops (that one is gated off below
/// a body-width of displacement, so it never even engages at walk speed).
///
/// UNGATED by displacement size on purpose: the joint gap is present at any speed, including a
/// single slow frame. NO clearance guard (unlike `sweep_gated_floor_lateral`'s "just released"
/// guard): a body walking toward a wall spends several frames already within `body_r` of its
/// line before actually crossing it (a normal walk step is a few px, `body_r` is 38), so gating
/// on "already within body_r" would suppress the exact frames this fix exists to catch --
/// verified against the pinned repro (`wall_corner_tests.rs`), which crosses the joint several
/// frames after first coming within `body_r`. The clamp is a stable fixed point (re-applying it
/// to an already-flush position is a no-op), and a stationary body never re-enters (`ray_vs_
/// capsule` requires a nonzero displacement), so this doesn't jitter or trap a body that backs
/// away -- backing away shrinks the displacement toward zero, never re-crossing the segment.
///
/// Clamp convention matches `sweep_solid_ink_crossing`, NOT `sweep_gated_floor_lateral`: `pos`
/// here is the fighter's ECB CENTER, so it rests a full `body_r` off the wall's line (the
/// ECB's leading edge flush against it), same as `sweep_walls`' own `wx -+ half_w` -- a flush
/// (zero-penetration) clamp would park the ECB CENTER on the wall's line instead, overlapping
/// half the ECB through it and, worse, landing exactly on/past a Floor segment's own boundary
/// at the joint (observed: this stood the fighter at the joint x, immediately re-triggering the
/// same Floor-lookup miss this fix backstops, one frame later).
///
/// NO DOUBLE-PROCESSING a segment `sweep_walls` already owns THIS frame: `half_h` recomputes
/// the exact same `cy = pos.y - ECB_HALF_H` sample `sweep_walls` used, and a segment whose
/// bounded span already contains that height is skipped here -- `sweep_walls` already resolved
/// it (with the caller's OWN tumble-kick/wall_bounce reflect, richer than the plain-restitution
/// reflect this fn applies). Without this guard a body `sweep_walls` had ALREADY correctly
/// bounced (e.g. off the main stage's own side wall, restitution 0) got a SECOND, cruder reflect
/// here and the two disagreed -- `geo_wiring_tests::tumbling_body_bounces_off_wall` caught this
/// during the fix (the tumble-kick bounce got zeroed back out by this fn's plain reflect).
///
/// INK ONLY (`SurfOwner::Ink`, like `sweep_solid_ink_crossing`): the main stage's own side walls
/// are architecture, not a hand-drawn/discretized joint, and a grounded body is never riding
/// `ground_ink` next to one (`apply_wall_joints` gates on that below too, belt and suspenders --
/// this caught the ledge-climb regressions where the ECB-center sample sits ABOVE the stage
/// wall's whole span for a body standing at ground level, which isn't a joint gap at all, just
/// nothing-there-at-that-height).
pub fn sweep_wall_joints(
    prev_pos: Vector2,
    pos: Vector2,
    body_r: f32,
    half_h: f32,
    surfs: &[Surf],
) -> Option<GatedFloorHit> {
    let disp = pos - prev_pos;
    let cy = pos.y - half_h;
    for surf in surfs {
        if surf.kind != SurfKind::Wall
            || !matches!(surf.gate, SideGate::Solid | SideGate::Soft)
            || !matches!(surf.owner, SurfOwner::Ink(_))
        {
            continue;
        }
        if cy >= surf.a.y && cy <= surf.b.y {
            continue; // sweep_walls' own height sample already owns this segment this frame
        }
        if geo::ray_vs_capsule(prev_pos, disp, surf.a, surf.b, body_r, 1.0).is_none() {
            continue;
        }
        let entry_offset = (prev_pos - surf.a).dot(surf.gate_normal);
        let target = entry_offset.signum() * body_r;
        let cur = (pos - surf.a).dot(surf.gate_normal);
        return Some(GatedFloorHit {
            pos: pos - surf.gate_normal * (cur - target),
            normal: surf.gate_normal,
            owner: surf.owner,
            restitution: surf.restitution,
        });
    }
    None
}

/// Call-site wrapper: writes back pos/vel and refreshes air resources on a blocked crossing, no-op
/// otherwise. Skipped while pinned to an ink floor, same as its two siblings: that walk tracks the
/// surface itself, and the FSM's own floor->wall fallback (the one this fn backstops) only ever
/// hands off to it the same frame `ground_ink` releases.
///
/// `was_ground_ink` (a snapshot of `ground_ink >= 0` from BEFORE this frame's FSM branches ran,
/// threaded in from the two za_warudo.rs call sites): this backstop ONLY fires for a fighter that
/// was riding ink at the frame's start -- the exact "walked off a Floor onto ground with no
/// spanning Wall/Floor at the new x" fallback this fixes. Without this gate, an ordinary airborne
/// body falling toward a ledge from way above, or climbing off a ledge hang onto the main stage,
/// could pass close enough to a Wall segment's endpoint to false-positive here (neither case is
/// the reported bug: `foundations_tests`' ledge-climb/-roll and `ledge_ink_tests`' turbo-glue
/// regression all start from a NON-ink-grounded state and caught this during the fix).
pub fn apply_wall_joints(
    prev_pos: Vector2,
    fighter: &mut Fighter,
    tune: &Tune,
    body_r: f32,
    half_h: f32,
    was_ground_ink: bool,
    surfs: &[Surf],
) {
    if was_ground_ink && fighter.ground_ink < 0 {
        if let Some(hit) = sweep_wall_joints(prev_pos, fighter.pos, body_r, half_h, surfs) {
            fighter.pos = hit.pos;
            fighter.vel = geo::reflect(fighter.vel, hit.normal, hit.restitution);
            touch_refresh(fighter, tune);
        }
    }
}

/// The three lateral dome guards a moving fighter runs at each za_warudo.rs collision site, in
/// order: the per-axis gated sweep (`apply_gated_floor_lateral`, the dome-shoulder fix,
/// byte-identical to before), the whole-displacement crossing backstop (`apply_solid_ink_
/// crossing`, the fast-diagonal fix), then the wall-joint backstop (`apply_wall_joints`, the
/// walk-speed joint fix). Folded into one call so the capped za_warudo.rs stays a single line
/// per site.
pub fn apply_lateral_backstops(
    prev_pos: Vector2,
    fighter: &mut Fighter,
    tune: &Tune,
    body_r: f32,
    half_h: f32,
    was_ground_ink: bool,
    surfs: &[Surf],
) {
    apply_gated_floor_lateral(prev_pos, fighter, tune, body_r, surfs);
    apply_solid_ink_crossing(prev_pos, fighter, tune, body_r, surfs);
    apply_wall_joints(prev_pos, fighter, tune, body_r, half_h, was_ground_ink, surfs);
}
