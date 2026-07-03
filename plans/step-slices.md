# Step slices: one reducer trait, monomorphized RWS

Design for making the major reducers (sim step phases, Nav, Lobby, World) instances of
ONE trait, fully monomorphized, every impl a ZST (2026-07-02). Supersedes the two-trait
split: reducer-trait.md's `Reduce` becomes an instantiation of this trait, and the sim
joins it instead of staying outside.

Amends reducer-trait.md boundary #1 ("leave the sim out"). That rule is right about
wrapping step() AS A WHOLE (ggrs is its store/replay). It is wrong about the inside:
step()'s phases are already a pipeline held together by comment blocks, and the pure/
effectful distinction dissolves once effects are inert descriptors.

## The argument (why one trait, at all)

A reducer is `(state, event) -> (state, effects)` where effects are DATA: lazy,
inert, descriptor-shaped (effect-JSX). The runner of effects is stateful/impure and
lives in the shell. Under that definition the pure sim reducer is the degenerate
instantiation, and Rust makes degeneracy free:

- `enum Never {}` is uninhabited. A phase with `Effect = Never` has a sink that can never
  be called; monomorphization strips the channel entirely. `Vec<Never>` cannot
  allocate because push is unreachable.
- So the sim pays literally zero (codegen-identical) for living on the same trait as
  the effectful FSMs.

The shape is the RWS monad, uncurried into Rust:
reader = env (inputs + tune), writer = effects (effect descriptors), state = the folded
struct. Composition is Kleisli on the value channel.

## 1. Type signatures

```rust
// core/src/slice.rs (trait + combinators; no deps, ~80 lines)

/// One reducer / one phase. Every impl is a ZST: no fields, all state in State,
/// all config in Context tables. The whole pipeline monomorphizes to straight-line code.
pub trait Slice {
    type Context<'a>: Copy; // reader: Cx{inputs,tune} for sim phases; () for Nav/Lobby
    type State;             // folded: SimState | Nav | Lobby | World
    type Event;             // value in (THE event, for single-phase reducers)
    type Output;            // value out, consumed by the NEXT slice same-tick (Acts; often ())
    type Effect;            // writer: inert descriptors for the shell runner. Never = pure
    fn reduce(
        st: &mut Self::State,
        ev: Self::Event,
        cx: Self::Context<'_>,
        fx: &mut impl FnMut(Self::Effect),
    ) -> Self::Output;
}

/// Uninhabited effect: Effect = Never is a compile-time proof the slice is pure.
pub enum Never {}

/// Chaining: A then B, A::Output feeds B::Event. Shared State/Context/Effect.
pub struct Then<A, B>(PhantomData<(A, B)>);
impl<A, B> Slice for Then<A, B>
where
    A: Slice,
    B: for<'a> Slice<State = A::State, Context<'a> = A::Context<'a>, Event = A::Output, Effect = A::Effect>,
{
    type Context<'a> = A::Context<'a>;
    type State = A::State;
    type Event = A::Event;
    type Output = B::Output;
    type Effect = A::Effect;
    #[inline(always)]
    fn reduce(st: &mut Self::State, ev: Self::Event, cx: Self::Context<'_>,
              fx: &mut impl FnMut(Self::Effect)) -> Self::Output {
        let mid = A::reduce(st, ev, cx, fx);
        B::reduce(st, mid, cx, fx)
    }
}

/// Effect-union adapter (Elm's Cmd.map tax): lift a phase's Effect into a wider enum.
pub struct MapEffect<A, F>(PhantomData<(A, F)>);
// impl: run A with a shim sink `|c| fx(F::from(c))`; From<Never> is trivially derivable
// for any enum (uninhabited source), so silent phases lift into any pipeline for free.
```

Sim instantiation:

```rust
// core/src/step/mod.rs
pub struct Cx<'a> { pub inputs: &'a [&'a InputFrame], pub t: &'a Tune }

pub type Acts = [Act; MAX_PLAYERS];

// Phase ZSTs, bodies moved verbatim from today's step() blocks:
pub struct Tick;      // Event=(),   Output=()    tick + rng + maybe_spawn_item
pub struct Fsm;       // Event=(),   Output=Acts  reduce_next_state loop (snapshots inside)
pub struct Actuate;   // Event=Acts, Output=()    apply_act loop
pub struct StrikeInk; // Event=(),   Output=()    melee-sweeps-ink block
pub struct Combat;    // Event=(),   Output=()    resolve_combat pairs + ink_hits_fighters
pub struct Items;     // Event=(),   Output=()    update_items
pub struct Ink;       // Event=(),   Output=()    update_paths / integrate / blast / prune

pub type Step = Then<Tick, Then<Fsm, Then<Actuate,
                Then<StrikeInk, Then<Combat, Then<Items, Ink>>>>>>;
const _: () = assert!(core::mem::size_of::<Step>() == 0);

pub fn step(s: &SimState, inputs: &[&InputFrame], t: &Tune) -> SimState {
    let mut n = *s;
    Step::reduce(&mut n, (), Cx { inputs, t }, &mut |e: Never| match e {});
    n
}
```

If the Then nest reads badly: a macro impl of Slice for tuples (keeping the adjacent
Event=Output constraint) gives `type Step = (Tick, Fsm, Actuate, StrikeInk, Combat, Items, Ink);`.

Existing reducers as instantiations:

| reducer | State | Event | Output | Effect | Context |
|---|---|---|---|---|---|
| sim phase | SimState | () / Acts | Acts / () | Never (today) | Cx |
| Nav (`router.rs:100`) | Nav | NavCmd | () | NavEffect (from NavOut::Fire) | () |
| Lobby (`lobby.rs:171`) | Lobby | Event | () | Effect (already exists) | () |
| World (future) | World | WorldEvent | () | Never | () |

## What the types buy (the actual payoff)

1. Phase order becomes ill-typed to shuffle. Actuate::Event = Acts and only Fsm produces
   Acts; composing them backwards fails at compile time. Today that ordering is 8
   comment blocks ("all FSMs run BEFORE any actuation...").
2. Snapshot discipline becomes typed. A `Freeze` phase with Output = InkSnapshot forces
   phases that must see frame-start ink to demand it in their Event; the "snapshot so the
   FSM doesn't borrow" comments become signatures.
3. One test harness for every reducer: drive events, collect effects, matches!-classify
   (net/tests/lobby.rs already does this shape by hand).
4. Purity is checkable: Effect = Never is a proof, per phase, that nothing escapes.

## Rollback: the one real addendum (where Elm's analogy stops)

Elm never re-runs update speculatively; ggrs does. An effect emitted at tick N re-fires on
every rollback re-simulation of N, including frames later rolled back entirely. So the
sim's effect runner has one mandatory property the Nav/Lobby runners don't need:
CONFIRMATION-AWARENESS. Execute an effect once, only when its frame confirms. Determinism
makes this sound: re-sims of the same tick emit identical effects, so dedupe by tick.

The codebase has already hand-built this runner twice:
- `kneeman/persist.rs` persist_ink: mirrors confirmed frames only ("mispredicted
  frames must never become facts")
- `kneeman/render.rs`: bangs/puffs/flashes derived by diffing prev_state/prev_vel,
  i.e. a hand-rolled effect-deriver made rollback-safe by re-deriving from state

Endgame: sim phases emit `Vfx::Bang(pos)` / `Vfx::Puff(pos)` / `Vfx::Flash(pos)` on
the writer channel; a confirm-gated runner in the shell replaces the prev_state diff
hacks. Effects never enter SimState, never fold into the checksum, never serialize:
derived output only.

## 2. Instance lifetimes

- Slice impls, Then, MapEffect: ZSTs, 'static, stateless. Compositions are types, values
  never exist.
- Cx / Context: borrowed for one reduce call.
- Event/Output carried values: Copy fixed arrays (Acts), stack-only, die inside step.
- Effects: born in a slice, moved into the sink, owned by the runner's buffer, dead
  after execution or rollback-drop. Never stored in State.

## 3. Storage layout, reads/writes

- SimState: unchanged. Checksum: unchanged (effects excluded by construction). Schema:
  no bump. ggrs: untouched; it still calls the one step fn.
- Sink implementation per store: sim offline = shell Vec drained per frame; sim
  netplay = ring keyed by tick, drained on confirm, truncated on rollback; Nav/Lobby =
  the Vec they already use.
- Uniqueness: one Step type per sim; one Store per shell FSM. No global registries.

## 4. Sequencing (each step: gates green, one commit)

1. `slice.rs`: trait + Never + Then (+ tuple macro if wanted) + size asserts. ~80 lines.
2. Step phases with Effect = Never: move today's blocks into ZST run() bodies verbatim.
   Gate: 120 tests + SyncTest (behavior), size_of == 0 (const assert). Pure refactor.
3. Lobby onto Slice (verbatim fit), Nav via NavOut -> Effect fold. Shared test harness.
4. World reducer joins when it lands (the rule-of-three third consumer named by
   reducer-trait.md).
5. Render effects: Effect::{Bang,Puff,Flash} from Combat/Ink phases + confirm-gated runner
   in the shell; delete the prev_state/prev_vel diff blocks in kneeman/render.rs.
   Behavior change, wants its own netplay soak.

## Costs, stated

- GAT bounds on Context make Then's where-clause ugly (see above). Contained to slice.rs.
- Effect unions across phases pay the MapEffect tax when a pipeline mixes fx types.
  From<Never> lifts silent phases for free.
- Error messages degrade from "expected Acts, found ()" (good) to GAT unification
  spew when Context types diverge (bad). Keep Context uniform per pipeline.
- Runner discipline stays per-store and unshared, on purpose (reducer-trait.md
  boundary #2 survives: the generic layer collects effects, never interprets them).

## Relation to siblings

- plans/reducer-trait.md: superseded by this file's trait; its Store/harness/boundary-2
  content carries over intact. Its boundary-1 is amended as described above.
- plans/collision-seams.md: orthogonal. PunchableFace/Randall carve capability seams
  INSIDE phases; Slice carves the sequence OF phases. Below both, free fns and table
  rows, same as before.
- docs/game-architecture/event-sourcing.md: the confirm-gated fx runner is the same
  confirmed-frame bridge idea the world layer uses (two-tier log).

## Rosetta stone (React)

React quietly solved rollback-shaped problems (speculative render, abandoned work)
with the same moves ggrs forces here, so the mapping is close to mechanical.

| React | this codebase |
|---|---|
| component render fn | `Slice::reduce` |
| `useState` cells (slot array, stable call order) | `State` struct fields (fixed layout, Copy) |
| props parent -> child, same render pass | `Output -> Event` through `Then<A, B>`, same tick |
| `useContext` | `Context<'a>` (`Cx{inputs, tune}`) |
| returned JSX (description of the world) | the returned `SimState` itself |
| VDOM reconciler diffing JSX -> minimal DOM ops | shell render pass diffing SimState -> scene-tree mutations |
| `useEffect(descriptor, deps)` | `fx(Effect)` into the sink |
| effects flush at COMMIT, never during render | effects execute at frame CONFIRMATION, never during rollback re-sim |
| StrictMode double-render / Concurrent abandoning a render | ggrs re-simulating a tick / rolling a frame back |
| fiber double-buffer (current / workInProgress) | `let mut n = *s` copy-then-mutate + ggrs snapshot history |
| dispatch an action | `InputFrame` (the only re-entry into the sim) |
| redux slice `(state, action) -> state` | a `Slice` with `Effect = Never` |
| redux-loop / Elm `update -> (Model, Cmd)` | `reduce -> Output` + effect sink |
| keys for list identity | fixed arrays with stable slots (`fighters[p]`, `items[k]`, `paths[i]`) |
| memo / deps arrays | none: full recompute at 60Hz (immediate-mode, egui's bet) |
| `useEffect` cleanup fn | unnecessary: rolled-back effects are dropped PRE-execution (inert descriptors) |

The "1 return + N effects" reading of hooks is right and has a third channel nobody
names: what a parent hands children mid-render (props) is pure, synchronous, same-pass
plumbing. That seat is `Output`. JSX's seat is taken by `State`: SimState IS the VDOM,
a pure description the shell reconciles against retained nodes.

Two disanalogies to keep in view:
1. Scheduling direction. React is demand-driven (state change schedules render); the
   sim is a fixed-timestep hot loop. Deps arrays and memo have no analog and should
   not get one.
2. Effect feedback. React effects may setState, closing a loop inside the runtime.
   Slice effects must never write sim state; the loop closes through the world
   (player, network) re-entering via InputFrame, or through explicit confirmed events
   (the A4 world log). Hidden feedback channels are the thing rollback cannot forgive.

## Projection onto current code (file:line -> React role -> Slice home)

| current code | React role | post-refactor home |
|---|---|---|
| `core/src/lib.rs:510` `step()` | root component render | `Step::reduce` (the Then chain), signature unchanged |
| `core/src/lib.rs:287` `SimState` | VDOM + all useState cells | `Slice::State` for every sim slice, untouched |
| `core/src/lib.rs:486` `InputFrame` | the dispatched action | `Cx.inputs` in `Context<'a>` |
| `core/src/za_warudo.rs:22` `reduce_next_state` | child component's useReducer (per fighter) | stays a free fn inside the `Fsm` slice body |
| step()'s phase comment blocks | component tree ordering (implicit) | `Then` chain: order becomes types |
| `shell/src/kneeman/mod.rs:82` `state: Mutable<SimState>` | the store + subscribe side | unchanged (reducer-trait.md: Mutable is the cell layer) |
| `shell/src/kneeman/render.rs:116,131` render_fighters/render_fighter | reconciler commit phase (retained nodes) | unchanged; it reconciles State, never sees effects |
| `shell/src/kneeman/mod.rs:91,96,97` prev_pos/prev_state/prev_vel diffing | derive-in-reconciler pattern (compute bangs/puffs from VDOM diff) | replaced by `Vfx::{Bang,Puff,Flash}` on the effect channel (sequencing step 5) |
| `shell/src/kneeman/persist.rs:19` persist_ink (offline-only, confirmed mirror) | hand-rolled useEffect flushed at commit | an `Effect` on the World store's channel, confirm gate intact |
| `net/src/lib.rs:404` advance_frame + snapshot save/load | fiber current/workInProgress + time travel | unchanged; ggrs stays the scheduler |
| `net/src/lib.rs:552` synctest_session | StrictMode double-render | unchanged; gate for slice migration step 2 |
| `shell/src/ui/menu/router.rs:100` Nav::reduce | useReducer returning value + firing dialog | `Slice` impl, `NavOut::Fire` folded into `Effect` |
| `net/src/lobby.rs:179` Lobby::reduce | useReducer + redux-saga effect queue | `Slice` impl verbatim (`Event`/`Effect` already its names) |

Runner shapes for the Vfx step (the one new piece of shell machinery):
- offline: every frame is instantly confirmed; drain the effect Vec each tick.
- netplay: ring buffer keyed by tick; drain up to the confirmed frame, truncate the
  speculative tail on rollback. Same discipline as the world bridge (bridge.rs).

## Intent lanes as a combined reducer tree (captured 2026-07-02, not started)

The pressure that makes this real: the c-stick now has FOUR claimants written as
bespoke gates threaded through `reduce_next_state`'s open-air locals (`aims_held`,
`at_helm`, `ac_armed`, `c_deflected` — computed once, read by blocks pages apart).
Priority is encoded by if-ordering: held item > ship helm > AC arm gun > Strong/Aerial
macro. Every new interceptor (stations are next) re-touches the same function. That is
the "bespoke logic closure every time" the user is done writing.

The combineReducers shape for it:

```rust
/// Props, not floating scope: everything the intent tree reads, derived ONCE from
/// (Fighter, InputFrame, snapshots) at the top of the fighter's scan. Pure derivation,
/// Copy, no ordering hazards — the JSX props object.
pub struct Reads {
    pub c: Vector2, pub c_deflected: bool, pub c_edge: bool,
    pub aims_held: bool, pub at_helm: bool, pub ac_armed: bool,
    pub sgn: f32, pub mag: f32, pub aim: Vector2, // ... the current locals, reified
}

/// One lane claimant = one ZST Slice: reduce(&mut Fighter, &Reads) -> Option<Act>.
/// The tree is an ordered list; first Some wins the lane. Priority becomes DATA
/// (an array literal you can read), not if-nesting:
const CSTICK_LANE: /* Then-chain or slice list */ =
    [HeldItem, Helm, AcArm, SmashMacro];
```

- Answers "do we need the open-air floating scoped variables": no — they are props.
  Reify them into `Reads`, computed once, passed down. A slice declares what it reads
  by field access; nothing reaches back into scan-local scope.
- Rule-of-three status (reducer-trait.md): the c-stick lane alone has 4 claimants
  (held item / helm / AC / macro), the jump lane has 4 (walljump / coyote / AC quick
  boost / double jump), and stations will add more of each. The abstraction is earned.
- This is step-slices applied one level deeper: `Fsm` stays a slice of `step()`, and
  the INSIDE of the FSM's intent phase becomes a slice list over `Reads`. Same trait,
  `State = Fighter`, `Context = (&Reads, &Tune)`, `Effect = Never`, `Output = Option<Act>`.
- Migration is mechanical and diffable: introduce `Reads` first (pure move, zero
  behavior change, kills the floating locals), then lift gates one at a time into the
  list. Each lift keeps the whole suite green.
