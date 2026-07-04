// Ship containment + 2026-07-04 playtest follow-ups, split from ship_tests.rs (file budget):
// the dome lateral-block/containment arc (the Part A/B tunneling bug and its container rework),
// strike-from-inside, the no-rotation row, and the zone-carrying hull. Declared as a crate-root
// child so `super::*` is the crate root.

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

/// Fighter 0 dropped onto the dome and settled inside the bowl; fighter 1 parked on the main
/// stage (same fixture as ship_tests::crewed).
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

// ── Part A/B playtest bug + fix (plans/body-unify.md step 5 follow-up) ────────────────────────────
//
// Report: "was able to hit other char into ship but blue never stopped them and they fell thru."
// Root cause: the hull's mid-slope "shoulder" segments classify as `SegClass::Floor`
// (StrokeProps::PEN: "Blue (Floor/Ledge) segments are SOFT"), and `Surf`'s Floor kind had NO
// horizontal collision anywhere in the movement lane -- `sweep_floors` only ever catches a body
// crossing a Floor's height going DOWN (a landing), never one arriving from the side. Only the
// near-vertical band (`SegClass::Wall`) blocked sideways, via `sweep_walls` (the control test
// below pins that it's fine, isolating the bug to the Floor-classified shoulder).
//
// Fixed by `body::sweep_gated_floor_lateral` (Part A: a swept-capsule lateral crossing test) +
// the hull's material row (Part B). Part B has since moved on: the step-5 `PassBackward`
// exit-only rim let crew "randomly clip out of blue things on the weird sloping parts"
// (2026-07-04 playtest), so the hull is now a plain SOLID container -- both directions block,
// the hatch is the one door -- and the lateral sweep covers Solid ink-owned Floor rows too.

#[test]
fn hitstun_launch_into_dome_equator_wall_blocks() {
    // Control: same launch shape as the failing shoulder test below, aimed at the EQUATOR instead
    // (y=520, segments 3/4, classified Wall). This must block -- pins that `sweep_walls` runs and
    // works correctly in `hitstun_slide`, isolating the bug to the Floor-classified shoulder band.
    let t = tune();
    let mut s = SimState::spawn();
    s.fighters[0].pos = Vector2::new(SHIP_HOME.x + 400.0, SHIP_HOME.y);
    s.fighters[0].vel = Vector2::new(-600.0, 0.0);
    s.fighters[0].state = CharState::Air;
    s.fighters[0].hitstun = 60;
    s.fighters[0].tumble = true;
    s.fighters[0].ground_ink = -1;
    s.fighters[0].ground_plat = -1;
    s.fighters[1].pos = Vector2::new(900.0, GROUND_Y);
    s.fighters[1].state = CharState::Stand;
    s.fighters[1].ground_plat = 0;
    for _ in 0..60 {
        s = step(&s, &[&IDLE, &IDLE], &t);
    }
    let f = &s.fighters[0];
    assert!(
        (f.pos - SHIP_HOME).length() >= SHIP_R - 20.0,
        "the equator wall must block: final pos={:?} dist_from_center={}",
        f.pos,
        (f.pos - SHIP_HOME).length()
    );
}

#[test]
fn hitstun_launch_into_dome_shoulder_blocks() {
    // Part A fix (sweep_gated_floor_lateral, body/mod.rs) + Part B (the hull's Floor rows are now
    // GateSide::PassBackward): the shoulder band -- segments 1-2, Floor-classified, moderately
    // sloped, span roughly x in [-10, 101], y in [272, 425] world (SHIP_HOME.x=-190) -- now blocks
    // an outside-arriving body laterally instead of tunneling through. At y=350 the hull boundary
    // sits at about x=62.6. Launch a tumbling fighter from OUTSIDE that boundary (x=210, well clear
    // of it) moving left at a moderate smash-attack speed, so it approaches the shoulder from the
    // SIDE rather than falling onto it from above.
    let t = tune();
    let mut s = SimState::spawn();
    s.fighters[0].pos = Vector2::new(SHIP_HOME.x + 400.0, SHIP_HOME.y - 170.0);
    s.fighters[0].vel = Vector2::new(-600.0, 0.0);
    s.fighters[0].state = CharState::Air;
    s.fighters[0].hitstun = 60;
    s.fighters[0].tumble = true;
    s.fighters[0].ground_ink = -1;
    s.fighters[0].ground_plat = -1;
    s.fighters[1].pos = Vector2::new(900.0, GROUND_Y);
    s.fighters[1].state = CharState::Stand;
    s.fighters[1].ground_plat = 0;
    for _ in 0..60 {
        s = step(&s, &[&IDLE, &IDLE], &t);
    }
    let f = &s.fighters[0];
    assert!(
        (f.pos - SHIP_HOME).length() >= SHIP_R - 20.0,
        "the shoulder must now BLOCK a body arriving from outside, same as the equator control: \
         final pos={:?} dist_from_center={}",
        f.pos,
        (f.pos - SHIP_HOME).length()
    );
}

#[test]
fn hitstun_launch_from_inside_the_shoulder_is_contained() {
    // The container promise (2026-07-04 playtest: "no way to stay inside of it from the
    // clipping"): a fighter INSIDE the hull, launched OUTWARD through the same shoulder band
    // (segment 2), must be BLOCKED by the solid rim -- the hatch is the only way out. Start
    // well inside the boundary (at y=350 the hull sits at x=62.6 world; x=0 is comfortably
    // inside, dist_from_center ~255 < SHIP_R=306) and launch outward (+x, away from center)
    // at the same speed as the outside-arriving repro's launch.
    let t = tune();
    let mut s = SimState::spawn();
    s.fighters[0].pos = Vector2::new(0.0, SHIP_HOME.y - 170.0);
    s.fighters[0].vel = Vector2::new(600.0, 0.0);
    s.fighters[0].state = CharState::Air;
    s.fighters[0].hitstun = 60;
    s.fighters[0].tumble = true;
    s.fighters[0].ground_ink = -1;
    s.fighters[0].ground_plat = -1;
    s.fighters[1].pos = Vector2::new(900.0, GROUND_Y);
    s.fighters[1].state = CharState::Stand;
    s.fighters[1].ground_plat = 0;
    let start_dist = (s.fighters[0].pos - SHIP_HOME).length();
    assert!(start_dist < SHIP_R - 20.0, "sanity: must actually start inside, dist={start_dist}");
    for _ in 0..60 {
        s = step(&s, &[&IDLE, &IDLE], &t);
        let dist = (s.fighters[0].pos - SHIP_HOME).length();
        assert!(
            dist < SHIP_R + 20.0,
            "the solid rim must contain an inside launch (frame dist={dist}, pos={:?})",
            s.fighters[0].pos
        );
    }
}

#[test]
fn holding_down_inside_the_bowl_never_drops_through() {
    // The other clip-out lane (2026-07-04 playtest): the hull was PEN-soft, so held-down --
    // every fastfall input during a scrap in the cockpit -- dropped crew straight through the
    // bowl bottom. The container hull is `solid = true`: held down, the floor holds.
    let (mut s, t) = crewed(); // settled on the bowl floor
    let hold_down = InputFrame {
        down: true,
        down_pressed: true,
        aim_y: 1.0,
        ..IDLE
    };
    for f in 0..90 {
        s = step(&s, &[&hold_down, &IDLE], &t);
        assert!(
            s.fighters[0].pos.y < SHIP_HOME.y + SHIP_R + 30.0,
            "must never fall out the bowl bottom (frame {f}, y={})",
            s.fighters[0].pos.y
        );
    }
    assert_eq!(
        s.fighters[0].ground_ink, SHIP_SLOT as i8,
        "still standing on the hull after holding down, state={:?}",
        s.fighters[0].state
    );
}


// ── 2026-07-04 playtest follow-ups ────────────────────────────────────────────────────────────────

#[test]
fn strike_from_inside_the_bowl_moves_the_hull() {
    // "hitting ship from inside moves it, no": there is NO side filter in the strike lane --
    // `strike_ink` hits any segment within the hitbox circle, whichever side it's approached
    // from. What the playtest actually saw is REACH: from the cockpit the only surface in range
    // is the bowl floor at your feet, and chest-height boxes (jab/ftilt) whiff it, exactly as
    // they whiff the main stage's floor. This pins the lane itself: a contact that DOES reach
    // the interior floor launches the hull the same as an outside hit.
    let t = tune();
    let mut s = SimState::spawn();
    let bowl_floor =
        ink_floor_y_at(&s.paths[SHIP_SLOT], SHIP_HOME.x).expect("bowl floor spans dead center");
    let contact_probe = Vector2::new(SHIP_HOME.x, bowl_floor - 10.0); // just above the floor, inside
    let hb = t.fsmash.boxes[0];
    let hit = stage::strike_ink(&mut s.paths, contact_probe, 60.0, &hb, hb.damage, 1.0, &t);
    assert!(hit, "a strike reaching the interior floor connects from inside");
    assert!(
        s.paths[SHIP_SLOT].percent > 0.0,
        "the hull took the damage: percent={}",
        s.paths[SHIP_SLOT].percent
    );
    assert!(
        s.paths[SHIP_SLOT].vel.length() > 0.0 || s.paths[SHIP_SLOT].shake > 0,
        "the hull reacts (launch or shake): vel={:?} shake={}",
        s.paths[SHIP_SLOT].vel,
        s.paths[SHIP_SLOT].shake
    );
}

#[test]
fn struck_hull_never_rotates() {
    // "why is ship rotating its inks": off-center strikes/grazes wrote `omega`, and the tumble
    // turned the hatch and station anchors with it. The hull's `spin_scale` row is 0.0 --
    // whatever writes `omega`, `rot` never accrues (integrate_ink zeroes it before the accrual).
    let t = tune();
    let mut s = SimState::spawn();
    // an off-center contact on the right equator, aimed to torque: force a launch + spin write
    let equator = SHIP_HOME + Vector2::new(SHIP_R, 0.0);
    let hb = t.fsmash.boxes[0];
    stage::strike_ink(&mut s.paths, equator, 60.0, &hb, hb.damage * 3.0, 1.0, &t);
    for _ in 0..30 {
        s = step(&s, &[&IDLE, &IDLE], &t);
        assert_eq!(
            s.paths[SHIP_SLOT].rot, 0.0,
            "the hull never turns, whatever spin the strike wrote (omega={})",
            s.paths[SHIP_SLOT].omega
        );
    }
}

#[test]
fn flying_hull_carries_the_blast_zone_with_its_crew() {
    // "ship does not contain ink that is blast-zone expandable": the hull is zone-maker material
    // now (`bake_ship` sets `props.zone`), and `ink_blast_zone` counts baked zone strokes even
    // mid-flight -- so under `ZoneMode::InkExtends` (the default) the KO rect follows the flying
    // ship and crew riding it past the static frame are NOT blast-KO'd.
    let t = tune(); // zone_mode: InkExtends by default
    let mut s = SimState::spawn();
    // teleport the flying ship far past the static left blast line, crew standing in the bowl
    let far_left = Vector2::new(BLAST_LEFT - 900.0, SHIP_HOME.y);
    s.paths[SHIP_SLOT].pos = far_left;
    s.paths[SHIP_SLOT].vel = Vector2::new(-2.0, 0.0); // mid-flight, not parked
    let bowl_floor = ink_floor_y_at(&s.paths[SHIP_SLOT], far_left.x).expect("bowl floor");
    s.fighters[0].pos = Vector2::new(far_left.x, bowl_floor);
    s.fighters[0].vel = Vector2::ZERO;
    s.fighters[0].state = CharState::Stand;
    s.fighters[0].ground_ink = SHIP_SLOT as i8;
    s.fighters[0].ground_plat = 0;
    s.fighters[1].pos = Vector2::new(900.0, GROUND_Y);
    s.fighters[1].state = CharState::Stand;
    s.fighters[1].ground_plat = 0;
    for f in 0..10 {
        s = step(&s, &[&IDLE, &IDLE], &t);
        // a blast KO respawns at a stage spawn point with fresh i-frames; neither may happen
        assert_eq!(
            s.fighters[0].invuln, 0,
            "crew riding the ship past the static frame is not KO'd (frame {f})"
        );
        assert!(
            (s.fighters[0].pos.x - far_left.x).abs() < 200.0,
            "crew stays with the ship, not respawned: x={}",
            s.fighters[0].pos.x
        );
    }
}

