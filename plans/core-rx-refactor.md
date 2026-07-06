# Pure-core rx refactor: slices, act vocabularies, macro kit

Large refactor plan (2026-07-05), grounded in a same-day code inventory. Everything in
this plan lands in `rust-sim/core`; shell and net only consume. The design target is
the rxjs/redux-toolkit shape the codebase already half-implements: `scan` pipelines of
ZST slices, action vocabularies as the priced surface, macros to kill the ceremony.
Each stage is written twice: pseudo-rxjs (the model) and projected Rust (the code).

Companions: `plans/step-slices.md` (the Slice trait design, landed as `core/src/slice.rs`),
`plans/rust-signals-kit.md` (paths/sigtree/routed kit, S0-S9), `plans/rsx-egui-integration.md`
(view layer). This plan is the core-side execution order that makes those three converge.

## COMPLETE (2026-07-06): rows 1-10 all landed on main, green

Rows 1-10 of §12 are done and committed to main, each green, checksums bit-identical, SyncTest
4p deterministic, `dl --check` clean. Rows 1-7 (merged as `dfe3d1d`): `18b7afe` `7b0f4b6`
(1-2, macros+Phase A), `0e5e580` (3, FighterSlice), `8b7cb65` (4, Each+Fsm), `af2c6cb`
(5, meter maintenance out of update_items), `6938079` (6, ItemAct channel + catch/attach),
`86f1287` (7, item strikes as ItemAct::Strike). Rows 8-9 (rails + codegen): `59f11f1`
(items→0 HARD ZERO via relocation — `wear.rs`→`fighters/`, `attach_badge`→`acts.rs`; no
allowlist), `a46b008` (slice-zst/acts-priced-surface/solid-both-directions rails;
`teleport-clears-ground` deliberately skipped, no real violator), `30b464f` (item registry
codegen, round-tripped). Row 10 (break-even): `fa0a7c5` (Tune path surface via dl-codegen,
112→117 leaves), `0a1d3e1` (Zoom combinator + RNG consumer), `001b0ab` (recompute hoist:
`tunes`/`np` now 1×, was 4×/6×). Rows 11-12 (shell/kit) are out of core scope, follow their
own plans. The recompute smell flagged in the eval is closed (row-10 commit 3). dl-codegen S4
proven twice (items registry + tune paths). NOTE: the Zoom static-lens and the runtime
`TunePath` prism are DIFFERENT focusing mechanisms (see `plans/move-language.md` §9).

Two deviations from the sketches below, pinned so they are not re-derived:
- **`Each` landed 3-param, not 2.** Actual: `Each<Inner, Provider, const N>` with
  `trait EachCx<Inner, const N>: Copy { fn live; fn idle; fn event(slot); fn slot_cx(slot) }`
  where `slot_cx` returns `Inner::Context<'_>` borrowing `&self`. The §3 2-param sketch could
  not thread the GAT context. `Slice for Each`: `State=[Inner::State;N], Event=(),
  Output=[Inner::Output;N], Effect=Inner::Effect`, bound `Inner::Output: Copy`.
- **`items-no-fighter-mut` does NOT reach 0 from Phase C alone.** Residual fighter-writes
  under `items/`: `attach_badge` (shared with `pickup_item`, which is the Actuate phase, out
  of Phase C scope) and `wear::arm`/`wear::tick` (fighter-owned timers physically located in
  items/). To hit 0: move `wear.rs` to a fighter module and route `pickup_item`'s attach
  through the ItemAct channel too. Decision for row 8: push to 0 (those two moves) vs
  allowlist the residual. Also: `ItemAct::AttachBadge` needed a `+arm:u8` field, and
  `ItemAct::Strike` could not reuse `Swing` (it borrows `&Hitbox`) so it carries an owned
  `Hitbox` + a `StrikeFollow{None,ArmHits,Fx}` tail; strikes apply immediately (not batched)
  because `combat::strike` sets hitstun the same-pass catch gate reads.

## 0. Ground truth (inventoried 2026-07-05)

### The step pipeline (lib.rs:186-332)

| lib.rs | phase | mutation shape |
|---|---|---|
| 188 | tick increment | `n.tick` |
| 192 | `stage::fixtures::drive_mover` | `&mut SimState` |
| 197-198 | per-fighter `tunes` array, `maybe_spawn_item` | `&mut SimState` |
| 204 | `steer_from_riders` (helm, pre-FSM) | `&mut SimState` |
| 209 | `let paths = n.paths` ink snapshot | copy |
| 216-227 | `zone` resolve + `bodies` hurtbox snapshot | copies |
| 228-242 | **Fsm**: `acts[p] = reduce_next_state(...)` per fighter | `&mut Fighter` each |
| 244-246 | **Actuate**: `apply_act(&mut n, p, acts[p], &tunes[p])` | `&mut SimState` |
| 247-274 | melee-strikes-ink | `&mut SimState` |
| 275-283 | `resolve_clank` unordered pairs | `pair_mut` |
| 284-296 | **Combat**: `resolve_combat` ordered pairs | `pair_mut` |
| 299-316 | `item_strikes`, `resolve_grab`, `booster_blast` | `&mut SimState` |
| 318 | **Items**: `update_items(&mut n, t)` | `&mut SimState` |
| 319-330 | ink: `integrate_ink`, billiard, `repin_mounted`, `ink_hits_*`, prune, `update_paths` | `&mut SimState` |

Acts are already a fixed Copy array: `let mut acts = [Act::None; MAX_PLAYERS]` (lib.rs:228),
filled in port order `for p in 0..np`, applied in a second port-order loop. The two-loop
discipline (all FSMs before any actuation) is comment-enforced today.

### The fighter FSM is already slice-shaped (za_warudo.rs:97-105)

```rust
pub(crate) fn reduce_next_state(
    f: &mut Fighter,
    items: &[Item; MAX_ITEMS],
    paths: &[InkPath; MAX_DRAWN],
    foes: &[Option<(Vector2, f32)>; MAX_PLAYERS],
    i: &InputFrame,
    t: &Tune,
    zone: Option<ZoneRect>,
) -> Act
```

- `foes` is a by-value copy of the frame-start `bodies` snapshot with the self slot
  set to `None` (lib.rs:231-232): cross-entity reads enter as projections.
- za_warudo.rs contains zero `&mut SimState`; all mutation is per-Fighter. Cross-entity
  writes leave as the returned `Act` descriptor.
- `Reads::derive` (za_warudo.rs:78) already reifies the intent-lane props struct from
  step-slices.md's "intent lanes" section.
- za_warudo.rs imports nothing from acts.rs and nothing from fx.rs.

### slice.rs is landed and unconsumed

`Slice` trait + `Never` + `Then` + `MapEffect` (core/src/slice.rs:12-83). The only impls
are the two test ZSTs in the same file. Production adoption count: 0. This plan is the
adoption.

### update_items holds the one violation (item.rs:740-941)

`update_items(n: &mut SimState, t: &Tune)`. Fighter writes inside it, in three clusters
plus combat strikes:

| cluster | sites | fields |
|---|---|---|
| meter maintenance | item.rs:751-756 (incl. `wear::tick` -> items/wear.rs:40) | `ac_gas`, `badges`, `badge_gas[..]` |
| catch resolution | item.rs:816-818 | `holding`, `pickup_hold`, `catch_win` |
| badge attach | item.rs:932-934 + items/behavior.rs:223-229 | `arm`, `arm_cd`, `qb_cd`, `badges`, `ac_gas` |
| strikes | item.rs:640-663 (`apply_item_throw_hit`), item.rs:1023-1052 (`explode`), behavior.rs dispatch hooks | via `combat::strike` |

item.rs constructs zero `Act` values; the intent channel out of items does not exist yet.

### items/ is the file-per-slice precedent

17 files. Dispatch is a sealed trait + hand-written match registry:
`items/behavior.rs:108` (`trait ItemBehavior`), `spec_for` (behavior.rs:184),
`dispatch_tick` (behavior.rs:206). Adding a kind = new file + two match arms + enum row.
The match arms are the manual registration this plan automates (section 8).

### Shell context (read-only for this plan)

`MenuCtx` already passes `&Mutable<SimState>/<Tune>/<[i64;2]>/<NetDebug>/<Identity>`
(router.rs:243-247). The rsx-egui lab (labs 1-7, all green) renders dioxus-rsx grammar
with compile-time CSS into egui and reads `Mutable<T>` per frame (lab 7). The view layer
is a subscriber waiting for handles; core owes it an echoed-state read surface plus a
dirty-path meta stream, and owes it nothing else.

## 1. The whole machine in pseudo-rxjs

```ts
// ---- core (this plan) ----
const step  = pipe(Tick, Fsm, Actuate, StrikeInk, Combat, Items, Ink)  // one scan body
const frame$ = input$.pipe(scan(step, spawn()))                        // 60hz, ggrs owns replay

// Fsm is an Each: one fighter slice mapped over the entity array, snapshot context
const Fsm     = each(fighters, (fighter, port) => fighterSlice(fighter, cxFor(port)))  // -> Acts
const Actuate = (state, acts) => acts.forEach((act, port) => applyAct(state, port, act))
const Items   = (state) => each(items, itemSlice)                      // -> ItemActs, then applied

// ---- kit (rust-signals-kit, consumes this plan) ----
const S = Signal(session$.pipe(switchMap(s => s.frame$)))   // the mounted root
S.fighters[0].pos.$()      // read: echoed frame, sync
S.tune.gravity.$(0.2)      // write: routed Act::Set(PathId, v) through the funnel

// ---- view (rsx-egui, consumes the kit) ----
const Hud = () => rsx`<label>{S.fighters[p].hp.$()}</label>
                      <button onclick={() => S.tune.gravity.$(0.2)}/>`  // intent dam carries it
```

redux-toolkit mapping (the ergonomics target):

| redux-toolkit | this plan |
|---|---|
| `createSlice` | `slice!` macro -> ZST + `impl Slice` + size assert (section 7) |
| `combineReducers` | `Then` chain / tuple macro: `type Step = (Tick, Fsm, ...)` |
| `createEntityAdapter` | `Each` over fixed entity arrays (section 3) |
| action creators | `Act` / `ItemAct` enum variants (the priced surface) |
| RTK listener middleware | effect sink + confirm-gated shell runner (step-slices.md step 5) |
| RTK path-addressed `state.x.y` updates | `#[derive(Paths)]` lens + `PathId` (kit S1, section 6) |

## 2. Phase A: Step as a Then chain (verbatim moves)

Pseudo-rxjs: `pipe(Tick, Fsm, Actuate, StrikeInk, Combat, Items, Ink)` replaces the
comment blocks of lib.rs:186-332; order becomes types.

### Signatures

```rust
// core/src/step.rs (new)
pub struct StepCx<'a> { pub inputs: &'a [&'a InputFrame], pub tune: &'a Tune }

pub type Acts = [Act; MAX_PLAYERS];

pub struct Tick;      // Event=(),   Output=()    lib.rs:188-227 (tick, mover, spawn, helm, snapshots)
pub struct Fsm;       // Event=(),   Output=Acts  lib.rs:228-242
pub struct Actuate;   // Event=Acts, Output=()    lib.rs:244-246
pub struct StrikeInk; // Event=(),   Output=()    lib.rs:247-283 (melee-ink + clank)
pub struct Combat;    // Event=(),   Output=()    lib.rs:284-316 (combat, item_strikes, grab, booster)
pub struct Items;     // Event=(),   Output=()    lib.rs:318
pub struct Ink;       // Event=(),   Output=()    lib.rs:319-330

pub type Step = Then<Tick, Then<Fsm, Then<Actuate,
                Then<StrikeInk, Then<Combat, Then<Items, Ink>>>>>>;
const _: () = assert!(core::mem::size_of::<Step>() == 0);
```

```rust
// pseudo-code body, one per ZST -- moved verbatim from the lib.rs block:
impl Slice for Fsm {
    type Context<'a> = StepCx<'a>; type State = SimState;
    type Event = (); type Output = Acts; type Effect = Never;
    fn reduce(st, _ev, cx, _fx) -> Acts {
        // let paths = st.paths; build zone, bodies, tunes   (moves from lib.rs:197,209,216-227)
        // let mut acts = [Act::None; MAX_PLAYERS];
        // for port in 0..np { foes = bodies; foes[port] = None;
        //   acts[port] = reduce_next_state(&mut st.fighters[port], ...); }
        // acts
    }
}
```

Snapshot placement decision: `paths`/`bodies`/`tunes` snapshots move INTO `Fsm::reduce`
as locals (they are consumed only by the FSM loop). If a later phase wants frame-start
ink, promote a `Freeze` phase with `Output = InkSnapshot` per step-slices.md payoff 2;
until then locals suffice and the surface stays small.

`step()` keeps its exact public signature; ggrs and every test are untouched:

```rust
pub fn step(s: &SimState, inputs: &[&InputFrame], t: &Tune) -> SimState {
    let mut n = *s;
    Step::reduce(&mut n, (), StepCx { inputs, tune: t }, &mut |e: Never| match e {});
    n
}
```

Gate: full core suite + SyncTest session, `size_of::<Step>() == 0`. Pure refactor, one commit.

## 3. Phase B: Each + FighterSlice (the character becomes a pluggable unit)

Pseudo-rxjs:

```ts
const Fsm = Each(FighterSlice)          // state: Fighter[N] zoomed out of SimState
// snapshot semantics: every fighter sees frame-start foes; emits one Act; port order
// is an implementation detail of the OUTPUT application, invisible during reduction
```

### Signatures

```rust
// core/src/slice.rs additions

/// Indexed zoom over a fixed entity array: run Inner once per live slot against a
/// per-slot event and context, collect Inner::Output into a fixed array.
/// Snapshot vs live is decided by what Cx carries: a Copy snapshot array = simultaneous;
/// re-derived per slot = port priority. The choice is visible in the Context type, PER PHASE.
pub struct Each<Inner, const N: usize>(PhantomData<Inner>);

pub trait EachCx<'a, Inner: Slice, const N: usize>: Copy {
    fn live(&self) -> usize;                          // np
    fn event(&self, slot: usize) -> Inner::Event;     // inputs[slot]
    fn cx(&self, slot: usize) -> Inner::Context<'a>;  // foes with self slot None'd, per-port tune
}

impl<Inner, const N: usize> Slice for Each<Inner, N>
where Inner: Slice {
    type State = [Inner::State; N];
    type Event = ();                       // events come through Context (they are per-slot)
    type Output = [Inner::Output; N];      // Acts when Inner = FighterSlice
    type Effect = Inner::Effect;
    // reduce: for slot in 0..cx.live() {
    //   out[slot] = Inner::reduce(&mut st[slot], cx.event(slot), cx.cx(slot), fx); }
}
```

```rust
// core/src/za_warudo.rs (or fighters/mod.rs when the folder lands)
pub struct FighterCx<'a> {
    pub items: &'a [Item; MAX_ITEMS],
    pub paths: &'a [InkPath; MAX_DRAWN],
    pub foes: &'a [Option<(Vector2, f32)>; MAX_PLAYERS],  // self slot already None
    pub tune: &'a Tune,                                    // per-port row from tunes
    pub zone: Option<ZoneRect>,
}

pub struct FighterSlice;
impl Slice for FighterSlice {
    type Context<'a> = FighterCx<'a>;
    type State = Fighter;
    type Event = InputFrame;
    type Output = Act;
    type Effect = Never;
    fn reduce(st, ev, cx, _fx) -> Act {
        reduce_next_state(st, cx.items, cx.paths, cx.foes, &ev, cx.tune, cx.zone)  // body verbatim
    }
}
```

The `Fsm` ZST from Phase A becomes a thin adapter: build the snapshots, then run
`Each<FighterSlice, MAX_PLAYERS>` against a `FsmEachCx` holding them. `reduce_next_state`
stays a free fn; only its call site changes.

Per-phase iteration semantics, recorded as the decision Each makes explicit:

| phase | semantics | why |
|---|---|---|
| Fsm | snapshot (simultaneous) | already true: `bodies` copy, foes self-None |
| Combat | live, ordered pairs (port priority) | `pair_mut` mutation mid-pass is the mechanic |
| Items | snapshot reads, descriptor writes | becomes true in Phase C |

Gate: checksums identical over a recorded-input corpus; suite + SyncTest green.

## 4. Phase C: ItemAct (items stop writing fighters)

Pseudo-rxjs:

```ts
const Items = pipe(
  Each(ItemSlice),          // per-item tick: physics, gas, behavior hooks -> ItemAct[]
  ApplyItemActs,            // the ONE place item intents become fighter effects
)
// meter maintenance (ac_gas drain, wear::tick) moves upstream into FighterSlice:
// it reads and writes only the fighter itself
```

### Signatures

```rust
// core/src/items/act.rs (new)
/// What an item tick may do to a fighter, as a descriptor. Mirrors Act: the item
/// slice decides WHAT purely; apply carries it out on the shared arrays.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum ItemAct {
    None,
    Caught { fighter: i8, item: i8 },              // item.rs:816-818 writes move here
    AttachBadge { fighter: i8, badge: Badge },     // behavior.rs:223-229 + item.rs:932-934
    Strike { fighter: i8, swing: Swing, from: Vector2 },  // apply_item_throw_hit / explode / hooks
}

/// Bounded Copy batch, fx-ring style: fixed array + count, overwrite refused (drop + debug_assert).
pub struct ItemActs { pub slots: [ItemAct; MAX_ITEM_ACTS], pub len: u8 }
```

```rust
// item.rs reshaped:
pub struct ItemSlice;   // State = [Item; MAX_ITEMS] via Each, Output = ItemActs
pub struct ApplyItemActs; // State = SimState, Event = ItemActs, Output = ()
// pseudo-code: for act in acts { match act {
//   Caught{..}      => { fighter.holding = ..; fighter.pickup_hold = true; fighter.catch_win = 0; }
//   AttachBadge{..} => { badges |= ..; ac_gas = AC_GAS_FRAMES; wear::arm(..); arm_cd = 0; qb_cd = 0; }
//   Strike{..}      => combat::strike(&mut n.fighters[fi], ..),
// }}
```

Moves, in dependency order:
1. Meter maintenance (item.rs:751-756) into `reduce_next_state`'s existing per-fighter
   scan. It reads `badges`/`hitlag` and writes `ac_gas`/`badge_gas`/`badges`, all on the
   fighter itself. `wear::tick` is called from exactly one site today; the move is total.
2. Catch resolution and badge attach become `ItemAct` variants; the writes relocate to
   `ApplyItemActs`.
3. Strikes from items (`apply_item_throw_hit`, `explode`, behavior hook strikes) become
   `ItemAct::Strike`. `explode`'s multi-fighter blast emits one act per struck fighter.
   Falloff math stays in item.rs; only the write crosses the channel.

After this phase, files under `items/` need `Fighter` only as a read (and eventually
lose even that: the behavior hooks take a projection). That wall is rail-enforced
(section 8) because the type system cannot see module boundaries.

Gate per move: `cargo test -p smash_core` (wings_wear, item_hurt, items_land,
tetris_drop suites cover all three clusters); checksums identical on the corpus.

## 5. Phase D: Actuate as a slice, Acts as the Output channel

Already 90% true: Acts is a fixed Copy array produced by Fsm and consumed by a loop.
`Actuate` (Phase A) formalizes it: `Event = Acts`, body = the lib.rs:244-246 loop over
`apply_act` (acts.rs:9). The type-level payoff from step-slices.md lands here: composing
Actuate before Fsm is ill-typed because only Fsm produces `Acts`.

Pseudo-rxjs: `Fsm -> Actuate` is `map(fsm).pipe(withLatestFrom(state), tap(apply))`
collapsed into the scan; in the slice world it is just `Then<Fsm, Actuate>`.

## 6. Phase E: Zoom + Paths convergence (one lens, two consumers)

Pseudo-rxjs:

```ts
// the SAME path literal serves the read tree and the write routing:
S.tune.gravity          // sigtree node (kit S2): selector + action-creator fused
Zoom(tune.gravity, GravitySlice)   // reduce-side: run a slice against a sub-state
dispatch(Set(TunePath.Gravity, 0.2))  // routed write: one generic reducer arm
```

### Signatures

```rust
// generated by #[derive(Paths)] (kit S1) or the sprefa track (kit S4):
pub struct tune_paths::gravity;   // ZST lens
pub trait Lens<Outer, Inner>: Copy {
    fn get(outer: &Outer) -> &Inner;
    fn get_mut(outer: &mut Outer) -> &mut Inner;
}
pub enum TunePath { Gravity, /* ... every leaf, serde-able */ }

// core/src/slice.rs addition:
/// Run Inner against a sub-state selected by a static lens. The kit's paths derive
/// and this combinator consume the same generated ZST: one derive, two surfaces.
pub struct Zoom<LensZ, Inner>(PhantomData<(LensZ, Inner)>);
impl<LensZ, Inner, Outer> Slice for Zoom<LensZ, Inner>
where Inner: Slice, LensZ: Lens<Outer, Inner::State> {
    type State = Outer;
    // reduce: Inner::reduce(LensZ::get_mut(st), ev, cx, fx)
}
```

The generic reducer arm for routed writes (kit S3) is itself a slice:
`PathWrites { Event = Act::Set(PathId, Value) | Act::Txn(..), Output = () }`, one match
arm calling the generated `PathId::set`. This is where the SetX-per-field slog dies.

Sequencing note: `#[derive(Paths)]` on `Tune` (flat, all-Copy) is kit S1 and can land
independently of Phases A-D. Zoom lands with its first real consumer to avoid an
unconsumed combinator (the slice.rs precedent: landed unconsumed is a smell this plan
is currently fixing).

## 7. The macro layer (killing the drudgery)

Ceremony inventory per hand-written slice today: ZST decl + 5 associated types + a
reduce signature with the GAT-carrying sink = ~12 lines before the body. The macro
target is 3.

```rust
// core/src/slice.rs (macro_rules!, no proc-macro dep in core)

// 1. Tuple-Then: type Step = (Tick, Fsm, Actuate, StrikeInk, Combat, Items, Ink);
//    macro impls Slice for tuples 2..=8 by folding Then, keeping the adjacent
//    Output=Event constraint so misordering still fails to compile.
slice_tuple_impls!(2..=8);

// 2. createSlice equivalent:
slice! {
    /// Fsm: run every fighter's FSM against frame-start snapshots.
    pub Fsm for SimState {
        context: StepCx<'a>, event: (), output: Acts,          // effect omitted = Never
        reduce(state, _ev, cx, _fx) { /* body */ }
    }
}
// expands to: pub struct Fsm; impl Slice for Fsm { ..types.. fn reduce {..} }
// plus: const _: () = assert!(size_of::<Fsm>() == 0);
```

| macro | replaces | track |
|---|---|---|
| `slice_tuple_impls!` | nested `Then<..>` spelling | macro_rules, in slice.rs |
| `slice!` | ZST + impl + size assert ceremony | macro_rules, in slice.rs |
| `#[derive(Paths)]` | lens ZSTs + PathId enum + set arms | proc-macro crate `paths` (kit S1) |
| sprefa codegen | the same paths file + items/fighters registries | `dl` programs + `--check` staleness rail (kit S4) |

Rule: macro_rules stays in core (zero deps); proc-macros live in the `paths` crate so
core's compile time is untouched until a slice opts in. The S4 comparison (proc-macro
vs generated checked-in file) already exists in the kit plan; this plan adds the items/
registry as a second codegen consumer (section 8).

## 8. .dl rails: the walls the type system cannot hold

The type system enforces phase order (Output=Event chaining), purity (`Effect = Never`),
and state reach (`&mut Fighter` vs `&mut SimState` in signatures). It cannot see module
boundaries, file layout, or registry completeness. Those are datalog's job; the repo
already runs 7 rails via `dl --check` pre-commit.

| rail (new) | rule | ratchet |
|---|---|---|
| `items-no-fighter-mut.dl` | no `&mut Fighter` and no `n.fighters[..] =` writes in `core/src/items/*` | allowlist today's 4 clusters, shrink to 0 across Phase C, then drop the allowlist |
| `fighter-mut-confine.dl` | `&mut Fighter` params confined to fighter-slice files (za_warudo.rs, fighter.rs, physics.rs, body/, combat.rs, acts.rs apply site) | seeded from the inventory; new files must join the list explicitly |
| `registry-staleness.dl` | every `core/src/items/<kind>.rs` has arms in `behavior.rs::{spec_for, dispatch_tick}`; diag names the missing arm | pairs with codegen: when dl GENERATES the registry, the rail checks the generated file is fresh (kit S4 pattern) |
| `slice-zst.dl` | every file containing `impl Slice for` also contains a `size_of` const assert | keeps the "compositions are types" property when `slice!` is bypassed |
| `acts-priced-surface.dl` | new `Act`/`ItemAct` variants require a same-commit edit to the vocabulary doc header | makes "new variant = design conversation" mechanical instead of remembered |

Auto-registration end state (the "file in a folder is ready to go" ask): a `dl` program
walks `items/` (later `fighters/`), emits the registry match arms as a checked-in
generated file, and the staleness rail turns a forgotten regen into a blocked commit.
Adding an item kind becomes: write the file, run the just target, done. Interactions
still resolve above, in the vocabulary and the pipeline order file, which stay
hand-written on purpose.

Rails from the hull-bug task (97d11f5), as reported by its agent:

| rail (new) | rule | note |
|---|---|---|
| `surface-color-confine.dl` | `SegClass`-keyed `Color` literals only under `shell/src/kneeman/` (render.rs + mod.rs:1240-1242 today) | keeps yellow=Ledge / purple=Wall / blue=Floor a single-site convention |
| `oneway-pair-test.dl` | any `SideGate::OneWay {` construction in `core/src/**` requires a test asserting BOTH a pass direction and a block direction (the hull_gate_tests escape/blocked pair) | one-way bugs are direction sign bugs; the pair is the only honest gate |
| `teleport-clears-ground.dl` | functions writing a discontinuous `pos` (grab latch, tech, station pin) must clear `ground_plat`/`ground_ink` or call `set_ground` in the same block | would have caught the latent wall-tech bug behind the pre-existing `synctest_runs_deterministic` failure (body/mod.rs:617 debug_assert) |

## 9. rsx-egui fold-in (the subscriber side, for the horizon)

Core owes the view exactly two surfaces, both already specced:
- echoed state reads: `Mutable<SimState>` today, sigtree handles after kit S2. rsx lab 7
  already proves the read pattern (`handle.get()` inside `egui_rsx!`, external
  signal -> repaint wiring).
- routed writes: the intent dam (router.rs) carries `Act::Set(PathId, v)` intents
  instead of bespoke variants where the write is 1-1 (kit S5). The dam pattern itself
  survives unchanged; egui still cannot poke Godot mid-draw.

Pilot order stays as rsx-egui-integration.md ranks it: About screen (proves the path
dep + cdylib), then widget-gap lab work, then charss grid (first real port, resolves
the theme mismatch), debug panel last. The charss and debug ports are the two big
consumers of `#[derive(Paths)]` handles: every slider row collapses to
`<Slider path={S.tune.gravity} />` once the paths derive and the sigtree handles exist.
Dependency edge: kit S1+S2 before pilot C; Phases A-E here have no shell dependency
and proceed in parallel.

## 10. Instance lifetimes

- Slice impls, Then, Each, Zoom, MapEffect, tuple compositions: ZSTs, stateless,
  'static. Values never exist; only the types do.
- `StepCx` / `FighterCx` / `EachCx`: borrowed for one reduce call, built on the stack
  by the enclosing phase, dead at its return.
- Snapshots (`paths`, `bodies`, `tunes`): Copy locals inside `Fsm::reduce`, one frame.
- `Acts` / `ItemActs`: Copy fixed arrays, born in one phase's Output, consumed as the
  next phase's Event, dead inside `step`. They never touch SimState.
- Effects (when any sim phase gains them, step-slices step 5): born in a slice, moved
  through the sink, owned by the shell runner's buffer, executed on frame confirmation
  or dropped on rollback. They never enter State.
- Generated lens ZSTs / PathId values: lenses are types; PathId values are Copy data
  riding in Acts and the meta stream.

## 11. Storage layout, reads/writes, uniqueness

- SimState layout: unchanged through every phase. Checksums: unchanged (Phases A/B/D
  are bit-identical refactors; C's write relocations are order-preserving within a tick
  and gated on corpus checksums). Schema: no bump. ggrs: untouched, still calls `step`.
- Reads: each phase reads SimState through `&mut` sequentially; cross-entity reads
  inside Each go through the Copy snapshot in Context, so slot iteration order cannot
  leak into results for snapshot phases.
- Writes: Fsm writes only `st.fighters[slot]` per slot; Actuate/ApplyItemActs are the
  unique sites where descriptor batches become cross-entity writes; Combat keeps its
  live ordered-pair mutation as a documented per-phase choice.
- Uniqueness: one `Step` type per sim; one `Acts` array per tick (stack); one `ItemActs`
  batch per tick; one registry file per entity folder (generated); one vocabulary enum
  per channel (`Act`, `ItemAct`). No global registries, no dyn, no interior mutability.

## 12. Sequencing (each row: gates green, one commit)

| # | commit | gate |
|---|---|---|
| 1 | `slice_tuple_impls!` + `slice!` macros in slice.rs, tests | core suite |
| 2 | Phase A: step.rs ZSTs, bodies moved verbatim, `Step` chain, lib.rs:186-332 dissolves | suite + SyncTest + size asserts |
| 3 | Phase B1: `FighterCx` + `FighterSlice` (call-site change only) | suite |
| 4 | Phase B2: `Each` + `Fsm` rebuilt on it; per-phase semantics table recorded in step.rs docs | corpus checksums identical |
| 5 | Phase C1: meter maintenance out of update_items into the fighter scan | wings_wear + item suites |
| 6 | Phase C2: `ItemAct` + `ApplyItemActs`; catch + attach relocate | item suites + corpus |
| 7 | Phase C3: item strikes as `ItemAct::Strike` | item_hurt + corpus |
| 8 | rails: `items-no-fighter-mut` + `fighter-mut-confine` allowlists shrink to final | `dl --check` |
| 9 | `registry-staleness.dl` + dl codegen for items/ registry | `dl --check` + just target |
| 10 | Phase E: Tune paths via dl-codegen (superseding `#[derive(Paths)]`) + `Zoom` with its first consumer + the recompute hoist | dl --check + kit S1 exit tests + SyncTest |
| 11 | kit S2/S3 (sigtree, routed) -- per rust-signals-kit.md | kit exits |
| 12 | shell: charss/debug rsx ports over handles (kit S5 + rsx pilot C) | Godot run + web export cycle |

Rows 1-9 are pure core and self-contained. Row 10 starts the kit convergence. Rows
11-12 leave core and follow their own plans; they are listed to pin the dependency
edges only.

## 13. Open questions (carried, with owners)

- Each's Event channel: `()` with per-slot events in Context (as specced) vs
  `[Inner::Event; N]` as the Event. Decide when writing Each; Context-carried keeps
  Then-compatibility since Event stays `()`.
- Value repr for path actions: kit S0 decision (generated enum vs canon bytes vs both).
- Does Router become a slice (Event = Intent, Effect = ShellFx via MapEffect) or stay
  the runner: decide at kit S5, evidence from Lobby's fit.
- Lobby migration: keep `&mut Vec<Effect>` or move to the sink closure: decide when
  Lobby joins the trait (step-slices step 3).
- Where per-character folders land (`fighters/` mirroring `items/`): after Phase B
  proves FighterSlice; ties to per-character kits backlog.

## 14. Coordination protocol (subagents, skills, rails)

- Every delegated sim task ends its report with a "Backprop suggestions" section:
  (a) skill/agent-definition deltas (smash-sim-mechanic skill, sim-mechanic agent)
  as suggestions to the coordinator, never direct edits; (b) invariants the task
  relied on that a `.dl` rail could hold, with a rule sketch.
- Accepted skill deltas propagate via the i:backprop agent to the skill source at
  `~/projects/claude-research/skills/` (the plugin cache is a symlink).
- Accepted rule sketches become rails in `.dl/` here, following the ratchet pattern
  in section 8: allowlist current reality, shrink with each commit, drop the
  allowlist when the wall is real.

## 15. Row status changelog (newest first)

- **2026-07-06, row 10 commit 3 (recompute hoist).** The phase split (rows 2/4) left
  `tunes: [Tune; MAX_PLAYERS]` rebuilt via `core::array::from_fn(|p| t.for_char(n.fighters
  [p].char_id))` in four phases (`Fsm`, `Actuate`, `StrikeInk`, `Combat`) and `np` rebuilt
  in six (`Tick`, `Fsm`, `Actuate`, `StrikeInk`, `Combat`, `Ink`) -- the old inline `step()`
  computed each once. Both now live on `StepCx`, computed ONCE in `step()` from the
  frame-start state `s` before the pipeline runs: confirmed `char_id` and `active` are
  untouched by every phase within a tick (the only writer of `char_id` is spawn/respawn,
  which preserves it, per step.rs's pre-existing doc; no phase in `Tick..Ink` touches
  `active`), so a snapshot taken before `Tick` even runs is bit-identical to what each
  phase would have recomputed for itself -- confirmed, did not stop.
  Trap found live: `StepCx.tunes` as `[Tune; MAX_PLAYERS]` BY VALUE (the plan's literal
  suggestion, "Copy, riding by reference or value as fits") compiles clean but overflows
  the stack -- `Tune` is ~19KB (`AttackData`/`ItemConfig`/`Roster` nested fields), so the
  4-wide array is ~76KB, and `StepCx` (now ~76KB) gets copied at that size through every
  level of the `Then` chain's nested `A::reduce`/`B::reduce` calls (6 levels for 7 phases);
  an unoptimized debug build doesn't collapse `#[inline(always)]` into one frame the way
  release does, and `mover_tests::mover_pos_is_pure_and_two_runs_from_one_snapshot_agree`
  (100 sequential `step()` calls) hit a real `SIGABRT` stack overflow under `cargo test`'s
  default per-test thread stack. Fixed by carrying `tunes: &'a [Tune; MAX_PLAYERS]` instead
  -- `step()` builds the array once in its own frame, every phase borrows it, `StepCx`
  stays a handful of pointers regardless of pipeline depth. Also removed the now-dead
  `let inputs = cx.inputs;` locals in `Actuate`/`StrikeInk` (unused once `np` no longer
  derives from `inputs.len()` there).
  Gate: 4p SyncTest green (`synctest_runs_deterministic_for_4_players`), plus the existing
  golden/roundtrip determinism suite (`simstate_bincode_roundtrip_resumes_identically`,
  `fixture_survives_serialize_roundtrip_and_replays_identically`,
  `replay_is_deterministic_across_runs`, `pure_replay_matches_the_ggrs_handler`) all green
  -- no corpus checksum moved. Final recompute count: `tunes` 1x (in `step()`), `np` 1x (in
  `step()`). `dl --check` exit 0; `cargo test -p smash_core -p smash_net` green (294 core
  tests) except the pre-existing single-player `synctest_runs_deterministic` wall-tech
  failure at `body/mod.rs:667`, reproduced byte-identical on clean main before this row and
  untouched by it (this commit never writes to `body/mod.rs` or `physics.rs`).

- **2026-07-06, row 10 commit 2 (Zoom + its first real consumer).** `Zoom<LensZ, Inner,
  Outer>` lands in `slice.rs`, mirroring the `Each`/`Then` doc + test shape. Section 6's
  sketch (`Zoom<LensZ, Inner>`, two type params) does not compile as written -- `Outer`
  only appears in the `where LensZ: Lens<Outer, ..>` bound, not in the struct itself, so
  rustc rejects it as unconstrained (E0207); `Zoom` needed a third type parameter
  (`PhantomData<(LensZ, Inner, Outer)>`), same reason `Each` already carries three
  (`Inner, Provider, const N`). The `Lens<Outer, Inner>` trait lands exactly as sketched
  (associated functions, no `self` -- lens types are ZSTs). Unit test
  `zoom_reduces_over_the_focused_field_and_is_zero_sized` reuses the existing `AddOne`
  fixture against a two-field `Pair` struct, proving the sibling field stays untouched
  (the lens actually confines the write) and the size assert holds.
  First real consumer: NOT the sketched TunePath-routed write -- `TunePath::set` already
  takes `&mut Tune` directly (it has no need to Zoom INTO Tune), and Zoom's `LensZ` is a
  compile-time-static single field, which doesn't fit dispatching across a runtime
  `TunePath` enum's 117 arms; using Zoom there would just mean 117 hand-written arms
  picking a lens, strictly more code than the existing `TunePath::set` match. Picked the
  "simpler existing sub-reducer" escape hatch instead: `SimState.rng`'s LCG step
  (`item.rs`'s `next_rng(state: &mut u64)`, already the honest minimal sub-state
  function -- pure, already isolated to `&mut u64`, already called from three real
  sites). Reshaped as `NextRng: Slice<State = u64>`, focused onto `SimState` via a hand-
  written `RngLens: Lens<SimState, u64>` (the `SimState` fields aren't a `dl`-elected
  struct, so no generated lens exists for it the way `tune_paths::lens::*` exists for
  `Tune` -- both are the same `Lens` shape regardless), composed as
  `Zoom<RngLens, NextRng, SimState>`. All three original `next_rng(&mut n.rng)` call
  sites (two in `item.rs`, one in `items/ac_core.rs`, found via a crate-wide grep after
  the first build caught the second file) now go through a `roll_rng(n: &mut SimState)`
  wrapper instead, so the composition is load-bearing, not a parallel unused path.
  Extracted the whole Zoom/Lens/LCG bundle into a new `core/src/rng.rs` (not left in
  `item.rs`, which the addition would have pushed to 1129 lines against its pinned R5
  budget cap of 1120 in `.dl/lint-file-budget.dl`) -- `rng.rs` also dodges an unrelated
  `.dl/slice-zst.dl` regex gotcha found live: `size_of::<Zoom<RngLens, NextRng,
  SimState>>() == 0` has two consecutive closing `>` at the end (the inner `Zoom<...>`'s
  own close, then the outer `size_of::<...>`'s), and the rail's `size_of::<[^>]*>` regex
  stops at the FIRST `>`, so it never matches through a directly-nested generic --
  worked around with a named alias (`type ZoomRng = Zoom<..>;` then
  `size_of::<ZoomRng>()`, no nested brackets) rather than special-casing the rail.
  `dl --check` exit 0, full `cargo test -p smash_core -p smash_net` green (294 core
  tests, including the new Zoom unit test and the three `rng.rs`-routed sites exercised
  by the existing item-spawn/AcCore-attach suites), 4p SyncTest green (rng's call sites
  run inside `step()`). The pre-existing single-player `synctest_runs_deterministic`
  wall-tech failure is untouched (this commit never goes near body/mod.rs or physics.rs).

- **2026-07-06, row 10 commit 1 (Tune paths via dl-codegen).** Section 6/8's "Paths"
  surface lands as the `dl`-generated track, NOT `#[derive(Paths)]` -- the plan text's
  "derive" is superseded: `dl` reads source + the type graph rather than expanding a
  macro, and the comment-marker election (`// sprefa:paths` on `struct Tune`) can later
  carry per-field policy tags a derive can't. A prototype of this exact codegen already
  existed in an unmerged worktree spike (`5c99bb4`, branched before the ship rows and
  rows 1-9), so this row PORTED that spike's two `.dl` files onto main -- reconciled to
  the row-9 on-main gen/staleness convention (`.dl/gen-items-registry.dl` +
  `.dl/registry-staleness.dl`), most visibly the staleness rail's rename from the spike's
  `lint-tune-paths-stale.dl` to `tune-paths-staleness.dl` (dropping the legacy `lint-`
  prefix rows 8-9 already moved away from) -- and then REGENERATED
  `core/src/tune_paths.rs` fresh against current main's `Tune` rather than reusing the
  spike's baked (and stale) file. The regen picked up all 5 ship-appended ledge fields
  (`ledge_ceil`/`ledge_reach_down`/`ledge_reach_x`/`ledge_lip_bite`/`ledge_min_len`) that
  postdate the spike's branch point: leaf count went 112 (spike, stale) -> 117 (current
  main), confirmed by grepping the generated file for all 5 new `TunePath` variants
  post-regen. `just regen-tune-paths` wires the regen command (mirrors
  `regen-items-registry`). `mod tune_paths;` in lib.rs + the `sprefa:paths` marker in
  tune.rs are each a 1-line addition, matching the spike's own footprint. Canary-verified
  live: hand-dropped the `LedgeCeil` variant -> `.dl/tune-paths-staleness.dl` fired
  (`dl --check` exit 2, diag `tune-paths-staleness`) -> restoring the generated file (or
  rerunning `just regen-tune-paths`) returned `dl --check` to exit 0; regen is convergent
  (byte-identical output on a second run). Gotcha: the first `dl .dl/gen-tune-paths.dl`
  run under the live daemon was a silent no-op (no `[gen] wrote ...` line, file
  unchanged) -- `--no-daemon` picked up the new `.dl` + target file and wrote it
  correctly, another instance of the skill's "stale sprefa daemon" trap, just short of
  a SIGKILL this time. Full suite green (`cargo test -p smash_core -p smash_net`); the
  pre-existing single-player `synctest_runs_deterministic` wall-tech failure
  (`body/mod.rs:667`) reproduces byte-identical on clean main (re-verified this row via
  `git stash`) and is untouched -- this commit does not go near body/, physics.rs, or any
  determinism-relevant file.

- **2026-07-06, row 9 completion (item registry codegen).** The auto-registration end
  state section 8 named ("a `dl` program walks `items/`, emits the registry match arms
  as a checked-in generated file, the staleness rail turns a forgotten regen into a
  blocked commit") landed for `spec_for`/`dispatch_tick`, same gen-sink + staleness-rail
  shape as `rust-signals-kit.md` S4's `gen-tune-paths.dl`/`lint-tune-paths-stale.dl` lab
  (read as the working template, per the task brief). New file
  `core/src/items/registry_gen.rs` holds both dispatch matches between
  `// sprefa:gen <region>`/`// sprefa:end` markers; `behavior.rs` re-exports them
  (`pub(crate) use super::registry_gen::{dispatch_tick, spec_for};`) so every existing
  `behavior::spec_for`/`behavior::dispatch_tick` call site (item.rs) is untouched.
  `.dl/gen-items-registry.dl` derives arms from every `impl ItemBehavior for
  <Variant>Kind` block under `core/src/items/*.rs`: the `<Variant>Kind` -> `ItemKind::
  <Variant>` mapping is a hard, exceptionless naming convention (verified against all 14
  kinds before relying on it) via `strip_suffix(kind, "Kind")`; `on_tick`-override
  membership (which kinds get a `dispatch_tick` arm vs falling through the hand-written
  trailing wildcard) needed the impl block's own line SPAN (via `sg`, not just its start
  line) to correctly separate two kinds sharing one file (`bomb.rs`'s BobGun/Bomb,
  `laser_gun.rs`'s LaserGun/LaserBolt) -- a same-file, different-kind `on_tick` would
  false-positive on a start-line-only test. `.dl/registry-staleness.dl` independently
  re-derives the same expected set and diffs it against what the generated file actually
  declares (four drift signals: impl-with-no-arm, arm-with-no-impl, each in both
  directions for the tick set). Round-trip confirmed clean, not lossy: first regen
  reordered the 14 `spec_for` arms to canonical (alphabetical-by-variant) order -- a
  one-time, behavior-inert cosmetic diff (Rust match-arm order never affects an
  exhaustive enum match) -- and reproduced the exact 5-kind `dispatch_tick` set
  (AcCore/Bomb/LaserBolt/PlasmaBall/Rocket) the hand-written version already had, byte-
  for-byte on the second run (convergent). Canary-verified twice: dropped an arm by hand
  -> `registry-staleness` fired -> `just regen-items-registry` fixed it and `dl --check`
  returned to exit 0. `just regen-items-registry` wires the regen command. Full suite +
  4-player SyncTest green throughout; the pre-existing single-player
  `synctest_runs_deterministic` wall-tech failure is unrelated and untouched.

- **2026-07-06, row 9 partial (structural guard rails).** Three of the four section 8
  rails landed, each verified live (a temporary canary edit made it fire, then reverted)
  and each PASSES on current main (they codify existing invariants, not new ones):
  `.dl/slice-zst.dl` (every file composing a Slice -- hand-written `impl Slice for` or
  the `slice!`/`slice_tuple_impls!` macros -- carries a `size_of::<..>() == 0` assert
  somewhere in it; today's four files, fighters.rs/slice.rs/acts.rs/step.rs, all already
  do); `.dl/acts-priced-surface.dl` (a changed line inside the `Act`/`ItemAct` enum body
  requires a changed `//!` header line in the same file/commit -- enum span located via
  `sg` structural match, since `type_entity`/`type_edge` turned out to carry NO per-
  variant line numbers for Rust enums, checked live before committing to the approach);
  `.dl/solid-both-directions.dl` (the hull-solid-wall guard in `body/mod.rs` --
  `self.owner < 0 && self.props.solid` -- must resolve `SideGate::Solid` on the very next
  line, not regress to `SideGate::OneWay`; guards the ship row-2 fix specifically,
  `oneway-pair-test`'s general OneWay-construction rule is untouched).
  **`.dl/teleport-clears-ground.dl` is SKIPPED, not authored** -- reported here instead of
  silently dropped, per the task's own escape hatch. Investigation (moves/throw.rs's
  dive-latch pin, station.rs's `occupy`/`stationed_step`, za_warudo.rs's wall-tech branch
  in `hitstun_slide`) found: the grab-latch pin already clears `ground_plat`/`ground_ink`
  inline (compliant); the station pin is DELIBERATELY exempt -- it keeps
  `ground_ink == SHIP_SLOT` so `booster_blast`'s seated-pilot exclusion keeps working
  (confirmed via `ship_tests.rs`; clearing it would REGRESS an already-fixed bug, not fix
  one); the wall-tech branch's `pos` write (`n.pos.x = w.x`) is a continuous wall-clamp
  shared with the non-tech bounce path a few lines below, not a discontinuous teleport,
  and its enclosing function (`hitstun_slide`) already contains an unrelated
  `set_ground` call for the FLOOR-tech branch further down -- a function-level span join
  would call wall-tech "compliant" by accident (false negative), while the real
  invariant this rail wants is BRANCH-level ("the write and the clear are in the same
  `if`"), which is outside what `sg`/`match`'s syntactic matching or `type_edge`'s
  non-control-flow graph can express without a hand-maintained per-branch line list that
  would just be a comment with extra steps. Did not touch the pre-existing
  `synctest_runs_deterministic` wall-tech `debug_assert` failure (confirmed byte-
  identical to clean main both before and after this row's edits) -- its actual trigger
  is not statically attributable to one of the three named call sites from inspection
  alone. Row 9's registry-staleness.dl + item-registry codegen (dl codegen kit S4
  pattern) landed separately -- see the entry above.

- **2026-07-06, row 8 (items→0 + the two fighter-mut rails).** The section 0 deviation
  note's "does NOT reach 0" residual is closed: `items/wear.rs` moved to
  `core/src/fighters/wear.rs` (fighter-owned badge-timer state, called from
  `fighters::tick_badge_meters`), and `items/behavior.rs::attach_badge` moved to
  `acts.rs` (the Actuate apply site, already `apply_item_act`'s home). Both were pure
  relocations -- same call sites, same tick, no behavior change; `pickup_item` (item.rs,
  root-level, out of `items/`) and `ItemAct::AttachBadge` (acts.rs) both now call the
  same `acts::attach_badge`. `.dl/items-no-fighter-mut.dl` lands as a HARD ZERO (no
  allowlist relation): no `&mut Fighter` param, no `fighters[..]` write, anywhere under
  `core/src/items/*.rs`. `.dl/fighter-mut-confine.dl` seeds its allowlist from the
  post-move inventory (za_warudo.rs, fighter.rs, fighters.rs, fighters/wear.rs,
  physics.rs, combat.rs, lib.rs, station.rs, ac_tests.rs, body/{mod,solid_ink}.rs,
  moves/{special,throw}.rs) so a future file gaining `&mut Fighter` must join the list
  explicitly. Gotcha found authoring the pair: `dl --check` unions same-named `rel`
  heads across every `.dl/*.dl` file, so the two rails' relations are prefixed
  `items_`/`confine_` to avoid a repeat of the collision that first made
  `fighter_mut_param` leak scope between them (see both files' headers).
