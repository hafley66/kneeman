//! PlasmaBall: the AC energy cannon's round (mod-api.md Tier 0 per-kind file), any
//! future cannon's ammo too (`ac::arm_spec`). A straight burn shot (`straight_burn_tick`,
//! shared with `LaserBolt`): fat and slow, spent on the first body or ink it burns,
//! pops an explosion fx on a fighter connect.

use crate::combat::Aim;
use crate::items::behavior::{straight_burn_tick, Attach, ItemBehavior, ItemCx, ItemFx, ItemSpec};
use crate::{FxKind, Item, Land};

pub(crate) struct PlasmaBallKind;

impl ItemBehavior for PlasmaBallKind {
    fn spec(&self) -> ItemSpec {
        ItemSpec {
            gravity: false,
            land: Land::Ignore,
            aims: false,
            draws: false,
            ricochet: false,
            boom_on_hit: false,
            is_projectile: true,
            attach: Attach::None,
            despawn_when_spent: false,
            catchable: false,
        }
    }

    fn on_tick(&self, it: Item, cx: &mut ItemCx) -> (Item, ItemFx) {
        let aim = Aim::Carry {
            vel: it.vel,
            up: 0.25,
        };
        let cfg = cx.t.plasma;
        let dmg = cfg.hit.damage;
        straight_burn_tick(it, cx, &cfg, false, aim, 3, dmg, Some(FxKind::Explosion))
    }
}
