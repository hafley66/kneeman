# InkPath storage & rollback cost: arena, broadphase, and why NOT event-sourcing

Directed 2026-07-07 ("make it cheap as fuck to add paths ... this is retarded, worst case
every time"). This plan records the measured cost model, the decisions that fall out of it
(some are "do nothing, it's free"), and the ordered slices that actually raise the path
ceiling. Guardrail for every slice: `core/src/state_budget_tests.rs` — the pinned sizes ARE
the spec; an accidental layout change trips a test.

Cross-refs: the collision-unify side is **plans/stage-strokes-migration.md** (bake the stage
as `owner<0` strokes) and **plans/body-unify.md**; the ink rigid-body model is
**plans/ink-billiards.md**. This plan owns the STORAGE LAYOUT + rollback-cost half only.

## Decision record — do not re-litigate

Measured from the code (`net/src/lib.rs`, `core/src/lib.rs`), not estimated:

- **The wire is already event-sourced.** GGRS ships `type Input` (a few bytes/frame); each
  peer derives state locally. `state_size_bytes` (bincode, 30_186 B) is the checksum/resync
  snapshot, NOT sent per frame. The per-frame checksum is a hand-rolled FNV-1a fold over
  fields (`checksum()`, net/lib.rs:181), not a bincode serialize.
- **The per-frame savestate is `SimState.clone()` = a ~26 KB memcpy**, kept in a ring of ~8
  frames (rollback window). Cost: `26 KB × 8 × 60fps = 12.5 MB/s`; memcpy runs ~10 GB/s, so
  **≈12 µs/frame = 0.07% of a 16.6 ms frame.** The copy is not a bottleneck.
- Crossover where the copy starts to matter: ~10_000 paths (`3.8 MB × 8 × 60 = 1.8 GB/s`).
  The O(N²) billiard hits `10⁸` pairs/frame long before that. **The billiard is the scaling
  wall, not the copy.**

Therefore:

- **DO NOT** switch paths to `Arc`/COW/persistent structures, and **DO NOT** event-source the
  geometry (checkpoint + replay). Both add machinery (alloc-order determinism, event log,
  O(frames×changes) restore) to eliminate a 12 µs cost that a diff would make *slower* at the
  one thing rollback needs — random-access O(1) restore to any of the 8 frames. Revisit only
  if a profiler shows the memcpy, which will not happen before the billiard does.
- The real limits, all independent of the copy:
  1. `MAX_DRAWN = 48` ceiling from **worst-case reservation** (`count × MAX_PATH_PTS` nodes
     reserved, ~most empty) → **arena** (slice 4).
  2. O(N²) `resolve_ink_billiard` → **broadphase** (slice 6).
  3. `i8` slot indices (`ground_ink`, `owner`, `anchor`) cap at **127** → **i16 widen** (slice 5).

## Done (this session)

| slice | commit | effect |
|---|---|---|
| ground accessors (`grounded`/`on_ink`/`ground_owner`) | `63e841d` | names the concept; unblocks the later `ground_plat` delete |
| state-size budget test | `7916e97` | pins InkPath/SimState/wire + growth model as asserts |
| born-shrink (`born:[u64;24]` → `stroke_born:u64` + `born_off:[u16;24]`) | `d48a88c` | InkPath 520→**384**, SimState 33_152→**26_624**, wire 36_714→**30_186** |

## Slice 4 — the arena (the fix for "worst case every time")

Decouple path COUNT from node STORAGE. Paths become cheap handles into one shared node pool
sized to *aggregate* ink on screen, not `count × per-path worst case`.

### Signatures

```rust
// today (post born-shrink, 384 B): three [MAX_PATH_PTS] arrays inline per path.
// struct InkPath { pts:[Vec2;24], born_off:[u16;24], class:[SegClass;24], len:u8, ... }

// target: PathHead ~120 B (NO arrays) + one shared Node pool.
struct PathHead {
    start: u16,        // first node index into SimState.nodes ; NODE_POOL <= u16::MAX
    len: u8,           // node count (per-stroke cap MAX_PATH_PTS unchanged)
    stroke_born: u64,
    props: StrokeProps, owner: i8, drawing: bool, budget: f32,
    pos: Vec2, vel: Vec2, percent: f32, mass: f32, shake: i64, rot: f32, omega: f32,
    anchor: i8, anchor_dir: Vec2,
}
struct Node { pt: Vec2, born_off: u16, class: SegClass }   // ~12 B

struct SimState {
    // ...
    paths: [PathHead; MAX_DRAWN],   // handles
    nodes: [Node; NODE_POOL],       // shared arena
    free:  FreeSpans,               // deterministic span allocator (see below)
}

// reads route through the head; world_pt is still the only world accessor.
impl PathHead {
    fn node(&self, nodes: &[Node], i: usize) -> &Node { &nodes[self.start as usize + i] }
    fn world_pt(&self, nodes: &[Node], i: usize) -> Vec2 { self.node(nodes,i).pt + self.pos }
    fn node_born(&self, nodes: &[Node], i: usize) -> u64 { self.stroke_born + self.node(nodes,i).born_off as u64 }
}
```

### Pseudo-code (allocation)

```
// push a node onto a growing (drawing) stroke:
//   if head.len == 0: alloc a span of MAX_PATH_PTS from `free` (first-fit by slab index,
//     NEVER by heap address — allocation order must be identical on every peer).
//   nodes[head.start + head.len] = Node{pt, born_off, class}; head.len += 1.
// finalize: optionally shrink the span to head.len, return the tail to `free`.
// destroy (expiry / eviction / blast): return [start, start+len) to `free`, head = EMPTY.
// pool-full: same policy as today's slot-full (board.rs::claim_stroke_slot evicts the
//   oldest owner>=0 stroke) — evict oldest player stroke to reclaim its span; baked
//   owner<0 strokes are never evicted.
```

### Instance lifetimes / determinism

- `nodes` + `free` live in `SimState`, roll back and checksum like everything else.
- **Uniqueness**: every live node index is inside exactly one `PathHead`'s `[start, start+len)`;
  `free` covers the complement. The allocator must be a pure function of state (fixed slab
  order / first-fit over slab indices), so two peers stepping the same inputs produce the
  same `start` for the same stroke. No `HashMap`, no address-derived ordering.
- Positional bincode: `nodes`/`free` are new END fields; `paths` changes element type
  (`InkPath` → `PathHead`) which is a wire break — bump nothing external, both peers run the
  same binary; re-pin the budget test.

### Sizing

`NODE_POOL` = realistic peak simultaneous nodes, not `MAX_DRAWN × MAX_PATH_PTS` (=1152 today,
mostly empty). Start ~640 (measure real peak in a heavy playtest first, then pin). Pool-full is
handled (evict), so undersizing degrades gracefully, it doesn't corrupt.

### What it buys (from the budget test's `projected_state_mem`)

| | today (arrays) | arena |
|---|---|---|
| cost to add one path slot | 384 B | **~120 B** |
| a 2-point line costs | full 384 B | 120 + 2×12 = 144 B |
| `MAX_DRAWN` 48→256 | +98 KB | +18 KB handles + fixed pool |

### Budget-test contract for this slice
`INKPATH`/`PathHead` pin → ~120; `nodes` pool pinned; add a `path_head_is_a_handle` test
(`size_of::<PathHead>() < size_of pre-arena InkPath / 3`); re-measure SIMSTATE_MEM/WIRE_BYTES.

### Ratchet note
`stage/mod.rs` is at cap 1480 (`.dl/lint-file-budget.dl`). Budget a sibling-module extraction
(e.g. `stage/arena.rs` for the pool + allocator) FIRST — do not grow `stage/mod.rs`.

### Alternative weighed (and rejected as the primary)
Just lowering `MAX_PATH_PTS` (24→N) is cheaper but keeps the worst-case-per-path model and
still reserves `count × N`. Fine as a stopgap; the arena is the structural fix. Keep the
per-stroke cap `MAX_PATH_PTS` as the span size even under the arena (bounds a single stroke).

## Slice 5 — i16 slot indices + bump MAX_DRAWN

Widen `ground_ink: i8` (fighter.rs:29), `owner: i8`, `anchor: i8` → `i16` (and the checksum
fold at net/lib.rs:208-209 casts). Cheap once paths are handles. Then bump `MAX_DRAWN` to the
target; the `ground_owner()` accessor (slice 1) already isolates the read side.

## Slice 6 — broadphase the billiard

`resolve_ink_billiard` (stage/mod.rs:1046) is `for i in 0..N { for j in i+1..N }` = N(N-1)/2.
Replace the all-pairs scan with a spatial hash / uniform grid over TRAVELING bodies only
(still/baked strokes are immovable and don't seed pairs). This is the actual enabler for path
count past ~100. Independent of storage; pair it with slice 5's bump.

## Slice 7 — stage-is-ink keystone

Bake the stage rects as `owner<0` strokes and collapse `SurfOwner::Platform` + the
`ground_plat`/`ground_ink` twin. Rides on the arena (baked strokes are just more handles) and
the accessors (slice 1). Owned by **plans/stage-strokes-migration.md** — this plan's slices
4-5 are its prerequisites.

## Changelog (newest first)

- 2026-07-07 (directed: Chris) — plan created. Decision record: copy is free (~12 µs/frame),
  wire already event-sourced; reject COW/event-sourcing; fix reservation (arena) + N² billiard
  + i8 cap instead. Slices 1-3 landed (`63e841d`, `7916e97`, `d48a88c`): accessors, budget
  test, born-shrink (InkPath 520→384, SimState 26_624). Companion artifact: the netcode-ring
  explainer (8-frame savestate ring visual).
