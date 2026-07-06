//! Whole-displacement swept crossing test for SOLID INK segments -- the fast-diagonal dome
//! tunneling fix (2026-07-05 playtest). Split out of `body/mod.rs` to stay under its file budget
//! (`.dl/lint-file-budget.dl`), alongside the per-axis sweeps it backstops.

use super::contact::SideGate;
use super::{apply_gated_floor_lateral, touch_refresh, GatedFloorHit, Surf, SurfOwner};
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

/// The two lateral dome guards a moving fighter runs at each za_warudo.rs collision site, in order:
/// the per-axis gated sweep (`apply_gated_floor_lateral`, the dome-shoulder fix, byte-identical to
/// before), then the whole-displacement crossing backstop (`apply_solid_ink_crossing`, the
/// fast-diagonal fix). Folded into one call so the capped za_warudo.rs stays a single line per site.
pub fn apply_lateral_backstops(
    prev_pos: Vector2,
    fighter: &mut Fighter,
    tune: &Tune,
    body_r: f32,
    surfs: &[Surf],
) {
    apply_gated_floor_lateral(prev_pos, fighter, tune, body_r, surfs);
    apply_solid_ink_crossing(prev_pos, fighter, tune, body_r, surfs);
}
