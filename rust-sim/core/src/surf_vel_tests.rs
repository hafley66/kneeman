// The other half of the mover fixture's ride-carry/landing-inherit tests (mover_tests.rs):
// there the surface is a KINEMATIC fixture (mass 0, driven from `SimState.tick`). Here it's a
// live TRAVELING stroke (mass > 0, its own `vel` written by `integrate_ink`'s gravity solve) --
// plans/body-unify.md step 4's whole point is that both go through the SAME seam
// (`path_surface_vel`), so a fighter can ride/land on either without the consumer caring which.
// Declared as a crate-root child so `super::*` is the crate root, same as mover_tests.rs.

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

/// A live traveling floor stroke (mass > 0, still under `integrate_ink`'s gravity, never
/// crossing another floor so it never settles) parked clear of every platform/fixture: centered
/// at `(170, 300)`, left of the left soft platform (starts at x=280) and ~422px from the ship's
/// bounding circle (center -190,520, radius 306) -- far past its cull reach. `drift` is the
/// horizontal vel under test (px/frame, ink-native); vertical vel starts at zero and grows a
/// hair from gravity each frame, same as any lobbed piece still in the air.
fn drifting_floor(tune: &Tune, drift: f32) -> InkPath {
    let points = [Vector2::new(110.0, 300.0), Vector2::new(230.0, 300.0)];
    let mut path = rehydrate_stroke(&points, 0, 0, tune);
    path.vel = Vector2::new(drift, 0.0);
    path
}

// ── ride carry ──────────────────────────────────────────────────────────────

#[test]
fn fighter_rides_a_slow_traveling_stroke_alongside_it() {
    let tune = Tune::from_char(&CharData::KNEEMAN);
    let mut sim_state = SimState::spawn();
    let slot = 0;
    sim_state.paths[slot] = drifting_floor(&tune, 1.5);
    assert!(
        sim_state.paths[slot].traveling(),
        "mass > 0 and vel != ZERO: a live traveling body, not a baked fixture"
    );
    let home = sim_state.paths[slot].pos;
    let fighter = &mut sim_state.fighters[0];
    fighter.state = CharState::Stand;
    fighter.ground_plat = 0; // the grounded-on-ink convention
    fighter.ground_ink = slot as i8;
    fighter.pos = home;
    fighter.vel = Vector2::ZERO;
    let mut stepped = sim_state;
    for _ in 0..20 {
        stepped = step(&stepped, &[&IDLE, &IDLE], &tune);
        let fighter = stepped.fighters[0];
        assert_eq!(
            fighter.ground_ink, slot as i8,
            "still riding at tick {}",
            stepped.tick
        );
        assert!(
            (fighter.pos.x - stepped.paths[slot].pos.x).abs() < 1.0,
            "x tracks the drifting stroke at tick {}: fighter {} vs stroke {}",
            stepped.tick,
            fighter.pos.x,
            stepped.paths[slot].pos.x
        );
    }
    // the stroke really did move -- otherwise the tracking assert above is vacuous.
    assert!(
        stepped.paths[slot].pos.x > home.x + 10.0,
        "the stroke actually drifted: {} vs home {}",
        stepped.paths[slot].pos.x,
        home.x
    );
}

// ── landing inherit ─────────────────────────────────────────────────────────

#[test]
fn landing_on_a_traveling_stroke_inherits_its_velocity() {
    let tune = Tune::from_char(&CharData::KNEEMAN);
    let mut sim_state = SimState::spawn();
    let slot = 0;
    sim_state.paths[slot] = drifting_floor(&tune, 2.0);
    let home = sim_state.paths[slot].pos;
    let fighter = &mut sim_state.fighters[0];
    fighter.state = CharState::Air;
    fighter.ground_plat = -1;
    fighter.pos = Vector2::new(home.x, home.y - 40.0); // straight above, falling
    fighter.vel = Vector2::new(0.0, 300.0);
    let mut stepped = sim_state;
    let mut landed = false;
    for _ in 0..30 {
        stepped = step(&stepped, &[&IDLE, &IDLE], &tune);
        let fighter = stepped.fighters[0];
        if fighter.ground_ink == slot as i8 {
            let surf_vel = stepped.paths[slot].vel.x * FPS; // the surf vel (px/s) this frame
            assert!(surf_vel > 0.0, "phase check: stroke still drifting right");
            assert!(
                (fighter.vel.x - surf_vel).abs() < 30.0,
                "landing frame vel.x includes the surf vel: {} vs {}",
                fighter.vel.x,
                surf_vel
            );
            landed = true;
            break;
        }
    }
    assert!(landed, "never landed on the traveling stroke");
}
