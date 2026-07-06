// Ship-hull playtest round (2026-07-05): the purple equator is one-way (an inside launch
// escapes OUT through it, still blocked from outside) and the yellow hatch lips are grabbable
// by a launched/recovering fighter (the plain crew-drop still falls straight through the hatch).
// Crate-root child so `super::*` is the crate root.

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

/// Fighter 1 parked far away on the main stage, idle, so no combat ever fires.
fn park_second(s: &mut SimState) {
    s.fighters[1].pos = Vector2::new(900.0, GROUND_Y);
    s.fighters[1].state = CharState::Stand;
    s.fighters[1].ground_plat = 0;
}

// ── Task 1: purple equator is one-way (passable from inside) ──────────────────────────────────────

#[test]
fn inside_launch_escapes_out_through_the_one_way_equator() {
    // A body launched from INSIDE the bowl straight at the right equator wall (segs 3/4,
    // Wall-classified, world x ~116, y 425..615) must now pass OUT through it: the purple rim is
    // one-way, blocking only from outside. Start well inside (x=0, dist_from_center 190 < SHIP_R)
    // at equator height, launched hard +x.
    let t = tune();
    let mut s = SimState::spawn();
    s.fighters[0].pos = Vector2::new(0.0, SHIP_HOME.y);
    s.fighters[0].vel = Vector2::new(900.0, 0.0);
    s.fighters[0].state = CharState::Air;
    s.fighters[0].hitstun = 60;
    s.fighters[0].tumble = true;
    s.fighters[0].ground_ink = -1;
    s.fighters[0].ground_plat = -1;
    park_second(&mut s);
    let start = (s.fighters[0].pos - SHIP_HOME).length();
    assert!(start < SHIP_R - 20.0, "sanity: must start inside, dist={start}");
    let mut escaped = false;
    for _ in 0..60 {
        s = step(&s, &[&IDLE, &IDLE], &t);
        if (s.fighters[0].pos - SHIP_HOME).length() > SHIP_R + 20.0 {
            escaped = true;
            break;
        }
    }
    assert!(
        escaped,
        "the one-way equator must let an inside launch OUT: final dist={} pos={:?}",
        (s.fighters[0].pos - SHIP_HOME).length(),
        s.fighters[0].pos
    );
}

#[test]
fn outside_launch_still_blocked_by_the_equator() {
    // The one-way is directional: a body arriving from OUTSIDE the same equator is still blocked
    // (mirror of ship_contain_tests::hitstun_launch_into_dome_equator_wall_blocks, kept local so a
    // regression in this file's fix is caught here too).
    let t = tune();
    let mut s = SimState::spawn();
    s.fighters[0].pos = Vector2::new(SHIP_HOME.x + 400.0, SHIP_HOME.y);
    s.fighters[0].vel = Vector2::new(-600.0, 0.0);
    s.fighters[0].state = CharState::Air;
    s.fighters[0].hitstun = 60;
    s.fighters[0].tumble = true;
    s.fighters[0].ground_ink = -1;
    s.fighters[0].ground_plat = -1;
    park_second(&mut s);
    for _ in 0..60 {
        s = step(&s, &[&IDLE, &IDLE], &t);
    }
    assert!(
        (s.fighters[0].pos - SHIP_HOME).length() >= SHIP_R - 20.0,
        "the equator still blocks from outside: dist={} pos={:?}",
        (s.fighters[0].pos - SHIP_HOME).length(),
        s.fighters[0].pos
    );
}

// ── Task 2: yellow hatch lips grabbable, directional (plans/ledge-ship-fixes.md #1/#3) ─────────────
//
// The `allow_container` special case is gone: a container (hull hatch) lip flows through the SAME
// directional below+outboard box as any other lip. Entry and exit are separated by GEOMETRY, not
// launch state: a body above the lip (dropping in) is rejected by the ceiling gate; a body already
// below/beside it (rising up through the throat toward the opening) is admitted.

/// Below the right hatch lip (world ~(-95,229)), inside the throat, already in the catch band --
/// the position a body rising up out of the hull toward the opening passes through.
fn below_the_right_hatch_lip(s: &mut SimState) {
    s.fighters[0].pos = Vector2::new(-95.0, 273.0);
    s.fighters[0].vel = Vector2::new(0.0, 300.0); // falling fast enough to satisfy ledge_fall_eps
    s.fighters[0].state = CharState::Air;
    s.fighters[0].ground_ink = -1;
    s.fighters[0].ground_plat = -1;
}

#[test]
fn rising_from_inside_grabs_the_yellow_hatch_lip() {
    // The user's exact complaint (ledge-ship-fixes.md #3): "i dont get ledge grab out of the
    // ship" -- a fighter approaching the hatch lip from below/inside on the ORDINARY plain-Air
    // path (no hitstun, no `allow_container` flag) now grabs the exit. The lip rides the hull
    // (ledge_ink = SHIP_SLOT), so a flying hull would carry the hang.
    let t = tune();
    let mut s = SimState::spawn();
    below_the_right_hatch_lip(&mut s);
    park_second(&mut s);
    let mut caught = false;
    for _ in 0..20 {
        s = step(&s, &[&IDLE, &IDLE], &t);
        if s.fighters[0].state == CharState::LedgeHold {
            caught = true;
            break;
        }
    }
    assert!(
        caught,
        "a plain (non-launched) body rising toward the hatch must grab the yellow lip, state={:?} pos={:?}",
        s.fighters[0].state, s.fighters[0].pos
    );
    assert_eq!(
        s.fighters[0].ledge_ink, SHIP_SLOT as i8,
        "the hang rides the hull stroke so a flying hull carries it"
    );
}

#[test]
fn plain_crew_drop_falls_through_the_hatch_never_grabs() {
    // The disambiguation that preserves the container: a fighter dropped in dead-center over the
    // hatch gap, well ABOVE both flank lips, must fall straight through into the bowl -- the
    // ceiling gate (`dy < -ledge_ceil`) rejects every hatch lip while the body is still above it.
    let t = tune();
    let mut s = SimState::spawn();
    s.fighters[0].pos = Vector2::new(SHIP_HOME.x, SHIP_HOME.y - SHIP_R - 40.0);
    s.fighters[0].vel = Vector2::new(0.0, 300.0);
    s.fighters[0].state = CharState::Air;
    s.fighters[0].ground_ink = -1;
    s.fighters[0].ground_plat = -1;
    park_second(&mut s);
    for _ in 0..60 {
        s = step(&s, &[&IDLE, &IDLE], &t);
        assert_ne!(
            s.fighters[0].state,
            CharState::LedgeHold,
            "a plain crew drop must never grab the hatch lip, pos={:?}",
            s.fighters[0].pos
        );
    }
    assert_eq!(s.fighters[0].ledge_ink, -1, "never latched a container lip");
}
