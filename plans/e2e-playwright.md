# E2E: two browsers, real WebRTC, dockerized server (Playwright)

Asked 2026-07-03: "full e2e test with literally playwright lol, with 2 pages connecting
with each other using an ubuntu docker image for the server."

## Inventory (recon 2026-07-03, all verified with file:line)

| Piece | Fact |
|---|---|
| Web export | `justfile:208-221` `godot-wasm` -> `godot-export` (pinned nightly + emsdk); preset "Web" in export_presets.cfg (threads+extensions, COOP/COEP); artifacts -> `build/web/` |
| Serving | prod: nginx `deploy/nginx/godot.conf` aliases `/game/` -> `/var/www/smash-godot/`. NO local dev server for the Godot export (`web-dev`/trunk serves the other `/play/` client) |
| Signaling | axum `smash-signaling` on 127.0.0.1:3537 (`signaling/src/main.rs`): routes `/rtc /status /vapid /subscribe /ev /turn /game`. Legacy matchbox_server on :3536 |
| Client dial | `rust-sim/shell/src/rtc.rs:38-43`: `wss://<origin>/rtc`, origin from `location.origin` — same-origin, so the test server must front both the static export AND /rtc |
| TURN | `/turn` HMAC mint `signaling/src/turn.rs` + coturn configs `deploy/coturn/` |
| Match-start flow | load `/game/` (turn-probe.js beacons `boot`/`turn` to /ev) -> tap status chip (`kneeman/mod.rs:1401` on_connect -> find_match) -> `/rtc` matched -> setup_peer -> host sends Room/Tune/Offer -> ICE -> channel open -> `session_begin` analytics + console "rollback running", Phase::Running |
| Observable signals | ONLY the `/ev` firehose (find_match -> phase -> session_begin) and the console log. Canvas-only game; no DOM, no window global, no exposed checksum |
| Existing infra | no playwright/CI/docker anywhere (vendored .ext/melee Dockerfile aside); `just net-test` drives the pure lobby FSM natively; deploy is a static musl binary + systemd, no docker |

## Design

One `docker compose` for the server side, Playwright (Node, in a new `e2e/` dir) for the
browser side. Keep the dev-mac no-docker rule for everything else — docker exists here
solely as the E2E server container (and later CI).

1. **Server image** (`e2e/server/Dockerfile`, ubuntu or debian-slim base): builds or
   COPYes the musl `smash-signaling` binary + an nginx (or serves static from axum's own
   `/game` route if it can — recon says `/game` is an axum route; check whether it can
   serve `build/web/` directly and skip nginx entirely). Must terminate ws for `/rtc` on
   the same origin the pages load from. TLS not needed if pages load `http://localhost`
   — but wss:// + COOP/COEP + SharedArrayBuffer (threads export) may force headers:
   COOP/COEP are response headers (fine over http://localhost, a secure context).
   `location.origin` ws scheme: rtc.rs derives wss from https — check the http fallback
   path (does it dial ws:// on http origins?). If not, mkcert a localhost cert into the
   container.
2. **Assets**: the wasm export (`just godot-wasm`) is built OUTSIDE the container on the
   host (emsdk toolchain stays host-side), `build/web/` volume-mounted in. The image
   never compiles the game.
3. **Playwright harness** (`e2e/`): two `browser.newContext()` (separate contexts, not
   pages — isolate storage/identity so the relay sees two players), both goto the served
   origin, drive find-match, assert match start.
4. **Match-started assertion**, two independent channels:
   - console: wait for "rollback running" on BOTH pages (exists today, zero code).
   - `/ev` poll: the harness queries the container's ev.log (or a test-only GET) for
     `session_begin` from both sessions.
5. **Input driving**: the status chip is canvas-drawn — no selector. Options: fixed
   canvas-coordinate click (brittle), keyboard path if one exists, or (best) a test-only
   query param `?autofind=1` that calls find_match on boot. That's a small shell change
   (kneeman boot reads JavaScriptBridge query params) — the ONE in-game change this plan
   wants; gate it to web builds + explicit param.
6. **Beyond connect (later)**: scripted inputs + checksum parity — expose a
   `window.__smash` debug hook (tick, checksum) from the shell under the same test gate;
   assert both pages' checksums match at tick N. That turns the E2E into a real desync
   canary, which SyncTest cannot cover (it never crosses a wire).

## Scripted inputs in tick-space (2026-07-03)

Chris: "would need a way to indicate a move/impulse of fixed length/game time."
Playwright keyboard events are wall-clock; browser scheduling decides which sim
tick samples a keydown, so duration-based assertions flake at the sampling
boundary. Fix: a **ScriptedDevice** at the local-input source.

- Script = list of `(start_tick, duration_ticks, InputFrame)`. Each frame, if an
  entry covers the current sim tick, it substitutes for the device poll.
- Impulses are exactly N ticks of game time. Scripted input rides the normal
  pipe through ggrs like human input -> two scripted pages are a real networked
  fight -> checksum-parity assertion is meaningful (the desync canary).
- Same shape the Rust tests use natively (InputFrame sequences + step), surfaced
  at the shell boundary.
- Triple duty: E2E driving, replay playback (fight input log plays through the
  identical path), server-side fight verification (plans/authoritative-splice.md).
- controls-as-crate fit: a device is a stream of InputFrames; a script is just
  another device.
- Hook surface: `window.__smash.script(json)` (or `?script=<base64>` at boot) on
  top of the planned `{tick, checksum, phase}` reads. Key scripts on absolute sim
  tick from session_begin; both peers execute identically by construction, no
  cross-page start sync in the harness.

## Gaps to build (ordered)

1. `?autofind=1` boot param + `window.__smash = {tick, checksum, phase}` test hook
   (shell, gated, tiny).
2. `e2e/server/Dockerfile` + compose (signaling + static + optional coturn).
3. `e2e/` Playwright project (pnpm, one spec: connect-and-run; second spec later:
   checksum parity over M scripted frames).
4. `just e2e` recipe: godot-wasm (cached) -> compose up -> playwright test -> compose
   down.
5. CI wiring (none exists today — separate decision).

## Open questions
- ws:// on http://localhost vs mkcert wss (depends on rtc.rs scheme derivation — check).
- TURN in the loop or host-network direct ICE only? (Direct is enough to prove the flow;
  TURNS/443 relay path is the VPN-proof one worth a second spec.)
- Does axum's `/game` route serve static adequately, dropping nginx from the image?

## Status
Plan only, not dispatched. Recon inventory above is complete; the `?autofind` +
`__smash` hook slice is the natural first task.
