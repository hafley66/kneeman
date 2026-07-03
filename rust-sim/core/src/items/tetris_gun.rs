//! TetrisGun: lobs a whole closed tetromino ink body per shot (mod-api.md Tier 0
//! per-kind file). No Item projectile -- the piece claims a path slot and is the plan's
//! "fired ink" (`fire_gun`'s TetrisGun branch); no per-tick behavior lives here.
//! `update_items`'s generic held-tool arms cover follow/settle via `spec()` alone.

use crate::items::behavior::{Attach, ItemBehavior, ItemSpec};
use crate::Land;

pub(crate) struct TetrisGunKind;

impl ItemBehavior for TetrisGunKind {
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
            despawn_when_spent: false, // a spent gun vanishes instantly in `fire_gun`, no idle unload
            // an uncatchable hand-tool: a flying tetromino gun reads awkward to snatch, and it
            // doubles as the proof the per-kind gate works (grab_tests). TetrisDropper (its
            // sibling, items/tetris_drop.rs) shares the same read.
            catchable: false,
        }
    }
}
