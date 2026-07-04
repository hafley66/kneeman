# DI + tech, the Melee/PM reference: launch velocity as its own component (2026-07-04)

Directed: PM-feel DI/teching as a FUTURE GOAL. The reference anecdote (from PM, not
this sim): tech a hard hit, the vertical launch cancels, the horizontal knockback
SURVIVES as a grounded slide that carries you fast toward the edge -- the amsah-tech
family. That slide is desired emergent behavior, the kind of "silly thing" the physics
must be overridable INTO, never hardcoded away.

## How Melee/PM do it (reference mechanics)

1. **Two velocity components, summed for position, decayed separately.** Knockback
   velocity is its own vector decaying linearly at a fixed per-frame rate, independent
   of friction and stick input; self-induced (controlled) velocity lives beside it.
   Every tech/landing rule then chooses PER MECHANIC what to do with the knockback
   component -- the amsah slide is exactly "ground tech kills the vertical part,
   keeps the horizontal part decaying while grounded."
2. **DI (directional influence)**: applied ONCE at launch; the stick's perpendicular
   component rotates the trajectory up to ~18 degrees. Redirects, never adds speed.
3. **SDI/ASDI**: hitlag stick re-taps shift POSITION a few px per tap; one automatic
   shift on the last hitlag frame. Position-space escape tools.
4. **Tech**: an input event ~20 frames before contact (lockout punishes mashing)
   converting the collision into a state transition. Missed tech = knockdown + bounce.
5. Character-contact response is entirely state-machine-scripted; Melee characters are
   kinematic. Physics owns only the launch arc; the FSM owns what a contact MEANS.

## The superset for this sim

- `Fighter.vel_launch: Vector2` appended (bincode positional). Integrator sums
  `vel + vel_launch`; `vel_launch` decays linearly (`launch_decay` Tune row);
  friction/air-drift touch only `vel`. Strikes write into `vel_launch`; DI rotates it
  at strike time; SDI nudges position during hitlag.
- Tech variants then become one-line policies over the component, each overridable:
  wall tech zeroes both axes; ground tech zeroes the NORMAL axis and keeps the
  tangential remainder decaying (the amsah slide, gravity-vector-relative per
  plans/trait-math.md normals discipline); a mode/material may choose differently.
- Trait-math placement: the decaying launch component generalizes to Launchable
  (launched strokes/items can reuse it); contact meaning stays in each class's own
  response code (see plans/body-unify.md override layering).

## Current-sim note (context, not a bug hunt)

Today the sim has ONE `vel` field, so launch and controlled momentum share storage and
each recovery path hand-picks what to zero (za_warudo.rs: tech-in-place zeroes X, tech
roll replaces X, expired-hitstun landings keep X under plain friction). The component
split is what makes PM-style per-mechanic choices expressible instead of accidental.
