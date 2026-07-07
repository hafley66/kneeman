# Body unify: the refactor arc that ends bespoke collision (2026-07-04, rev 2)

Directed: make inks work with the pending solvers via one refactor arc instead of
bespoke wiring every time -- mass + momentum impulses, "it bounces because its row says
bounce," through trait math (plans/trait-math.md).

Rev 2 correction (directed): NO discrete response enum at the core. A closed
choose-your-own-adventure table caps the outcomes at whatever it enumerates, and the
game will ask for more (amsah-style tech slides, mode physics swaps, silly overrides
-- plans/di-tech.md). The core is a CONTINUOUS solver that always computes the generic
impulse answer; specificity enters only through named override seams. Sometimes it's
generic, sometimes it's not, and the architecture is: generic by default, bespoke by
explicit override, never a fork inside the core.

## PROGRESS (2026-07-06): steps 1-2 + 5-6 partly landed via the ship work

`body/contact.rs` now holds `Contact`, `SideGate` (Solid/Soft/OneWay), and `Material`
{restitution, friction, gate}; `collide()` (body/mod.rs) is the generic impulse core;
`resolve_ink_billiard` is rewired onto it (step 1). The ship containment rows (022d8b7,
89d6879, and the earlier hull commits) advanced steps 2/5/6: the hull is a SOLID + bounce
container (restitution > 0 hulls rebound off the invincible stage, not hardcoded LOCK),
`SideGate::Solid` both-ways, and the ship is unparked / flying zero-g. Step 4 (surf.vel rider
inherit) landed via 42072a87 + the row-4 rider re-pin (`step::repin_ink_riders`) -- see the
2026-07-07 audit below, it is DONE, not partial. PENDING
frontier: step 3 (free items join the solve) and step 7 (fracture pass — per-joint impulse vs
`break_impulse`, destructible tetrominoes + hull-ramming integrity; the first new SimState
field of the arc). Note: the "solver proposes, mechanic disposes" override IS the same shape
as the rx refactor's FighterSlice (generic pipeline + bespoke override) and move-language.md's
RPS `interact()` table (the combat-contact override seam).

## Step 4 audit (2026-07-07, directed by a "collapse the moving-surface seam" task)

Dispatched to close what looked like a live redundancy: `Surf.vel` (the landing-frame rider
inherit) documented as dead (every emitter hardcoding ZERO) alongside `path_surface_vel` +
`cling_wall_vel` (the continuous ride/cling carry) as the only live path. That description was
stale by the time this landed -- `git blame` on `body/mod.rs`'s `Randall for InkPath` shows
42072a87 (2026-07-04) already wired `let vel = path_surface_vel(self) * FPS;` onto every Ink
Floor row, and `n.vel += hit.vel`/`h.vel` (za_warudo.rs, 3 landing sites) already reads it. Two
tests already pin the landing-frame gap and were GREEN on this task's base, not red:
`landing_on_a_traveling_stroke_inherits_its_velocity` (surf_vel_tests.rs, a live mass>0 stroke)
and `landing_on_the_mover_inherits_its_velocity` (mover_tests.rs, the kinematic triangle-wave
fixture). No new test was needed -- writing one to fail first would have meant reverting
already-shipped, already-tested behavior just to re-discover it.

What genuinely remained: the `Surf.vel` field doc comment (body/mod.rs) still claimed "every
emitter writes ZERO ... dormant", which was simply wrong and is exactly the confusion that
made this look like an open redundancy. Fixed in place: the doc now says Ink Floor rows carry
`path_surface_vel(self) * FPS` and explains why the two READ sites (soup emission for landing,
direct `paths[slot]` index for the frame-to-frame ride/cling/repin carry) are not competing
sources -- both trace to the same `InkPath.vel`, `path_surface_vel` is the one accessor either
side calls, and routing the continuous-carry sites through a Soup lookup instead of their
existing O(1) slot index would trade that for a re-scan with no behavior change and nothing
actually deduplicated (there was never a second independent number, only a second CALL SITE of
the same pure function). `path_surface_vel` has 3 non-emitter call sites today (za_warudo.rs's
ride carry, `cling_wall_vel`'s wall-cling wrapper, `step::repin_ink_riders`'s stale-carry
correction) plus the emitter itself; each needs the value at a different point in `step()`'s
phase pipeline (Fsm-phase carry vs. the post-Ink-phase repin correction), so collapsing to a
single caller would need to smuggle the Soup itself across phases for no gain.

Verified clean before touching anything (baseline-first, per the skill's own trap list):
`cargo test -p smash_core -p smash_net` -- 302 + 58 passed, 0 failed, including both
`smash_net::synctest_runs_deterministic` and `synctest_runs_deterministic_for_4_players`
green (this base does NOT reproduce the skill's noted wall-tech continuity baseline failure --
it has evidently since been fixed upstream of this worktree). `dl --check` exit 0. This
commit's only functional surface is the doc-comment fix above plus this changelog entry.

## The bespoke inventory (what exists, each its own dialect)

| site | body class | contact math | response today |
|---|---|---|---|
| fighter integrator + sweep_floors | fighter | ECB vs Soup | land/wall/slide hardcoded |
| item integrator + item_landing | item (point) | point vs Soup | settle/despawn, local |
| integrate_ink | traveling stroke | points vs Soup/plats | arc/stack/LOCK hardcoded (never bounces off stage) |
| resolve_ink_billiard | stroke x stroke | segment x segment | collide() -- the real impulse exchange |
| strike / strike_ink / item_strikes | any | hit shapes vs hurt shapes | Launch |

`collide()` is already the correct core (Coulomb impulse exchange, mass-aware,
restitution + friction as continuous inputs). The refactor makes everything that
collides feed it by default and expresses today's special cases as overrides.

## The layering (replaces the rev-1 Response enum)

```
contacts -> filters -> generic impulse solve -> overrides
```

1. **Contact generation** (one dialect for all pairs):
   ```rust
   pub(crate) struct Contact {
       point: Vector2,
       normal: Vector2,
       depth: f32,
       relative_vel: Vector2,
   }
   ```
   Produced by ShapeSet x ShapeSet queries (geo.rs math); every pair class emits the
   same Contact. Dimension-disciplined: normals and dot products, no component cases.

2. **Filters** decide whether a contact EXISTS at all (they run before physics, they
   are geometry policy): one-way side gates (signed-side pass), soft-platform
   drop-through, phase/intangibility. A filtered contact is dropped, full stop.
   ```rust
   pub(crate) struct Material { restitution: f32, friction: f32, gate: SideGate }
   pub(crate) enum SideGate { Solid, Soft, OneWay }
   ```
   Materials carry CONTINUOUS inputs (restitution, friction) plus the gate. Lowered
   from StrokeProps rows; plats/items get const rows. No behavior verbs in here.

3. **Generic impulse solve** is the default for every surviving contact: collide()
   with masses from the Body trait (infinity = baked/immovable). Restitution 0 is a
   dead stop, restitution 1 is a full bounce, friction bleeds tangential -- a
   continuum, not branches. A traveling hull meeting the invincible stage bounces
   because its restitution row says so; nothing chose "Bounce" from a menu.

4. **Overrides** are code at named seams, per the traits-encode-semantics rule
   (plans/trait-math.md): a body class (or a state within it) may inspect the contact
   + the solved impulse and replace or amend the outcome.
   - Fighter: the FSM is the override -- tech consumes the contact into a state
     transition (which velocity axes survive is that mechanic's choice, see
     plans/di-tech.md), landing converts to grounded states, walls arm walljump.
     Melee/PM precedent: character contact response is scripted, only the arc is
     physics.
   - Ink: settle/lock is an override predicate (slow + still + floor-ish normal ->
     bake into terrain), applied AFTER the generic solve instead of replacing the
     whole path. A hull that is piloted or over a restitution threshold never
     satisfies it, so the flying ship keeps bouncing.
   - Items: pickup-at-rest is the same shape of predicate.
   - Grip (wall cling, sticky ink, Reception rows) is an override that arrests the
     solved motion; frames/budget policy lives with the mechanic, not the solver.
   Overrides are trait impls / plain code on the class -- open-ended, growable, and
   the "reverse solving" hook: the solver proposes, the mechanic disposes.

## The arc (each step ships alone, tests green, ratchet-clean)

1. **Contact extraction.** New module (body/contact.rs): ShapeSet x ShapeSet ->
   Contact for existing pair classes. Rewire resolve_ink_billiard onto it,
   behavior-identical.
2. **Materials + generic solve as ink's default.** Lower StrokeProps into Material;
   route traveling-stroke-vs-stage through collide() with the settle predicate as the
   override. Known behavior change, wanted: restitution > 0 hulls bounce off the
   invincible stage instead of hardcoded LOCK.
3. **Free items join the solve.** Thrown/free items route contacts through collide()
   (mass from the heft-ish row); grounded pickup stays as their at-rest override.
4. **Surf.vel emit (rider inherit).** Randall-for-InkPath emits path.vel; the movement
   lane picks it up at landing. The agreed cross-lane seam.
5. **One-way ink.** SideGate::OneWay filter + blue/purple side render off the same row
   (plans/lovers-ship.md v3).
6. **Unpark the ship.** Density > 0 + exhaust reaction impulse; the hull is now just a
   free body -- stage bounce fell out of step 2, riders out of step 4, seats already
   rotate with the hull. ZERO GRAVITY (directed 2026-07-04): the hull's gravity term
   is 0 -- it moves like a topdown Zelda thing in space, thrust along helm.aim is the
   only force, coasting otherwise. No hover-vs-gravity mechanism; this is the
   mode_gravity x body_scale product from trait-math.md with the body factor at zero.
7. **Fracture pass.** Per-joint impulse magnitude (collide() output) vs
   StrokeProps.break_impulse -> split event -> connectivity (plans/lovers-ship.md).
   Event-driven only. First new SimState field of the arc (severed-joint state).
   FIRST CUSTOMER (directed 2026-07-04): destructible tetrominoes. Strike a settled
   piece past a damage threshold and line segments break off -- falling free or
   exploding away as flying projectiles (they are 1..n-segment strokes, so a severed
   run is just a new stroke claiming a slot via stage/board.rs, inheriting the launch
   impulse + percent). Two channels per the meter doctrine: chip damage accumulates
   toward the threshold (hp on the JOINT), a big enough single impulse severs
   instantly. Below threshold, hits shake/launch the whole piece as today.
   SECOND CUSTOMER (directed 2026-07-04): ramming cost. The impulse channel reads the
   per-joint magnitude at EVERY contact the solver produces -- strikes, billiard,
   AND the hull's own stage bounces -- so flying the ship into things hard enough
   stresses/severs hull joints. Piloting recklessly has a hull-integrity price; the
   fracture pass never cares whether the impulse came from a punch or a wall.

Later, on top: leading-face ram box (momentum-scaled hit shapes from mass * velocity),
structural gravity (support walk over the joint/pin edge set), Fighter.vel_launch
component split (plans/di-tech.md) so launch physics rides the same solver family.

## Determinism rules (unchanged by the arc)

Pair iteration in fixed order (class order, then slot/handle order); filters and
override predicates are pure functions of state + rows; collide() unchanged. No new
SimState fields until step 7. Every step: cargo test --workspace + dl --check + a net
checksum soak when integrator output changes shape.

## Fences per step

Each step is one agent-sized task: new module + the one consuming site + tests, no
cross-step reaching. Steps 1-2 are the foundation pair (opus, sequential); 3-5 are
independent after 2; 6 depends on 2+4; 7 depends on 6. Naming: descriptive identifiers
everywhere in new modules (no single letters), normals-not-components math throughout.
