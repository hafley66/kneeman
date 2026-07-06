//! Actuate one fighter's emitted `Act` into the `SimState`: the only place item intents become
//! item effects, plus the footstool cross-fighter effect. Split out of `lib.rs` (R5).

use crate::items::act::{ItemAct, ItemActs};
use crate::items::behavior::attach_badge;
use crate::slice::{Never, Slice};
use crate::state::Act;
use crate::{ac, drop_item, fire_gun, pair_mut, pickup_item, station, throw_item, SimState, Tune};

/// Actuate one fighter's emitted `Act` into the SimState. The only place item intents become item
/// effects; `reduce_next_state` decided WHAT to do (purely), this carries it out on the shared item array.
pub(crate) fn apply_act(n: &mut SimState, idx: usize, act: Act, t: &Tune) {
    match act {
        Act::None => {}
        Act::Fire { auto, aim, aim_y } => fire_gun(n, idx, auto, aim, aim_y, t),
        Act::Drop => drop_item(n, idx),
        Act::Throw { dir } => throw_item(n, idx, dir, t),
        Act::Pickup => pickup_item(n, idx, t),
        // node-laying needs the raw stick (cursor/ruler aim), which apply_act doesn't have — it runs
        // in `update_paths`. Act::Draw exists only so `reduce_next_state` suppressed the jab; nothing to do here.
        Act::Draw => {}
        Act::Footstool { victim } => footstool(n, idx, victim as usize, t),
        Act::ArmFire { aim } => ac::ac_fire(n, idx, aim, t),
        // occupy a ship station: the one-rider check + lock live in the mount seam module.
        Act::Occupy { station: s } => station::occupy(n, idx, s),
    }
}

/// The ONE place item intents become fighter effects (plans/core-rx-refactor.md section 4). The
/// item pass (`update_items`) decides WHAT purely and hands over a batch; this applies it on the
/// shared fighter array, so `items/` never writes a fighter for catch/attach. State = SimState,
/// Event = the batch, Effect = Never (pure). Lives here, beside `apply_act`, off the item pass.
pub struct ApplyItemActs;
impl Slice for ApplyItemActs {
    type Context<'a> = ();
    type State = SimState;
    type Event = ItemActs;
    type Output = ();
    type Effect = Never;
    #[inline(always)]
    fn reduce(n: &mut SimState, acts: ItemActs, _cx: (), _fx: &mut impl FnMut(Never)) {
        for act in acts.as_slice() {
            match *act {
                ItemAct::None => {}
                ItemAct::Caught { fighter, item } => {
                    let f = &mut n.fighters[fighter as usize];
                    f.holding = item;
                    f.pickup_hold = true; // same release-before-fire latch as a ground pickup
                    f.catch_win = 0; // latch spent: one press can't catch twice
                }
                ItemAct::AttachBadge {
                    fighter,
                    badge,
                    arm,
                } => {
                    attach_badge(n, fighter as usize, badge);
                    let f = &mut n.fighters[fighter as usize];
                    f.arm = arm;
                    f.arm_cd = 0;
                    f.qb_cd = 0;
                }
            }
        }
    }
}
const _: () = assert!(core::mem::size_of::<ApplyItemActs>() == 0);

/// Hop off another fighter's head: the jumper pops up (no air jump spent — the FSM never
/// consumed one), the victim staggers. Airborne victims get shoved down as well; grounded
/// ones just flinch in place. Bails if the victim turned guarded since the FSM's snapshot.
fn footstool(n: &mut SimState, idx: usize, victim: usize, t: &Tune) {
    if victim >= n.active as usize || victim == idx {
        return;
    }
    let (fa, fv) = pair_mut(&mut n.fighters, idx, victim);
    if fv.invuln > 0 || fv.intangible {
        return;
    }
    fa.vel.y = t.footstool_v;
    fa.fast_falling = false;
    if fv.ground_plat < 0 && fv.ground_ink < 0 {
        fv.vel.y = fv.vel.y.max(t.footstool_spike); // shoved down, never popped up
        fv.hitstun = fv.hitstun.max(t.footstool_stun);
        fv.tumble = false; // a footstool never knocks down on landing
    } else {
        fv.hitstun = fv.hitstun.max(t.footstool_stun / 2);
    }
}
