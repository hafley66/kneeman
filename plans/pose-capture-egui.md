# Pose-capture egui port: one tool, standalone or in-engine (captured 2026-07-04)

Directed: if the solid.js-style rsx-egui macros work out (gate = the XP cutover
verdict), port tools/pose-capture into egui so it runs standalone AND drops into
Godot without pain.

## What the tool is today

tools/pose-capture: a single static HTML page. Camera (getUserMedia) -> MediaPipe
Selfie Segmentation live cutout -> guided capture of the 14 clips (mirrors
ALL_CLIPS in sprite.rs, idle required, clip_fallback covers gaps) -> exports a zip
of transparent PNGs + character.json that roster::parse_character loads. Persists
per-prefix in IndexedDB. Needs an HTTPS tunnel for phone cameras.

## Why egui makes it two-for-one

The game's menus are already egui inside Godot (the memory-router shell), so an
egui pose tool embeds through the same bridge the menus use -- and the SAME crate
compiles as a standalone eframe binary for the laptop-webcam flow. One UI, two
mounts. It is also the second real consumer of the rsx macro after the game
menus, which is the actual test of "did the macros work out."

## Dependency swaps (web -> native)

| web piece | native replacement | note |
|---|---|---|
| getUserMedia | nokhwa (standalone) / Godot CameraServer frames (embedded) | phone case becomes the Godot-on-Android build -- no HTTPS tunnel ever again |
| MediaPipe Selfie Segmentation | ONNX portrait-matting model (MODNet / u2net class) via ort or tract | quality parity is THE port risk; validate first |
| IndexedDB | plain directories under the tool's data dir | captures become ordinary files, git-able |
| zip + manual import | write the roster layout directly (user:// merge, plans/photo-character.md) | embedded mount can skip the zip entirely: capture -> playable |
| canvas compositing | egui TextureHandle per preview frame | one texture upload per camera frame, well within budget |

## Phases (each lands alone)

1. **UI port, zero ML, zero camera.** eframe standalone: rsx-egui screens for the
   clip rail / frame grid / prefix header; file-drop or file-picker supplies
   images; slice + export writes the roster layout. Proves the macro on a second
   app and already replaces slice_sheet.py for sheet workflows.
2. **Cutout.** ONNX matting behind a trait (input RGBA, output alpha). Bench the
   candidate models on real captures BEFORE wiring UI; if none match MediaPipe,
   the tool still ships with photo-in/manual-threshold and the web page stays the
   segmentation front end.
3. **Live camera.** nokhwa capture thread -> texture preview -> countdown/snap
   parity with the web tool.
4. **Godot embed.** Mount the same screens through the menu bridge; camera frames
   from Godot on Android (the photo-character plan's native path); write straight
   into user:// roster and hot-load the character.

## Fences

- The tool is dev/create tooling: no rollback, no SimState, no core dependency
  beyond roster parsing (which is already the shell's job).
- rsx macro gaps found here feed the macro lab, not workarounds inside the tool.
- Keep the web page working until phase 3 reaches capture parity; it is the only
  phone path until the Godot-Android mount exists.
