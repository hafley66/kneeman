//! InkGun: drawn-shot gun (mod-api.md Tier 0 per-kind file). C-stick aims the anchor,
//! hold attack to draw a shape riding the hand, release to fire it as an impulsed ink
//! body (plans/body-bus.md step 8). No per-tick behavior of its own here -- the anchored
//! draw/fire cycle runs in `stage::update_paths`; `update_items`'s generic held-tool arms
//! cover follow/settle/unload via `spec()` alone (same `Attach::Hand` family as the pen).

use crate::items::behavior::{Attach, ItemBehavior, ItemSpec};
use crate::Land;

pub(crate) struct InkGunKind;

impl ItemBehavior for InkGunKind {
    fn spec(&self) -> ItemSpec {
        ItemSpec {
            gravity: true,
            land: Land::Settle,
            aims: true,
            draws: true,
            ricochet: false,
            boom_on_hit: false,
            is_projectile: false,
            attach: Attach::Hand,
            despawn_when_spent: true, // an idle empty ink gun unloads, same as the pen
            catchable: true,
        }
    }
}
