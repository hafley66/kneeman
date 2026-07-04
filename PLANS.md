# PLANS

Roadmap index, distilled 2026-07-02 from `plans/*.md` (19 files), `chat_log/*.md` (20 session
logs), and `docs/game-architecture/`. Detailed specs live in `plans/`; session history in
`chat_log/`; settled architecture in `docs/game-architecture/README.md`. This file is the map,
not the spec.

## Now

| item | detail | source |
|---|---|---|
| Movement-desync bug (THE open bug) | peers pair, world inits, ggrs stuck `Synchronizing`, never `Running`. Mode A (channel stuck connecting) vs Mode B (channel open, sync packets not crossing) undetermined. Firehose diagnostics built; needs a live 2-device test. | chat_log/20260701.3 |
| Ship stale wasm | pump-before-menu fix committed but devices run old wasm. Run `just ship`. | 20260701.1, .3 |
| Verify multi-frame Strip render in-game | `just import`, launch, pick falcon/lucario. Untested. | 20260701.6 |
| Godot import gate on `ignatius_rigged.glb` | headless import, confirm clean Skeleton3D + skinned mesh before more splat-lab work. | 20260701.4 |
| A4 durable stroke persistence | `AddStroke` on confirmed-frames log, `world/fold.rs`, rehydrate into `SimState.paths`, Envelope versioning. Wants a fresh session. | 20260701.6 |

## Dependency spine

```
stage-strokes-migration (KEYSTONE)
  ├── wall-gun
  ├── forge-arena  (umbrella: wall jump, platform gun, growing blast zones,
  │                 static camera handoff, off-screen indicators)
  └── terraria-camera-minimap  (works before it, single-pass after it)

ink-billiards (steps 0-3 landed; 4-9 remain)
  └── collision-seams  (PunchableFace/Randall traits; picks up ink-billiards' trait door)

reducer-trait ──> world-protocol <──reads with──> world-mapping
                      └── first producer: forge-arena §2 (platform gun)
                      └── AssetId blobs: gif-background-library

hitbox-modeling (A+E done) ──> moveset-core (landed) ──> per-character kits
```

Re-opened decision: `docs/game-architecture/` locked world = VPS-authoritative;
`plans/world-protocol.md` revises to P2P + SQLite everywhere, VPS as an always-on peer.
Treat that one point as open; everything else in docs/ is settled.

## plans/ index

| plan | scope | status | depends on |
|---|---|---|---|
| stage-strokes-migration | large | specced, not started. Keystone: stage geometry becomes `owner<0` InkPaths, retire `PLATFORMS`/`FLOOR_*` consts. Flags `MAX_DRAWN=6` budget. | - |
| ink-billiards | large | specced; steps 4-9 remain (fighter-hits-ink kb, ink-ink billiards, Ink Gun, Tetris Gun, Eraser Laser, optional ink-hits-fighter) | schema break is step 0 |
| collision-seams | large | specced, not started. `PunchableFace` + `Randall` ZST views; 6 launch rituals -> one `strike()`, 4 integrators -> one `land_sweep()`. Pure code motion. | ink-billiards trait door |
| hitbox-modeling | large | partial: slices A (multi-hitbox+priority) and E (PM kb formula) landed; B swept capsule, C capsule hurtboxes, D clank/rebound remain | - |
| moveset-core | med-large | landed (commit 212f545). Backlog: smash charge, angled ftilt, L-cancel, RAR, decomp traction tables; later move-stealing loadouts | hitbox-modeling A/E |
| forge-arena | large | specced umbrella with build order, not started | stage-strokes (hard) |
| wall-gun | medium | specced, open design questions | stage-strokes (hard) |
| terraria-camera-minimap | medium | specced, shell-only, safe to land anytime | none (better after keystone) |
| world-protocol | v.large | specced, foundation crate unbuilt. Content-addressed Seed/WorldId, hash-chained event log, `WorldStore` over SQLite, bincode CI rail, ggrs confirmed-frame bridge | reducer-trait |
| world-mapping | large | partial: pure `smash_world` exists, 20 tests green; 6 impedance gaps ❌ | world-protocol |
| reducer-trait | small-med | specced, deferred until World lands (rule of three) | - |
| n-player | med-large | partial: core arity done (45+6 tests green); net/shell/mesh remain | - |
| single-process-server | medium | design executed: consolidation to one axum binary is live. TLS-flip half abandoned. | - |
| server-flip-runbook | medium | ABANDONED at the TLS step: box serves non-`/game` routes, nginx stays as TLS front. Cleanup steps still valid. | single-process-server |
| gif-background-library | medium | planned, not started; `Dialog::GifImport` is a stub | menu scaffold (landed) |
| controls-as-crate | small | draft, held until second consumer | - |
| netplay-as-crate | small | draft, mostly a file split | reducer-trait |
| router-as-crate | small | draft, held until second consumer | reducer-trait |
| sim-as-library | small | draft, packaging only | - |

## Backlog (no plan file yet)

### netplay
- Shell slice 3b: render 4 fighters (loop over `0..active`, per-fighter sprite/hud/tag/trail arrays, camera frames N). 20260630.3
- Mesh transport: `MeshSocket` one channel per peer, addressed SDP/ICE, lower member_id offers; then `RelaySocket` star. 20260630.3, lobby-netplay-plan
- Lobby list/discovery feed: relay `list`, versioned lobby grid, 60s empty-lobby TTL. Join button is dead today. 20260701.1, .3
- Disconnect tolerance: handle ggrs `Disconnected/Resumed` (`gone[]`, `tolerate`) so a drop doesn't kill the match. lobby-netplay-plan
- Phase-2 kneeman rewire: delegate to tested `net::lobby::Lobby::reduce`, drop Offer/Answer/Ice from Signal. 20260701.1, .3
- Couch device-index conflict: P1 merges pad[0] AND P3=pad[0]. 20260630.3
- N-player replay fixture: `replay::InputLog` to `[NetInput; MAX_PLAYERS]`, 4-player synctest. lobby-netplay-plan
- `MatchMode` ruleset seam: `Stocks(u8)`/`Timed(u32)` + shell scoreboard. lobby-netplay-plan §3

### combat / moveset
- Per-character kits (#20): per-character AttackData/SpecialMove tables; ONE global moveset today. 20260629.3, 20260701.6
- Swept-hitbox primitive: box center interpolates `prev_off -> off` along the limb path. 20260630.4
- Re-author DAIR as contract-then-stomp using the swept primitive (early meteor, late sourspot). 20260630.4
- SDI + acting out of hitstun (full PM kit; only trajectory DI exists). 20260629.1
- Item-grab pickup cone: forward-biased capsule, `Tune.pickup_reach`/`pickup_r`. 20260630.4
- `Tune.weight` per-Fighter once a second real character lands. 20260630.4
- `item.rs` hardcoded `0..2` loops -> `0..active` (three sites). 20260630.4
- Multi-box debug draw: show upcoming/spent windows faded. 20260630.4
- Presentation-effect descriptor stream (Fx out to shell actuators); VFX currently ad-hoc pools. 20260629.0, 20260630.7

### ink / drawing
- Ink ledge-grab OR drop the `Ledge` class (undecided; leaning drop). 20260630.0, .1, .5
- "Highest crossed surface wins" when platform + ink cross the same frame. 20260630.1
- Tap-A forced-minimum stroke, hold = continuous pen. 20260630.7
- Promote `SLOPE_SLIDE_ACCEL` const to Tune slider. 20260701.0
- Finite-pen-ink UX: gas budget currently 1e9 for testing; tune + "spent" feedback. 20260630.7, .8
- Retire `owner<0` never-expires special case into `stroke_life < 0` sentinel. 20260701.6
- Pencil/pen unification into StrokeRegistry rows (in progress). 20260701.6

### menu / UI / shell
- Tune registry + search: 117-field `Tune`, ~20 slider walls -> `&[FieldSpec]` + search box. 20260630.5
- Control rebinding (Controls screen is display-only). 20260630.7
- Blast-zone debug rect (B1), minimap Control (B2), danger tint on edge tags (B3). 20260701.6
- Gamepad menu nav: decide analog stick vs dpad-only; verify Start-to-open feel. 20260630.7
- Gizmo toggle: flip the checkbox once at runtime to confirm. 20260630.5

### art pipeline
- Sprite bridge: rigged glb -> pose idle/walk/jump -> side-on PNGs -> `roster::Character`. 20260701.4
- Real friend scan -> playable character (`just rig-splat` + sprite bridge). 20260701.4
- 2D-sprite vs 3D/splat renderer decision (leaning sprites). 20260701.2, .4
- RoA `.gml` frame-data import -> per-character AttackData (parse `atk(`/`win(`/`hbox(`). 20260701.6
- Missing hang/climb clips for all 6 imported RoA chars. 20260701.6
- Dedicated art for specials/dair/dtilt/wallbounce (placeholders today). 20260630.0

### code org
- Extract `integrate` block from `advance` into `physics::integrate` (bisects under determinism oracle). 20260630.1, .2
- Promote per-fighter verbs to methods, shrink za_warudo import list. 20260630.5
- Server cleanup: retire `/play`, matchbox unit, matchbox bits of setup-vps.sh, `/var/www` canvas. 20260701.1, .3

## Someday / visions

- `gdcss` crate: CSS-for-Godot, NFA selector matcher + specificity poset + differential-dataflow inheritance over SceneTree. The publishable artifact. 20260630.5
- `egui_rsx!` + `style!` macros: macro_rules muncher + scoped-push cascade. 20260630.5
- Generic 2D engine extraction: seams already shaped (`geo.rs`, `stage.rs`, data-driven moves); smash-specific residue = CharState FSM + Tune. 20260630.1, .5
- RFG-style 2D destruction: stroke splitting + support-graph falls on the local-space rebase; thrown items destroy terrain. 20260701.6
- Move-stealing loadouts. plans/moveset-core
- Live statechart overlay in egui (state highlight + frame-synced input scroll). 20260628.0
- "Flappy Ness": lost-Melee adventure level with infinite jump, the original first-playable idea. 20260628.0
- SSE `/ev/stream` for in-browser firehose tail. 20260701.3
- Fixed-point sim for cross-machine rollback (f32 fine while both peers run identical wasm). 20260628.0

## Parked / abandoned / declined

| item | disposition |
|---|---|
| In-process TLS (retire nginx) | abandoned: box serves non-`/game` routes; nginx stays TLS front |
| Docker + Caddy compose deploy | obsolete: superseded by single axum binary + toolchain pin |
| Config via ProjectSettings/autoload | declined: Tune/Feel/identity have different lifetimes |
| `solid:true` force-wall pen preset | parked: flag kept off for a future preset |
| Ally ink pass-through (Splatoon vs Melee) | parked decision, ink-billiards |
| Tetris piece representation (4 InkPaths vs shape-bitmap) | open question, ink-billiards |
| Random tool roll on pen spawn | waits on a second pen tool |


# HUMAN INPUT PLANS:
1. badge idea: wall jump badge, hitting opposite facing direction in the air will spawn a vertical ink plat in front of you in facing and then read ur side press as a wall jump, so the user gets to pick where wall jump happens. they have to be passable veritcals which means you can tech/wall jump or press toward them while passing or being close and wall hang (cling to wall and dont move, resets jump). 
  - this neccesites making ink more flexible, and vertical blue ink _possible_ but dont make the purple impassable vertical ink from the OG ink gun, keep that, wewant both kinds. solid blue = passable, purple is not, invincible "stage" ink has infinite health and no hurtbox
2. 
