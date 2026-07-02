# Body bus: one physics, two passes

Unification plan from the 2026-07-02 Q&A (45 answers). Goal: jenga-tower physics innate,
smash rules layered on top as policy. Supersedes the type signatures in
plans/collision-seams.md §1 (hurt_circle narrowphase, floors/walls split, bool guard);
its duplication inventory and Melee research stand as reference, not doctrine.
plans/ink-billiards.md remains canonical for ink lifecycle; rotation DROPPED there is
stale (rot/omega/bake_rotation landed in 17d7df4).

## Decisions from the Q&A (do not relitigate)

- Friction is a coefficient on the SURFACE. Body-side landing policy stays a row (LandRule).
- Floor/wall/ceiling/ledge is NOT baked: classified at read time against a gravity
  vector. No hardcoded down. Ledge = endpoint of a floor run (neighbor absent or past
  the wall threshold).
- A surface is passable or impassible, one flag. Platform vs stage = that flag only.
- ANY surface touch refreshes air_jumps + air_dodges. Wall-ladder climbing is intended
  play (wall hang for everyone later).
- Launched fighters join the same surface soup (hitstun_slide's private world dies).
- Bodies may contribute surfaces: items and eventually fighter ECBs (Ultimate precedent:
  ECB as conditionally impassible surface). SurfOwner reserves the variants now.
- Moving surfaces carry riders (surface velocity adds; momentum transfer is real).
- Hurt/hit narrowphase is capsules, plural, per body: fighter emits 1 today, shaped
  later; ink emits its polyline; item emits a point-capsule. Circle is broadphase only.
- Punchable response is graded: invincible-punchable (Sandbag: flies, no hp), vincible
  (crate: hp, breaks), fighter (percent + Launched). Bombs read their own detonate
  policy when struck.
- Clank is real and generic: attack-cap vs attack-cap in the same contact pass, higher
  damage wins ("war"). Reserved pass, not built yet, but the pass structure must admit it.
- guard() is an enum, not a bool. Shield is itself punchable and timed.
- Billiards at full rigid-body fidelity (level c): inertia in the impulse denominator,
  omega in relative velocity. Smash cancels are special rules ON TOP of correct physics.
- Traveling-vs-still launch threshold is ink POLICY, not bus law: the trait lets each
  impl choose its response to an incoming impulse.
- Traveling ink deals real damage and Launched state: drawn pieces are kill moves.
  Some ink becomes a standing attack box (hazard).
- Big ink smacks bombs: they detonate. Laser bolts ricochet off traveling ink
  (reflect across the incident normal).
- Hitbox rows grow a flavor field (Brick/Energy/...) reserved for reflectors. Not built.
- Aim: per-item flag; c-stick aims when the held item wants it, arrow tell rendered,
  neutral arrow points along movement; fire falls back to facing on neutral c-stick.
  Aim never turns the character.
- Drawn-shot gun: main stick moves, c-stick moves the cursor, A gates the stroke.
  anchor_dir fixed at A-press (re-aim later, TODO). Release launches along anchor_dir
  (TODO marker for slingshot-by-swipe). Stroke mass adds to the launch momentum.
  Start dot highlighted; drawing back within a radius closes the loop (closed =
  standable). Same gas budget as the pen; meter must render.
- Hit mid-draw: stroke SURVIVES anchored, loses half its mass, owner flips to the
  hitter, launches back at the drawer. High stakes.
- The save: buffered airdodge consumed at hitstun end. Consumes an air_dodges charge.
  Shield press arms tech AND save; first applicable event wins. Velocity zeroed below
  a percent threshold (default 100), linear scale above, both Tune. Save into ground
  is just a waveland, no special case.
- Everything tunable, PM-flavored defaults.
- Slice trait adopted during this arc, not overspecified: new passes written as slices,
  existing phases ported opportunistically.
- Caps: fixed arrays stay (rollback stays Copy + alloc-free), but starving a cap must
  WARN loudly (shell-side pressure counter), and raising a cap is a routine batched
  schema bump, not a redesign. Flagged decision, revisit if warn spam proves the model wrong.

## 1. Type signatures

```rust
// core/src/geo.rs ────────────────────────────────────────────────────────────

/// One collision segment, whoever owns it. Friction and passability ride the surface.
pub struct Surf {
    pub a: Vector2,
    pub b: Vector2,
    pub friction: f32,     // floor: ~1.0, wall: low, ink: StrokeProps row
    pub passable: bool,    // true = drop/pass-through (soft platform, soft ink)
    pub vel: Vector2,      // surface velocity (moving platform); riders inherit it
    pub owner: SurfOwner,
}

pub enum SurfOwner { Platform(u8), Ink(u8), Item(u8), Fighter(u8) }
// Item/Fighter reserved (ECB-as-surface later); only Platform/Ink emitted this arc.

/// Gravity-relative classification, computed at read time. `down` comes from Tune.
pub enum SurfClass { Floor, Wall, Ceiling }
pub fn classify_surf(s: &Surf, down: Vector2) -> SurfClass;
// angle of outward normal vs -down; thresholds shared with ink classify() (one definition).

/// Anything that contributes terrain. One method: classification is the reader's job now.
pub trait Randall {
    fn surfs(&self, out: &mut impl FnMut(Surf));
}

/// Capsule = segment + radius. THE narrowphase shape for both buses.
pub struct Capsule { pub a: Vector2, pub b: Vector2, pub r: f32 }
pub fn seg_seg_closest(a1: Vector2, a2: Vector2, b1: Vector2, b2: Vector2) -> (Vector2, Vector2);
// the one new primitive; capsule-capsule = seg_seg distance vs r_a + r_b. ~20 lines, deterministic.

/// Contact between two shapes: point, normal (a→b), depth.
pub struct Contact { pub p: Vector2, pub n: Vector2, pub depth: f32 }

// core/src/body.rs (new) ─────────────────────────────────────────────────────

/// The 2D rigid-body view every mover projects into the impulse solver.
/// inv_mass / inv_inertia = 0.0 encodes immovable (still ink pre-unlock, stage).
pub struct BodyBits {
    pub pos: Vector2,
    pub vel: Vector2,
    pub omega: f32,
    pub inv_mass: f32,
    pub inv_inertia: f32,  // derived, not stored: (len/mass)·Σ|r_i|² inverted at projection
}

/// Full impulse exchange with rotation + tangential friction. Pure, symmetric.
pub fn collide(a: &mut BodyBits, b: &mut BodyBits, c: &Contact, e: f32, mu: f32);

/// How a falling/flying body reacts to surface contact. Per body class, a row.
pub struct LandRule {
    pub bounce_over: f32,   // impact speed above which it bounces instead of settling
    pub restitution: f32,
    pub drops_soft: bool,   // may pass `passable` surfs on down-input
}

/// Swept surface contact for one moving body. Replaces the crossed-from-above blocks in
/// integrate_collide / hitstun_slide / integrate_ink / update_items. Swept, so fast thin
/// bodies don't tunnel through thin walls.
pub fn sweep_body(
    prev: Vector2, pos: Vector2, vel: Vector2, shape: &[Capsule],
    surfs: &[Surf], rule: &LandRule, down: Vector2,
) -> Option<Landing>;
pub struct Landing { pub surf_ix: usize, pub contact: Contact, pub out_vel: Vector2, pub bounced: bool }
// caller applies its own state change; the ONE refresh site (any-surf = reset
// air_jumps/air_dodges) and the surface-velocity rider add live at this choke point.

// core/src/combat.rs (new) ───────────────────────────────────────────────────

pub enum Guard {
    Open,
    Invuln,                 // spawn i-frames: hit whiffs entirely
    Intangible,             // dodge: passes through
    Shield { left: f32 },   // punchable itself; timed; stub this arc, shape reserved
}

pub struct Launch { pub dmg: f32, pub vel: Vector2, pub hitstun: i64, pub tumble: bool, pub hitlag: i64 }

pub enum Aim {
    Angle { deg: f32, facing: f32 },
    Radial { center: Vector2, up: f32 },
    Carry { vel: Vector2, up: f32 },
    Stick { dir: Vector2, facing: f32 },  // c-stick aimed fire; facing fallback on neutral
}

/// Anything that takes a hit. Capsule iterator IS the hurt shape.
pub trait PunchableFace {
    fn bound(&self) -> (Vector2, f32);                       // broadphase only
    fn hurt_caps(&self, out: &mut impl FnMut(Capsule));      // fighter: 1 today, N later
    fn percent(&self) -> f32;                                // invincible-punchable returns 0 forever
    fn heft(&self, t: &Tune) -> f32;
    fn guard(&self) -> Guard;
    fn absorb(&mut self, l: Launch, contact: Vector2, t: &Tune);
    // impl's choice: fighter = Launched; ink = unlock-vs-shake threshold; bomb = detonate;
    // crate = hp loss; sandbag = fly only. The threshold POLICY lives here, not in strike.
}

/// One fn, all rituals. DI applied by the fighter caller after, as today.
pub fn strike<S: PunchableFace>(s: &mut S, hb: &Hitbox, dmg_scale: f32, aim: Aim, contact: Vector2, t: &Tune);

// Hitbox row grows (reserved, zero-cost now):
//   pub flavor: HitFlavor   // Brick | Energy | Electric — reflector rules later
// Clank (reserved pass): attack-cap vs attack-cap, same contact pipeline, higher hb.damage
// wins; loser's box disarms. `trait Clank` name still reserved, NOT built this arc.

// core/src/item.rs ───────────────────────────────────────────────────────────

pub struct ItemLogic {
    pub gravity: bool,
    pub land: LandRule,
    pub detonate: Detonate,          // Contact | Fuse(i64) | OnHit | Never
    pub punch: Punch,                // No | Invincible | Hp(f32)
    pub ricochet: bool,              // bolts reflect off traveling ink
    pub aims: bool,                  // c-stick aim + arrow tell while held
    pub draws: bool,                 // pen-style hold-A semantics (ink gun)
    pub hit: Hitbox,
}
// one row per ItemKind, 'static like MENU_ITEMS; new item = ItemCard + ItemLogic + sprite.
```

Input/FSM deltas (signatures only):

```rust
Act::Fire { auto: bool, aim: Vector2 }          // aim from c-stick when logic.aims
// za_warudo intent scan: held item with .aims + deflected c-stick routes cx/cy to aim,
// suppressing Strong/Aerial; .draws routes A-hold to the anchored draw, c-stick to cursor.

// InkPath schema bump (batched, one commit):
pub anchor: i8,          // -1 none; else fighter idx the drawing rides (drawn-shot mode)
pub anchor_dir: Vector2, // fixed at A-press; launch direction on release

// Tune additions (not checksummed): surf_friction rows, save_zero_pct (100.0),
// save_scale, ink_launch_speed stays, aim_reach, close_loop_r, mass_as_weight scale.
```

## 2. Pseudo-code (the two passes inside step())

```text
terrain pass (per mover: fighters incl. launched, items, traveling ink):
  surfs = fixed-cap buffer <- PLATFORMS.surfs() + each still ink.surfs()   [+ items later]
  landing = sweep_body(prev, pos, vel, my_caps, surfs, my LandRule, t.down)
  if landing:
    vel = landing.out_vel + surf.vel            # rider inherits moving surface
    refresh(air_jumps, air_dodges)              # ONE site, any surf class
    my policy: fighter -> Land/tech/walltech by SurfClass; ink -> bake_rotation+lock;
               item -> logic.detonate/settle/disarm

hit pass (every hitter x every PunchableFace, one N x M sweep):
  hitters: fighter attack caps, item contact caps, traveling ink segs, hazard ink segs
  broadphase bound() circles -> narrowphase capsule pairs (seg_seg_closest)
  fighter-hitbox x fighter-hitbox: reserved clank slot (war: higher dmg wins)   [later]
  on touch: strike(receiver, hb_row, scale, aim, contact, t)
    strike: match guard() { Invuln|Intangible -> whiff; Shield -> stub; Open ->
      kb = knockback_units(percent+dmg, dmg, heft, hb)
      absorb(Launch{..}, contact)  }            # impl decides unlock/shake/detonate/break

billiard sub-pass (body x body, no Hitbox row: momentum only):
  traveling ink x {traveling ink, still ink, items, fighters-in-launch?}
  contact -> project both to BodyBits (still ink: inv_mass=0 until unlock policy fires)
  collide(a, b, contact, e = max(e_a, e_b), mu = pairwise friction)
  # Box2D restitution convention (max); one line to change
  post: receiver policy hook (bomb: detonate; bolt: reflect vel across contact.n;
        still ink: if |impulse| clears launch threshold -> unlock + inherit vel)

the save (in the hitstun branch):
  shield press arms tech_buf as today (one press, both meanings)
  at hitstun==0 with tech_buf live and airborne and air_dodges > 0:
    air_dodges -= 1
    vel *= if percent < t.save_zero_pct { 0.0 } else { linear scale (Tune) }
    state = AirDodge                            # into ground = waveland, no special case

drawn-shot (update_paths):
  A-press with logic.draws: claim path slot, drawing=true, anchor=idx,
    anchor_dir = cstick (facing fallback), pos = f.pos + anchor_dir*reach, pts LOCAL
  each frame: pos rides the fighter; cursor = c-stick in char space plants nodes;
    start dot render; node within close_loop_r of pts[0] -> close the loop
  hit mid-draw: mass *= 0.5, owner = hitter, release NOW along -anchor_dir (back at drawer)
  A-release: finalize (mass, centroid) then vel = anchor_dir * launch + f.vel carry,
    omega from contact math; slot is now fired ink, same afterlife as a tetris shot
    # TODO marker: slingshot = vel along last cursor swipe instead of anchor_dir
```

## 3. Instance lifetimes

- `Surf`, `Contact`, `Capsule`, `BodyBits`, `Launch`, `Landing`: stack temporaries inside
  one step(). Never stored, never serialized. `BodyBits` is a projection; writes copy back
  through the owner (ink: vel/omega; fighter: vel; item: vel).
- `PunchableFace`/`Randall` impls: ZST views over structs already in SimState. No new owners.
- `ItemLogic`, `LandRule`: `'static` rows, or Tune fields where hot-tuning matters.
- Drawn-shot stroke: born anchored (drawing, anchor=idx) -> released (anchor=-1,
  Traveling) -> same afterlife as any fired ink. The anchor fields are the only new
  serialized state in this arc.

## 4. Storage layout, reads/writes, uniqueness

- Schema bump, ONE batched commit: InkPath += anchor(i8) + anchor_dir(Vector2);
  checksum fold extended the same commit; SyncTest gates it. Nothing on Fighter/Item.
- Caps today: MAX_PLAYERS 4, MAX_ITEMS 8, MAX_DRAWN 12, MAX_PATH_PTS 24. Unchanged this
  arc. Shell-side pressure warn: log/overlay when paths/items occupancy > 80% for N
  seconds (no sim change, not checksummed).
- Surf buffer: `[Surf; MAX_SURFS]` stack array; worst case = platform segs + 12 paths x 23
  segs ≈ 300; broadphase culls per mover before narrowphase.
- Write discipline per tick (extends ink-billiards §4): input/FSM -> terrain pass ->
  hit pass -> billiard sub-pass -> prune. Each pass reads the previous pass's writes,
  no same-tick write conflicts within a pass (strike writes only through absorb;
  collide writes only vel/omega pairs).
- Uniqueness: one ItemLogic row per ItemKind; one LandRule per body class; one refresh
  site (sweep_body's Landing consumer); one classification fn (ink classify() rebased
  onto classify_surf, same thresholds).

## 5. Sequencing (each step: targeted pure tests + full suite + SyncTest, medium weight)

1. combat.rs: strike + Aim + Guard + PunchableFace (capsule-iterator seam), impl Fighter.
   Fold the 5 fighter rituals; fix `for fi in 0..2`. Pure refactor, 120-test gate.
2. impl PunchableFace for InkPath (resolve_hit_ink folds in; unlock-vs-shake moves into
   absorb). impl for Item stubs (Punch::No everywhere, behavior unchanged).
3. geo: seg_seg_closest + Capsule + Contact + circle-overlap/falloff absorption
   (collision-seams cluster C). classify_surf with `down` param; rebase ink classify().
4. Surf + Randall + sweep_body. Port integrate_collide (behavior identical, SyncTest).
   Retire hitstun_slide's private world: launched fighter = mover with its own LandRule
   (walls/floors/ink all real now; tech/walltech keyed off SurfClass at the one site).
   Any-surf refresh lands here. BEHAVIOR CHANGE, feel-test.
5. Items through sweep_body + ItemLogic rows (collapse update_items arms). Items land on
   platforms/ink, bounce per row, detonate per row. BEHAVIOR CHANGE, tests first.
6. body.rs: BodyBits + collide. Billiard sub-pass: ink x ink (unlock policy via absorb),
   ink x item (bomb OnHit, bolt ricochet), ink x fighter (real damage: strike with
   Aim::Carry, kill moves live). Conservation + threshold pure tests.
7. Aimed guns: Act::Fire{aim}, ItemLogic.aims, angled bolts, aim-arrow render (Vfx).
8. Drawn-shot gun: anchor fields (THE schema commit), c-stick cursor, close-loop,
   release launch with mass momentum, mid-draw-hit ownership flip, gas meter render.
9. The save: buffered airdodge at stun end, zero-below-pct + linear-above (Tune),
   charge consumed, shared shield arming. Feel-test vs PM.
10. Pressure warn (shell), moving-platform rider hook behind Surf.vel (dormant until a
    moving platform exists).

Slice trait: slice.rs lands with step 1 (the ~80 lines from plans/step-slices.md);
passes 6/9 written as slices from birth; older phases ported when touched, not before.

## Explicitly out of scope this arc

- Clank pass (structure admits it; not built). Reflector/HitFlavor rules. Shield combat.
- ECB-as-surface emission (SurfOwner variants reserved, dormant).
- Gravity as a live gameplay variable (plumbed as `down: Vector2`, only ever (0,1) for now).
- Cap growth / heap SimState. Warn first, measure, then decide.
- Slingshot release, mid-draw re-aim (TODO markers at the release site).
