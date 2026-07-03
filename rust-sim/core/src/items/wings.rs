//! WingsBadge: a passive character mod granted on pickup (mod-api.md Tier 0 per-kind
//! file). No hand slot, no drop, no throw -- consumed the instant `pickup_item` reaches
//! it, setting the fighter's badge bit. Ground physics only otherwise (falls, settles);
//! no per-tick behavior lives here.

use crate::items::behavior::{Attach, ItemBehavior, ItemSpec};
use crate::{Badge, Land};

pub(crate) struct WingsBadgeKind;

impl ItemBehavior for WingsBadgeKind {
    fn spec(&self) -> ItemSpec {
        ItemSpec {
            gravity: true,
            land: Land::Settle,
            aims: false,
            draws: false,
            ricochet: false,
            boom_on_hit: false,
            is_projectile: false,
            attach: Attach::Badge(Badge::Wings),
            despawn_when_spent: false,
            catchable: false,
        }
    }
}
