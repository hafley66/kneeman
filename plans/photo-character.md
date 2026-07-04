# Photo character: camera -> playable char on Android native, min code (2026-07-04)

Directed: take a photo natively on Android (installed app, off the web export) and become
your own character in-game, goofy on purpose, minimum code. "Ghost image" = the
pose-capture ghost refs (tools/pose-capture, RoA falcon ghosts at /game/poses/): pose
like the ghost, the photo becomes that clip's frame.

## Why min code is actually available

The character pipeline is already pure data, zero sim involvement:
- `assets/roster.json`: characters are rows (`dir`, `scale`, `offset_y`, `clips[]` with
  `files/frames/fps/loop`); clips support `frames: 1` (airdodge is a 1-frame strip
  today), so ONE photo = a valid character (paper-doll idle everywhere), and every
  further pose is just another photo.
- Sprites load from `res://assets/<dir>/` strips; the sim never sees pixels. A photo
  char needs no SimState/netcode/determinism work.
- Engine is Godot 4.7 (project.godot features). Android plugin v2 (4.2+) applies.

## v1 flow (system camera, no in-game feed)

1. In-game "make me" screen: pick a clip slot, show the ghost ref pose (pose-capture
   ref art) as the "match this" card.
2. Launch the SYSTEM camera via an Android plugin-v2 that fires ACTION_IMAGE_CAPTURE /
   gallery pick and returns bytes (GodotGetImagePlugin-Android is the reference shape,
   Godot 4.2+; vendor or reimplement, it is ~a few hundred lines of Kotlin). The OS app
   does focus/flash/retake; we write zero camera UI.
3. Cutout, min-code ladder (stop at the first rung that looks funny enough):
   a. rect scale/offset only (paper doll) -> b. user-dragged circle/ellipse crop ->
   c. luma/chroma threshold alpha. NO ML on-device for v1.
4. Save `user://chars/<name>/<clip>_strip1.png` + a roster row. Seam to add: the shell's
   roster load reads `res://assets/roster.json` today; teach it to merge a
   `user://chars/roster.json` after (one function).
5. Char select: user chars appear in charss like any roster row.

## v2 seams (already in the tree)

- Netplay visibility: peers need the pixels -> `WorldStore::put_asset` (content-addressed
  bytes, blake3 id, ASSET_MAX cap, the SetBackground channel) carries the strip; a
  `SetCharSkin`-shaped event references the AssetId. Same rehydrate path as gif
  backgrounds.
- Live viewfinder with the ghost overlaid translucent over the camera feed (the real
  japanese-game-show experience): needs an in-game camera feed, Godot 4.4+ plugins exist
  (kiwijuice56 godot-android-camera; j20001970 CameraServerExtension). Deluxe only;
  v1 ships without it.
- splat-lab (separate repo) is the 3D scan cousin; this plan is the 2D sprite path and
  shares only the "phone captures you" idea.

## Fences / order

1. roster user:// merge + hand-copied test photo char (no Android at all, proves rows).
2. crop UI (rect -> circle) on desktop with a file dialog.
3. Android plugin capture wiring; permission (CAMERA not needed for ACTION_IMAGE_CAPTURE;
   READ_MEDIA_IMAGES only for gallery pick, verify per target SDK).
4. v2 asset-channel sync, only when wanted.
