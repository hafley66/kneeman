//! Sealed, crate-internal, statically dispatched item behavior (plans/mod-api.md Tier
//! 0). This file holds the trait, the shared data row (`ItemSpec`), the tick context
//! (`ItemCx`), the effect descriptors (`ItemFx`) that `update_items` (the ONE applier)
//! turns into state, and the two generated dispatch matches (`spec_for`/`dispatch_tick`)
//! that are the only shared merge points besides the `ItemKind` enum itself.
//!
//! Rollback constraints: every impl below is a ZST -- all state stays in the shared
//! `Copy` `Item`; dispatch is a plain match (no dyn, no vtable in state).

use crate::body::Soup;
use crate::combat::{Aim, Swing};
use crate::item::item_landing;
use crate::{
    geo, hurtbox, out_of_bounds, strike_ink, Badge, Fighter, FxKind, Item, ItemConfig, ItemKind,
    Land, SimState, Tune, Vector2, DT, FLOOR_LEFT, FLOOR_RIGHT,
};

use super::act;
use super::ac_core::AcCoreKind;
use super::bomb::{BobGunKind, BombKind};
use super::ink_gun::InkGunKind;
use super::laser_gun::{LaserBoltKind, LaserGunKind};
use super::pen::PenKind;
use super::plasma::PlasmaBallKind;
use super::rocket::RocketKind;
use super::tetris_drop::TetrisDropperKind;
use super::tetris_gun::TetrisGunKind;
use super::wings::WingsBadgeKind;

/// How a kind attaches to a fighter, if at all. Classifiers (`is_gun`/`is_pen`/
/// `is_held_tool`/`badge`) derive from this -- one source of truth (mod-api.md Tier 0).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Attach {
    /// Not attachable: a bare projectile.
    None,
    /// Held in hand on pickup: follows the hand, drops on grab/death (guns, pens).
    Hand,
    /// Consumed on reach + attack via `pickup_item`; grants a fighter badge bit, no
    /// hand slot. AcCore also grants a badge, but by touch (its own `on_tick`), so it
    /// stays `Attach::None` here -- matches `badge()` returning `None` for it today.
    Badge(Badge),
}

/// The data row an item behavior publishes: flight shape (`gravity`/`land`/`aims`/
/// `draws`/`ricochet`/`boom_on_hit`), attach mode, whether it's a transient projectile,
/// and whether an idle empty one unloads on the ground (a spent pen vs. a spent gun,
/// which vanishes instantly on its last shot instead). Classifiers derive from this;
/// `update_items`'s generic held-tool/badge arms read it instead of matching literal
/// kinds. (Panel-tunable numbers -- spawn weight, the hit row -- stay in `Tune`/
/// `ItemConfig`, not duplicated here: this row is only what's truly static per kind.)
pub(crate) struct ItemSpec {
    pub gravity: bool,
    pub land: Land,
    pub aims: bool,
    pub draws: bool,
    pub ricochet: bool,
    pub boom_on_hit: bool,
    pub is_projectile: bool,
    pub attach: Attach,
    pub despawn_when_spent: bool,
    /// A thrown one in flight can be snatched out of the air by a live grab
    /// (`update_items`' catch pass) instead of hitting. Only meaningful for throwable
    /// hand-tools; projectiles/badges leave it false. Appended at the struct's END
    /// (field-order discipline, same as the sim's serialized structs).
    pub catchable: bool,
}

/// What an `on_tick` hook decided beyond its own returned `Item`; `update_items` is the
/// ONE applier that turns this into state -- collapses the doubled attach path (Wings
/// via `pickup_item`, AcCore via touch) and the Bomb/Rocket explode path into one place.
pub(crate) enum ItemFx {
    /// Nothing beyond the returned `Item`.
    None,
    /// The item is spent; the slot clears.
    Despawn,
    /// Blast at this center (`explode`), then the slot clears.
    Explode(Vector2),
    /// A fighter touched an auto-attach core: grant the badge + roll the arm weapon,
    /// then the slot clears. `fx_at` is the touch point (`FxKind::Transform`).
    Attach {
        fighter: usize,
        badge: Badge,
        arm: u8,
        fx_at: Vector2,
    },
}

/// Everything an `on_tick` hook needs beyond its own `Item`: the rest of `SimState`
/// (fighters to hit, ink to chip, the RNG, the fx ring), the floor/wall soup collected
/// once per `update_items` call, and the active player count. Borrowed fresh per slot.
pub(crate) struct ItemCx<'a> {
    pub n: &'a mut SimState,
    pub t: &'a Tune,
    pub soup: &'a Soup,
    pub np: usize,
}

/// Sealed, crate-internal, statically dispatched (mod-api.md Tier 0). Impls are ZSTs --
/// all state stays in the `Copy` `Item`; a future kind needing more gets a fixed-size
/// `Item` field, never heap. Dispatch is the generated match in `spec_for`/
/// `dispatch_tick` below (no dyn, no vtable in state); a spec-only kind writes none of
/// the hooks.
///
/// `on_touch`/`on_land`/`on_struck` have no caller yet -- today's five kinds with real
/// per-tick logic all fold their contact/landing/strike handling into `on_tick` (folding
/// is possible because the whole state they need is already in `ItemCx`). They stay part
/// of the sealed surface for the next kind that needs a narrower seam than "the whole
/// tick", per mod-api.md's hook list; `#[allow(dead_code)]` until one is exercised.
pub(crate) trait ItemBehavior {
    fn spec(&self) -> ItemSpec;

    /// Advance one tick: mutate the item's own fields (a fresh `Item` copy in, one out)
    /// and report the effect `update_items` must apply beyond that.
    fn on_tick(&self, it: Item, cx: &mut ItemCx) -> (Item, ItemFx) {
        let _ = cx;
        (it, ItemFx::None)
    }

    /// A fighter's hurtbox meeting the item outside the tick's own contact sweep.
    #[allow(dead_code)]
    fn on_touch(&self, it: &Item, who: &Fighter) -> ItemFx {
        let _ = (it, who);
        ItemFx::None
    }

    /// The item settled on a floor.
    #[allow(dead_code)]
    fn on_land(&self, it: &mut Item) -> ItemFx {
        let _ = it;
        ItemFx::None
    }

    /// A flying ink body slammed the item.
    #[allow(dead_code)]
    fn on_struck(&self, it: &mut Item, swing: &Swing<'_>) -> ItemFx {
        let _ = (it, swing);
        ItemFx::None
    }
}

/// `ItemKind::None` never reaches a hook (`update_items` skips inactive slots), but the
/// dispatch matches below stay exhaustive over `ItemKind` rather than pre-filtering it.
struct NoneKind;
impl ItemBehavior for NoneKind {
    fn spec(&self) -> ItemSpec {
        ItemSpec {
            gravity: false,
            land: Land::Ignore,
            aims: false,
            draws: false,
            ricochet: false,
            boom_on_hit: false,
            is_projectile: false,
            attach: Attach::None,
            despawn_when_spent: false,
            catchable: false,
        }
    }
}

/// A mounted ship station (plans/lovers-ship.md "v2: stations"). Inert as an item: not a
/// projectile, no attach mode (never pocketed — the `mount >= 0` gate in `update_items` skips
/// its whole tick, and a fighter interacting with it OCCUPIES the station instead of pocketing
/// it), no gravity, no landing. Only its `spec()` matters; it writes no per-tick hook.
struct StationKind;
impl ItemBehavior for StationKind {
    fn spec(&self) -> ItemSpec {
        ItemSpec {
            gravity: false,
            land: Land::Ignore,
            aims: false,
            draws: false,
            ricochet: false,
            boom_on_hit: false,
            is_projectile: false,
            attach: Attach::None,
            despawn_when_spent: false,
            catchable: false,
        }
    }
}

/// The one dispatch match for the data row. The only other shared merge point besides
/// the `ItemKind` enum itself and `dispatch_tick` below (mod-api.md Tier 0's registry).
pub(crate) fn spec_for(kind: ItemKind) -> ItemSpec {
    match kind {
        ItemKind::None => NoneKind.spec(),
        ItemKind::Station => StationKind.spec(),
        ItemKind::LaserGun => LaserGunKind.spec(),
        ItemKind::LaserBolt => LaserBoltKind.spec(),
        ItemKind::BobGun => BobGunKind.spec(),
        ItemKind::Bomb => BombKind.spec(),
        ItemKind::Pen => PenKind.spec(),
        ItemKind::TetrisGun => TetrisGunKind.spec(),
        ItemKind::InkGun => InkGunKind.spec(),
        ItemKind::WingsBadge => WingsBadgeKind.spec(),
        ItemKind::AcCore => AcCoreKind.spec(),
        ItemKind::Rocket => RocketKind.spec(),
        ItemKind::PlasmaBall => PlasmaBallKind.spec(),
        ItemKind::TetrisDropper => TetrisDropperKind.spec(),
    }
}

/// The one dispatch match for the per-tick hook. `update_items` calls this only for
/// kinds whose tick isn't already generic (held-tool follow/settle, badge settle stay
/// literal in `update_items`, gated by `spec_for`'s classifiers instead).
pub(crate) fn dispatch_tick(kind: ItemKind, it: Item, cx: &mut ItemCx) -> (Item, ItemFx) {
    match kind {
        ItemKind::LaserBolt => LaserBoltKind.on_tick(it, cx),
        ItemKind::Bomb => BombKind.on_tick(it, cx),
        ItemKind::Rocket => RocketKind.on_tick(it, cx),
        ItemKind::PlasmaBall => PlasmaBallKind.on_tick(it, cx),
        ItemKind::AcCore => AcCoreKind.on_tick(it, cx),
        _ => (it, ItemFx::None),
    }
}

/// Grant a fighter a badge bit. The one applier for both attach paths: `pickup_item`'s
/// reach-based grab (Wings) and `update_items`'s touch-based AcCore attach. AcCore also arms
/// its own fuel meter here (plans/ac-ship-backlog.md item 1): `ac_gas` frames of wear before the
/// badge auto-clears, ticked in `item::update_items`. Every OTHER badge arms the generic
/// per-badge wear table instead (`super::wear`, queue-2026-07-03 item 6) -- the default
/// de-spawn-after-pickup timeout, same tick site.
pub(crate) fn attach_badge(n: &mut SimState, fighter: usize, badge: Badge) {
    n.fighters[fighter].badges |= badge as u8;
    if badge == Badge::AcCore {
        n.fighters[fighter].ac_gas = crate::ac::AC_GAS_FRAMES;
    }
    super::wear::arm(&mut n.fighters[fighter], badge);
}

/// Shared shape for a straight-flying burn shot (LaserBolt / PlasmaBall -- mod-api.md's
/// named duplication): fly straight, burn the first non-owner it meets through the one
/// strike ritual, chip ink the same way, fizzle at range or bounds. Kinds differ only in
/// cfg row, aim mode, hitlag weight, damage, and whether a connect pushes an fx.
#[allow(clippy::too_many_arguments)]
pub(crate) fn straight_burn_tick(
    mut it: Item,
    cx: &mut ItemCx,
    cfg: &ItemConfig,
    extra_bounds: bool,
    aim: Aim,
    hitlag_bonus: i64,
    dmg: f32,
    on_hit_fx: Option<FxKind>,
) -> (Item, ItemFx) {
    let p = it.pos + it.vel * DT;
    it.pos = p;
    it.timer -= 1;
    // items always read the static frame here (never `Tune::zone_mode` -- see item.rs's despawn
    // sites): `cfg.zone_exempt` is the only escape hatch.
    let mut spent = it.timer <= 0 || (out_of_bounds(p) && !cfg.zone_exempt);
    if extra_bounds {
        spent = spent || p.x < FLOOR_LEFT - 400.0 || p.x > FLOOR_RIGHT + 400.0;
    }
    for fi in 0..cx.np {
        if fi as i8 == it.owner {
            continue; // your own shots pass through you
        }
        let (bc, br) = hurtbox(&cx.n.fighters[fi]);
        if geo::circles_touch(p, cfg.hit.r, bc, br) {
            // strike write + the on-hit fx (pushed at `p` when the strike connects) relocate to
            // acts::apply_item_act, so this hook holds no `&mut Fighter`. Applied immediately:
            // bit-identical, and the catch gate still reads the hitstun/hitlag it sets.
            let follow = match on_hit_fx {
                Some(kind) => act::StrikeFollow::Fx { kind, at: p },
                None => act::StrikeFollow::None,
            };
            crate::acts::apply_item_act(
                cx.n,
                act::ItemAct::Strike {
                    fighter: fi as i8,
                    hb: cfg.hit,
                    dmg,
                    kb_scale: 1.0,
                    hitlag_bonus,
                    interrupt: false,
                    aim,
                    from: bc,
                    follow,
                },
                cx.t,
            );
            spent = true;
        }
    }
    if strike_ink(
        &mut cx.n.paths,
        p,
        cfg.hit.r,
        &cfg.hit,
        dmg,
        it.facing,
        cx.t,
    ) {
        spent = true;
    }
    if spent {
        (Item::EMPTY, ItemFx::Despawn)
    } else {
        (it, ItemFx::None)
    }
}

/// No extra terrain check (Bomb's arc has none beyond the shared floor sweep).
pub(crate) fn no_extra_boom(_pre: Vector2, _post: Vector2, _cx: &ItemCx) -> bool {
    false
}

/// Shared shape for an arcing-or-straight blast round (Bomb / Rocket -- mod-api.md's
/// named duplication): advance under `gravity` (0 = straight, like a bazooka round),
/// detonate on fuse-out, any floor the shared landing sweep catches, an `extra_boom`
/// terrain check (Rocket's wall sweep), or grazing any non-owner -- then blast, applied
/// by `update_items` via the returned `ItemFx::Explode`. `Tune.bomb.hit.r` is the contact
/// radius both share (Rocket "detonates like a Bomb").
pub(crate) fn blast_round_tick(
    mut it: Item,
    cx: &mut ItemCx,
    gravity: f32,
    extra_boom: fn(Vector2, Vector2, &ItemCx) -> bool,
) -> (Item, ItemFx) {
    let mut v = it.vel;
    v.y += gravity * DT;
    let p = it.pos + v * DT;
    let landed = item_landing(&it, p, v, cx.soup).is_some();
    let extra = extra_boom(it.pos, p, cx);
    it.pos = p;
    it.vel = v;
    it.timer -= 1;
    let mut boom = it.timer <= 0 || landed || extra;
    for fi in 0..cx.np {
        if fi as i8 == it.owner {
            continue; // doesn't detonate on its own thrower's body in flight
        }
        let (bc, br) = hurtbox(&cx.n.fighters[fi]);
        if geo::circles_touch(p, cx.t.bomb.hit.r, bc, br) {
            boom = true;
        }
    }
    if out_of_bounds(p) && !cx.t.bomb.zone_exempt {
        // fell past a blast zone: quiet despawn, NO explosion. Static frame only (item rule, not
        // `Tune::zone_mode`); `bomb.zone_exempt` covers Rocket too (it shares the Bomb config row).
        (Item::EMPTY, ItemFx::Despawn)
    } else if boom {
        (Item::EMPTY, ItemFx::Explode(p))
    } else {
        (it, ItemFx::None)
    }
}
