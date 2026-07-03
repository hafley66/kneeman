# GIF background + user gif library

## Context

The shell (Godot 4 + gdext, web export via wasm + native) should let the player set an
arbitrary animated GIF as the stage background, and keep a personal library of GIFs they
import once and pick from later. The library must persist in the same place on both the
browser build and the PC build.

This rides on the XP-Luna menu redesign: the gif picker is a route (`Route::Background`)
and the import step is a query-param dialog (`Dialog::GifImport`) layered over it. Nav is
the memory-router model: one `Mutable<Location>` BehaviorSubject, screens dispatched by
`match` each frame (switchScan).

## Why it is feasible (no blockers)

- **Storage is already solved.** `user://` is Godot's per-user store — a real file on
  native, IndexedDB-backed on web. The shell already uses it (`kneeman.rs:153`,
  `user://identity.cfg`). A gif library at `user://gifs/<name>.gif` persists on both
  targets with no extra plumbing — this is the "localStorage equivalent wherever they
  may be" the request asks for.
- **Decode is pure Rust.** The `image` crate's `GifDecoder` (or the `gif` crate) compiles
  to wasm32-unknown-emscripten, so the same decode path works native + web.
- **Render is a Godot node**, not egui. A background node behind the `Grid` draws the
  current frame; egui stays the menu layer only.

## Pieces

### 1. Decode (new dep: `image` with the `gif` feature, or `gif` directly)
- `fn decode_gif(bytes: &[u8]) -> GifAnim` -> frames as `Vec<(ImageTexture, delay_ms)>`.
- Cap dimensions / frame count (a large gif decodes to many full RGBA buffers in RAM).
  Decode lazily or downscale on import.

### 2. Background node (new: `shell/src/background.rs`)
- A Godot node drawn behind `Grid` (lower z / added earlier). Holds the active `GifAnim`,
  an elapsed accumulator, and the current frame index.
- `_process(dt)`: advance accumulator, step frame when its delay elapses, set the node's
  texture. Cover the viewport (`Sprite2D`/`TextureRect`, stretch to `screen_rect`).
- Reads the active-gif pick from a settings cell so a menu change applies live.

### 3. Game-time coupling (the gif freezes with the action)
The gif must run on **game time**, not wall-clock, so it freezes during hitlag (the impact
"pop") along with the fighters. We have a clock: `SimState.tick` (u64, +1 per `step()` at
60Hz, `lib.rs:645`). But `tick` does NOT pause on impact — hitlag is per-fighter
(`Fighter.hitlag`, `lib.rs:685`); a frozen fighter early-returns while `tick` keeps
counting. So "felt game time" = exclude freeze frames.

The gif is cosmetic (shell-side, not rollback state), so gate it on the rendered fighters:

- **Freeze-gate (start here):** each visual frame, `frozen = state.fighters.iter().any(|f|
  f.hitlag > 0)`. Hold the current gif frame while `frozen`; advance by `dt` otherwise. No
  sim change. Gives the full effect: gif stops on every hit, resumes after.
- **Sim-frame clock (later, if wanted):** advance the gif by `tick` deltas, skipping the
  deltas accumulated while `frozen`. Ties the gif to the 60Hz match clock so any future
  slow-mo / final-hit slowdown carries the background with it.

On a clean hit both fighters get the same `hitlag` (`lib.rs:1569-1570`), so they freeze
together and the background freeze reads as one beat. `any(hitlag > 0)` also catches the
one-sided cases.

### 4. Library storage (`user://gifs/`)
- `fn list_gifs() -> Vec<GifEntry>` — scan `user://gifs/`, entry = name + path + cached
  first-frame thumbnail.
- `fn save_gif(name, bytes)` — write bytes to `user://gifs/<name>.gif`.
- `fn load_gif(name) -> Vec<u8>` — read back for decode.
- Active pick persisted to a settings cfg (alongside identity), so the background restores
  on next launch.

### 5. Import flow (`Dialog::GifImport`, new dep: `rfd` for native)
- Native: `rfd::FileDialog` (async on web) -> bytes.
- Web: `<input type=file>` via `JavaScriptBridge` -> bytes (rfd's web path also works).
- On bytes: validate as gif, optional downscale, `save_gif`, refresh the picker list.

### 6. Menu wiring (in the XP menu redesign)
- `Route::Background` screen: grid of `list_gifs()` thumbnails + an "Import" tile that
  opens `Dialog::GifImport`; a "none" tile to clear the background. Selecting a tile emits
  `Intent::SetBackground(name)`.
- New intents: `SetBackground(String)`, `ImportGif` (open dialog), and the import-complete
  path that calls `save_gif`.
- The reducer writes the pick to the settings cell; the background node reads it.

## Open questions
- Thumbnail cost: decode-first-frame-only on list, or cache thumbnails to
  `user://gifs/.thumbs/`?
- Size policy: hard cap (reject > N MB / > M px) vs auto-downscale on import.
- Fit mode: cover / contain / tile / stretch for non-viewport-aspect gifs.

## World coupling (added 2026-07-02)

A picked gif is world content, not just a local setting: on pick, `asset_id(bytes)` ->
`put_asset` into the local `WorldStore` (world-protocol.md §T task W1) and emit
`WorldEvent::SetBackground { bg: Some(id) }` (already a variant; non-sim event, host-broadcast
path per §D.5). Peers fold it, find the id in `missing_assets`, and pull the blob P2P (§T task
W2). The background node renders from store bytes, never a path — `user://gifs/` is the import
staging + personal library, the store is what syncs.

## Test contracts (tasking)

Finalized 2026-07-02 for agent dispatch (tests are the contract). Policy pins (orchestrator
defaults, adjustable at review): reject gifs with either dimension > 1024 px or bytes > 8 MiB
(= ASSET_MAX, world-protocol.md §T); fit mode = cover; thumbnails = decode-first-frame-on-list
(no thumb cache until it hurts).

### Task G1 — decode + game-time clock (shell, pure functions, no godot objects in tests)

1. `decode_gif` on a tiny 2-frame fixture (bytes inlined as a const in the test) -> 2 frames,
   each frame's delay_ms matches the fixture, dims match.
2. non-gif bytes -> Err, no panic; empty slice -> Err.
3. a gif over the dim cap -> Err(TooBig) (reject, not downscale — revisit if it annoys).
4. frame clock is a pure fn `advance(anim_pos, dt_ms, frozen) -> anim_pos`: a scripted
   sequence of (dt, frozen) steps shows frozen spans advance nothing, unfrozen spans step
   frames on their delays, and the position wraps at the loop end.
5. freeze predicate: `frozen(state) == state.fighters[..active].iter().any(|f| f.hitlag > 0)`
   — asserted against a SimState fixture with one fighter in hitlag, and against none.

### Task G2 — library, pick flow, world event (shell + core/src/world touchpoint)

1. `save_gif`/`load_gif`/`list_gifs` round-trip through an injected root dir (std::fs under a
   tempdir in tests; `user://gifs/` in prod via the same wrapper).
2. list on a dir with a non-gif file skips it (no panic, not listed).
3. pick flow: `Intent::SetBackground(name)` -> settings cell updated AND the staged world
   event equals `SetBackground { bg: Some(asset_id(bytes)) }`; picking "none" stages
   `SetBackground { bg: None }`.
4. fold already applies `SetBackground` (world/fold.rs) — extend/confirm: fold(seed, [set a,
   set b]) ends with bg == b; fold(seed with bg=Some(a), []) == a (seed default holds).
5. rejoin render source: given a folded state with bg = Some(id) and a store holding the
   blob, the background resolver returns the bytes; with the blob missing it returns None
   and reports the id (the shell queues a Want — W2's job, not asserted here).

Dependency order: G1 is free-standing; G2 needs W1's `put_asset` (world-protocol.md §T).
The import dialog (rfd / JS bridge) and the Godot background node stay UNTESTED surface —
manual verification at review, keep them thin over the tested pure parts.

## Status
W1/W2 (world-protocol.md §T) and G1/G2 all landed 2026-07-02: gif.rs (decode + clock, G1),
gif_lib.rs (library over injected root) + BgSource resolver on WorldRuntime (G2), asset blobs
on WorldStore (W1), AssetWant/AssetChunk transfer in net/src/assets.rs (W2). Remaining
untested surface: the Godot background node, the import dialog (rfd / JS bridge), the
Route::Background picker UI wiring, and full-canvas compositing for gifs using partial
frames + disposal (decode is frame-local today).
