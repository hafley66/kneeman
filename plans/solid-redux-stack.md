# Solid+Redux stack for the sim and shell

Goal: express the sim + shell as a recognizable Solid.js + Redux/RTK analog, where the sim is a
pure reducer over serializable actions, the shell is a thin dispatcher + effect-drainer, and the
UI (egui-rsx now, Godot subtrees later) reads reactive cells. No redux-saga generators, no
rxjs-observable pipelines. State stays `Copy + serde`, deterministic, rollback-grade.

This is a plan, not committed code. Surveys current state; lays out signatures + lifetimes +
storage for each piece; ranks the implementation sequence. The menu port in this worktree
(`rsx-menu-port` branch) is the visible consumer; this architecture is the foundation it
eventually sits on.

## Current state (what's already there)

| piece | where | status |
|---|---|---|
| pure scan `step(state, inputs, tune) -> state` | `rust-sim/core/src/lib.rs` | ✅ pure, deterministic |
| `smash_redux::Store<S, A>` (scan + subject) | `rust-sim/redux/src/lib.rs:31` | ✅ written, **unused** |
| `Mutable<SimState>` (BehaviorSubject cell) | `rust-sim/shell/src/kneeman/mod.rs:110,194` | ✅ in kneeman; also Lab 7 of `labs/rsx-egui-mvp/` |
| egui-rsx reads cell per frame | `labs/rsx-egui-mvp/demo/src/lib.rs` (Lab 7) | ✅ in lab; not yet in shell |
| hand-rolled dispatch | `rust-sim/shell/src/kneeman/session.rs:305-317` (`step_local`) | ⚠️ bypasses `Store` |
| reducer-external mutation (smell) | `rust-sim/shell/src/kneeman/session.rs:322-329` (`poll_spawn_keys`) | ⚠️ not rollback-safe |
| intent-dam effects pattern | `rust-sim/shell/src/ui/menu/mod.rs` (`out: &mut Vec<Intent>`) | ✅ menu only; not sim |
| `ggrs::Config::State = SimState` | `rust-sim/net/src/lib.rs` | ✅ rollback knows the cell |

`grep -rn 'smash_redux' rust-sim/` returns nothing. The store crate is dead code today.

## Target: 4 layers

```
   ┌────────────────────────────────────────────────────────────────────────┐
   │ UI:        egui_rsx! + #[component]   (and later: godot_rsx!)          │
   │           reads Mutable<T>::get() per frame; intent closures push Msgs  │
   ├────────────────────────────────────────────────────────────────────────┤
   │ Subject:   Mutable<SimState>, Mutable<Tune>, ... (futures-signals)     │
   │           BehaviorSubject; .set() in the Store subscriber; .signal()   │
   │           wired to ctx.request_repaint() by the shell (Lab 7 pattern)  │
   ├────────────────────────────────────────────────────────────────────────┤
   │ Store:     smash_redux::Store<SimState, SimAction>                     │
   │           dispatch(Action) -> reducer(&state,&action) -> state' ->     │
   │           subscribers fire (Mutable.set + render + fx drain)           │
   ├────────────────────────────────────────────────────────────────────────┤
   │ Reducer:   sim_reducer as `fn(&SimState, &SimAction) -> SimState`      │
   │           wraps smash_core::step; owns ALL state mutation              │
   │           pushes Fx intents into state.fx_queue; never does I/O        │
   └────────────────────────────────────────────────────────────────────────┘
```

The shell is two functions: `dispatch` (one line) and `drain_fx` (a match). Everything else is
the reducer (pure) or the UI (reads cells). Saga-style orchestration is replaced by Fx values
the reducer emits and the shell interprets.

## Piece 1: `SimAction` enum + `sim_reducer`

### Signature

```rust
// smash_core/src/action.rs  (new module, re-exported from lib.rs)
pub enum SimAction {
    Tick { p0: InputFrame, p1: InputFrame },
    SpawnItem { kind: ItemKind, tool: Tool, stroke: Stroke },
    SetTune(Tune),
    Reset,
}

pub fn sim_reducer(s: &SimState, a: &SimAction) -> SimState;
```

### Pseudo-body

```rust
pub fn sim_reducer(s: &SimState, a: &SimAction) -> SimState {
    // The reducer owns ALL mutation. Tune lives in state (not a side channel) so the reducer
    // is the only thing that reads/writes it. Rollback replays the action log; tune changes
    // appear in the log too, so rollback stays consistent across tune edits (caveat below).
    match a {
        SimAction::Tick { p0, p1 } => step(s, &[*p0, *p1], &s.tune),
        SimAction::SpawnItem { kind, tool, stroke } => {
            let mut n = s.clone();
            spawn_kind(&mut n, *kind, *tool, *stroke, &n.tune);
            n
        }
        SimAction::SetTune(t) => {
            let mut n = s.clone();
            n.tune = t.clone();
            n
        }
        SimAction::Reset => SimState::spawn(),
    }
}
```

### Storage layout

- `SimAction` is the wire type for replays + netcode. `#[derive(Copy, Clone, serde::Serialize,
  serde::Deserialize)]`. `InputFrame`, `Tune`, `ItemKind/Tool/Stroke` already impl these.
- `sim_reducer` is a `fn` pointer (per `redux/src/lib.rs:33`'s determinism contract: no
  closures, no captures). Config rides in `SimState` or `SimAction`, never the closure env.

### Sequence of reads/writes

1. Shell samples input (`session.rs:298-301` `sample_input`).
2. Shell calls `store.dispatch(SimAction::Tick { p0, p1 })`.
3. `sim_reducer` reads `s` + `a`, returns `s'`.
4. `Store::dispatch` (`redux/src/lib.rs:56-62`) sets `state = s'`, fires subscribers.
5. Subscribers do their thing (Piece 2 + Piece 3).

### Uniqueness conditions

- The reducer is the ONLY writer of `SimState`. Anything outside it (`poll_spawn_keys`,
  `tune.set(...)` from egui sliders) becomes a `SimAction`. This is the bug-fix for
  `session.rs:322-329` being rollback-unsafe (it mutates state after `step`).
- One `Store<SimState, SimAction>` instance per game session (`kneeman` instance). Not
  per-frame, not per-player.

### Rollback caveat (existing, surfaced)

`SetTune` mid-match desyncs rollback: peer A's tuned `step` produces a different state than peer
B's. Already true today (the menu's `Intent::SetZoneMode` writes `Mutable<Tune>` directly).
Two fixes, pick later:
- (a) Tune is part of the negotiable match config; locked at match start. Editable in the menu
  only while offline. Simple, matches how fighting games actually ship.
- (b) `SetTune` actions are folded into the rollback action log + checksummed. Heavier; only
  worth it if mid-match tuning becomes a real feature.

## Piece 2: `Store → Mutable` bridge

### Signature

```rust
// rust-sim/shell/src/kneeman/mod.rs (existing fields change role)
pub struct KneeMan {
    store: smash_redux::Store<SimState, SimAction>,  // source of truth (was: state cell)
    state: Mutable<SimState>,                         // BehaviorSubject for the UI
    tune:  Mutable<Tune>,                              // UI-owned; reads back via SetTune action
    // ... existing fields unchanged
}
```

### Pseudo-body of the wiring (in `KneeMan::boot` or equivalent)

```rust
// One-time setup, runs once at fighter spawn.
let mut store = smash_redux::Store::new(sim_reducer, SimState::spawn());
let state_cell = Mutable::new(SimState::spawn());
// Store -> BehaviorSubject. Clone is the cost of doing this without borrow entanglement;
// SimState is already Clone (it's stored in ggrs + checksummed + netcode-resumed by value).
let state_for_sub = state_cell.clone();
store.subscribe(move |s| state_for_sub.set(s.clone()));
// ctx.request_repaint() wiring happens here too, same pattern as Lab 7:
let ctx_for_sub = ui_ctx.clone();
state_cell.signal().for_each(move |_| { ctx_for_sub.request_repaint(); async {} });
```

### Lifetimes

- `Store` owns `SimState`. Lives as long as `KneeMan` (one per fighter instance; freed when the
  scene tree tears the node down).
- `Mutable<SimState>` is `Clone` (inner `Rc<RefCell<...>>`); the cell outlives any single
  subscriber because subscribers hold a clone, not a borrow.
- The subscribe closure captures `state_for_sub` by move; the closure itself is `Box<dyn FnMut>`
  inside `Store::subs` (`redux/src/lib.rs:34`).

### What `step_local` collapses to

```rust
// session.rs:305-317 becomes:
pub(super) fn step_local(&mut self) {
    let frame = Self::sample_input(self.state.get().tick);
    let p2 = crate::controls::poll_p2();
    self.last_aim = sim::Vector2::new(frame.cx, frame.cy);
    self.store.dispatch(SimAction::Tick { p0: frame, p1: p2 });
    // subscriber did state_cell.set(state'); Mutable's signal triggers repaint; render_fighters
    // runs in the subscriber (or here, reading state_cell.get() post-dispatch).
    let next = self.state.get();
    self.base_mut().set_position(gv(next.fighters[0].pos));
    self.render_fighters(&next);
    self.update_camera();
    self.update_touch();
    self.drain_fx(&mut next.clone());   // Piece 3
    self.base_mut().queue_redraw();
}
```

`poll_spawn_keys` becomes a dispatch:

```rust
// was: poll_spawn_keys(&mut next), mutating state post-step.
// now: dispatch a SpawnItem action, which the reducer handles.
for i in crate::controls::number_key_edges(&mut self.spawn_prev) {
    if let Some(card) = sim::MENU_ITEMS.get(i) {
        self.store.dispatch(SimAction::SpawnItem {
            kind: card.kind, tool: card.tool, stroke: card.stroke,
        });
    }
}
```

Rollback now sees the spawn in the action log; deterministic across peers.

## Piece 3: `Fx` as values (the saga replacement)

### Signature

```rust
// smash_core/src/fx.rs (new) or in lib.rs
#[derive(Copy, Clone, Default, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum Fx {
    #[default]
    None,
    Sfx(SfxId),                          // play sound
    Particle { kind: u16, pos: Vec2 },   // spawn particle burst
    CamShake(f32),                       // screen shake magnitude
    Toast(StringId),                     // transient UI message
}

// Extend SimState (FOLD into smash_net::checksum or peers desync):
pub struct SimState {
    // ... existing fields
    pub fx_queue: [Fx; MAX_FX],   // ring buffer; MAX_FX = 32 or 64
    pub fx_head: u8,              // next write slot; wraps mod MAX_FX
}
```

### Pseudo-body of the queue push (reducer side)

```rust
// smash_core/src/step.rs or wherever hits are resolved
fn push_fx(s: &mut SimState, fx: Fx) {
    let idx = s.fx_head as usize % MAX_FX;
    s.fx_queue[idx] = fx;
    s.fx_head = s.fx_head.wrapping_add(1);
}
```

The reducer pushes Fx values where it currently has shell callbacks (hit landed -> Sfx,
explosion -> Particle). The reducer is still pure; it's just appending to a buffer.

### Pseudo-body of the drain (shell side)

```rust
// session.rs (after dispatch)
fn drain_fx(&mut self, s: &mut SimState) {
    for fx in s.fx_queue.iter_mut() {
        match *fx {
            Fx::None => {}
            Fx::Sfx(id) => self.audio.play(id),
            Fx::Particle { kind, pos } => self.spawn_particle(kind, pos),
            Fx::CamShake(mag) => self.camera.shake(mag),
            Fx::Toast(id) => self.toasts.show(id),
        }
        *fx = Fx::None;   // drain
    }
}
```

### Why this replaces redux-saga

Sagas are generators that `yield` effect descriptors (`put`, `call`, `takeEvery`); a scheduler
interprets them, enabling cancel/race/debounce. The fighter's per-frame effects have none of
those lifecycles — a sound plays, a particle spawns, a camera shakes for N frames. Mapping those
to a flat `Fx` enum + a shell `match` covers the same ground without generator scheduling, and
keeps everything `Copy + serde`. Cancels/races already live where they belong: in `ggrs`'s
deterministic frame window for netcode, and in the sim's own state machine for hitstun/etc.

### Storage layout

- `fx_queue: [Fx; MAX_FX]` is a fixed-size ring (no alloc; `SimState` stays `Copy`). `MAX_FX`
  sized by the max simultaneous distinct effect bursts in a single frame (32 covers a 4-player
  super; 64 is paranoid).
- `fx_head: u8` wraps; we never read it during drain (drain walks the whole array, sets
  `Fx::None`). It's the write cursor only.
- **Fold `fx_queue` AND `fx_head` into `smash_net::checksum`** (AGENTS.md rule: every new
  `SimState` field folds in or peers desync). Same for `sim_reducer` adding fields.

## Piece 4 (DEFERRED): `godot_rsx!` for declarative Node2D subtrees

egui-rsx works because egui is **immediate mode**. Godot's scene tree is **retained**. Different
macro shape:

```rust
// sketch only -- NOT for this architecture pass. Defer until the menu port proves rsx-in-shell.
let fighter = godot_rsx! {
    Node2D { name: "Fighter", position: spawn,
        Sprite2D { texture: frog_tex, centered: true }
        Area2D { name: "Hurtbox",
            CollisionShape2D { shape: capsule }
        }
    }
};
fighter.base.set_position(gv(next.pos));    // updates stay imperative (Solid-style)
```

`godot_rsx!` would build the subtree ONCE at spawn, return a struct of handles, and never
re-diff. Closer to Solid.js's compiled templates (DOM-once + fine-grained effects) than to
React's per-render reconcile. Not needed for the Solid+Redux core; revisit after the menu port
ships and rsx-in-shell has proven itself.

## What this plan explicitly does NOT include

- **No redux-saga generators.** Fx-as-values + shell match is the saga replacement.
- **No rxjs-observable operator pipelines.** Per AGENTS.md: "Rx style lives only on the edges."
  `Mutable::signal()` is the only observable used; it drives `ctx.request_repaint()` and
  nothing else. Operators live in `futures::Stream` on the edges (netcode, telemetry) if
  needed, never in the sim or UI.
- **No `combineReducers`.** Rust `match` over `SimAction` IS the combinator. `smash_core::step`
  has its own internal decomposition; it doesn't need a framework.
- **No middleware.** Logging / persistence / devtools sit OUTSIDE the store: a `Store::subscribe`
  callback that snapshots state to disk or pushes it to a debug UDP port. The store stays a
  literal `scan(reducer)` + subject (per `redux/src/lib.rs:1-24`).
- **No godot_rsx! in this pass.** Deferred per Piece 4.

## Implementation sequence

Ranked by foundation-first, smallest-blast-radius-first.

| step | scope | risk | touch |
|---|---|---|---|
| 1 | `SimAction` enum + `sim_reducer` in `smash_core` | low | new module, no existing code broken |
| 2 | Fold `poll_spawn_keys` into `SimAction::SpawnItem` dispatch path | low | `session.rs:322-329` |
| 3 | Wire `KneeMan` to `Store<SimState, SimAction>`. `Mutable<SimState>` becomes a subscriber, not source of truth | medium | `kneeman/mod.rs:110`, `kneeman/session.rs:305-317` |
| 4 | Add `Fx` enum + `fx_queue` to `SimState`; **fold into checksum** | medium | `core/src/lib.rs`, `net/src/lib.rs::checksum` |
| 5 | Push Fx values from `step` (hit landed -> Sfx, etc.); drain in shell post-dispatch | medium | `core/src/step.rs` (or wherever), `session.rs` |
| 6 | Re-evaluate: `SetTune` rollback story (lock-at-match-start vs fold-into-log) | design | menu + net |
| 7 | (Much later, post-menu-port) `godot_rsx!` macro for declarative scene construction | high | new crate |

Steps 1-3 are the Solid+Redux core: a real reducer + store wiring + the existing Mutable as a
subject. Steps 4-5 are the Fx pattern (saga replacement). Step 6 is the existing tune-desync
caveat surfaced as a decision. Step 7 is a separate macro project.

## Cross-references

- `redux/src/lib.rs` -- the unused store. Read the crate docs (lines 1-24) for the
  "literal redux, no middleware, no thunks" philosophy this plan inherits.
- `labs/rsx-egui-mvp/demo/src/lib.rs::view_reactive` (Lab 7) -- the immediate-mode reactivity
  pattern: `Mutable::get()` inside `egui_rsx!`, `.set()` between frames. The shell's
  `Mutable<SimState>` already follows this; Piece 2 makes the Store the writer instead of
  `session.rs::step_local`.
- `plans/rsx-egui-integration.md` -- the menu port. The port will benefit from this architecture
  (the menu's `out: &mut Vec<Intent>` is exactly the Fx pattern; once the sim has it too, the
  shell has one consistent effect-drain shape for both).
- `AGENTS.md` "Architecture (the FRP model, realized)" -- the existing Mutable<SimState> +
  Mutable<Tune> wiring. This plan formalizes the missing Store layer above it.
- `AGENTS.md` "intent architecture + new moves + grab button" (2026-06-29 entry) -- the existing
  `Act::Fire/Drop/Pickup` enum for item intents. Same pattern as `Fx`; if `Fx` lands, consider
  merging the two (Act = per-fighter intents the FSM emits, Fx = global effects the reducer
  emits -- they're different granularities, but the mechanism is the same).
