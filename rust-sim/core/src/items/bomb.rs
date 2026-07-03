//! BobGun (pickup weapon) + Bomb (its lob): mod-api.md Tier 0 per-kind file. The gun
//! has no per-tick behavior of its own -- see `laser_gun.rs`'s header. The bomb is an
//! arcing blast round (`blast_round_tick`, shared with `Rocket`): gravity drags the lob
//! into a parabola, detonating on fuse-out, any floor, or grazing a non-owner.

use crate::items::behavior::{
    blast_round_tick, no_extra_boom, Attach, ItemBehavior, ItemCx, ItemFx, ItemSpec,
};
use crate::{Item, Land};

pub(crate) struct BobGunKind;

impl ItemBehavior for BobGunKind {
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

pub(crate) struct BombKind;

impl ItemBehavior for BombKind {
    fn spec(&self) -> ItemSpec {
        ItemSpec {
            gravity: true,
            land: Land::Detonate,
            aims: false,
            draws: false,
            ricochet: false,
            boom_on_hit: true,
            is_projectile: true,
            attach: Attach::None,
            despawn_when_spent: false,
            catchable: false,
        }
    }

    fn on_tick(&self, it: Item, cx: &mut ItemCx) -> (Item, ItemFx) {
        let gravity = cx.t.bomb.proj_gravity;
        blast_round_tick(it, cx, gravity, no_extra_boom)
    }
}
