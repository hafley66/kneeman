//! Ink-board slot policy: who gets a path slot when a new stroke needs one.
//! Shared by the pen/ink-gun draw start (stage) and the tetris fire paths (items),
//! which previously disagreed -- the draw start silently dropped the stroke on a full
//! board while tetris evicted, so guns "sometimes didn't emit" and landed pieces
//! vanished under later shots.

use crate::stage::{InkPath, MAX_DRAWN};

/// Claim a slot for a NEW stroke: a free slot if any, else evict the oldest settled
/// player stroke -- EXPIRING strokes (stroke_life >= 0, pen doodles) go first, and
/// PERMANENT ones (tetris pieces, stroke_life < 0) only as the last resort, so laid
/// terrain outlives doodles instead of dying to them. Baked stage strokes (owner < 0),
/// mid-draw strokes, and traveling bodies are never evicted. `None` = every slot is
/// untouchable; the caller keeps its ammo and the shot never happens.
pub(crate) fn claim_stroke_slot(paths: &[InkPath; MAX_DRAWN]) -> Option<usize> {
    if let Some(free) = paths.iter().position(|path| !path.active() && !path.drawing) {
        return Some(free);
    }
    let evictable = |path: &InkPath| {
        path.active() && !path.drawing && !path.traveling() && path.owner >= 0
    };
    let oldest_where = |permanent: bool| {
        paths
            .iter()
            .enumerate()
            .filter(|(_, path)| evictable(path) && (path.props.stroke_life < 0) == permanent)
            .min_by_key(|(_, path)| path.node_born(0))
            .map(|(slot, _)| slot)
    };
    oldest_where(false).or_else(|| oldest_where(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::StrokeProps;
    use crate::Vector2;

    /// A settled 1-segment player stroke born at `tick` with the given material row.
    fn settled_stroke(tick: u64, props: StrokeProps) -> InkPath {
        let mut path = InkPath::EMPTY;
        path.pts[0] = Vector2::new(0.0, 0.0);
        path.pts[1] = Vector2::new(50.0, 0.0);
        path.stroke_born = tick;
        path.born_off = [0; crate::stage::MAX_PATH_PTS];
        path.len = 2;
        path.props = props;
        path.owner = 0;
        path.mass = 1.0;
        path
    }

    #[test]
    fn free_slot_wins_before_any_eviction() {
        let mut paths = [InkPath::EMPTY; MAX_DRAWN];
        paths[0] = settled_stroke(5, StrokeProps::PEN);
        assert_eq!(claim_stroke_slot(&paths), Some(1), "first empty slot");
    }

    #[test]
    fn full_board_evicts_the_oldest_expiring_stroke_never_a_permanent_one() {
        // NB: PEN and TETRIS presets are BOTH stroke_life -1 (permanent) today; the
        // expiring tier exists for timed-ink rows (panel stroke-life slider).
        let timed_ink = StrokeProps {
            stroke_life: 600,
            ..StrokeProps::PEN
        };
        let mut paths = [InkPath::EMPTY; MAX_DRAWN];
        for (slot, path) in paths.iter_mut().enumerate() {
            // even slots permanent (tetris), odd slots timed doodles; older = lower tick
            let props = if slot % 2 == 0 {
                StrokeProps::TETRIS
            } else {
                timed_ink
            };
            *path = settled_stroke(slot as u64, props);
        }
        // slot 0 (tick 0) is the oldest overall but PERMANENT: the oldest EXPIRING
        // stroke is slot 1 (tick 1), and that is who dies.
        assert_eq!(claim_stroke_slot(&paths), Some(1));
    }

    #[test]
    fn all_permanent_board_still_yields_a_slot_as_last_resort() {
        let mut paths = [InkPath::EMPTY; MAX_DRAWN];
        for (slot, path) in paths.iter_mut().enumerate() {
            *path = settled_stroke(100 - slot as u64, StrokeProps::TETRIS);
        }
        // all tetris: the oldest piece (highest slot index here, lowest tick) goes,
        // so the guns never dead-lock on a terrain-locked board.
        assert_eq!(claim_stroke_slot(&paths), Some(MAX_DRAWN - 1));
    }

    #[test]
    fn baked_drawing_and_traveling_strokes_are_untouchable() {
        let mut paths = [InkPath::EMPTY; MAX_DRAWN];
        for (slot, path) in paths.iter_mut().enumerate() {
            *path = settled_stroke(slot as u64, StrokeProps::PEN);
        }
        paths[0].owner = -1; // baked stage stroke
        paths[1].drawing = true; // mid-draw
        paths[2].vel = Vector2::new(60.0, 0.0); // traveling body
        assert_eq!(
            claim_stroke_slot(&paths),
            Some(3),
            "oldest EVICTABLE stroke, skipping baked/drawing/traveling"
        );
    }
}
