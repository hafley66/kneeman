//! Lateral gate sweep tests (the dome-shoulder tunneling bug): split out of `body/mod.rs`'s own
//! `tests` module to keep that file under its R5 line budget (.dl/lint-file-budget.dl). Reuses
//! `tests`'s `floor`/`wall`/`gated` fixture builders (`pub(super)` there for exactly this).

use super::tests::{floor, gated, wall};
use super::*;

#[test]
fn sweep_gated_floor_lateral_denies_or_admits_by_gate_direction() {
    // A 45-degree shoulder floor (0,0)->(100,100), crossed PERPENDICULARLY dead center, so
    // the block-response projection lands exactly back at the crossing point.
    let prev_pos = Vector2::new(20.0, 80.0);
    let pos = Vector2::new(80.0, 20.0);
    let vel = Vector2::new(600.0, -600.0);
    let shoulder = gated(floor(0.0, 0.0, 100.0, 100.0, false), SideGate::OneWay { forward: true });
    let hit = sweep_gated_floor_lateral(prev_pos, pos, vel, 0.0, &[shoulder])
        .expect("crossing against the pass direction blocks");
    assert!(
        (hit.pos - Vector2::new(50.0, 50.0)).length() < 1e-3,
        "clamped flush to the crossing point: {:?}",
        hit.pos
    );
    assert!(vel.dot(hit.normal) < 0.0, "normal opposes the blocked travel");

    // flip `forward`: the SAME crossing now runs WITH the pass direction -- admitted, no hit.
    let passes = gated(floor(0.0, 0.0, 100.0, 100.0, false), SideGate::OneWay { forward: false });
    assert!(
        sweep_gated_floor_lateral(prev_pos, pos, vel, 0.0, &[passes]).is_none(),
        "crossing with the pass direction must pass clean through"
    );
}

#[test]
fn sweep_gated_floor_lateral_never_fires_for_platform_or_soft_floors() {
    // CRITICAL FENCE: Platform-owned rows (the main stage, whatever their gate) and Soft rows
    // (every ordinary blue stroke, whoever owns them) get NO lateral block, even for the exact
    // same crossing the OneWay test above blocks.
    let prev_pos = Vector2::new(20.0, 80.0);
    let pos = Vector2::new(80.0, 20.0);
    let vel = Vector2::new(600.0, -600.0);
    for solid in [true, false] {
        let plain = floor(0.0, 0.0, 100.0, 100.0, solid); // owner: Platform(0)
        assert!(
            sweep_gated_floor_lateral(prev_pos, pos, vel, 0.0, &[plain]).is_none(),
            "a Platform-owned floor must never lateral-block (solid={solid})"
        );
    }
    let mut soft_ink = floor(0.0, 0.0, 100.0, 100.0, false);
    soft_ink.owner = SurfOwner::Ink(3);
    assert!(
        sweep_gated_floor_lateral(prev_pos, pos, vel, 0.0, &[soft_ink]).is_none(),
        "a Soft ink floor must never lateral-block"
    );
}

#[test]
fn sweep_gated_floor_lateral_blocks_solid_ink_floors_both_directions() {
    // The container hull (2026-07-04 playtest): a SOLID ink-owned sloped Floor blocks a lateral
    // crossing from EITHER side -- unlike OneWay there is no admitted direction. Same 45-degree
    // shoulder and perpendicular crossing as the OneWay test above, run both ways.
    let mut shoulder = floor(0.0, 0.0, 100.0, 100.0, true);
    shoulder.owner = SurfOwner::Ink(7);
    for (prev_pos, pos) in [
        (Vector2::new(20.0, 80.0), Vector2::new(80.0, 20.0)), // from below-left of the line
        (Vector2::new(80.0, 20.0), Vector2::new(20.0, 80.0)), // from above-right of the line
    ] {
        let vel = (pos - prev_pos) * 6.0;
        let hit = sweep_gated_floor_lateral(prev_pos, pos, vel, 0.0, &[shoulder])
            .expect("solid ink floor blocks a lateral crossing from either side");
        assert!(
            (hit.pos - Vector2::new(50.0, 50.0)).length() < 1e-3,
            "clamped flush to the crossing point: {:?}",
            hit.pos
        );
    }
}

#[test]
fn sweep_gated_floor_lateral_ignores_wall_kind_surfaces() {
    // Wall segments already get full handling via `sweep_walls`; this fn only looks at
    // Floor-kind rows, so a gated Wall surf here is a no-op.
    let gated_wall = gated(wall(50.0, 0.0, 100.0), SideGate::OneWay { forward: true });
    assert!(sweep_gated_floor_lateral(
        Vector2::new(0.0, 50.0),
        Vector2::new(100.0, 50.0),
        Vector2::new(600.0, 0.0),
        0.0,
        &[gated_wall],
    )
    .is_none());
}

#[test]
fn sweep_gated_floor_lateral_requires_an_actual_crossing_this_frame() {
    // drifting parallel alongside the segment (never crossing it) is not a hit.
    let shoulder = gated(floor(0.0, 0.0, 100.0, 100.0, false), SideGate::OneWay { forward: true });
    assert!(sweep_gated_floor_lateral(
        Vector2::new(10.0, 20.0),
        Vector2::new(20.0, 30.0),
        Vector2::new(600.0, 600.0),
        0.0,
        &[shoulder],
    )
    .is_none());
}

#[test]
fn sweep_gated_floor_lateral_body_radius_catches_a_corner_cut() {
    // Two gated floor segments meeting at a "V" vertex (0,0), like the hull's own shoulder-
    // to-wall joins: both arms exist only at y >= 0, so a pass slightly BELOW the vertex
    // never crosses either segment's exact bounded line -- a zero-width ray always cuts that
    // corner clean; a nonzero `body_r` (any real fighter has width) catches it via the
    // capsule's endpoint disc.
    let left = gated(floor(-10.0, 10.0, 0.0, 0.0, false), SideGate::OneWay { forward: false });
    let right = gated(floor(0.0, 0.0, 10.0, 10.0, false), SideGate::OneWay { forward: true });
    // horizontal pass at y=-2 (2px under the vertex); radius 3 still leaves `prev_pos`
    // outside the capsule at t=0 (dist to vertex ~5.4px), a genuine entry not a degenerate
    // already-embedded start.
    let prev_pos = Vector2::new(-5.0, -2.0);
    let pos = Vector2::new(5.0, -2.0);
    let vel = Vector2::new(600.0, 0.0);
    assert!(
        sweep_gated_floor_lateral(prev_pos, pos, vel, 0.0, &[left, right]).is_none(),
        "zero-radius: passing under the vertex never touches either segment's exact line"
    );
    assert!(
        sweep_gated_floor_lateral(prev_pos, pos, vel, 3.0, &[left, right]).is_some(),
        "a body with real width (radius > the 2px dip) must catch the corner it cuts"
    );
}
