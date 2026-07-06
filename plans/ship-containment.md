# Ship containment: solid bouncy hull, clean entry, coherent rider-follow

Plan (2026-07-06), grounded in a full ship-mechanic code map (same day). Executor: the
`sim-mechanic` agent, main working tree, pin-repro-first, each fix = one commit + a
`plans/ledge-domain.md` changelog entry. Determinism is the gate: every row that touches
the sweep/snap/step-order path must pass a SyncTest session.

Design change recorded: this SUPERSEDES the 97d11f5 one-way-purple decision. The hull is
no longer a one-way membrane; it is a **solid bouncy container**, exit only via the top
hatch. The one-way `OneWay{forward:false}` override at `body/mod.rs:172` is retired.

Map correction: the wall/floor sweeps live in `body/mod.rs` + `body/solid_ink.rs`, NOT
`physics.rs`. `physics.rs` holds ledge-snap / drift kinematics.

## Landed (2026-07-06): rows 1-3 done in main; rows 4-5 remain

Committed to main, green, SyncTest 4p deterministic, `dl --check` clean:
- `6306782` — row 1 (+ ledge-ship-fixes rows 1-4): directional below+outboard grab zone,
  hatch exit works, turbo-glue gone, min-len lips, down-opt-out.
- `beb5d38` — row 2: hull purple walls Solid both-ways + wall/lateral bounce restitution
  (supersedes 97d11f5's one-way).
- `c9a7332` — row 3: entry force-field. Repro implicated TWO bugs: `occupy_intent` now
  requires GRAB (an attack press near the helm was hijacking to Occupy and freezing the
  fighter), and `booster_blast` now exempts contained crew (`ground_ink==SHIP_SLOT`) +
  the seated pilot (a resting body near the hull was launched when anyone thrust).

Signature ripples the refactor merge must reconcile: `try_ledge_snap(n,t,paths,sgn)`
(dropped `allow_container`), `Lip` lost `container`, `emit_path_lips(.., min_len:f32, ..)`,
`Surf`/`WallHit`/`GatedFloorHit` gained `restitution:f32` (transient), baked-solid Wall gate
is now `SideGate::Solid`, `station::occupy_intent(f,items,t,grab)` (dropped `&InputFrame`),
`booster_blast` gained the exclusion check. 5 Tune/MatchTune fields appended
(`ledge_ceil/reach_down/reach_x/lip_bite/min_len`). `hand_anchor`/`hand_reach_x`/`hand_rise`
now dormant (`#[allow(dead_code)]`).

### Row 4 (rider-follow) — DESIGN READY, not implemented (research from the checkpoint)
- Wall-cling ALREADY does both-axis carry (`za_warudo.rs:907`) — needs only direction A
  (post-ink re-pin), NOT B. Only the grounded-on-ink branch (`za_warudo.rs:1314-1365`) is
  x-only and needs B.
- Direction A: a new pass after `integrate_ink`+`resolve_ink_billiard`, alongside
  `repin_mounted` (`lib.rs:326`), correcting each fighter with `ground_ink>=0`/`wall_ink>=0`
  by `real_delta - stale_carry` where `real_delta = paths[slot].pos - snap[slot].pos`,
  `stale_carry = path_surface_vel(&snap[slot])`.
- Direction B subtlety: the grounded branch's y is OVERWRITTEN by `ink_floor_y_near` on
  success, so carried y only matters for the `INK_STEP_MAX` gate + the fall-to-Air resting y.
  Use `carried_y = prev_y + ride.y` in both places.
- UNRESOLVED before coding: is `wall_ink` reliably reset to -1 on landing? Gate the re-pin
  on current `state`, not the raw field, to avoid double-applying a stale wall correction.
- SyncTest is mandatory for this row (touches step order/follow math).
- FILE-BUDGET HAZARD: `za_warudo.rs` is AT its ratchet cap (1670) and `body/mod.rs` AT the
  900 budget after row 2's trims. Any addition needs an equal-or-greater trim/extraction
  first, or `dl --check` blocks the commit.

Row 5 (hull-through-stage-ink layering) — untouched, own plan, design-first.

## 0. Coupling: the exit must land with the containment

Making purple impassable traps the player unless the hatch exit works. The hatch exit is
`plans/ledge-ship-fixes.md` rows 1-4 (directional grab gate + delete `allow_container`).
Those land FIRST in this pass, then the solid hull. Sequence is in section 5.

## 1. Purple = hard solid + bounce, no one-tick tunnel  (user bug: "impassable, multi-bounce in the ball")

Root: `body/mod.rs:159-180` (`impl Randall for InkPath`) gives baked solid fixtures
(`owner < 0 && props.solid`, i.e. the hull) Wall rows a `OneWay{forward:false}` gate.
`gate_admits` (`body/contact.rs:91`) then passes a body moving outward and blocks inbound
— one-way OUT. User wants both-ways-solid so bodies bounce inside.

Fixes:
1. **Solid override**: at `body/mod.rs:172`, hull (`props.solid`) Wall rows become
   `SideGate::Solid` (block both directions), not `OneWay{forward:false}`. Floor rows
   already keep the stroke's own `Solid` gate — unchanged.
2. **Close the tunnel** (user: "even if in 1 tick my ecb is past it from velocity
   interpolation"): the per-axis `sweep_walls` (`body/mod.rs:393`) samples the wall span
   only at THIS frame's `cy`, so a fast body crosses a short purple segment in x during a
   frame it has already fallen past the sample band. The swept backstop
   `sweep_solid_ink_crossing` (`body/solid_ink.rs:28`, commit 2954822) sweeps the full
   one-frame displacement as a capsule against Solid + Ink-owned surfs, Floor AND Wall
   alike. VERIFY its filter (`body/solid_ink.rs:42-52`) admits BAKED (`owner < 0`) Solid
   walls, not only `SurfOwner::Ink`. If it filters on Ink-owner, widen it to include
   `owner < 0 && material == Solid`. After step-1 makes the hull Wall rows Solid, this
   backstop is what makes "impassable at all" true under tunneling — confirm coverage,
   do not assume it.
3. **Bounce**: `bake_ship` (`stage/mod.rs:270-274`) sets `gate_side=Off, solid=true,
   gravity_scale=0, spin_scale=0`. Check `props.bounce`; if 0, set a restitution so a
   body hitting the solid hull rebounds (the "multi bounce" fantasy). The wall-hit
   response (`WallHit` application in za_warudo integrate_collide) must apply `bounce`
   restitution to `vel.x` on the blocked axis, and the solid-ink-crossing clamp
   (`body/solid_ink.rs:57-58`) likewise. If bounce is not currently read on a hull wall
   hit, wire it. Numbers are a Tune/props row, panel-tunable.

Semantic the user stated ("once your ECB crosses me from my back you cannot come through
this direction, at all"): with the hull Wall rows Solid + the swept backstop covering
them, a body is on whichever side its ECB center resolved to and cannot cross back through
a purple segment in either direction. Entry/exit is only the hatch GAP (the open top of
the loop with the two ledges), never a purple wall. No per-body latch state (rollback:
no new Fighter fields); the guarantee is pure geometry + the swept capsule.

Pinned tests (`hull_gate_tests` / a new `hull_solid_tests`):
- body inside the bowl, driven fast at a purple wall -> blocked, rebounds (no tunnel, no escape).
- body outside, driven fast at a purple wall -> blocked (no tunnel in).
- body rising through the hatch GAP -> passes (the gap is not a wall).

## 2. Entry force-field  (user bug: "entering the ball has weird force field, maybe the pilot item or a ledge initiate")

Three candidates from the map; the agent REPROS first to pick the culprit, then fixes so
casual entry preserves momentum (required for the bounce fantasy) and only a DELIBERATE
helm-mount pins:

| candidate | site | force |
|---|---|---|
| helm occupy zeroes velocity | `station.rs:126-127` (`occupy`) | `vel = ZERO` hard kill on mount |
| stationed_step pos-snap | `station.rs:151-155` | teleports body to `SHIP_STATIONS[0]` anchor, `vel=ZERO`, every frame |
| booster exhaust blast | `ship.rs:54-69` (`booster_blast`) | sets `vel = ex*(booster_kb*thrust)`, `hitstun`, `Launched` for ANY body in the annulus, NOT gated to non-pilot/non-contained |
| spurious hatch-lip ledge-snap | `physics.rs:105` `grab_ledge` via container lips | snaps `pos`/`vel`/state `LedgeHold` — reads exactly as a yank |

Likely: casual entry should NOT auto-`occupy` the helm (occupy is for deliberate piloting,
and its `vel=ZERO` kills the momentum you need to bounce). Distinguish entering-the-ball
(fall in, keep momentum, bounce) from taking-the-helm (deliberate input, pin + zero). If
the culprit is the container-lip ledge-snap, ledge-ship-fixes row 3 (delete
`allow_container`, directional gate) already removes it — verify overlap before writing
new code. If it is `booster_blast` catching an entering body, gate the blast to exclude
bodies whose `ground_ink == SHIP_SLOT` (inside the hull) or the seated pilot.

Pinned test: a body falls into the hull with horizontal momentum -> retains momentum
(bounces), is NOT teleported/zeroed unless a helm-mount input fired.

## 3. Coherent rider-follow when the hull moves  (user bug: "when the ball moves it gets wonky")

Root (map, cross-cutting note): step order is FSMs (each runs `integrate_collide`, which
does all rider-follow) BEFORE `integrate_ink` moves the hull that frame (`lib.rs:186-331`).
So contained bodies follow the hull's PREVIOUS-frame pos/vel — one frame stale.
`repin_mounted` (`lib.rs:326`, `station.rs:76-80`) was added to fix exactly this lag for
the mounted CONSOLE, but grounded/clinging RIDERS get no equivalent re-pin. Second defect:
the grounded-on-ink ride-carry is x-only (`za_warudo.rs:1324`,
`n.pos.x += path_surface_vel(&p).x`); a hull moving vertically is followed only via
`ink_floor_y_near` bounded by `INK_STEP_MAX`, so a fast vertical hull move drops the
stander to Air (`za_warudo.rs:1357-1364`).

Fix directions (pick after repro; the agent evaluates, this is the heaviest + most
rollback-sensitive row):
- **A. Post-ink rider re-pin**: after `integrate_ink`/`resolve_ink_billiard`
  (`lib.rs:320-325`), before or alongside `repin_mounted`, re-pin grounded
  (`ground_ink == moved hull`) and clinging (`wall_ink == moved hull`) fighters by the
  hull's per-frame delta (mirror `repin_mounted`'s console fix for bodies). Cleanest, most
  local; matches the existing precedent.
- **B. Both-axis ride carry**: extend the x-only carry (`za_warudo.rs:1324`) to y and
  raise/handle the vertical follow so a vertically-moving hull does not shed standers.
  Needed regardless if the hull is meant to fly vertically with occupants.
- **C. Reorder** hull integration before rider-follow: largest blast radius, rejected
  unless A+B are insufficient (reordering the step pipeline fights the Spine refactor
  landing in parallel — avoid).

Gate: SyncTest MUST pass (this touches step order / follow math). If A+B cannot hold
determinism without a step reorder, STOP and report rather than forcing C.

Pinned tests:
- fighter standing in the bowl, hull driven horizontally -> rides with it, no drift/stutter.
- fighter standing in the bowl, hull driven vertically -> stays planted (does not drop to Air).
- checksums identical across a recorded ship-flight corpus; SyncTest green.

## 4. Hull through stage ink (ledge-ship-fixes 5b, folded)  — investigation, own commit

`Soup::collect` (`body/mod.rs:231-258`) flattens platforms + stage walls + all hull/stage
strokes into ONE swept set with NO owner precedence (`sweep_walls` returns the FIRST
matching wall in iteration order). When the hull overlaps stage strokes a contained body
sees both surface sets and can snap to the wrong one. Two candidate directions (pick after
repro): a contained body sweeps only its container's surfs + platforms; OR a collision
layer on the hull vs stage strokes, Soup filters by the swept body's layer. Keep as its
own commit after 1-3; do not fold into the solid-hull commit.

## 5. Sequencing (each: pinned test green, SyncTest where noted, one commit, changelog entry)

| # | commit | source | gate |
|---|---|---|---|
| 1 | ledge-ship-fixes rows 1-4 (directional grab gate, min-len lips, delete allow_container, down-opt-out) — the HATCH EXIT | ledge-ship-fixes.md | ledge_direction + hull_gate tests |
| 2 | purple Wall rows -> Solid; verify/widen swept backstop to baked solid walls; bounce restitution | §1 | hull_solid_tests + SyncTest |
| 3 | entry preserves momentum (repro -> fix occupy/booster/ledge-snap culprit) | §2 | entry-momentum test |
| 4 | rider-follow re-pin (dir A+B) when hull moves | §3 | rider-follow tests + SyncTest + corpus |
| 5 | hull-through-stage-ink layering (5b) | §4 | own repro + test |

Rows 1-2 are the coupled containment core (solid hull needs the hatch exit). Rows 3-5 are
sequential ship polish. All share the ship/collision file-set — one agent, no parallelism.

## 6. Determinism / house rules

- No new Fighter fields (rollback: the guarantees are geometry + step order, not per-body state).
- New Tune/props rows append (bincode positional); `Tune`/`StrokeProps` grow at the end.
- SyncTest is the gate for §1's backstop widening and §3's follow/step-order change.
- Pre-existing `smash_net::synctest_runs_deterministic` failure (wall-tech, body/mod.rs:617)
  is NOT introduced here; if it still fails on clean main, note it, do not fix in this pass.

## 7. Coordination (section-14 protocol)

End the report with: (a) Backprop suggestions for the smash-sim-mechanic skill / sim-mechanic
agent def, as suggestions only; (b) `.dl`/sprefa rail sketches — candidates: a rail that a
hull `props.solid` Wall row is Solid-not-OneWay (guards a regression back to the one-way
override), and the `oneway-pair-test` rail from core-rx-refactor §8 now inverted to a
`solid-both-directions-test` for the hull.
