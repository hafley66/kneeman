// The parked ship (plans/lovers-ship.md): hull = baked circle stroke, helm = rider c-stick,
// booster exhaust = knockback volume off the rim. Declared as a crate-root child so
// `super::*` is the crate root.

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

/// Fighter 0 dropped onto the dome and settled; fighter 1 parked far away on the main stage.
fn crewed() -> (SimState, Tune) {
    let t = tune();
    let mut s = SimState::spawn();
    s.fighters[0].pos = Vector2::new(SHIP_HOME.x, SHIP_HOME.y - SHIP_R - 40.0);
    s.fighters[0].vel = Vector2::ZERO;
    s.fighters[0].state = CharState::Air;
    s.fighters[1].pos = Vector2::new(900.0, GROUND_Y);
    s.fighters[1].state = CharState::Stand;
    s.fighters[1].ground_plat = 0;
    for _ in 0..60 {
        s = step(&s, &[&IDLE, &IDLE], &t);
    }
    (s, t)
}

#[test]
fn hull_is_enterable_terrain() {
    // dropped over the center: falls THROUGH the top hatch and lands inside the bowl.
    let (s, _t) = crewed();
    let f = &s.fighters[0];
    assert_eq!(
        f.ground_ink, SHIP_SLOT as i8,
        "settled on the hull stroke, state={:?}",
        f.state
    );
    let bowl_floor = SHIP_HOME.y + SHIP_R;
    assert!(
        (f.pos.y - bowl_floor).abs() < 20.0,
        "feet inside the cockpit bowl, y={}",
        f.pos.y
    );
}

#[test]
fn deckhand_cstick_steers_not_smashes() {
    let (mut s, t) = crewed();
    let steer = InputFrame { cx: 1.0, ..IDLE };
    s = step(&s, &[&steer, &IDLE], &t);
    assert!((s.helm.aim - Vector2::new(1.0, 0.0)).length() < 1e-4);
    assert!((s.helm.thrust - 1.0).abs() < 1e-4);
    // the flick routed to the helm, not the Strong lane: no smash comes out
    for _ in 0..20 {
        s = step(&s, &[&IDLE, &IDLE], &t);
        assert!(
            !matches!(
                s.fighters[0].state,
                CharState::Fsmash | CharState::Usmash | CharState::Dsmash
            ),
            "helm flick must not smash, got {:?}",
            s.fighters[0].state
        );
    }
    // throttle dies with the stick, aim is sticky (the engine marker stays put)
    assert_eq!(s.helm.thrust, 0.0);
    assert!((s.helm.aim - Vector2::new(1.0, 0.0)).length() < 1e-4);
}

#[test]
fn groundling_cstick_never_steers() {
    let (mut s, t) = crewed();
    let flick = InputFrame { cx: 1.0, ..IDLE };
    // fighter 1 stands on the main stage: its c-stick is still a smash macro
    s = step(&s, &[&IDLE, &flick], &t);
    assert_eq!(s.helm.thrust, 0.0, "only hull riders drive the engine");
    let mut smashed = false;
    for _ in 0..20 {
        s = step(&s, &[&IDLE, &IDLE], &t);
        smashed |= s.fighters[1].state == CharState::Fsmash;
    }
    assert!(smashed, "off-ship the flick still buys a smash");
}

#[test]
fn booster_blasts_down_the_exhaust() {
    let (mut s, t) = crewed();
    // victim hovers at the LEFT rim, outside the hull — dead center of the exhaust
    // sector once the pilot steers RIGHT (flame out the back).
    s.fighters[1].pos = Vector2::new(SHIP_HOME.x - SHIP_R - 60.0, SHIP_HOME.y);
    s.fighters[1].vel = Vector2::ZERO;
    s.fighters[1].state = CharState::Air;
    s.fighters[1].ground_plat = -1;
    let steer = InputFrame { cx: 1.0, ..IDLE };
    s = step(&s, &[&steer, &IDLE], &t);
    let v = &s.fighters[1];
    assert_eq!(v.state, CharState::Launched, "exhaust launches");
    assert_eq!(v.hitstun, t.booster_stun);
    assert!(
        v.vel.x < -t.booster_kb * 0.9,
        "blown out the back (left), vel.x={}",
        v.vel.x
    );
}

#[test]
fn idle_engine_does_not_blast() {
    let (mut s, t) = crewed();
    s.fighters[1].pos = Vector2::new(SHIP_HOME.x - SHIP_R - 60.0, SHIP_HOME.y);
    s.fighters[1].vel = Vector2::ZERO;
    s.fighters[1].state = CharState::Air;
    s.fighters[1].ground_plat = -1;
    let s = step(&s, &[&IDLE, &IDLE], &t);
    let v = &s.fighters[1];
    assert_ne!(v.state, CharState::Launched, "no throttle, no flame");
    assert_eq!(v.hitstun, 0);
}

/// Grounded fighter 0 on the hull surface at world-x `x`, walking with `facing`; fighter 1 parked
/// far away on the main stage. No settling loop — the caller drives the walk.
fn grounded_on_hull(x: f32, facing: f32) -> (SimState, Tune) {
    let t = tune();
    let mut s = SimState::spawn();
    let y = ink_floor_y_at(&s.paths[SHIP_SLOT], x).expect("x is over a walkable hull segment");
    s.fighters[0].pos = Vector2::new(x, y);
    s.fighters[0].vel = Vector2::ZERO;
    s.fighters[0].state = CharState::Stand;
    s.fighters[0].facing = facing;
    s.fighters[0].ground_ink = SHIP_SLOT as i8;
    s.fighters[0].ground_plat = 0;
    s.fighters[1].pos = Vector2::new(900.0, GROUND_Y);
    s.fighters[1].state = CharState::Stand;
    s.fighters[1].ground_plat = 0;
    (s, t)
}

#[test]
fn walking_over_the_rim_falls_in_without_teleporting() {
    // The playtest bug (plans/ac-ship-backlog.md item 2): walking off the dome over the cockpit
    // opening used to TELEPORT the fighter down into the bowl, then across to the far ledge —
    // the grounded-ink pin snapped to the nearest Floor even when it was a whole hull-diameter
    // away. Fixed: a discontinuous drop drops you into Air (fall in with gravity) instead.
    let start_x = SHIP_HOME.x - 0.45 * SHIP_R; // on the upper-left dome shoulder, left of the hatch
    let (mut s, t) = grounded_on_hull(start_x, 1.0);
    let walk = InputFrame { dir: 1.0, ..IDLE };
    let mut prev = s.fighters[0].pos;
    let mut inside = false;
    for _ in 0..240 {
        s = step(&s, &[&walk, &IDLE], &t);
        let f = &s.fighters[0];
        let disp = (f.pos - prev).length();
        assert!(
            disp < 90.0,
            "per-frame displacement bounded (no teleport): {disp}px at {:?}",
            f.pos
        );
        prev = f.pos;
        // grounded again on the hull, below its center = standing inside the bowl
        if !airborne(f.state) && f.ground_ink == SHIP_SLOT as i8 && f.pos.y > SHIP_HOME.y {
            inside = true;
            break;
        }
    }
    let f = &s.fighters[0];
    assert!(
        inside,
        "ended INSIDE the bowl on the hull floor, pos={:?} state={:?}",
        f.pos, f.state
    );
    assert!(
        f.pos.x < SHIP_HOME.x + SHIP_R,
        "did not teleport out to the far ledge, x={}",
        f.pos.x
    );
}

#[test]
fn dropped_above_the_opening_falls_in_with_gravity() {
    // Drop straight down the hatch: a plain gravity fall that lands on the bowl floor, never a
    // sideways or upward snap on the way in.
    let t = tune();
    let mut s = SimState::spawn();
    s.fighters[0].pos = Vector2::new(SHIP_HOME.x, SHIP_HOME.y - SHIP_R - 30.0);
    s.fighters[0].vel = Vector2::ZERO;
    s.fighters[0].state = CharState::Air;
    s.fighters[0].ground_ink = -1;
    s.fighters[0].ground_plat = -1;
    s.fighters[1].pos = Vector2::new(900.0, GROUND_Y);
    s.fighters[1].state = CharState::Stand;
    s.fighters[1].ground_plat = 0;

    let mut prev_y = s.fighters[0].pos.y;
    let mut landed = false;
    for _ in 0..180 {
        s = step(&s, &[&IDLE, &IDLE], &t);
        let f = &s.fighters[0];
        if airborne(f.state) {
            assert!(
                f.pos.y >= prev_y - 1.0,
                "monotonic descent (no upward snap): y={} prev={}",
                f.pos.y,
                prev_y
            );
            assert!(
                (f.pos.x - SHIP_HOME.x).abs() < 40.0,
                "falls straight down the hatch (no lateral snap): x={}",
                f.pos.x
            );
            prev_y = f.pos.y;
        } else {
            landed = true;
            assert_eq!(f.ground_ink, SHIP_SLOT as i8, "landed on the hull stroke");
            assert!(
                f.pos.y > SHIP_HOME.y,
                "settled in the lower bowl, y={}",
                f.pos.y
            );
            break;
        }
    }
    assert!(landed, "settled onto the hull floor within 180 frames");
}

#[test]
fn ac_boost_climbs_out_of_the_bowl() {
    // The bigger hull is DEEP: full-hop + double-jump reach ~504px but the rim sits ~597px above
    // the bowl floor, so base jumps alone do NOT clear it (flagged in the report). The Armored
    // Core boost is the way out — sustained upward thrust that beats the doubled gravity.
    let (mut s, t) = crewed(); // fighter 0 settled on the hull floor inside the bowl
    assert_eq!(
        s.fighters[0].ground_ink, SHIP_SLOT as i8,
        "starts crewed inside the bowl"
    );
    let rim_y = SHIP_HOME.y - 0.951 * SHIP_R; // cockpit lip height (vertices 14/16)
    s.fighters[0].badges |= Badge::AcCore as u8;
    let mut escaped = false;
    for f in 0..240 {
        // jump off the floor once, then hold jump with the stick up = constant boost out the hatch
        let inp = if f == 0 {
            InputFrame {
                jump: true,
                jump_held: true,
                aim_y: -1.0,
                ..IDLE
            }
        } else {
            InputFrame {
                jump_held: true,
                aim_y: -1.0,
                ..IDLE
            }
        };
        s = step(&s, &[&inp, &IDLE], &t);
        if s.fighters[0].pos.y < rim_y {
            escaped = true;
            break;
        }
    }
    assert!(
        escaped,
        "AC boost clears the cockpit rim (feet above y={rim_y}), ended at y={}",
        s.fighters[0].pos.y
    );
}
