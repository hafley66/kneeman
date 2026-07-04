# String gun: silly-string ink emitter (2026-07-03)

Chris: "a string gun, basically its fixed radius from user, and c-stick aims it
and it draws but pushes out, like there is constant flow of impulse from the tip
of the cursor and radius it flys out at, its like a silly string can but with
our inks, it just flows out and continues flying, has controllable gas/energy.
we are stretching the trait foundation with this as a scenario."

## Shape

- Held tool. The NOZZLE is a cursor at fixed radius R from the fighter, aimed
  by the c-stick (the Lovers turret-aim shape from the reusable-kits riff).
- While attack is held: ink continuously EMITS from the nozzle with outward
  velocity along the aim (constant impulse at the tip). Emitted ink keeps
  flying ballistically, then lands/settles/bakes like other travel ink.
- Gas: ink_budget pattern (Pen/InkGun drain per emitted length), the can
  empties like silly string.

## Where it stretches the trait foundation (the point of the exercise)

1. **aims AND draws breaks the gun/pen dichotomy.** item.rs:205-215 derives
   the classes: `is_gun = aims && !draws`, `is_pen = draws && !aims`. The
   string gun is `aims && draws` -- deliberately excluded today. Every call
   site branching on is_gun/is_pen (intent scan, HUD, fire routing) meets an
   item in neither class. Fix direction: the SPEC carries explicit routing
   knobs (fire_kind: Projectile | Stroke | Stream) instead of call sites
   re-deriving classes from flag combos. This is the ItemSpec maturation the
   scenario is designed to force.
2. **Draw origin leaves the body.** The pen draws at the fighter's position;
   this draws at pos + aim*R. Draw-origin needs to become a spec/callback
   input, not an assumption.
3. **A stroke that is growing AND flying at once.** Today a path is either
   `drawing` (pinned, grows) or traveling (whole-path rigid pos/vel/omega).
   Silly string's already-emitted tail flies while the head keeps extending.
   Two implementations:
   - **Chunked emission (cheap, first version):** every N frames seal a short
     segment as its own tiny traveling stroke, vel = aim * flow_speed. Rides
     everything that exists (tetromino_path precedent: spawn a traveling path
     from code, integrate_ink does the rest). Cost: MAX_DRAWN slot pressure --
     a stream eats slots; needs a per-gun live-chunk cap with overwrite-oldest,
     and it reads as dashes, not a string.
   - **Per-point velocity (the real thing):** emitted points carry their own
     vel in one connected path -- a flying rope. This is exactly bendy ink
     (plans/ink-materials.md #3, PBD chain); the string gun is its first
     consumer and best test scenario.
4. **Constant impulse at the tip.** If the emission impulse also reacts on the
   holder (recoil), the can is a thruster -- silly-string jetpack. Billiards
   layer covers the ink side (mass > 0 strokes push/get pushed); holder recoil
   is one vel add. Open question below.

## Open questions
- Recoil on the holder (jetpack potential) or reactionless?
- "Controllable gas/energy": flow rate modulated by anything (hold duration,
  trigger analog), or fixed rate until empty?
- Emitted string material: default row? sever-able (destructible ladder #1)?
- Chunked v1 first, or wait for bendy ink and do it right?

## Status
Captured, not designed, not dispatched. Sibling captures:
plans/expanding-circle-gun.md (driven geometry), plans/ink-materials.md (the
bendy ladder this wants), plans/platform-gun.md.
