# Open-source extraction: the kind stack for godot-rust netplay

Goal: package what this repo already proved so a godot-rust dev can build THEIR game on it —
their physics, their items, their maps — and get deterministic state, rollback netplay, and a
deployable server without reading our game's source. Everything works WITHOUT netplay first;
netplay is an add-on layer, never a requirement.

Supersedes nothing; this is the umbrella over the existing sibling plans:
sim-as-library.md, netplay-as-crate.md, reducer-trait.md, router-as-crate.md,
controls-as-crate.md, single-process-server.md.

## The layering (each layer usable alone)

```
redux            Store = scan(reducer) + subject. Zero deps. SHIPPED (rust-sim/redux).
  ▲
rollback         ggrs adapter as a store enhancer: a SHORTFORM BUFFER — a bounded
                 speculative window scanning the same pure reducer over predicted
                 inputs. Confirmed frames leave it exactly once, as commit actions
                 dispatched into a downstream (world) store. smash_net is already
                 generic over `RollbackSim`; this renames the seam in redux terms
                 and splits the generic half out (netplay-as-crate.md steps 1-5).
  ▲
smash-game       SimState reducer + world reducer + all game content (moves, items,
                 ink, stages). The flagship example, not the library.
  ▲
shell            godot gdext / egui: subscribes to stores, samples input, renders.
server kit       one musl binary (signaling+static+push, single-process-server.md)
                 + coturn config + deploy scripts. Engine-agnostic.
```

## What is deliberately NOT a seam

- **Items and physics.** No plugin traits, no integrator hooks. Their reuse mechanism is
  purity: the game's reducer is a plain function over plain data, so someone who wants a
  different physics engine writes their own reducer body and keeps every layer above and
  below. Designing trait seams here is how frameworks rot (reducer-trait.md hard rule 2).
- **The FSM itself.** `CharState`/`za_warudo` are OUR game. The reusable artifact is the
  shape (pure step, Copy state, data-table moves) plus the docs that teach it.

## Layer 1: `redux` (built)

```rust
pub struct Store<S, A> { state: S, reducer: fn(&S, &A) -> S, subs: … }
impl Store {
    fn new(reducer, initial) -> Self;
    fn state(&self) -> &S;
    fn dispatch(&mut self, a: A) -> &S;      // one scan step, then notify
    fn subscribe(&mut self, f: impl FnMut(&S) + 'static) -> Sub;  // the subject half
    fn unsubscribe(&mut self, Sub);
    fn replace_reducer(&mut self, fn(&S, &A) -> S);
}
pub fn replay<S, A>(reducer, initial, actions) -> S;  // fold the log = load = test harness
```

- `fn` pointer, not closures: the reducer captures nothing, so config rides in the action
  or state where replays can see it. This IS the determinism contract, encoded in a type.
- Subscribers get `&S` only; re-entrant dispatch is a borrow error, not a runtime check.
- No middleware / combineReducers / async: a struct-of-substates + `match` is
  combineReducers in Rust; effects are values; async lives outside.
- Publishing: name TBD (`redux` is taken on crates.io); `publish = false` until named.
  MIT OR Apache-2.0 already in the manifest.

## Layer 2: rollback = the shortform buffer

The one NEW idea beyond netplay-as-crate.md's mechanical split: state the ggrs layer in
store terms, with an explicit commit boundary into the durable world.

```rust
/// A bounded speculative window over a pure reducer. Offline it is not present at all —
/// the plain Store scans the same reducer. Online it predicts remote inputs, rolls back
/// on mispredict (re-scan from the last confirmed snapshot), and each frame that becomes
/// CONFIRMED is emitted downstream exactly once.
pub struct Shortform<S: Copy + PartialEq, I> {
    reducer: fn(&S, &Frame<I>) -> S,   // the same fn the offline store uses
    session: ggrs::P2PSession<…>,
    confirmed: u64,                    // last frame already committed downstream
}
pub struct Frame<I> { pub n: u64, pub inputs: [I; MAX_PLAYERS] }
pub enum Commit<I> { Frame(Frame<I>) }  // the world store's action vocabulary (subset)

impl Shortform {
    /// Advance one render tick: poll ggrs, re-scan on rollback, then for every newly
    /// confirmed frame call `commit` (usually `world_store.dispatch`).
    fn tick(&mut self, local: I, commit: impl FnMut(Commit<I>));
}
```

- This matches the two-tier event log already designed (docs/game-architecture/): the
  shortform window is lossy and fast; the world reducer folds only confirmed frames and
  is what persistence/replay/spectate read.
- Mechanics of the split are netplay-as-crate.md steps 1-5 (generic `RollbackSim` core
  out of smash_net; `NetInput`/checksum/synctest stay with the game). Add: the generic
  crate depends on `redux` for the downstream store type, nothing else.

## Layer 3: smash-game stays the example

- sim-as-library.md's API-curation steps still apply to `smash_core` (curated prelude,
  serde feature gate, determinism doc), but the pitch changes: smash_core is the WORKED
  EXAMPLE of a reducer the stack runs, not the product. Someone's platformer, racer, or
  board game is the same shape.
- Stage-as-data (kill FLOOR_LEFT/RIGHT/GROUND_Y/PLATFORMS consts) stays on the list —
  it is what makes the example game moddable, and in-map char switch mechanics want it.

## Server kit (the godot-rust community piece)

Target: a `server/` folder someone can point at a $5 box and have netplay in an evening.

1. Single binary: single-process-server.md as written (axum + rustls-acme on :443,
   /rtc rendezvous relay, static hosting, web-push). The signaling/ crate is the seed.
2. TURN: coturn config template + the /turn REST-mint endpoint (already built here) +
   turn-probe.js for diagnosing. Document the finding that VPN-proof relay needs
   TURNS on :443 (memory: turn-coturn-netplay) — that one paragraph saves strangers a
   week.
3. Deploy: deploy/ scripts generalized — env file for domain/creds, systemd unit,
   `just deploy` shape. No docker (replicate-on-fresh-mac rule).
4. README with the three-tier fallback story: direct p2p -> TURN relay -> (later) the
   central input relay from single-process-server.md zoom 2.

## Sequencing

1. ~~redux crate~~ (done, rust-sim/redux, 4 tests).
2. smash_net generic split + Shortform/Commit boundary (netplay-as-crate.md + above).
3. Offline shell adopts `Store<SimState, Frame<NetInput>>` so offline and online scan
   the same reducer through the same types (proves layer 1 for real).
4. Stage-as-data in smash_core.
5. Server kit folder + README.
6. Curate smash_core surface, examples/ (headless bot match; minimal egui client),
   DETERMINISM.md, dual license files, then names + first publishes.

Rule of three check (reducer-trait.md): Nav, Lobby, World, and now the sim-offline store
all sit on the same shape — the abstraction is earned.
