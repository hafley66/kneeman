# rust-signals-kit: path-addressed signal tree over reducer-owned state

Multi-session plan (specced 2026-07-05). Goal: a Rust kit that mimics
`@hafley/signals` (path-addressed projection tree, dual sync-get/set + stream
interface, routed writes) built on existing crates, consumed first by
`rust-sim/shell` (egui + Godot) over `smash_core` + `redux`.

## Resume context (from the 2026-07-05 hafley-rxjs session)

Read this section first when picking the plan up cold; it is the session state the
sessions below assume.

### What exists in kneeman today (the four rows)

| Layer | Reducer | Write path | Read path |
|---|---|---|---|
| frame sim | `step(state, input, tune)` | input funnel (rollback owns it) | `state_cell: Mutable<SimState>` echoed per frame (kneeman/mod.rs ~194) |
| durable world | `fold(build, log)` | `WorldRuntime::append` (single funnel) | `world()` re-fold |
| menu nav | `Nav::reduce` | Intent vec drained after the egui frame | `Location` |
| ui cells | none | direct `Mutable::set` in kneeman | `Mutable::get` (MenuCells passes raw `&Mutable` refs, ui/menu/router.rs ~243) |

Three reducers of one shape (`scan`) plus a cell bag. The redux slog lives only in
the fourth row's future: formalizing tune/charsel/identity as actions makes every
action `SetX(v)` with reducer arm `s.x = v`. The kit's answer: the state shape
enumerates its own action vocabulary.

### The model, in pseudo-rxjs (what the kit implements)

```ts
const frame$   = input$.pipe(scan(step, spawn()))     // 60hz, rollback-owned
const world$   = event$.pipe(scan(fold, genesis))     // durable log
const session$ = new BehaviorSubject<Session>(local)  // which engine is mounted

const S = Signal(session$.pipe(switchMap(s => s.frame$)))  // THE singleton

S.fighters[0].pos.$()   // read: last echoed frame, always sync
S.tune.gravity.$(0.2)   // write: a ROUTED COMMAND, never a store poke
//  local session: dispatch(Set(path, v)) -> reducer -> frame$ -> echoes into S
//  net session:   rides the funnel; S updates on the CONFIRMED frame
const UI = Signal({ route, charsel, toasts, gizmos })  // locally authoritative
```

One sentence: a signal node is a selector and an action-creator fused, and which
store backs it is a switchMap upstream of the root (`SignalExt::switch`).

Two hazards decided: (1) path-writes never enter the ggrs input vocabulary
(fixed-size per frame; peers desync) — the Gated policy enforces this at the
routing layer. (2) The echo write is async under netplay, so sync read-after-write
lies for a few frames; surfaced as pending/confirmed on the meta sink (same shape
as `BgSource::Missing` in world_runtime.rs: named but not yet held).

### JS evidence the kit builds on (hafley-rxjs, measured this session)

Assumption tests: `hafley-rxjs/packages/signals/src/4_assumptions.test.ts`.
Findings + owner rulings, as they bear on the kit:

- No-dedupe (sibling write re-emitted `[1,1]`) and same-value re-emit are
  INTENTIONAL lazy-subject mode in JS. In Rust the kit inverts this: dedupe by
  `PartialEq` is the default (`dedupe_cloned`), lossy latest-value semantics on
  `.signal()`, lossless `futures::Stream` only for event-shaped things. S2 ports
  these tests with inverted expectations.
- Per-method shareReplay duplication in JS (`$.pipe` vs `$.lift` backed by separate
  chains) is a bug class the Rust design avoids by construction: one selector per
  node handle, period.
- Per-key node caching (`??=` forever) is fine for struct fields and wrong for
  collections. Agreed collection design (applies to BOTH the JS lib and this kit,
  they converge on futures-signals' model): a collection node owns ONE keyed diff
  stream (`{added, removed, changed}` per emission, ref-equality skip), key-child
  handles filter it, and an `$each()` iteration surface consumes it directly.
  This is `signal_vec`/`signal_map` (`VecDiff`/`MapDiff`) natively — S0 must audit
  them and S2 must use them for `fighters[i]` instead of hand-rolling.

### Event-names ruling (why the action vocabulary is mostly paths)

Pathed batched writes (`Act::Set(PathId, Value)` / `Act::Txn`) ARE the vocabulary
for the 1-1 class; one generic reducer arm. Formal event names survive in exactly
three places: durable logs that outlive the schema (PathId enums renumber on
struct edits; `world/migrate.rs` exists for this reason), multi-path intents where
per-path LWW is the wrong merge under sync (`Reset{to}`), and rollback inputs.
Frame sim and ui state are never replayed across schema versions, so path-writes
cover them entirely.

### Convergence with the rxjs-debugger (the other active project)

The meta sink (principle 5, S7) is the Rust twin of `signalDispatch` +
rxjs-debugger's event-sourced tracker. Full debugger eval + task list:
`hafley-rxjs/chat_log/2026-07-05-opus-eval.md` (sections 5-6). Sequence agreed:
debugger rock solid first, then this kit; keep the two meta-event designs one
design so the kneeman devtool panel (S7) and the JS debugger stay the same shape.

### Artifact pointers

- Session eval doc (all findings, exhaustive): `hafley-rxjs/chat_log/2026-07-05-opus-eval.md`
- JS assumption tests: `hafley-rxjs/packages/signals/src/4_assumptions.test.ts`
- JS signals source (reference implementation): `hafley-rxjs/packages/signals/src/1_SignalCreator.ts`
- redux crate this composes onto: `rust-sim/redux/src/lib.rs` (untouched by the kit)

## Design principles (decided up front, revisit only with evidence)

1. **Do not invent rx.** Base layer is `futures-signals` (already in shell):
   - `Mutable<T>` = BehaviorSubject (current value + change notification).
   - `SignalExt::switch` = switchMap. The mounted-root singleton is
     `Mutable<Session>` switched into the active engine's state signal.
   - `SignalExt::dedupe_cloned` / `PartialEq` dedupe = distinctUntilChanged, built in.
   - Lossy latest-value semantics are correct for STATE. Anything event-shaped
     (meta sink, devtool feed, input edges) rides `futures::Stream` instead, lossless.
   - Polling-on-notify under the hood is acceptable; ergonomics are the product.
2. **Two representations per path, generated together:**
   - Typed lens: one ZST per field path, `get(&S) -> &T` / `set(&mut S, T)` /
     `update(&mut S, impl FnOnce(&mut T))`. Compile-time, zero-cost, IDE-completable.
   - Reflective `PathId` enum: serde-able plain data. This is what rides in actions,
     the meta sink, and the devtool. Lens <-> PathId conversion both directions.
3. **Writes are routed, reads are projections.** A handle's `set` does whatever its
   subtree's ownership policy says:
   - `Local` subtree (ui: route, charsel, toasts, gizmos): `Mutable::set`. Done.
   - `Reduced` subtree (SimState, Tune): construct `Act::Set(PathId, Value)` or
     `Act::Txn(Vec<(PathId, Value)>)`, push into the `redux::Store` funnel, value
     echoes back through the scan. Reads always come from the echoed state.
   - `Gated` subtree (anything gameplay-affecting while a net session is mounted):
     refuse, queue, or convert to a synchronized event. Policy lives at the routing
     layer, not at call sites.
4. **Pathed batched writes ARE the action vocabulary** for the CRUD class. One generic
   reducer arm: `Act::Set(p, v) => p.set(&mut s, v)`; `Txn` is the batch/transaction.
   Formal event names survive only where the name carries information the path cannot:
   - **Durable logs that outlive the schema** (world event log + `world/migrate.rs`):
     a `PathId` enum renumbers when the struct is edited, so raw path-writes in a
     durable log are a versioning trap. Durable events keep names (or the log stores
     a schema-versioned path map). Frame-sim and ui state have no such problem: they
     are never replayed across schema versions.
   - **Multi-path invariants**: one intent fanning out to several fields where merge/
     conflict semantics matter under sync (LWW-per-path is wrong for e.g. `Reset{to}`).
   - **Rollback inputs**: ggrs input is the event stream, fixed-size per frame.
     Path-writes never enter it. This is principle 3's `Gated` policy.
   Everything else: the state shape enumerates its own actions. This kills the
   SetX-per-field slog while keeping the redux determinism contract (path enum is
   data; replays see it).
5. **Meta sink from day one** (the `signalDispatch` twin): every routed set emits
   `{path, origin, seq, changed: !ptr_eq}` on a static lossless channel. The egui
   devtool panel and the dirty-path drain for Godot are both consumers of this one
   stream. Async echo under netplay surfaces here as pending/confirmed (same shape
   as `BgSource::Missing`: named but not yet held).

## Crate layout (inside rust-sim workspace until S9)

| crate | contents |
|---|---|
| `paths` | derive macro (or sprefa-generated file): path modules, PathId enums, Value repr, lens impls |
| `sigtree` | `Root<S>` over `Mutable<S>`, typed handles (`get/set/update/signal/stream`), mounted root via `switch`, ownership policies |
| `routed` | `Act::Set/Txn`, the generic reducer arm, funnel wiring into `redux::Store`, meta sink |
| (existing) `redux` | untouched; `routed` composes onto it |

## Sessions

> PROGRESS (2026-07-06): **S4 (path codegen) LANDED** — the dl-codegen approach won over
> `#[derive(Paths)]` (dl reads source + type graph, and a `// sprefa:paths` comment marker
> carries per-field policy a derive can't). `core/src/tune_paths.rs` (117-leaf `TunePath` +
> `set` + lens ZSTs) is generated from `struct Tune` by `.dl/gen-tune-paths.dl`, drift-gated
> by `.dl/tune-paths-staleness.dl`, regen via `just regen-tune-paths` (core-rx-refactor row
> 10, `fa0a7c5`). This partially satisfies **S1 (Paths surface)**. `Zoom` (the S2/S3 focusing
> combinator) also landed in `slice.rs` (`0a1d3e1`) — but note it is a COMPILE-TIME static
> lens (ZST); the runtime `PathId`/prism dispatch (`TunePath::set`, for routed writes/editor)
> is a separate mechanism. The nested/collection path model below (line 249) is the design;
> the flat-`Tune` case is now shipped.

### S0 — decision spike (no product code)
- Audit `futures-signals` against needs: `switch` (session swap), `dedupe_cloned`,
  `MutableVec`/`signal_vec` (fighter lists), `signal_map`, executor story under Godot
  (poll from `_process` vs spawned futures). Write findings down.
- Decide `Value` representation: (a) generated per-root `Value` enum over leaf types,
  (b) canon bytes (`canon`/`decanon` already exist in core), (c) both (enum for hot
  paths, bytes for devtool wire). Bias: (a) for sim, it stays `Copy`-ish and checksums
  fold cleanly.
- Skim lens prior art for API shape only (druid `#[derive(Lens)]`, `lens-rs`): steal
  the derive ergonomics, skip the crates (unmaintained / nightly-flavored).
- Decide prism story now: `Option`/enum fields need partial lenses
  (`get -> Option<&T>`, set is a no-op on wrong variant). Path type encodes totality.
- Exit: `plans/rust-signals-kit-adr.md` with the three decisions + chosen test list
  (port the JS assumption tests: sibling-write must NOT re-emit here, identical-value
  write must NOT re-emit, handle identity stable).

### S1 — `paths` MVP via proc-macro
- `#[derive(Paths)]` on `Tune` first (flat, all-Copy: easiest real target).
  Generates: `tune::paths::gravity` ZST + lens impl, `TunePath` enum + serde,
  `TunePath::set(&mut Tune, TuneValue)`, lens<->enum conversion.
- Nested struct support second (`SimState.fighters[i].pos.x`: struct-in-struct plus
  indexed access; index rides in the PathId variant payload).
- Exit: roundtrip tests (lens set == enum set), serde stability test, and a
  compile-time check that adding a field is a non-breaking additive enum change.

### S2 — `sigtree`
- `Root<S>`: owns `Mutable<S>`, hands out typed handles generated from `paths`.
  Handle surface: `.get()` (clone leaf), `.set(v)` (policy-routed), `.update(f)`,
  `.signal()` (`map` + `dedupe_cloned`), `.stream()`.
- Mounted root: `Mutable<Mount>` + `SignalExt::switch` so consumers hold ONE handle
  while local-vs-net-vs-replay engines swap behind it.
- Collection nodes (the D design from resume context): indexed/keyed subtrees
  (`fighters[i]`, future maps) ride `MutableVec`/`signal_map` diff streams, one
  diff per write, key-child handles filter it; `each()` iteration surface for
  renderers. No per-key selector fan-out, no `??=`-forever node cache for dynamic
  keys.
- Exit: the ported assumption tests pass with INVERTED expectations vs JS (sibling
  write does NOT re-emit, identical-value write does NOT re-emit, stable handle
  identity, switch swaps without resubscription, collection diff emits O(changed));
  egui-side smoke: a bare egui test app reading `.get()` per frame.

### S3 — `routed`
- `Act::Set(PathId, Value)` / `Act::Txn(...)` + the one generic reducer arm, composed
  with hand-written semantic arms via a wrapper enum (`Act::Path(..)` | `Act::App(A)`).
- Ownership policies wired: `Local` bypasses the store; `Reduced` goes through
  dispatch and echoes; `Gated` returns a `Pending` token.
- Meta sink emitting per routed set; `replay()` determinism test including `Txn`.
- Exit: write-through-echo test (set on a Reduced handle is observable via the same
  handle's signal after dispatch, and via `replay` of the action log).

### S4 — sprefa codegen track
- A `dl` program over the type graph emitting the same routing file the proc-macro
  produces (paths module + PathId + reducer arm) as checked-in generated source.
- A `.dl` `--check` rail: `diag` when the generated file is stale against the struct
  (the pre-commit hook already runs `dl --check`).
- Compare against proc-macro: compile time, IDE experience, debuggability of
  generated code. Pick the canonical track; keep the other behind a feature/justfile
  target. (Bias to check: generated-file track wins on compile time and on being
  greppable; macro track wins on zero-drift.)
- Exit: both tracks produce byte-identical path surfaces for `Tune`; decision recorded.

### S5 — shell integration, egui side
- Convert ONE settings page end to end (Feel or Rules): `MenuCells` raw `&Mutable`
  refs replaced by `sigtree` handles; the page's per-field plumbing deleted.
- Intent drain stays (egui can't poke Godot mid-draw; single-writer rule holds) —
  intents now carry `PathId` writes instead of bespoke variants where 1-1.
- Exit: the page works in the running game; diff shows net deletion in menu code.

### S6 — Godot adapter
- Dirty-path drain: consume the meta sink per frame in `_process`, walk a
  registry of `PathId -> node binding` closures, poke node properties. No
  per-node subscriptions, no executor question.
- One visible binding converted (toasts or background) as proof.
- Exit: sim write -> Godot node update with no per-field glue at the call site.

### S7 — meta sink devtool (the JS devtool's rust twin)
- egui debug panel: per-path write timeline (path, origin, frame, changed flag),
  filter by subtree, pending/confirmed coloring for gated writes.
- This is the payoff of principle 5; scope to read-only display this session.
- Exit: visible timeline in the existing debug UI during play.

### S8 — net gating + determinism hardening
- `Gated` policy under a mounted ggrs session: define the Tune-change story
  (lobby-time exchange vs synchronized world event), test both refusal and queueing.
- Determinism suite: same action log with interleaved `Txn`s folds to identical
  checksums on two stores; PathId serde snapshot test guarding variant stability.
- Exit: documented policy + green determinism suite.

### S9 — extraction
- Lift `paths`/`sigtree`/`routed` out of the workspace as the kit; README written as
  the JS<->Rust mapping table (Signal tree <-> Root/handles, `$()` <-> `.get()`,
  `$.pipe` <-> `.signal()/.stream()`, signalDispatch <-> meta sink, switchMap
  singleton <-> mounted root).
- Publish decision deferred to here on purpose.

## Nested + collection paths (design, 2026-07-06; from the dl-codegen spike)

The flat-`Tune` spike works; nesting and collections are the unproven part. The design
splits on ONE hard constraint: `PathId` must stay `Copy` for the rollback tree (it rides
inside `Acts`, a Copy fixed array snapshotted every frame). That decides every collection
case, and it means the path model is DIFFERENT per tree:

| shape | rollback tree (SimState) | durable / UI tree (world, menu) |
|---|---|---|
| nested struct | recurse fields, `.field` | same |
| fixed array `[T; N]` | `[i]`, `u32` index in payload, symbolic (never unroll N) | same |
| `Vec<T>` | allowed if bounded; `[i]` | `[i]` |
| tuple `(A, B)` | `.0`/`.1` positional | same |
| `HashMap<K, V>` | FORBIDDEN unless `K` is a Copy id -> `[KeyId]` | `[key]`, `String`/`KeyId` in payload |
| `Option<T>` / enum | prism (partial lens) + `Variant` discriminant | same |

A `String` map key or a variable-length `Vec<Seg>` path is legal ONLY in the durable/UI
tree (rides the funnel + event log, not the frame). SimState is already all fixed arrays
(`fighters: [Fighter; N]`, `items: [Item; N]`), `Vector2` is a struct not a tuple, and
has no String-keyed maps — so the rollback tree needs only nested-struct + fixed-array +
prism. Hashes never touch rollback state by construction.

### Representation
Runtime `PathId`: a FLAT-BAKED enum, index symbolic in the payload (stays Copy, small):
```rust
#[derive(Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum SimPath {
    TuneGravity,                            // fixed chain, no payload
    FighterPosX  { fighter: u8 },           // array index is a Copy payload, not unrolled
    ItemAttachSlot { item: u8, slot: u8 },  // nested arrays: one payload per index level
    FighterModeTag { fighter: u8 },         // prism leaf (variant discriminant in Value)
}
```
Variant count = STRUCTURAL leaves (index symbolic), not leaves x N.

Compile-time lens, split by shape:
- struct-field paths -> ZST lenses (as today).
- collection paths -> Copy structs carrying the index (`FighterPosX { fighter: usize }`);
  zero-heap, Copy, still monomorphizes. `Zoom`'s bound relaxes from "ZST lens" to
  "Copy lens" for these.

### dl enumeration + where SCIP is required
- struct recursion needs field->type->target-sym resolution. Flat `Tune` needed only syn
  (`ast field_declaration`); the spike ran ZERO scip. Nested `SimState` wants the SCIP
  index: `type_link(src, dst, kind)` gives the resolved sym->sym edge (or `scip_ref` +
  `scip_name` on the moniker), disambiguating two structs sharing a bare name across
  modules. dl BUILDS THE INDEX ON DEMAND from within the program: head the user-derived
  gate `scip_want(".").` (engine-read, `src/rels/scip.rs`), and for each wanted root
  `scip_setup::ensure_index` runs `rust-analyzer scip . --output .dl/index.scip` (install
  `rustup component add rust-analyzer`) unless an index already exists, then the scip
  rels populate (one-tick data-driven-scan lag; missing toolchain skips loudly). NOT a
  manual out-of-band step. NOTE: `scip_want` is a user-derived relation, so it is absent
  from `rel_catalog`/`relations.md` -- invisible to a reference reader (this is why the
  spike missed it; filed as a docs gap). Fallback without scip: name-join on
  `type_entity` by bare type name (ambiguous across modules) or ast type-text parsing
  (fine only if names are unique in the crate).
- container kind from the ast type node (`[T;N]`/`Vec<T>`/`(A,B)`/`HashMap<K,V>`/
  `Option<T>`); element/key/value type via the generic edge (`type_edge .. "generic" ..`)
  or ast children. Keep index/key symbolic; do not unroll N.
- termination: Rust by-value type graph is a DAG, recurse to scalar leaves; `Box`/`Rc`/
  cycles need a visited-set guard.

### Prisms (the S0 prism decision, concretized)
Partial lens: `get(&S) -> Option<&T>` (None on wrong variant), `set` no-ops on wrong
variant. Totality is encoded in the path type (total lens vs prism) so a consumer can't
write into an inactive variant. This is the one place the lodash-path model needs a
Rust-specific extension. `Value` must carry the variant discriminant for a prism-leaf set.

Sequencing: this lands as S1's "nested support second" step, gated behind loading a SCIP
index into the dl generator. Spike `SimState.fighters[i].pos.x` end to end BEFORE
committing the whole state tree (the flat generator does not prove the recursion).

## Risks / open questions

- **PathId stability**: enum variant renumbering on struct edits. Fine for frame/ui
  state (never replayed cross-version); the serde snapshot test in S8 is the tripwire
  if a path action ever leaks toward the durable log.
- **Sum types**: prisms (S0 decision) — the one place the lodash-path model needs a
  Rust-specific extension.
- **Value enum growth** on big roots (`SimState`): if it bloats, split Value per
  subtree root rather than per workspace.
- **futures-signals lossiness**: intermediate states are skippable by design. Anything
  that must see every transition (combo counters, devtool) belongs on the meta sink /
  streams, never on `.signal()`. Write this on the box.
- **Proc-macro compile time** on the 1.6k-line core: the S4 comparison exists because
  of this; the sprefa track is the escape hatch.
