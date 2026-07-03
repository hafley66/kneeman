# Authoritative world + rollback bubbles: the stream framing (2026-07-03)

Chris: "how far are we from authoritative mode for mmo style, and can we splice a
local fight (when 2 players are near each other) and switch to rollback ... its
all time reducer math buffering logic ... we just use locality and lazy streaming
concepts/tools for it."

Both modes are the same `scan(reduce, s0)`; they differ only in WHERE the
accumulator lives, WHEN it reduces, and what the rewind target is on correction.

## The two pipelines (rxjs pseudo)

Rollback (P2P) -- N identical scans, one per peer, reducing NOW on speculative
input:

```ts
const inputs$ = merge(local$, remote$.pipe(predictUntilArrival()));
const state$  = inputs$.pipe(scan(reduce, s0), shareSnapshots(WINDOW));
// correction: acc = snapshots[tick]; replay inputBuffer[tick..now] synchronously
```

Authoritative -- ONE canonical scan on the server, deliberately late; client scan
is a disposable rebase:

```ts
// server
canonical$ = merge(...clients.input$).pipe(bufferTime(TICK), scan(reduce, s0));
// client
feel$ = canonical$.pipe(withLatestFrom(unacked$),
                        map(([auth, pending]) => pending.reduce(reduce, auth)));
```

| | rollback | authoritative |
|---|---|---|
| where scan reduces | every peer, symmetric | server (real) + client (throwaway rebase) |
| when | frame t, before inputs complete | t+delta, after server orders the batch |
| rewind target | own past snapshot | server's latest emission |
| canonical by | convergence (deterministic reduce + eventually-complete merge; checksums verify) | decree (server's ordering) |
| scaling | merge needs completeness: cost/stall grows with N | upstream = local$ only; others arrive pre-reduced |

## The splice contract

World's canonical scan emits fight-start event -> payload seeds `s0` of a fresh
two-peer rollback pipeline (exactly today's game) -> final accumulator folds back
into the server scan as one ordinary event. Two clocks never interleave; the
world waits on the result event. Free bonus: shipping the fight's input log to
the server replays deterministically through the same reduce = verification of a
P2P fight without the server simulating 60Hz live.

## Distance (2026-07-03)

Fight bubble: done (current game: ggrs + WebRTC + checksums). World tier: design
only (docs/game-architecture), zero code. Gap ladder in dependency order:

1. server sim host: smash_core is pure; a tokio loop runs a coarse-tick world
   reducer natively on the signaling box
2. client<->server data path (today's server is signaling only; only data path is
   P2P datachannel)
3. world state shape: NOT SimState (fixed-size snapshot is bubble-sized by
   construction); event-log entities at coarse tick per the recorded decision
4. persistence: two-tier event log -> sqlite first, PG/sqlx per docs
5. client predict+reconcile vs server: same resim machinery, rewind target is the
   server emission instead of a peer input
6. AOI/interest management, accounts: the actual MMO tax; irrelevant at small N

First concrete slice when active: server sim host with a trivial world reducer
(lobby-space positions) fed by the existing ws path, sqlite event log.

## Status
Framing + gap ladder only, nothing dispatched. Re-evaluate SpacetimeDB 2.x
against this before building tier-1 (their client-side wasm execution +
DbContext-generic modules moved toward the shared-reducer shape; 60Hz rollback
suitability and float determinism unverified as of 2026-07-03).
