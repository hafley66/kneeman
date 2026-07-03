//! LaserGun (pickup weapon) + LaserBolt (its shot): mod-api.md Tier 0 per-kind file.
//! The gun itself has no per-tick behavior -- `update_items`'s generic held-tool arms
//! (follow the hand, settle on drop, arm on throw) cover every `Attach::Hand` kind, keyed
//! off `spec()` alone. The bolt is a straight burn shot (`straight_burn_tick`, shared with
//! `PlasmaBall`): dead-flat, weaker on auto-fire, fizzles past the stage's edge margin.

use crate::combat::Aim;
use crate::items::behavior::{straight_burn_tick, Attach, ItemBehavior, ItemCx, ItemFx, ItemSpec};
use crate::{Item, Land};

pub(crate) struct LaserGunKind;

impl ItemBehavior for LaserGunKind {
    fn spec(&self) -> ItemSpec {
        ItemSpec {
            gravity: true,
            land: Land::Settle,
            aims: true,
            draws: false,
            ricochet: false,
            boom_on_hit: false,
            is_projectile: false,
            attach: Attach::Hand,
            despawn_when_spent: false,
            catchable: true,
        }
    }
}

pub(crate) struct LaserBoltKind;

impl ItemBehavior for LaserBoltKind {
    fn spec(&self) -> ItemSpec {
        ItemSpec {
            gravity: false,
            land: Land::Ignore,
            aims: false,
            draws: false,
            ricochet: true,
            boom_on_hit: false,
            is_projectile: true,
            attach: Attach::None,
            despawn_when_spent: false,
            catchable: false,
        }
    }

    fn on_tick(&self, it: Item, cx: &mut ItemCx) -> (Item, ItemFx) {
        // auto-fire bolts (gas == 1.0, the weak flag) hit softer -- the funny tax.
        let scale = if it.gas == 1.0 {
            cx.t.laser.autofire_dmg
        } else {
            1.0
        };
        let dmg = cx.t.laser.hit.damage * scale;
        let aim = Aim::Angle {
            deg: cx.t.laser.hit.angle,
            facing: it.facing,
        };
        let cfg = cx.t.laser;
        straight_burn_tick(it, cx, &cfg, true, aim, 2, dmg, None)
    }
}
