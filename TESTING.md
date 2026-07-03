# TESTING

How this repo is tested, layer by layer, and the insights that shaped each layer.
Cousin to README.md; the E2E design history lives in plans/e2e-playwright.md.

## The one principle

The sim is a pure function: `step(&SimState, &[&InputFrame], &Tune) -> SimState`,
Copy/fixed-size state, bincode-stable bytes. Every test layer below is a different
way of exercising that same function, so "what a test proves" is always a statement
about inputs and bytes, never about timing or luck.

## Layer 1: native tests (`cargo test --workspace` from rust-sim/)

~280 tests (294 with `--features smash_core/storage`). Mostly INTEGRATION tests in
unit clothing: they build a `SimState`, feed real `InputFrame` sequences through the
real `step()` for N frames, and assert on the resulting state -- the same code path
netplay runs. Genuinely unit-scoped tests cover pure helpers (geometry, script
lookup, ws scheme derivation).

Conventions:
- Tests pin BEHAVIOR ("walljump kicks away and refunds the air jump"), and a few
  pin LITERALS (stage geometry tables, fixture slots) to catch accidental drift.
- Golden-bytes tests (storage feature) serialize states and compare against checked
  in bytes: the bincode encoding IS the network/persistence contract, so an
  encoding change fails a test instead of desyncing a match. Corollary: struct
  fields and enum variants are append-at-END only.
- Determinism tests re-run N frames from one snapshot twice and require identical
  bytes (`mover_tests.rs::mover_pos_is_pure_and_two_runs_from_one_snapshot_agree`)
  -- rollback re-simulation is exactly that re-run.

## Layer 2: dl rails (`dl --check --root .`, pre-commit + every agent gate)

Structural tests over the codebase itself (datalog over code, see CLAUDE.md):
file line budgets with a downward-only ratchet (`.dl/lint-file-budget.dl`),
call-density clustering (`.dl/lint-file-clustering.dl`), and symbol confinement
(`.dl/lint-file-confinement-r5.dl`: `struct Fighter`/`fn respawn` live in
fighter.rs, combat resolution in combat.rs). These fail commits, not runtime.

## Layer 3: E2E (`just e2e` -- Playwright, two real browsers, real WebRTC)

### Topology
One process is the whole local server: the signaling binary serves the Godot web
export at `/game` (COOP/COEP headers included, `GAME_DIR` env points it at
`build/web/`) AND terminates the `/rtc` websocket on the same origin -- mandatory,
because the client derives its ws dial URL from `location.origin`. The recipe
scans upward from port 8787 past busy listeners, runs Playwright, and kills the
server on exit. The wasm export is NOT rebuilt by the recipe (`just godot-wasm &&
just godot-export` first). Docker artifacts in e2e/server/ are CI-targeted and
unused locally.

### Test hooks (shell/src/webtest.rs, all boot-param gated, zero cost in normal play)
- `?autofind=1` -- fire find_match at boot (the status chip is canvas-drawn; no DOM
  selector exists to click).
- `?script=<base64 json>` -- install a ScriptedDevice: a JSON array of
  `{start_tick, duration_ticks, frame}` that SUBSTITUTES for the local device poll
  at covered ticks. Scripted input rides the normal pipe through ggrs, so it is
  indistinguishable from a human press.
- `window.__smash = {tick, checksum, phase, at}` -- refreshed once per physics
  tick. `checksum` is a blake3 hex of `bincode(SimState)`; `at[tick]` pins
  checksums to their tick, records only during phase "running", and wipes on
  phase change.
- `?dumpstate=1` (forensics, not a test surface) -- `__smash.stateAt[tick]` pins
  base64 `bincode(SimState)` every 60th Running tick for two-peer byte-diffing;
  `__smash.debug` carries handshake fields.

### What the three specs prove
1. `connect-and-run`: two browser CONTEXTS (separate storage/identity) load
   `/game/?autofind=1`, the relay pairs them, WebRTC opens, and BOTH pages log
   "rollback running". Proves the full production connect path: static serving,
   ws signaling, SDP/ICE, data channel, ggrs session start. ~4s.
2. `checksum-parity`: both pages load the same `?script=` impulse, match each
   other, and must report byte-identical SimState checksums at the same net-session
   tick. This is the DESYNC CANARY: it proves the two machines simulate the same
   world across a real wire, which native SyncTest can never test (it never leaves
   the process).
3. `party`: MAX_PLAYERS contexts join ONE private room via `?join=` (the invite
   link path), the relay forms the party on its Full arm, the client opens a mesh
   channel per pair, every page reaches "rollback running", and all k checksum
   maps agree at a common tick — connect proof and k-way desync canary in one
   trace. ~17s (6 pairwise ICE exchanges).

### Insights that make it deterministic (each learned the hard way)
- **Script in tick-space, not wall-clock.** Playwright key events land on whatever
  sim tick the browser scheduler picks; a "fixed-length impulse" is only fixed if
  the script is keyed to `SimState.tick`. That is the entire reason ScriptedDevice
  exists.
- **Checksums only compare at the SAME tick.** `tick` is serialized inside
  SimState, so two live `checksum` reads (racing pages) can never match. Hence
  the `at[tick]` map.
- **Individual ticks can be MISSING from one page's map.** The hook publishes once
  per physics frame, and rollback catch-up advances several sim ticks in one
  frame. Specs intersect the two maps and compare at the newest common tick.
- **Eras must not blend.** The offline boot sim counts ticks too, and session
  start resets state; recording only during "running" and wiping on phase change
  keeps offline-era and net-era values from colliding at the same tick numbers.
- **One worker.** Every page joins the relay's single 'default' room; two tests
  running concurrently cross-match each other's pages.
- **A failing parity spec is byte-diffable.** `?dumpstate=1` + a scratch Playwright
  probe finds the first differing byte; bincode is positional, so a native probe
  (mutate a field, re-serialize, diff) maps the offset to a field name in minutes.

### The party spec's first catch (2026-07-03)
First run: the relay formed the 4-party, then no page ever started a session.
The relay's /ev log showed `party_routing_error {to:null, from:0}`: the host's
`room`/`resume`/`tune` frames carry no "to" (the client delegates fan-out to the
relay), but wire protocol v2's router DROPPED missing-"to" frames at k>2 — so
guests never received the host's Tune and `begin_mesh_session`'s got_tune gate
held everyone at "matched" forever. Two independently-built slices (relay,
client) each self-consistent, disagreeing about one contract clause; only a test
that runs BOTH sides catches that class. Fixed: missing "to" at k>2 broadcasts
to every other member. Lesson: the relay's own /ev events (`sid:"relay"`) are
first-class forensics — the diagnosis was one grep, no browser probe needed.

### The parity canary's first catch (2026-07-03)
On its first live run, checksum-parity failed at EVERY tick. Byte-diff pinned one
byte: offset 595 = `fighters[1].char_id`. Two stacked production bugs:
1. Godot's `Json.parse_string` types every JSON number as FLOAT, and the relay
   handshake readers used strict `try_to::<i64>` -- so the peer's roster pick
   (`pchar`) NEVER decoded, for anyone, ever (rtc.rs `variant_int` now falls back
   through f64).
2. An unset character pick was sent raw (-1) and the two peers resolved it
   DIFFERENTLY (sender clamped to 0, receiver kept the slot's spawn default 1).
   The wire now carries the resolved pick.
Net effect before the fix: matches could silently run the guest as different
characters on the two screens, with per-char physics. Fixed in 21bfda0; verified
by byte-identical states at ticks 0..240.

## Running everything

```
cd rust-sim && cargo test --workspace                         # native, ~280
cd rust-sim && cargo test --workspace --features smash_core/storage  # + golden bytes
cd rust-sim && cargo fmt --all -- --check
dl --check --root .                                           # structural rails
just godot-wasm && just godot-export                          # refresh build/web
just e2e                                                      # two-browser E2E
```

## Gaps / next
- Parity spec drives one impulse; richer scripted scenarios (KOs, items, ink) are
  the same mechanism with longer scripts.
- The ScriptedDevice doubles as replay playback and server-side fight verification
  (plans/authoritative-splice.md) -- neither wired yet.
- CI: e2e/server/Dockerfile + compose exist, untested (no docker on the dev mac);
  no CI pipeline runs any of this yet.
