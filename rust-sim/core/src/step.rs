//! The step pipeline as a `Then` chain of ZST phases (plans/core-rx-refactor.md section 2).
//! `step()`'s old inline comment blocks (lib.rs:186-332) become seven `Slice` impls composed
//! by the tuple macro: order is now a type, and a misordered pipeline fails to compile
//! (the adjacent `Output = Event` constraint). Every phase is a ZST; `Step` is a ZST.
//!
//! Pure refactor: bodies moved verbatim from the lib.rs line ranges named on each phase.
//! The only transcription change is `s.fighters[p].char_id` -> `n.fighters[p].char_id` when
//! rebuilding the per-fighter `tunes` snapshot inside a phase: `char_id` is written only at
//! spawn and preserved across respawn (fighter.rs:332), so it is frame-stable and the two
//! reads are bit-identical. Recomputed per phase because the snapshot is a local, not shared.
//!
//! Per-phase iteration semantics (recorded for Phase B):
//! | phase  | semantics                        | why                                        |
//! |--------|----------------------------------|--------------------------------------------|
//! | Fsm    | snapshot (simultaneous)          | `bodies` copy, foes self-`None`            |
//! | Combat | live, ordered pairs (port prio)  | `pair_mut` mutation mid-pass is the mechanic |
//! | Items  | reads + writes on shared arrays  | descriptor channel arrives in Phase C      |

use crate::acts::ApplyItemActs;
use crate::fighters::{FighterCx, FighterSlice};
use crate::item::{ink_hits_items, maybe_spawn_item, update_items};
use crate::slice::{Each, EachCx, Slice};
use crate::{items, slice, stage, station};
use crate::{
    apply_act, attack_for, booster_blast, charge_mult, hitbox_center, hurtbox, ink_blast_zone,
    ink_hits_fighters, pair_mut, push_fx, resolve_clank, resolve_combat, resolve_grab,
    steer_from_riders, Act, FxKind, InkPath, InputFrame, Item, SimState, Tune, Vector2, ZoneMode,
    ZoneRect, MAX_DRAWN, MAX_ITEMS, MAX_PLAYERS,
};

/// Shared per-tick context for every step phase: the frame's inputs and the match tune.
/// Per-fighter tune rows and the ink/hurtbox snapshots are rebuilt as phase locals.
#[derive(Copy, Clone)]
pub struct StepCx<'a> {
    pub inputs: &'a [&'a InputFrame],
    pub tune: &'a Tune,
}

/// One frame's emitted actions, produced by `Fsm` and consumed by `Actuate` (the Output channel).
pub type Acts = [Act; MAX_PLAYERS];

/// `Fsm`'s frame-start snapshots, packaged as an `EachCx` provider so the per-slot loop lives in
/// `Each::reduce`. Every field is a snapshot taken before any fighter is advanced, so slot order
/// cannot leak into a result (the "simultaneous" semantics recorded in the module table).
#[derive(Copy, Clone)]
struct FsmEachCx<'a> {
    inputs: &'a [&'a InputFrame],
    tunes: &'a [Tune; MAX_PLAYERS],
    items: &'a [Item; MAX_ITEMS],
    paths: &'a [InkPath; MAX_DRAWN],
    bodies: &'a [Option<(Vector2, f32)>; MAX_PLAYERS],
    zone: Option<ZoneRect>,
    live: usize,
}

impl<'a> EachCx<FighterSlice, MAX_PLAYERS> for FsmEachCx<'a> {
    fn live(&self) -> usize {
        self.live
    }
    fn idle(&self) -> Act {
        Act::None // dormant slots (>= live); no downstream phase reads them
    }
    fn event(&self, slot: usize) -> InputFrame {
        *self.inputs[slot]
    }
    fn slot_cx(&self, slot: usize) -> FighterCx<'_> {
        let mut foes = *self.bodies;
        foes[slot] = None; // you can't footstool yourself
        FighterCx {
            items: self.items,
            paths: self.paths,
            foes,
            tune: &self.tunes[slot],
            zone: self.zone,
        }
    }
}

slice! {
    /// Tick: advance the frame counter, drive the mover, maybe spawn an item, steer the ship.
    /// lib.rs:188-204 (the `tunes`/snapshot lines move into `Fsm`).
    pub Tick for SimState {
        context: StepCx<'a>, event: (), output: (),
        reduce(n, _ev, cx, _fx) {
            let inputs = cx.inputs;
            let t = cx.tune;
            n.tick = n.tick.wrapping_add(1);
            // The mover's body is a PURE function of the new tick, re-derived before anything reads
            // terrain this frame (the ink snapshot below, every Soup::collect). Never integrated, so
            // rollback re-simulation can't drift it.
            stage::fixtures::drive_mover(n);
            maybe_spawn_item(n, t);
            let np = (n.active as usize).min(inputs.len());
            // helm: who's piloting the parked ship this frame (c-stick aims, attack thrusts -- only the
            // fighter SEATED at the station, `Fighter.station >= 0`; plans/lovers-ship.md "v3
            // simplification"). Runs before the FSM phase so the exhaust below sees this frame's steering.
            steer_from_riders(n, np, inputs);
        }
    }
}

slice! {
    /// Fsm: each fighter's FSM scans its raw input and emits a pure "next action" (Act).
    /// All FSMs run before any actuation (frame-start snapshots). lib.rs:197,209,216-242.
    pub Fsm for SimState {
        context: StepCx<'a>, event: (), output: Acts,
        reduce(n, _ev, cx, fx) {
            let inputs = cx.inputs;
            let t = cx.tune;
            // Per-fighter view of the config: physics + moveset resolve through each fighter's `char_id`
            // (its `CharSpec` roster row); the match knobs are shared. `char_id` is sim state and can only
            // change on respawn (which preserves it), so a frame-start snapshot stays valid all frame. With
            // every fighter on the same row this array is `t` repeated -- the old single-`Tune` behavior.
            let tunes: [Tune; MAX_PLAYERS] = core::array::from_fn(|p| t.for_char(n.fighters[p].char_id));
            let np = (n.active as usize).min(inputs.len());

            // Phase 1: the input is never mutated. All FSMs run BEFORE any actuation so no fighter's
            // advance sees another's already-applied effect (preserves the old two-then-two ordering).
            let paths = n.paths; // ink is fixed for the frame (it mutates last, in update_paths); snapshot to collide
            let items = n.items; // read-only snapshot so the FSM decides pickup-vs-jab without borrowing
                                 // frame-start hurtbox snapshot (footstool targets); guarded bodies are already excluded
                                 // so the FSM never converts a jump into a footstool on an intangible foe.
            // The frame's effective FIGHTER blast rect, resolved once from this ink snapshot so every
            // fighter's KO check this tick sees the same rect. `None` is `ZoneMode::Off` (fighters never
            // KO at the edges). Items are UNAFFECTED by `zone_mode` -- they always despawn off the static
            // `out_of_bounds` frame (item.rs's despawn sites), never this rect.
            let zone: Option<ZoneRect> = match t.zone_mode {
                ZoneMode::Off => None,
                ZoneMode::Static => Some(ZoneRect::STATIC),
                ZoneMode::InkExtends => Some(ZoneRect::extended(ink_blast_zone(&paths))),
            };
            let mut bodies = [None; MAX_PLAYERS];
            for p in 0..np {
                let f = &n.fighters[p];
                if f.invuln == 0 && !f.intangible {
                    bodies[p] = Some(hurtbox(f));
                }
            }
            // The per-fighter loop now lives in `Each::reduce`: run `FighterSlice` once per live slot
            // against the snapshot provider, collect the `Acts`. Simultaneous semantics -- every slot
            // sees the same frame-start `bodies`/`items`/`paths`, self slot `None`d per slot.
            let each_cx = FsmEachCx {
                inputs,
                tunes: &tunes,
                items: &items,
                paths: &paths,
                bodies: &bodies,
                zone,
                live: np,
            };
            <Each<FighterSlice, FsmEachCx<'_>, MAX_PLAYERS> as Slice>::reduce(
                &mut n.fighters,
                (),
                each_cx,
                fx,
            )
        }
    }
}

slice! {
    /// Actuate: actuate in handle order (spawns bolts / drops / picks up on the shared item array).
    /// Only `Fsm` produces `Acts`, so composing `Actuate` before `Fsm` is ill-typed. lib.rs:244-246.
    pub Actuate for SimState {
        context: StepCx<'a>, event: Acts, output: (),
        reduce(n, acts, cx, _fx) {
            let inputs = cx.inputs;
            let t = cx.tune;
            let tunes: [Tune; MAX_PLAYERS] = core::array::from_fn(|p| t.for_char(n.fighters[p].char_id));
            let np = (n.active as usize).min(inputs.len());
            // Phase 2: actuate in handle order.
            for p in 0..np {
                apply_act(n, p, acts[p], &tunes[p]);
            }
        }
    }
}

slice! {
    /// StrikeInk: melee hitboxes sweep the drawn strokes on their first active frame, then clank.
    /// lib.rs:247-283.
    pub StrikeInk for SimState {
        context: StepCx<'a>, event: (), output: (),
        reduce(n, _ev, cx, _fx) {
            let inputs = cx.inputs;
            let t = cx.tune;
            let tunes: [Tune; MAX_PLAYERS] = core::array::from_fn(|p| t.for_char(n.fighters[p].char_id));
            let np = (n.active as usize).min(inputs.len());
            // Melee strikes ink: each hitbox sweeps the drawn strokes ON ITS FIRST ACTIVE FRAME only —
            // ink has no per-victim re-hit grid, so the start frame is the one-hit-per-box-per-swing gate.
            // Runs before the fighter pass so this tick's fresh hitlag can't freeze `frame` at `start`
            // and re-trigger; a fighter mid-hitlag from an earlier hit is skipped outright.
            for p in 0..np {
                let f = n.fighters[p];
                if f.hitlag > 0 {
                    continue;
                }
                let Some(atk) = attack_for(&tunes[p], f.state) else {
                    continue;
                };
                for hb in atk.live_boxes() {
                    if f.frame != hb.start {
                        continue;
                    }
                    let (hc, hr) = hitbox_center(&f, hb);
                    stage::strike_ink(
                        &mut n.paths,
                        hc,
                        hr,
                        hb,
                        hb.damage * charge_mult(&f, &tunes[p]),
                        f.facing,
                        &tunes[p],
                    );
                }
            }
            // Clank: two live non-transcendent hitboxes meeting cancels moves before any hit resolves.
            // Within `clank_diff` % both rebound; past it only the weaker move does (the stronger one's
            // box stays live for the combat pass below). Aerials/projectiles author `transcendent`
            // boxes, so only grounded melee trades — the Melee priority rule.
            for a in 0..np {
                for b in (a + 1)..np {
                    resolve_clank(n, a, b, &tunes[a], &tunes[b]);
                }
            }
        }
    }
}

slice! {
    /// Combat: pairwise combat + grabs over every ordered (attacker, victim) pair, then item
    /// strikes and the booster blast. Live ordered-pair mutation (port priority). lib.rs:284-316.
    pub Combat for SimState {
        context: StepCx<'a>, event: (), output: (),
        reduce(n, _ev, cx, _fx) {
            let inputs = cx.inputs;
            let t = cx.tune;
            let tunes: [Tune; MAX_PLAYERS] = core::array::from_fn(|p| t.for_char(n.fighters[p].char_id));
            let np = (n.active as usize).min(inputs.len());
            // Phase 3: pairwise combat + grabs over every ordered (attacker, victim) pair. The victim's
            // stick this frame feeds trajectory DI, so each call passes the defender's aim. `pair_mut`
            // borrows the two distinct fighters at once (generalizes the old hand split).
            for a in 0..np {
                for b in 0..np {
                    if a == b {
                        continue;
                    }
                    let aim_b = Vector2::new(inputs[b].dir, inputs[b].aim_y);
                    let (fa, fb) = pair_mut(&mut n.fighters, a, b);
                    resolve_combat(fa, b, fb, aim_b, &tunes[a], &tunes[b]); // a attacks b (victim b DIs)
                }
            }
            // Items are strikeable bodies (Strikeable, plans/trait-math.md): after fighter-vs-fighter
            // combat, live hitboxes chip item hp + knock items back; a 0-hp item despawns.
            items::hurt::item_strikes(n, np, &tunes);
            for a in 0..np {
                for b in 0..np {
                    if a == b {
                        continue;
                    }
                    // a grabs b: the grab kit + pummel + throw are the grabber's character. A Falcon up-B
                    // command grab returns the explosion position on its boom frame; paint the fireball there.
                    let boom = {
                        let (fa, fb) = pair_mut(&mut n.fighters, a, b);
                        resolve_grab(fa, fb, a as i8, b as i8, inputs[a], inputs[b], &tunes[a])
                    };
                    if let Some(pos) = boom {
                        push_fx(n, FxKind::Fire, pos); // dedicated cheesy fireball draw
                    }
                }
            }
            booster_blast(n, t); // the ship's engine exhaust is a knockback volume
        }
    }
}

slice! {
    /// Items: move bolts, follow held guns, resolve bolt hits. lib.rs:318.
    pub Items for SimState {
        context: StepCx<'a>, event: (), output: (),
        reduce(n, _ev, cx, fx) {
            let t = cx.tune;
            crate::fighters::tick_badge_meters(n); // Phase C1: meter maintenance, fighter-owned now
            // Phase C2: update_items emits fighter effects as an ItemActs batch instead of writing
            // fighters inline; ApplyItemActs (in acts.rs) is the ONE place they land.
            let item_acts = update_items(n, t);
            <ApplyItemActs as Slice>::reduce(n, item_acts, (), fx);
        }
    }
}

slice! {
    /// Ink: integrate traveling ink, billiard impulses, repin mounts, ink hazards, prune, lay/extend.
    /// lib.rs:319-330.
    pub Ink for SimState {
        context: StepCx<'a>, event: (), output: (),
        reduce(n, _ev, cx, _fx) {
            let inputs = cx.inputs;
            let t = cx.tune;
            let np = (n.active as usize).min(inputs.len());
            let snap = n.paths; // frame-start ink snapshot: traveling paths stack onto STILL ink as-of-now
            for i in 0..stage::MAX_DRAWN {
                let mut p = n.paths[i];
                stage::integrate_ink(&mut p, &snap, i, t); // traveling ink arcs + settles/stacks (locks)
                n.paths[i] = p;
            }
            stage::resolve_ink_billiard(n, t); // traveling↔ink impulse: momentum, spin, the un-lock chain
            station::repin_mounted(n); // hull pos/rot final: mounted consoles follow the flying ship
            ink_hits_items(n, t); // flying ink pops bombs, ricochets bolts, shoves ground items
            ink_hits_fighters(n, np, t); // a flying piece is a live hazard — its maker included
            stage::prune_outside(n); // still ink that settled outside the blast zone dies
            stage::update_paths(n, inputs, t); // lay/extend/finalize drawn ink, decay old nodes
        }
    }
}

/// The whole step, order-as-type. Composing these in any other order fails to compile
/// (the adjacent `Output = Event` constraint the tuple macro preserves).
pub type Step = (Tick, Fsm, Actuate, StrikeInk, Combat, Items, Ink);
const _: () = assert!(core::mem::size_of::<Step>() == 0);
