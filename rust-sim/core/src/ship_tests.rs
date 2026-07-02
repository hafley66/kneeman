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
