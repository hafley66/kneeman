# Move language: moves as timeline scripts, contact as an overlap graph

Design (2026-07-06), from a working session that started as "what is the closed kanji-radical
alphabet of a character" and converged on a different answer: the enum-verb model (`SpecialKind`)
was a local optimum, and the right base language is the tier-2 move-script (`timeline!`, mod-api.md)
promoted to the base, plus one genuinely new piece — a rock-paper-scissors contact model over an
overlap graph. This plan captures the decomposition; it is NOT yet scheduled. Companions:
`plans/mod-api.md` (tier 2 = the VM this promotes), `plans/charspec-axes.md` (the axes this
subsumes), `plans/body-unify.md` (the "solver proposes, mechanic disposes" override shape this
mirrors for combat), `plans/core-rx-refactor.md` (the `Effect` sink this routes hit outputs into).

## The hard line (keep it): FSM stays match arms, only MOVE BODIES become scripts

mod-api.md rule 2 stands. `reduce_next_state` / the `CharState` transitions stay plain exhaustive
match arms — control flow, borrow-checked, `.dl`-visible, rollback-debuggable. This language scripts
the *content of a move* (its boxes + displacement over frames), never the state machine that selects
moves. `Morph` stays a verb because it is an FSM concern (writes `char_id`), not a move body.

## Scope: this is an ENTITY-BEHAVIOR language; Smash and Zelda are presets, not genres

Thinking past the Smash roster (2D fighters, platformers, 2D-Zelda topdown) yields the real scope:
there are two orthogonal layers, and only Layer 1 is this language.

- **Layer 1 — entity behavior (THIS language).** How one body acts frame-to-frame: movement, attacks,
  items, projectiles, collision response. Windows + handlers + boxes + RPS + spawn + material. Genre-
  agnostic — it covers the entity side of essentially every 2D action game. Smash's 20/22 archetypes,
  SF-style specials/cancels/supers, Mario movement/enemies, Zelda sword-arcs/bombs/boomerang, AND the
  ship all live here.
- **Layer 2 — world logic (NOT this language; see world-protocol.md / world-mapping.md / lovers-ship.md).**
  Rooms, camera/screen transitions, spawn waves, keys/locks/switches, quest flags, dialogue, inventory
  persistence, win conditions. About the WORLD, not one entity — different clock (room/event, not the
  per-frame move clock), different state (persistent, not per-match rolled-back).

**Genre is a point in Layer 1's value-space, not a new language — the ship proves it.** A zero-g ship
in an asteroid field driven by a Smash fighter is Smash × 2D-Zelda, built with NO new rule kind: just
`gravity: 0` (body-fact) + `displace-basis: aim` (steer, already shipped) + mount/`on-thrust` handlers
+ hull material. Flip gravity on and displace on facing, same character is a platform fighter. The two
games share Layer 1 completely and differ only in Layer 2 — which is WHY the mix works.

Four small Layer-1 primitives the cross-genre view adds beyond the Smash-only survey (all data flags):
`displace-basis: facing|aim|homing` (exists for the ship); **input-sequence selection** (motion inputs
— the one new selection kind, a predicate over an input sequence in a window); `seek: owner|nearest|aim`
(boomerang return, homing, tether); and **persistent per-entity resource** (hearts/rupees/ammo — the
one boundary case straddling in-match `meter` (L1) and world-inventory (L2); decide which side owns it).

The two walls stay two, unchanged by going broad: a **second input stream** (Ice Climbers / co-op AI
puppet — the rollback input contract) and **true world-progression** (Layer 2, a different language).
When the rule-survey lands its counts, the design question is not "does this cover Smash" but "which of
the 12 rule-groups are Layer 1 (universal) vs secretly Layer 2 (world logic leaking into entity rules)."

## 0. The finding that motivated this (the "distinct code path" test)

A symbol earns a place in the closed alphabet only if it needs a distinct CODE PATH. Anything
expressible as a point in an existing struct's number-space, or as a composition of other symbols,
is not a radical. Applied to the shipped + proposed `SpecialKind`:

| verb | verdict | why |
|---|---|---|
| Punch / Lunge / Fall | collapse to one **Displace** | `run_special` arms are byte-identical: `n.vel = Vector2::new(n.facing * m.move_x, m.move_y)`. Three points in the `(move_x, move_y)` plane, not three verbs. |
| Rise | real (barely) | ends in `Helpless` if airborne + gravity-exempt gating — a terminal-state branch, not a velocity difference. Under the script model it becomes a Displace track + a `Transition → Helpless when airborne`. The name dies. |
| DiveGrab | real | routes contact through `resolve_grab` (latch/throw), emits no hitbox — a different contact code path. |
| Missile | real | touches the item array (spawn). |
| Thunder | collapse: `Missile + caps` | Thunder ⊇ Missile: spawn + a steer stance + `on_touch(owner) → launch`. "Steerable" is already `ItemSpec.steered` (a data flag); the self-hit is the bolt's own `on`-rule. No Thunder verb. |
| ChargeHold | collapse: input predicate | "release routes to another verb's payload" = a two-stage input pattern (a selection predicate), a prefix on another verb, not a parallel verb. |
| Morph | real | writes `char_id`. FSM concern, stays. |

So the honest orthogonal special-verb alphabet is ~5 (Displace, Grab, Spawn, Morph, and Rise-as-a-
terminal-flag), not the 9 the plan was drifting toward. The raw enum inventory across core is 161
variants (48 of them `CharState`); the "distinct code path" filter sheds a large fraction — the
Punch/Lunge/Fall pattern repeats (`TechInPlace`/`TechRoll`, `Roll`/`SpotDodge`, several `Act` rows).

## 1. The architecture — three tiers by data-flow direction (open with this)

The whole design rests on one rule for what lives where, and it is about data-flow direction, not
category. **A value lives in the rolled-back sim iff it is consumed in a later frame than the one
that produced it.** Everything else is either derived-transient (recompute) or a terminal output
(runtime Effect). This is why arbitrarily rich moves cost near-zero rollback state.

| tier | example | reconciled by | in the checksum? |
|---|---|---|---|
| **Static content** | the move scripts — box trees, transform tracks, timelines | lobby hash-and-"got it"; ship `.charb` bytes ONCE on mismatch (mod-api.md rule 1). Constant across the match. | no; never on the wire per-frame |
| **Derived / transient** | the live box set this frame; `tunes`/`bodies` snapshots | recomputed each frame from `(state, frame) + static content`; born and dead inside `step` | no (same pattern as step.rs phase-locals) |
| **Rolled-back state** | which move + how far in (`Fighter.state` + `Fighter.frame`, already tiny) + the `HitGrid` | ggrs save/restore | yes |
| **Runtime Effect sink** | the spark vfx, hitlag freeze visuals, screenshake, hit sfx | emitted as `Effect` descriptors, executed by the shell on frame-confirmation, DROPPED on rollback (the rx refactor's channel) | no |

Consequences pinned so they are not relitigated:

- **No box geometry ever crosses the wire, ever.** Both peers derive the identical box set from the
  synced `(state, frame)` clock + the identical static script. "When the move started playing" is
  just `now − Fighter.frame`.
- **Move complexity has zero rollback cost.** A 40-box multi-hit script and a 1-box jab re-simulate
  from the same `(state, frame, grid)`. Adding a character adds static content (lobby-hashed bytes),
  not per-frame state or netcode payload.
- **The hit ALGORITHM is already "runtime"** — the overlap test + RPS resolution is pure code, re-run
  each frame, stores nothing.
- **The hit MEMORY (`HitGrid`) is the one irreducible cross-frame residue** — a hit on frame 5
  suppresses re-hits on 6-7, so the mark is produced on 5 and read on 6+. It cannot be derived from
  `(state, frame)` (it depends on the *position history* since activation); re-deriving would be
  O(move-length) per frame AND need the unstored history — strictly worse than ~8 bytes of grid.
- **The hit OUTPUTS leave the world** via the Effect sink. The trap this avoids: hit-tracking in a
  non-rolled-back layer desyncs — after a rollback the sim re-simulates the corrected timeline while
  the runtime's tracking still reflects the mispredicted one. Anything that feeds BACK INTO the
  deterministic sim must be inside it; only terminal outputs may leave.

Net new SimState across the whole language: **`HitGrid` (fixed-size Copy bits) + `mode`/`meter` if
those axes are taken.** Three-ish fields for an unbounded move vocabulary.

## What this language is FOR: the Godot editor round-trip

This language is not an internal refactor with a nice shape. It is the **serialization format between
a Godot character editor and the hashable deterministic core.** Godot is the mutable authoring surface;
the language is the compiled, content-hashed artifact the sim runs. The round-trip:

```
Godot editor (mutable attrs: boxes, tracks, curves, role menus, meter widgets)
   ── lower ──▶  language facts (.charb canonical bytes)  ── hash ──▶  lobby "got it"
   ◀── load ───  (same bytes rehydrate into inspector widgets for re-editing)
                                    │
                          static-content tier ─ never on the wire, constant across the match
```

The editor edits Godot-side attributes; those translate DOWN to language facts; the facts serialize to
canonical bytes and content-hash; the hash is what peers exchange at lobby (mod-api.md rule 1). Editing
is bidirectional — the same bytes must rehydrate into the Godot inspector, so lowering is a two-way seam.

**This is what forces the override doctrine to split, and it makes the split decidable.** "Smash logic
exists WITHIN the generic resolver as overrides" (body-unify.md step 4) is true, but an override is one
of exactly two things, and only the editor round-trip tells them apart:

| override kind | what it is | editor-authorable? | in the hash as… |
|---|---|---|---|
| **parameterized** (DATA) | a fixed code path's *inputs*: `knockback_units(bkb, kbg, angle, weight)` with the numbers chosen per move; a meter's cap/rate; an anchor's offset; a role assignment; a curve's control points | **yes** — Godot widgets, lowers to `.charb` facts | the content bytes |
| **code** (VOCABULARY) | the fixed interpreter itself: `collide()`, the `knockback_units` *function*, `interact(Role,Role)`, the FSM skeleton, a grip predicate | **no** — this is the closed set the editor selects FROM | an engine-version stamp; different versions mismatch and refuse |

So `knockback_units` is not vestigial (debt #5) and it is not editable-as-code either: the **function is
fixed vocabulary**, its **parameters are editable facts**. Smash's ~80 characters are almost entirely the
first row — the *same* knockback function, *different numbers per move* — which is exactly why an editor
can build them without a programmer. A character that needs the second row (a genuinely new response the
parameter space can't express) is a **developer** action: it extends the vocabulary, bumps the version
stamp, and only then does the editor expose the new widget.

**This is the real reason orthogonality is the whole game.** The editor can only compose from the closed
vocabulary. Every non-orthogonal bespoke code path is a character the editor CANNOT make — it's a dev
task instead of a design task. The "distinct code path test" restated in editor terms: *does this force
new vocabulary, or can the editor compose it from primitives that already exist?* Shrinking the radical
set is not elegance for its own sake — it is directly the count of characters authorable without touching
Rust. The four nouns (window/handler/anchor/meter) are the editor's widget categories; the closed role
+ effect enums are its dropdowns; the fixed functions behind them are the vocabulary the version hash
pins so both peers compute bit-identically.

### Don't build an editor — the Godot shell (4.7) already IS one

We do not author a bespoke UI. Every widget category above maps onto a built-in Godot 4.7 editor surface;
the character is a custom `Resource`, and Godot's own inspector/timeline/viewport edit it for free. The
only code we write is the schema, the bake, and the load-back:

| language piece | Godot-native editor surface (zero bespoke UI) |
|---|---|
| **box-tree** (BoxNode: shape, role) | a scene of `Node2D` + `CollisionShape2D`/`Area2D`; edit shapes with the 2D viewport handles; the tree IS the box hierarchy |
| **window / timeline / transform-track** | `AnimationPlayer` — its track editor gives keyframes, Bezier curve tracks (the displacement/`hang_vel` curves), and **call-method tracks** (the `handler` events: `on_flip`, `on_thrust` become method-call keys) |
| **meter / role pick / knockback params / body attrs** | `@export` vars on the `Resource`: enum → dropdown, `@export_range` float → slider, `Curve` → the built-in curve editor, `Vector2` → the inspector's vector field |
| **the whole character** | one custom `Resource` (`.tres`), authored entirely by Godot's stock inspector |

The bespoke code is small and all at the **translation seam**, not the UI:
1. a `Resource` schema mirroring the language nouns (`@tool` so it lives in-editor),
2. a **bake** step (`@tool` button or `EditorExportPlugin`) that lowers the `Resource` tree → canonical
   `.charb` bytes — the deterministic fixed-point representation the **Rust core** hashes (Godot's f32
   `Curve`/`AnimationPlayer` values are quantized at bake, never trusted raw — Godot authors, it never
   runs the sim),
3. an import/load-back (`EditorImportPlugin` or the same `@tool`) so `.charb` rehydrates into the inspector.

Godot is the mutable front-end; the Rust core is the only thing that hashes and simulates. The seam is
the ~3 pieces above, not a from-scratch editor.

### The two open joints, resolved by the editor test

Running the two soft joints through *"can a designer pick it from a Godot widget, or does it need Rust?"*
lands both in the same place — the variable part is data, the fixed part is vocabulary:

- **states-outside-FSM (#3: station, Morph) → MODAL OVERLAY, not new `CharState`s.** The decision the debt
  ledger left open resolves toward overlay. A *stationed* fighter is `anchor` (rider slaved to the mount
  body, the third noun) + a `frozen` mode (FSM-skip) — both already widgets: pick the mount, set the
  offset/release, flip the mode. *Morph* is a `handler` effect that writes `char_id` (swap which `.charb`
  is active) — a dropdown target, pure data. Neither needs a new Rust match arm, so neither should be
  promoted to a `CharState`: the editor can compose both from `anchor` + `mode` + a `char_id`-swap effect
  that already exist. Promoting them to FSM arms would put them on the *code/vocabulary* side (dev-only)
  for no reason — the overlay keeps them designer-authorable. The hard-line rule holds: the 48 arms stay
  fixed vocabulary; station/morph are overlay DATA on top.
- **RPS 5×5 (`interact(Role,Role)→Winner`) → the matrix is VOCABULARY, the role pick is DATA.** The 25
  cells are a global rule (grab beats shield, shield beats hit, counter beats hit) — authored ONCE, in
  the version hash, identical for every character. So the corner cases (Grab×Counter, Guard×Grab) are a
  one-time engine decision, NOT something the editor exposes. What the editor exposes is a single dropdown
  per box: *which role does this box carry.* `interact` the function is fixed vocabulary; `box.role` is
  the editable fact. This is why the 5×5 doesn't need to be per-character authorable — it never was
  character data.

Both joints resolve by the same cut the Godot round-trip forces everywhere: **the selection is a widget,
the resolution is a version-pinned function.**

## The rule catalog + the THIRD noun (from the 2026-07-06 survey)

An exhaustive reverse-engineering of `core/src` into declarative rules (the full catalog is the
survey artifact; counts here). **≈250 distinct rules across 12 groups**, item-behavior table ~300
cells across 14 kinds. Groups: body facts (94: CharData 36 + CharSpec-kit 32 + MatchTune 26),
frame properties (9), displacement (6), boxes (17), contact outcomes (~30), handlers (22), spawns
(6), effects (5 kinds/5 sites), materials (22), item behavior (10 flags × 14 kinds), selectors
(~22), transitions (~30). Most are `[expressible]` today; **14 are `[NEW]` primitives** the language
must add: `hang_vel` velocity-clamp track, super-armor per-window flag, aim-source axis (facing vs
stick), position-pin displace mode, authored hurtbox, `Counter`/`Convert` role, `Caps{steerable,
absorb,reflect}`, special-move `Spawn` verb, booster sector-blast, ledge-snap-as-role, break-impulse,
Effect descriptors (screenshake/spark/sfx — hitlag is a sim-fact today, should be an Effect), and
positional guard (shield as a bubble box, the headline win).

The survey found the model needs a **third noun** — a GEOMETRIC one (not `bind`; that reads as the
functional-programming monad op). Windows (time-triggered) and handlers (event-triggered) do not
express one thing: entity A's transform slaved to entity B over many frames.

> **anchor** — A is positioned relative to B's coordinate system until a release event; A scrubs its
> own ground state while anchored. This is CSS Anchor Positioning (an element placed relative to an
> anchor element) / absolute positioning against a containing block. (Not "tether" — that word is
> already the ranged-grab/zair archetype in charspec-axes.md; a tether-recovery is one INSTANCE of
> anchor, not the primitive. "anchor" also generalizes the term the station code already uses.)

Grab-hold (throw.rs pin), station-mount (station.rs anchor), ledge-hang (`ledge_ride`), and ship-
rider (`step::repin_ink_riders`, built in ship row 4) are the SAME primitive, hand-rolled four times,
each fighting the "grounded" invariant separately. `anchor { to: <body>, offset: Vector2, release:
<predicate> }` unifies them. Without it every grab/mount/ride mechanic stays bespoke. Add it as the
third block type beside `window` and `on`.

The four survey "resisters" resolve as: (1) cross-body pinning → the `anchor` noun above; (2) the ship
booster field → a `Push`-role box with an annulus `Shape` + `:owner`/containment selector (box +
shape + predicate, no new concept); (3) `hurtbox()`/`intangible()` pose-as-code → the PORT (hurtbox
becomes an authored `Hurt`-role box, giving the resolver both sides as data); (4) station/morph as
states outside the 48-arm `CharState` enum → DECIDE: promote to real `CharState`s (Stationed/Morphing)
or a modal-overlay. Only (1) needed a new primitive; the rest are ports or decisions.

### The FOURTH noun: `meter` (a declared time-varying scalar — CSS animations)

Same "hand-rolled N×" shape as `anchor`, found in the survey's ~6 scalar timers: `badge_gas[N]`
(wear), `ac_gas` (fuel), `Item.gas` (use-meter), `Fighter.charge` (smash bank), `arm_cd`/`qb_cd`
(cooldowns), `shield_hp` (regen/decay). Each re-implements tick + clamp + pause + boundary action.
One declarative rule, and CSS animations are the exact model: the declaration says the start/end
semantics, the runtime interpolates and owns interruption.

> **meter** — `meter <name> { cap, fill|drain: rate when <cond>, pause-when: <cond>, reset-on:
> <event>, at-empty: <action>, at-full: <action> }`. The runtime ticks, clamps to `[0,cap]`, fires
> the boundary action, and honors interruption. `pause-when: hitlag` IS today's `if hitlag != 0
> { return }` in `wear::tick`/`ac_gas`; `reset-on: state-exit` is the `charge_mult` leak-guard;
> `at-empty: clear-badge` is `badges &= !bit`.

The rollback twist (where CSS bends): a CSS animation's value is cosmetic/runtime; a gameplay meter's
value is **authoritative sim-state** (a draining meter at frame N changes frame N+1). So it splits
three-tier like everything else — declaration = **content** (lobby-hashed), tick/clamp/interrupt =
**runtime code** (pure, re-run each frame, the "engine"), the current value = **one sim-fact scalar**
in SimState (the one part CSS has no equivalent for). Subsumes charspec-axes axis A (the generic
meter) and generalizes it from one field to a declared rule per quantity.

**The six axes of a meter.** Every hand-rolled timer is a point in this space; the axes are what an
editor exposes as widgets:

| axis | values | distinguishes |
|---|---|---|
| direction | fill / drain | charge (fill) vs fuse/gas/lifetime (drain) |
| drive cond | always / while-held / while-active | lifetime ticks always; charge while held; gas per use |
| boundary action | despawn / detonate / launch / enable-release / break / exit-stance | what at-empty/at-full *does* |
| **reader** | self / **another entity** | item reads its own gas; a caster's FSM reads its *bolt's* liveness ← the hard one |
| persistence | per-move / per-entity / per-stock | dies with the move vs banked on the `Fighter` |
| rollback tier | value = sim-state; cap/rate/cond = content | the CSS-less twist above |

The five that exist today are all `reader: self`: `Item.gas` (drain·per-use·despawn), bomb/rocket
fuse (drain·always·detonate), `Fighter.charge` (fill·while-held·payout·**per-entity**), `shield_hp`
(fill+drain·break·per-entity), `ac_qb_cd` (drain·enable-release·per-entity).

**`reader: another-entity` is the one axis none of the five cover — and it dissolves debt #7.** "The
FSM watches its own projectile" (Thunder's stance exit: *is my bolt still alive?*) is not a special
seam to build; liveness IS a meter (the bolt's `lifetime`), and the caster's exit is a handler
predicate `on caster.bolt.lifetime == 0 → recover`. Build the cross-entity meter read once and every
"special that reacts to its own spawn" (Thunder/PKT2, Snake mortar, Villager Lloid, homing-steer
exits) falls out — no timeout approximation. The `Fsm` phase already snapshots items read-only, so
the channel is a predicate lookup, not new plumbing.

**The `persistence` axis resolves the L1/L2 boundary** (§Scope's straddling case): **per-move** meters
carry no SimState (derived from `Fighter.frame`); **per-entity** meters (charge/shield/cd) are the ones
whose *value* lives in `Fighter` (in the checksum); **per-stock/match** would be a third tier — none
exist yet, so the cut is "per-entity = `Fighter` field, world-inventory = L2."

The language is now four nouns → the three-tier sink: **window** (time-triggered), **handler**
(event-triggered), **anchor** (transform-slaved to another body), **meter** (a ticking scalar, read by
self OR another entity).

## 2. Type signatures (the language)

```rust
// A move is an SVG `<g transform>` TREE. The GROUP PARENT's Timeline animates its center; its
// CHILDREN (boxes) sit in the parent's LOCAL frame and "play on the center" — they ride every diff
// the timeline applies. That riding IS `anchor`, and Godot gives it for FREE: parent Node2D +
// AnimationPlayer (the timeline), CollisionShape2D children, transform inheritance = children on the
// center. Nests to a tree (a child may be a sub-group). The tree is STATIC CONTENT (arena-indexed in
// .charb, rides the handshake), so depth + box-count cost ZERO rollback state.
struct Move { root: Group, edges: [Edge; MAX_EDGE] }
struct Group { track: Timeline, children: [Child; MAX_CHILD] } // parent transform + local-frame kids
enum Child { Box(BoxNode), Sub(GroupId) }                       // leaf hitbox | nested <g> (arena index)

// A move BODY's timeline holds only PER-MOVE authored deltas: displacement, velocity, and TURN —
// ONE thing, a physical diff applied at a frame, not separate structs. "turn rate" is not a knob;
// it's the coefficient of an Aim-sourced heading diff. Punch/Lunge/Fall are three keyed Pos tracks.
// Gravity/drag are NOT here — they're environment globals (below). Same mechanism, diff (source,axis,coeff).
struct Timeline { keys: [Key; MAX_KEY] }
struct Key { window: Range<i64>, diff: Diff }
enum Diff {
    Pos(Vector2), Vel(Vector2),                       // clock-keyed displacement / velocity set (px, px/s)
    Steer { source: AimSource, rate: f32, max: f32 }, // INPUT-sourced heading diff; `rate` IS the turn rate
}
enum AimSource { Stick, CStick, Facing, Helm }        // [NEW] axis from the survey

// GRAVITY is an ADDITIVE VECTOR SUM computed each frame, NOT a single-override slot (directed 2026-07-06):
//   effective_gravity(fighter) = char.ecb_gravity + stage.gravity + Σ active_hazard.gravity + move.mode_grav
// Contributions FOLD (additive vectors): an invert-hazard adds ~(-2×base), two hazards sum, zero-g
// (Thunder/ship/Zelda) is a contribution that cancels base to ~0. Rollback-clean: the total is DERIVED
// each frame from active sources (never STORED → no accumulation drift); only the sources are state
// (char base = content, a hazard's on/off = its own item state). percent_scale(pct, debt #5) scales the sum.
// CAMERA turn is the cosmetic twin (shell reads the summed direction; Effect sink, dropped on rollback).

// COMPOSITION PRINCIPLE (directed 2026-07-06): it's the DOM — a CHAIN OF DIVS with transforms. Expect
// MULTIPLE of any modifier and COMBINE them down the chain, NEVER a single override slot. Same rule for
// every quantity, only the FOLD OPERATOR changes:
//   • transform (the div/group chain)  → matrix COMPOSE (×)   ← the canonical case; parent∘child∘…, = anchor
//   • gravity / velocity contributions → vector SUM (+)
//   • drag / percent / speed scalars   → PRODUCT (×)
// Recomputed each frame from active sources (never stored → rollback-clean, no drift). The single-slot
// "override" is the anti-pattern; the default shape is always "a set of contributions + a combine rule."
// This is what lets effects overload/stack without bespoke wiring — and it's why the box tree, gravity,
// and status effects are ALL the same shape: a chain/set folded by its operator, exactly like CSS.

// COLLISION LAYERS = Godot collision_layer/mask (built-in, the panel IS the editor). A body carries
// a MASK of which surface classes it collides with. Thunder's mask = {Solid} — passes Soft (light
// plats), stopped by walls. A background trophy's mask = {} — "in the background", goes anywhere.
// This is body-unify.md's FILTER stage expressed as DATA: the mask is the FIRST filter (does a contact
// exist for this pair at all?), THEN SideGate (Solid/Soft/OneWay) is the geometry filter, THEN
// collide() solves. No new pipeline stage — the layer/mask is just authored filter bits.
struct Body { layer: LayerBits, mask: LayerBits }  // small bitmask; Godot's layer panel edits it

// A box is a node: a frame window, a shape, an RPS role, and its own on-collide rule.
struct BoxNode { window: Range<i64>, id: u8, shape: Shape, role: Role, on: Contact }
//                                         ^Hitbox.id + refresh ALREADY exist as the dedup primitives
//               ^Shape (Ball/Cuboid/Segment/Capsule) ALREADY exists (geo.rs:55)

// THE NEW PIECE: contact roles as rock-paper-scissors.
enum Role { Hit, Guard, Counter, Grab, Hurt }
enum Contact { Effect(HitEffect), Convert, Absorb, Reflect, Catch }
enum HitEffect { Launch, Bounce, Trip, Bury, Freeze, Paralyze }   // "hit = launch/bounce/trip/..."

// Capabilities are flags any active thing carries — held item, spawned bolt, fighter mid-move.
// "anything can be held or in use and activate c-stick control." Thunder dissolves into this.
struct Caps { steerable: bool, absorb: bool, reflect: bool }

// THE EDGE: the FSM, embedded as DATA. An intent is an EVENT, not just a move-trigger — the same
// Intent that STARTS a move at neutral can BRANCH the current one mid-flight ("when this intent
// during this, do diff velocity"). An edge fires on an event, optionally scoped to a window, and
// either writes an effect or jumps to a CharState. In-move branches are pure data; state jumps pick
// from the CLOSED CharState set (a dropdown). The 48 match arms stay vocabulary; the edges BETWEEN
// them are authored. This is how the state machine embeds without breaking the hard line.
struct Edge { on: Event, during: Option<Range<i64>>, then: Then }
enum Event { Intent(Intent), Contact(Role), Meter(MeterRef, Cmp, f32), Timeout(i64) }
enum Then { Displace(Vector2), Vel(Vector2), Spawn(SpawnId), Retarget(Aim), Goto(CharState) }

// MOTION MODE: the physics regime a body runs under. Thunder-bolt == ship == Zelda-topdown == ONE
// mode {gravity 0, drag 0, aim-steer}. Genre is a POINT in this value-space (Scope's claim, literal).
// `mode: i8` in SimState selects the block; gravity = base * mode_gravity * percent_scalar (debt #5).
struct Mode { gravity: f32, drag: f32, steer: Option<Steer> }

// STEER: the "physical feel" of aim-control, as DATA — the feel IS the numbers. The integrator is
// fixed vocabulary (fixed-point, NO trig: cos/sin aren't bit-identical across platforms, station.rs).
struct Steer { aim_source: AimSource, turn_rate: f32, accel: f32, max_speed: f32 } // deg/frame, px/s^2, px/s
enum AimSource { Stick, CStick, Facing, Helm }   // [NEW] axis from the survey

// Move SELECTION = intent-binding + a buffer-window predicate. "charge" and "comboed with this =
// diff animation" are selection rules, NOT verbs. Reuses the existing buffer machinery.
struct Loadout { slots: [Select; N_INTENTS] }
struct Select { intent: Intent, window: i64, combo_with: Option<Intent>, move_id: MoveId }
//              ^Lane/Action/IntentLane buffer ALREADY exists (state.rs); flick_x_age/smash_window
//               ALREADY does "held N frames -> different move" for smash-vs-tilt, b_rev_window for b-reverse.
```

## 3. Contact resolution — an overlap graph, not a pairwise winner

Boxes overlay each other; a move is a live SET of boxes; a frame produces a SET of outcomes.
Multi-hit is the default, not a case. The pairwise `beats(a,b) -> one winner` sketch was wrong.

```rust
// per frame: ALL live boxes across every fighter+item, tagged. Fixed-size (rollback Copy). The cap
// is "how many boxes can be live at once", NOT "one hit per move".
struct LiveBox { owner: u8, id: u8, role: Role, shape: Shape, on: Contact }
type Frame = [LiveBox; MAX_LIVE];

fn resolve(f: &Frame, grid: &mut HitGrid) -> ArrayVec<Outcome, MAX_OUT> {
    let mut out = ArrayVec::new();
    for (a, b) in overlapping_pairs(f) {                 // many pairs -> many hits, same frame
        if grid.connected(a.owner, a.id, b.owner) { continue }   // per-(box,victim) dedup
        match interact(a.role, b.role) {                 // RPS resolves PER PAIR
            Land(effect) => { out.push(effect on b); grid.mark(a.owner, a.id, b.owner) }
            Guarded      => {}                           // b's guard box covered THIS a-box only
            Converted    => { /* counter banks a's damage, flips b to swing */ }
        }
    }
    out
}

// HitGrid: per (attacker, box_id, victim) "already connected" bit — Melee's it_hit mask.
// Fixed size MAX_PLAYERS x MAX_BOX x MAX_PLAYERS = 4*4*4 = 64 bits = 8 bytes. Rollback Copy.
// THE one new cross-frame SimState field. `refresh` re-arms a slot for repeating multi-hits.
struct HitGrid(/* 64-bit mask, or [u16; MAX_PLAYERS] per-attacker */);
```

Two properties fall out, both wins over today's model:

- **Multi-hit is free.** A rapid-jab is one box whose `refresh` re-arms the grid every K frames. A
  two-box tipper lands BOTH boxes if they overlap different victims; `id`-priority picks one when they
  overlap the same victim. Deletes the `frame == hb.start` one-hit hack (which exists today ONLY
  because there is no grid to write into).
- **Guard becomes positional, for free.** A guard box nullifies only the attacker-boxes it
  geometrically overlaps. A hit box reaching a part of the victim the guard box doesn't cover LANDS.
  Poke-under-shield, crossup, disjoint-beats-shield become geometry, not rules. Shield stops being a
  global `CharState` and becomes a bubble box — which is what Melee/PM shield actually is, and what
  body-bus already hinted (`guard()` is an enum; shield is itself punchable and timed).

## 4. Instance lifetimes

- `Move` / `Loadout` values: const presets in `chars/*.rs`, or decoded from `.charb`; one copy per
  roster row inside `Tune`, resolved per-tick via `for_char`. Same life as `CharSpec` today.
- The interpreter and the resolver hold nothing — ZSTs (Slice phases), reading the borrowed `Move`
  and writing the fighter + grid. Same as every step phase.
- `LiveBox`/`Frame`: born in the contact phase, dead at its return. Never stored.
- `HitGrid`: lives in SimState for the whole match; re-armed per activation via `id` windows +
  `refresh`; cleared on move end.
- Hit `Outcome`s that are pure output (vfx/sfx/hitlag visuals): become `Effect` descriptors, owned by
  the shell runner's buffer, executed on frame-confirmation or dropped on rollback.

## 5. Storage layout, reads/writes, uniqueness

- SimState growth across the whole language: `HitGrid` (8 bytes) + `mode: i8`/`meter: f32` if the
  overlay/meter axes are taken. Bincode positional, append-only.
- Static content (`Move`/`Loadout` arrays) grows `Tune`/`CharSpec` by append; rides `Seed`/`canon`;
  lobby-hashed. No per-frame wire cost.
- Reads: the contact phase reads the derived `Frame` (built from `state`+`frame`+scripts) and the
  grid. Move selection reads the intent buffer.
- Writes: `resolve` writes fighter state consequences (damage/kb/grid marks) into SimState and pushes
  outputs to the Effect sink. Grid marks are the only cross-frame write the contact system makes.
- Uniqueness: one grid per sim; one resolver; one `Role`/`HitEffect`/`Caps` vocabulary matched in one
  place; `char_id` remains the only identity, branch-free outside `for_char`.

## 6. What stays closed vs dissolves (migration)

| closed alphabet (small — the real radicals) | dissolves into open script/data |
|---|---|
| VM instructions (~6: Displace, OpenBox, Gate, Flip, Spawn, Transition) | move timelines (Punch/Lunge/Fall/Missile/Thunder all become data) |
| `Role` (Hit/Guard/Counter/Grab/Hurt) | intent->move bindings (loadouts; move-stealing) |
| `Shape` (4, exists) | transform tracks (px/game-unit facts) |
| `HitEffect` (Launch/Bounce/Trip/Bury/Freeze/Paralyze) | physics numbers as facts, via the Paths surface (row 10, landed) |
| `Caps` flags (steerable/absorb/reflect) | selection windows (charge = buffer-window data) |
| `CharState` (48 — FSM skeleton, stays match arms) | — |

Closed-alphabet drops toward ~25 true radicals (roles + shapes + effects + caps + VM ops) plus the 48
`CharState`. `AttackData`/`SpecialKind` migrate: `AttackData` becomes a degenerate one-window `Move`;
each `SpecialKind` arm becomes a preset `Move`; `run_special`'s velocity-set arms become Displace
tracks; `DiveGrab` becomes a Grab-role box; `Missile`/`Thunder` become Spawn + `Caps`.

## 7. The one genuinely new decision: the RPS table shape

Today combat is four ad-hoc paths (strike hit->hurt, clank hit<->hit, guard-gate, grab). Collapsing
them into `interact(role_a, role_b)` + per-box `on` is the real proposal; it is the same shape as
body-unify's "generic solve + override" (the RPS table IS the override seam for combat contacts).
DECIDE: is guard/counter/hit a clean 3-cycle, or does it need to be a full `Role x Role -> Winner`
matrix to admit the off-cycle cases (projectile vs melee, `transcendent`, intangible, grab-vs-guard,
grab-vs-airborne)? Lean: a full 5x5 matrix (25 cells, most trivial), authored once, canary-tested —
a 3-cycle will not hold the corner cases.

## 7.5 Worked example: encoding Smash physics (the validation)

The whole spec survives the hardest genre because **almost all of Smash physics is authored data on
the existing primitives; only ~4 functions are irreducible fixed code, and they already exist.**

| Smash element | primitive | data / vocab | rollback tier |
|---|---|---|---|
| per-char gravity, fall speed, weight, air-speed, traction | body scalars (multipliers on `Env`) | data | content |
| stage gravity, hazard-invert | `Env` globals (inherit cascade) | data | content +1 rolled-back scalar if a hazard writes |
| walk/dash/run, aerial drift | `Diff::Vel`/`Steer` (input-sourced, capped) | data | content; vel is existing `Fighter.vel` |
| jump, short-hop, fast-fall | edges (`on jump-intent → Vel`; down-flick → cap) | data | state+frame (tiny, exists) |
| double/multi-jump | meter `jumps_used` (cap N, reset-on: land) | data | existing `Fighter` field |
| hitstun | meter (drain, at-empty → actionable) | data | rolled-back (exists) |
| hitlag freeze | `pause-when: hitlag` on meters+timelines | data | 1 flag (exists) |
| shield / ledge / landing-lag | meter / anchor+edges / `on Contact(ground) → Goto` | data | exists / derived-transient |
| fighter-vs-stage, plat pass-through | collision `mask`/`gate` | data | content |
| hit/shield/grab/counter | RPS `interact()` + role picks | matrix=vocab, role=data | `HitGrid` |
| knockback launch | `collide()` + override seam | generic=code, curve params=data | vel (exists) |

**The irreducible 4** (fixed vocabulary, version-hashed, ALREADY WRITTEN): `knockback_units(bkb,kbg,pct,weight)`
(moves/mod.rs:634), `di_deflect(angle, stick)`, `hitstun(knockback)`, `air_accel(vel_x, stick_x, accel, max)`
(one shape for drift + traction). Plus generic `collide()` (exists) and a 2-line gravity integrator.
Encoding Smash physics is NOT writing physics — the functions exist; it's exposing their *parameters* as
authored data and letting timeline/meter/edge machinery drive the states between them.

A fast-faller's fair, end to end:

```
move fair:
  body scalars (char): gravity_mult 1.6, fall_max 3.4, weight 1.05, air_accel 0.08, air_max 1.4
  root group:
    track:    Timeline [ Steer{Stick, air_accel, air_max} ]        // drift while the move plays
    children: Box{ 8..12, Capsule@local, Hit, Effect(Launch{angle 45, bkb 30, kbg 90}) } // → knockback_units
              Box{ 0..20, Hurt }                                    // authored hurtbox (no armor = vulnerable)
  edges:
    on Contact(ground) → Goto(LandingLag{frames 12})               // aerial landing lag
    on self.frame == 20 → Goto(Fall)
  inherited: Env.gravity * gravity_mult, clamped at fall_max        // the fall
  on down-flick → set vel.y = fall_max                             // fast-fall
```

Nothing there is new code. Net new rolled-back SimState for ALL of Smash physics ≈ zero beyond what
`Fighter` already holds (vel/pos/percent/state/frame/shield/jumps) + `HitGrid` + optional `Env`/`mode`
scalars. Smash physics = existing tiny state, driven by content, through 4 existing functions.

## 8. How to get there — empirically, not on paper

> MEASURED (2026-07-06). Both experiments ran. **Prototype** (Falcon up-B on `HitGrid`+resolver,
> worktree `0b64b56`): GO — the decomposition held under construction, `HitGrid` is one field, the
> 5×5 RPS matrix is confirmed necessary, Falcon reproduced bit-for-bit with no new fields. Caveat:
> the FSM-wiring seam and move-vs-terrain override order were argued, not integrated (prototype 2's
> job). **Lucas sprawl** (built the specials on the CURRENT enum model, worktree `b8c64c8`): the
> verb model (`SpecialKind`/`Act`) HELD, "Thunder ⊇ Missile" mostly held, and the write wall held
> (no fighter code touched). The sprawl was NOT in the verbs — it concentrated on `ItemSpec`-as-a-
> literal-struct (a classifier bit costs O(existing kinds)), the ratchet caps, and a new gap: the
> FSM can't observe item liveness (Thunder's exit is a timeout hack). See plans/architecture-debt.md
> #6, #7. **Net: this full move-language is VALIDATED but NOT URGENT.** The measured pain has three
> targeted fixes that are cheaper and pay off on existing code FIRST: (a) `ItemSpec` → trait-with-
> defaults, (b) an FSM↔item liveness seam, (c) the `anchor` unification. Build those; this language
> is the long play they build toward.

charspec-axes §8 already designed swordsman-lucas as the trigger: "if row 3 sprawls, that sprawl is
the finding." Lucas's PK-fire/Thunder is exactly where the enum-verb model strains. So: build Lucas's
specials on the CURRENT model as the stress test, measure where it sprawls against this language,
and let the concrete sprawl drive the build order here — OR prototype ONE existing move (Falcon up-B,
a Grab-role + Displace + terminal-Helpless) on this language first to test the `HitGrid` + resolver
before the plan calcifies. The tier-2 ruling waits for "the first character a CharSpec cannot
express"; Lucas is that character, on purpose. Nothing here gets built speculatively.

## 9. Open decisions

- RPS table: 3-cycle vs full 5x5 matrix (§7). Lean full matrix.
- `MAX_LIVE` / `MAX_BOX` / `MAX_KEY` sizing (rollback fixed arrays; pick from the richest real move).
- `HitGrid` encoding: one 64-bit mask vs `[u16; MAX_PLAYERS]` per-attacker (readability vs packing).
- Two focusing mechanisms confirmed distinct in row 10: static `Zoom` (compile-time lens, ZST) for
  in-sim composition vs runtime `PathId`/prism dispatch (`TunePath::set`) for the editor/routed-write
  path. The move editor rides the latter; the contact resolver composes with the former.
- Migration ordering: strangler (new resolver behind the old, corpus-checksum-gated) vs big-bang.
```
