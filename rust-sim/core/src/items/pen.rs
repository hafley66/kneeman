//! Pen: drawing tool (mod-api.md Tier 0 per-kind file). No per-tick behavior of its own
//! -- `update_items`'s generic held-tool arms (follow the hand, settle, unload when
//! empty) cover every `Attach::Hand` kind via `spec()` alone; node-laying itself runs in
//! `stage::update_paths` (the tool is `Item.tool`, not a kind-specific tick).

use crate::items::behavior::{Attach, ItemBehavior, ItemSpec};
use crate::Land;

pub(crate) struct PenKind;

impl ItemBehavior for PenKind {
    fn spec(&self) -> ItemSpec {
        ItemSpec {
            gravity: true,
            land: Land::Settle,
            aims: false,
            draws: true,
            ricochet: false,
            boom_on_hit: false,
            is_projectile: false,
            attach: Attach::Hand,
            despawn_when_spent: true, // an idle empty pen unloads (unlike a spent gun)
            catchable: true,
        }
    }
}
