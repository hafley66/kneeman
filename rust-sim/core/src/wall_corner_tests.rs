// Playtest bug (2026-07-06): "holding a direction (left/right) into ink, the fighter slips
// straight through purple ink strokes and through the ship hull -- nothing kept me in the ship
// hull while I held left into and out of it." Happens at WALK speed (slow, sustained press),
// not just fast diagonals; affects any/all purple (Wall-classified) player strokes AND the
// baked hull rim.
//
// Root cause: `sweep_walls` (body/mod.rs) samples a Wall segment's own bounded y-span at ONE
// height per frame -- the ECB center, `cy = pos.y - ECB_HALF_H` (70px above the feet). A
// GROUNDED WALK (not a fall) holds that sampled height essentially constant while it approaches
// a Floor-to-Wall JOINT: if the Wall segment right at that joint is shorter than ECB_HALF_H --
// an entirely plausible shape for a hand-drawn zigzag stroke (`min_seg` only floors segments at
// 10px) or a discretized rim near a bend -- the sampled height never lands inside that short
// wall's own span, on ANY frame, however slowly the fighter approaches: a speed-INDEPENDENT gap
// at the segment join, distinct from the already-fixed fast-diagonal dome-tunneling bug
// (`sweep_solid_ink_crossing`, which is itself gated OFF below a body-width's worth of
// displacement and so never engages at walk speed regardless).
//
// Declared as a crate-root child (`use super::*`) so `super::*` is the crate root, same
// convention as every other `*_tests.rs`.

use super::*;

const IDLE: InputFrame = InputFrame {
    dir: 0.0,
    aim_y: 0.0,
    cx: 0.0,
    cy: 0.0,
    jump: false,
    jump_held: false,
    shorthop: false,
    shield_held: false,
    shield_pressed: false,
    down: false,
    down_pressed: false,
    attack: false,
    attack_held: false,
    grab: false,
    special: false,
};

fn tune() -> Tune {
    Tune::from_char(&CharData::KNEEMAN)
}

#[test]
fn walking_at_walk_speed_into_a_short_wall_joint_stays_blocked() {
    let t = tune();
    let mut s = SimState::spawn();
    // A plain default-pen stroke (row 0, `solid: false` -- an ORDINARY purple wall, the material
    // every player's freehand wall draws unless they force-solid it): a flat floor running into
    // a SHORT (40px, under ECB_HALF_H's 70px) near-vertical wall segment, planted in clear
    // airspace well away from every other spawn fixture.
    const SLOT: usize = 5;
    let stroke = rehydrate_stroke(
        &[
            Vector2::new(600.0, 200.0),
            Vector2::new(680.0, 200.0),
            Vector2::new(680.0, 160.0),
        ],
        0,
        0,
        &t,
    );
    assert!(
        matches!(stroke.class[0], SegClass::Floor | SegClass::Ledge),
        "sanity: the approach segment is walkable (Floor/Ledge, may be a lip at the open end): {:?}",
        stroke.class[0]
    );
    assert_eq!(stroke.class[1], SegClass::Wall, "sanity: the joint segment classifies as a Wall");
    s.paths[SLOT] = stroke;
    s.fighters[0].pos = Vector2::new(600.0, 200.0);
    s.fighters[0].vel = Vector2::ZERO;
    s.fighters[0].state = CharState::Stand;
    s.fighters[0].ground_ink = SLOT as i8;
    s.fighters[0].ground_plat = 0;
    s.fighters[1].pos = Vector2::new(900.0, GROUND_Y);
    s.fighters[1].state = CharState::Stand;
    s.fighters[1].ground_plat = 0;
    // WALK_THRESH (0.25) < 0.35 < DASH_THRESH (0.5): a sustained analog press, walk speed only.
    let hold_right = InputFrame { dir: 0.35, ..IDLE };
    for frame in 0..180 {
        s = step(&s, &[&hold_right, &IDLE], &t);
        let f = &s.fighters[0];
        assert!(
            f.pos.x <= 680.0 + 5.0,
            "the wall joint must stay blocked while WALKING into it (frame {frame}): pos={:?}",
            f.pos
        );
    }
}
