// C1 (plans/turnkey-extension.md): characters became data. `CharSpec` is the per-character mod
// unit, `MatchTune` the match-global split; a fighter resolves physics + moveset through its
// `char_id` roster row (`Tune::for_char`). These tests pin (1) KNEEMAN-through-CharSpec reproduces
// the old constants, and (2) a distinct roster row actually drives a distinct fighter. Declared as
// a crate-root child so `super::*` is the crate root.

use super::*;

// ── (1) KNEEMAN through the CharSpec/MatchTune split == the old flat `Tune::from_char` constants.

#[test]
fn default_resolves_the_kneeman_constants() {
    let t = Tune::default();
    // physics: source units -> pixels, exactly as the old from_char did.
    assert_eq!(t.gravity, acc(0.17), "gravity = acc(CharData.gravity)");
    assert_eq!(t.run_speed, vel(2.34), "run_speed = vel(run_max)");
    assert_eq!(t.fullhop_v, -vel(3.68), "jump velocities are negative (up)");
    // character kit resolved from CharSpec source units.
    assert_eq!(t.walljump_v, -vel(2.6), "walljump kit resolves from source");
    assert_eq!(t.crawl_speed, vel(0.45), "crawl kit resolves from source");
    assert_eq!(t.weight, 104.0, "weight is a character stat");
    // match knobs resolved from MatchTune.
    assert_eq!(t.techroll_speed, vel(2.4), "techroll_speed is a match knob");
    assert_eq!(t.booster_kb, vel(2.6), "booster is a match knob");
    assert!(t.items_on, "items default on");
}

#[test]
fn from_char_matches_resolve_of_kneeman_spec() {
    // The kept `Tune::from_char(CharData)` path and the new resolve path agree field for field on
    // the sim-visible knobs (the whole struct minus the non-PartialEq item/stroke configs).
    let a = Tune::from_char(&CharData::KNEEMAN);
    let b = Tune::resolve(&CharSpec::KNEEMAN, &MatchTune::default());
    assert_eq!(a.gravity, b.gravity);
    assert!(a.jab == b.jab, "moveset comes through identically");
    assert!(a.specials == b.specials);
    assert_eq!(a.weight, b.weight);
    assert_eq!(a.di_max_angle, b.di_max_angle);
}

#[test]
fn for_char_row0_is_the_flat_view() {
    // Row 0 is the panel-editable flat view: `for_char(0)` returns it verbatim, so a panel edit to
    // any field (char or match) drives a char-0 fighter with zero re-resolve.
    let mut t = Tune::default();
    t.gravity = 12345.0; // a "panel edit" to a char field
    t.knockback_mult = 9.0; // and a match field
    let v = t.for_char(0);
    assert_eq!(v.gravity, 12345.0);
    assert_eq!(v.knockback_mult, 9.0);
}

#[test]
fn panel_match_edits_carry_into_other_rows() {
    // A match-global panel edit reaches every fighter, including ones on a non-zero roster row
    // (they re-resolve against the live match knobs).
    let mut t = Tune::default();
    t.roster[1].phys.gravity = 0.4; // make row 1 distinct so for_char(1) re-resolves
    t.knockback_mult = 9.0; // panel edits a match knob on the flat view
    assert_eq!(
        t.for_char(1).knockback_mult,
        9.0,
        "row 1 re-resolve keeps the live match edit"
    );
}

// ── (2) the seam is real: a distinct CharSpec row resolves distinct physics + weight per fighter.

#[test]
fn roster_row_drives_distinct_resolution() {
    let mut t = Tune::default();
    let mut heavy = CharSpec::KNEEMAN;
    heavy.phys.gravity = 0.40; // a floatier/heavier feel than KNEEMAN's 0.17
    heavy.weight = 200.0;
    t.roster[1] = heavy;

    assert_eq!(t.for_char(0).gravity, acc(0.17), "row 0 unchanged");
    assert_eq!(
        t.for_char(1).gravity,
        acc(0.40),
        "row 1 uses its own physics"
    );
    assert_ne!(t.for_char(0).gravity, t.for_char(1).gravity);
    assert_eq!(t.weight_of(0), 104.0);
    assert_eq!(t.weight_of(1), 200.0, "weight resolves per character");
}

#[test]
fn char_id_indexing_clamps_out_of_range() {
    // A menu pick past the sim roster resolves the last row instead of panicking.
    let t = Tune::default();
    let big = t.for_char(200);
    assert_eq!(big.gravity, t.for_char((ROSTER_N - 1) as u8).gravity);
}

#[test]
fn heavier_roster_row_falls_faster_through_step() {
    // End-to-end through `step`: two airborne fighters, identical except char_id -> roster row.
    // Row 1 gets doubled gravity; after stepping it must have fallen further. Proves per-fighter
    // physics resolution is wired through the real reducer, not just the accessor.
    let mut t = Tune::default();
    let mut fast = CharSpec::KNEEMAN;
    fast.phys.gravity = 0.34; // 2x KNEEMAN
    t.roster[1] = fast;

    let mut s = SimState::spawn_n(2);
    for f in s.fighters.iter_mut() {
        f.state = CharState::Air;
        f.pos = Vector2::new(600.0, 200.0);
        f.vel = Vector2::ZERO;
        f.ground_plat = -1;
        f.fast_falling = false;
    }
    s.fighters[0].char_id = 0;
    s.fighters[1].char_id = 1;

    let mut cur = s;
    for _ in 0..10 {
        cur = step(&cur, &[&IDLE, &IDLE], &t);
    }
    assert!(
        cur.fighters[1].vel.y > cur.fighters[0].vel.y,
        "the heavier-gravity roster row accelerates downward faster ({} vs {})",
        cur.fighters[1].vel.y,
        cur.fighters[0].vel.y
    );
}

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
