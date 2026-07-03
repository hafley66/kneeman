//! The parked ship (plans/lovers-ship.md): who's steering this frame (helm aim + throttle) and
//! the booster exhaust knockback volume. Split out of `lib.rs` (R5).

use crate::state::airborne;
use crate::{hurtbox, stage, CharState, InputFrame, SimState, Tune, Vector2};

/// Helm: the hull is a station. The lowest-index fighter standing ON the ship
/// (ground_ink == SHIP_SLOT) with a deflected c-stick pilots this frame: c-stick direction is
/// desired travel, deflection is throttle. Aim survives idle frames (the engine marker stays
/// where you left it); thrust does not. Runs before the FSM phase so the exhaust and the
/// za_warudo Strong-lane gate both see this frame's steering.
pub(crate) fn steer_from_riders(n: &mut SimState, np: usize, inputs: &[&InputFrame]) {
    n.helm.thrust = 0.0;
    for p in 0..np {
        let f = &n.fighters[p];
        if airborne(f.state) || f.ground_ink != stage::SHIP_SLOT as i8 {
            continue;
        }
        let c = Vector2::new(inputs[p].cx, inputs[p].cy);
        let len = c.length();
        if len < 0.4 {
            continue;
        }
        n.helm.aim = c / len;
        n.helm.thrust = len.min(1.0);
        break;
    }
}

/// The engine exhaust is a knockback volume: an arc sector off the rim opposite `helm.aim`
/// (the flame is at the BACK — steer right, fire blows left). Any fighter caught in it while
/// the engine burns is launched down the exhaust axis. `hitstun > 0` skips give it a pulse
/// cadence instead of a stunlock; dodges (intangible) sail through. When the hull unparks,
/// the reaction to this impulse on the stroke body is the ship's flight — the engine really
/// is "just knockback".
pub(crate) fn booster_blast(n: &mut SimState, t: &Tune) {
    if n.helm.thrust <= 0.0 {
        return;
    }
    let hull = &n.paths[stage::SHIP_SLOT];
    if hull.len == 0 {
        return;
    }
    let center = hull.pos;
    let ex = -n.helm.aim; // exhaust axis, unit
    for p in 0..(n.active as usize) {
        let f = &mut n.fighters[p];
        if f.hitstun > 0 || f.hitlag > 0 || f.intangible || f.invuln > 0 {
            continue;
        }
        let (c, r) = hurtbox(f);
        let v = c - center;
        let d = v.length();
        // inside the annulus [rim, rim + reach] (hurtbox radius counts) and within the
        // sector: v·ex >= cos(half-angle) · |v|, no trig at runtime.
        if d + r < stage::SHIP_R || d - r > stage::SHIP_R + t.booster_len {
            continue;
        }
        if v.dot(ex) < t.booster_cos * d {
            continue;
        }
        f.vel = ex * (t.booster_kb * n.helm.thrust);
        f.hitstun = t.booster_stun;
        f.tumble = false;
        f.state = CharState::Launched;
        f.frame = 0;
    }
}
