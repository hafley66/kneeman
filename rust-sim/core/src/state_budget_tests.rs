//! State-size budget: the rollback state's byte cost, pinned so growth is caught the frame
//! it happens, not discovered in a profiler months later.
//!
//! Two costs, both paid per path:
//!   - IN-MEMORY (`size_of`): ggrs savestates `SimState` (it's `Copy`) up to ~8x/frame during
//!     rollback. Every byte here is copied on every savestate.
//!   - WIRE (`state_size_bytes`, bincode fixint LE): the net checksum + resume-snapshot cost.
//!     Larger than in-memory because bincode widens each enum discriminant to 4 bytes.
//!
//! The `paths[MAX_DRAWN]` array is ~69% of the whole state (down from ~75% pre-shrink: shrinking
//! `InkPath` shrinks its own share too, since the non-path "rest" of the state is fixed), so "make
//! it cheap to add paths" is really "shrink `InkPath` and/or bound the N^2 billiard pass". This
//! file encodes the growth model those decisions ride on as executable asserts, not prose
//! estimates. When a pinned number changes DELIBERATELY, update the const AND the changelog note;
//! an ACCIDENTAL change trips here.

#[cfg(test)]
mod state_budget {
    use crate::stage::{InkPath, MAX_DRAWN, MAX_PATH_PTS};
    use crate::{state_size_bytes, Fighter, SimState, Vector2};
    use core::mem::size_of;

    // ── pinned sizes (measured 2026-07-07, native x86_64/arm64; no pointer-width fields in the
    //    state, so these are identical on wasm32) -- re-measured after the born[] -> stroke_born +
    //    born_off[] shrink (was InkPath=520, SimState=33_152, wire=36_714) ──
    const INKPATH_MEM: usize = 384;
    const FIGHTER_MEM: usize = 408;
    const SIMSTATE_MEM: usize = 26_624;
    const WIRE_BYTES: u64 = 30_186;

    #[test]
    fn pinned_sizes_hold() {
        assert_eq!(
            size_of::<InkPath>(),
            INKPATH_MEM,
            "InkPath size changed. Each byte costs MAX_DRAWN({MAX_DRAWN}) x ~8 savestates/frame. \
             If deliberate, re-pin INKPATH_MEM and note the SimState delta."
        );
        assert_eq!(size_of::<Fighter>(), FIGHTER_MEM, "Fighter size changed (x MAX_PLAYERS).");
        assert_eq!(size_of::<SimState>(), SIMSTATE_MEM, "SimState size changed; re-pin deliberately.");
    }

    #[test]
    fn wire_size_is_fixed_regardless_of_active_fighters() {
        // Dormant fighter/item/path slots still encode: the wire size is CONSTANT, which is what
        // lets a peer checksum/snapshot without knowing the roster. If this drifts, the net
        // resume-snapshot and checksum both move.
        assert_eq!(state_size_bytes(&SimState::spawn()), WIRE_BYTES);
        assert_eq!(state_size_bytes(&SimState::spawn_n(4)), WIRE_BYTES);
        assert_eq!(state_size_bytes(&SimState::spawn_n(1)), WIRE_BYTES);
    }

    #[test]
    fn adding_a_path_costs_exactly_one_inkpath() {
        // No inter-element padding: the memory to add one slot is precisely one InkPath, so the
        // growth model below is exact, not approximate.
        assert_eq!(size_of::<[InkPath; MAX_DRAWN]>(), MAX_DRAWN * size_of::<InkPath>());
    }

    #[test]
    fn paths_dominate_the_state() {
        // The paths array is the large majority of the rollback state. Any ceiling decision is
        // really a decision about this one array. Threshold dropped 70 -> 65 after the born[]
        // shrink: shrinking InkPath necessarily shrinks its OWN share of the total too (the
        // non-path "rest" of SimState is fixed), so the dominant fraction fell from ~75% to ~69%
        // -- a real, expected consequence of the win, not a regression.
        let paths = MAX_DRAWN * size_of::<InkPath>();
        let pct = paths * 100 / size_of::<SimState>();
        assert!(pct >= 65, "paths are only {pct}% of state; the dominance assumption broke");
    }

    /// Unordered pair count of the `resolve_ink_billiard` double loop (`for i in 0..N, j in i+1..N`).
    /// This is O(N^2): the reason a naive MAX_DRAWN bump past ~100 needs a broadphase, not just RAM.
    fn billiard_pairs(n: usize) -> usize {
        n * (n - 1) / 2
    }

    /// Projected in-memory SimState if `InkPath` were `path_bytes` and there were `slots` of them,
    /// holding everything else constant. Lets a shrink/grow proposal be checked before it's built.
    fn projected_state_mem(slots: usize, path_bytes: usize) -> usize {
        let rest = SIMSTATE_MEM - MAX_DRAWN * INKPATH_MEM; // fighters, items, helm, fx, scalars
        rest + slots * path_bytes
    }

    #[test]
    fn growth_model_is_documented() {
        // Memory grows LINEARLY in the count; the billiard pass grows QUADRATICALLY.
        assert_eq!(billiard_pairs(MAX_DRAWN), 1128); // 48 slots -> 1128 pairs/frame
        assert_eq!(billiard_pairs(128), 8128); //  7.2x the pairs
        assert_eq!(billiard_pairs(256), 32_640); // 28.9x the pairs

        // At today's (post-shrink) InkPath size, doubling/quadrupling the ceiling costs (holding
        // InkPath fixed):
        assert_eq!(projected_state_mem(MAX_DRAWN, INKPATH_MEM), SIMSTATE_MEM); // identity check
        assert_eq!(projected_state_mem(128, INKPATH_MEM), 8_192 + 128 * 384); // 57_344 B (2.15x)
        assert_eq!(projected_state_mem(256, INKPATH_MEM), 8_192 + 256 * 384); // 106_496 B (4.00x)
    }

    #[test]
    fn born_array_is_the_prime_shrink_target() {
        // REALIZED, not projected: `born: [u64; MAX_PATH_PTS]` (per-node absolute tick, as fat as
        // the geometry itself) is GONE, replaced by one stroke-base `u64` (`stroke_born`) plus
        // per-node `[u16; MAX_PATH_PTS]` offsets (`born_off`, covers 65_535 frames ~= 18 min
        // @60fps -- well past any stroke_life). This asserts the shrink actually landed.
        let geometry = size_of::<[Vector2; MAX_PATH_PTS]>();
        assert_eq!(geometry, 192, "geometry is unaffected by the born shrink");

        let born_shrunk = size_of::<u64>() + size_of::<[u16; MAX_PATH_PTS]>();
        assert_eq!(born_shrunk, 56, "stroke_born + born_off: what the fat born[] became");

        // For scale: what born[] used to cost, and what the shrink saved per path / in total.
        let born_was = size_of::<[u64; MAX_PATH_PTS]>();
        assert_eq!(born_was, 192, "born was as fat as the geometry itself");
        let saved_per_path = born_was - born_shrunk;
        assert_eq!(saved_per_path, 136);
        assert_eq!(saved_per_path * MAX_DRAWN, 6_528); // ~20% off the pre-shrink 33_152 B state

        // The realized InkPath size, measured, not hand-computed.
        assert_eq!(size_of::<InkPath>(), 384, "InkPath 520 -> 384, REALIZED by the born shrink");
        assert_eq!(INKPATH_MEM, 384);
    }
}
