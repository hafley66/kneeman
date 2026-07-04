# Trait math: the proposed type system (consolidated 2026-07-04)

The session-long design converged here. Rule of discernment: **struct** = a quantity you
tune (slider), **enum** = a closed choice replay resolves from data (menu), **trait** = a
capability sentence connecting god structs to solvers (compile-time only, no dyn, never
serialized). No-dyn + bincode force this split on their own.

**Traits encode semantics, enums encode selection.** Behavior is always code; an enum
exists only where an INSTANCE picks among behaviors at runtime. Litmus per behavior:
varies by struct class only -> trait impl (ledges, block math, integrators, absorb).
Varies per instance/kind at runtime -> enum id on the instance + a match arm (materials,
window fx, shield flavor). Varies in magnitude only -> struct fields (most cases).
The forcing function is storage alone: serialized state can NAME a behavior, never
contain one, so a choice needs an enum exactly when it lives in SimState, the world log,
or an editable/synced row. Editor-editability is the consequence, never the reason.

## Quantities (structs, tunable rows)

    Vector2  Window{start,len}  Hitbox  AttackData  ThrowData  SpecialMove
    Hurt{off,r}  HurtSet=[Hurt;MAX_HURTS]        # multi-hurtbox items: per-KIND const row
    Move{windows:[Window;N]}  MovesetMap=[MoveId;LANES]
    Status{id,stacks,timer}  StrokeProps(+break_impulse)  Reception{restitution,grip,tech_ok}
    Acquire{box:Hurt, mode:AcquireMode}          # per-kind acquisition row
    Pin{host:BodyRef, local:Vector2, normal_local:Vector2}  # frozen relative transform
    BodyRef{class,idx}                           # fighter/item/stroke handle
    GuardPolicy{hp:Option<f32>, decay:f32, gate:GuardGate}  # shields are rows too
    GuardSet = [Hurt; MAX_GUARDS] + GuardPolicy  # a shield IS boxes: N shapes pinned to
                                                 # the host, same primitive as HurtSet;
                                                 # arc/bubble/split are just shape data

## Closed choices (enums, append-only, bincode positional)

    ItemKind  StrokeId  CharState  Act  SpecialKind  IntentLane
    WindowFx{Hit, SetVel, TurnOk, NoGravity, Armor, SpawnItem{kind}, ...}
    DeathFx{Despawn, Explode, Launch, TearOff}
    AcquireMode{Pickup, GrabsYou, BadgeStick, Occupy}   # AC core = GrabsYou: its box catches YOU
    PinBreak{Release, DieWith}                          # what a pin does when its host dies
    StatusId  DamageType  Guard{Open, Shield{left}}
    Shape{Circle{c,r}, Capsule{a,b,r}, Rect{lo,hi}}   # THE geometry vocabulary; capsule
      # is the workhorse: circle = a==b, line = r~0, item = point circle, ECB = vertical
      # capsule, stroke = capsule chain, arc shield = capsules along the rim.
      # ShapeSet = [Shape; N] is the compound ("many boxes as one"). Every collision
      # question is ShapeSet x ShapeSet closest-distance: one capsule-capsule fn
      # (parry2d has it) + rect overlap. Query layer (geo.rs) is already shape-generic;
      # this makes the STORED rows shape-generic too (hit/hurt/guard/acquire/ecb/terrain).
    GuardGate{Always, OnlyStill}   # Lovers arc: invincible + non-depleting while STILL,
                                   # disabled while the host moves; fighter = Always+hp+decay

## Capabilities (traits, monomorphized solvers, three impls each)

    Body         pos/vel/mass; dots()                  # participation: everything is dots
    Extent       segs() -> Surf iter                   # lines only; dot bodies yield none
    Strikeable   hurts() -> (HurtShape, HurtSet); absorb(Launch)
    Guardable    guard() -> Guard
    Destructible hp_mut(); death() -> DeathFx
    Gravitable   gravity_scale() -> f32                # 0 = floats
    Grabber / Grabbable
    Movable      moveset() -> &MovesetMap; pilot() -> Option<PlayerIdx>

## Meters (distinct concepts, never merge them)

    percent (Fighter.damage)  amplifier: a term in the impulse formula; death is SPATIAL
    hp (stroke/item)          gate: damage -> subtraction; death is NUMERIC (DeathFx)
    gas (Item.gas)            fuel: USE -> subtraction; combat never touches it
    shield_hp                 hp-shaped (gate + regen) mounted on the guard layer

    percent feeds Strikeable::absorb's launch math; hp belongs to Destructible; gas is
    the tool lane. All three compose on one entity (boss item: knocked around more over
    time AND eventually dies AND runs dry) -- three fields, three spenders.

Ink meter lifecycle (directed 2026-07-04): inks come in all kinds along this axis.
Knockback-only inks carry percent alone (today's InkPath.hp field IS percent-shaped
despite the name -- scales knockback taken, flag for rename). Anchored inks carry hp
that gates the ATTACHMENT: damage chips it, and at zero the stroke breaks off its
anchored parent/sibling -- detach IS the destruction event, not deletion. The detached
stroke then lives on as a free body governed by percent knockback. So hp is the meter
of the EDGE (the pin/joint), percent is the meter of the BODY; one stroke transitions
attached(hp) -> detach event -> free(percent). This is the same two-channel break as
the fracture plan (chip damage vs over-threshold impulse, plans/body-unify.md step 7):
both channels sever an edge, and everything after severance is ordinary body physics.

## The unifications

- **Ink vs item = Extent only.** A 1-segment throwable ink and an item differ in one
  trait (one Surf vs none). Hurt geometry: Circle sets for dots, Capsule per segment for
  lines; strike<T: Strikeable> takes either. Render差 is shell-only (png clips vs
  tessellated stroke); participation identical.
- **Item fx = fighter/move fx.** The per-kind behavior modules (items/*.rs verbs over
  ItemConfig params) converge to MovesetMap rows on items, same WindowFx vocabulary.
  Held trigger = holder's lane routed via ItemRemaps; ambient behavior = a perpetual
  looping Move (bomb fuse = timed window firing Explode; gun = Attack-lane move firing
  SpawnItem{bullet}). Floating platform = gravity_scale 0 + looping SetVel move, so
  platform patrols are authored in the same timeline editor as attacks.
- **Acquisition generalized.** Every "this box makes two bodies attach" is an Acquire
  row: classic pickup (you grab it), AC core (GrabsYou: proximity command grab, it grabs
  you), badges (BadgeStick on contact), stations (Occupy). Direction is the mode; the
  grab RPS applies to all of them.
- **Pin is the generic stuck-to-a-surface-normal property.** On contact, record the
  intersection in host-local coords; each frame world pos = host.pos + rot(host.rot) *
  local. station_anchor already IS this math (hull-local offset, rotated). Customers:
  station mount, badges pinned to fighters, arrows/tetris pieces stuck in walls, wall
  cling (fighter pinned to a Surf under Reception grip), ink weld/repair. Reception
  decides IF you stick; Pin records BEING stuck; PinBreak says what host death does.
- **Possession = station generalized.** Fighter.station -> control: BodyRef; ItemRemaps
  says which lanes route to the possessed body; its MovesetMap says what they do. Ship =
  possessed line body [(CStick, steer), (Attack, boost)]. Pet fire-breathing ink =
  possessed stroke whose Attack move fires SpawnItem{Fire}.
- **Shields are GuardPolicy rows.** `Guardable::guard()` reads the row plus host state:
  fighter = {hp, decay, Always}; a Lovers-style arc shield = {hp: None, OnlyStill}, so it
  is invincible and non-depleting while its host holds still and simply OFF while the
  host moves. One block path in strike(), N shield behaviors as data.
- **Items form trees, in data.** SpawnItem lineage (owner), Pin hosts, and possession
  handles are parent edges over flat arrays: gun spawns bullet, badge pins to fighter,
  fighter pins to ship. No pointers, no scene graph struct; the forest is implied by
  handles, and cascade rules (PinBreak::DieWith, motion inheritance) are walks over it.
- **Destructible is graph logic, confirmed as the classification.** Intra-stroke joints
  and inter-body pins are one edge set; fracture, support, tear-off, and DieWith
  cascades are connectivity queries run on EVENTS (chip, over-threshold impulse, host
  death), never per frame.
- **Disjoints are already free; readiness is per-frame hurt shapes (directed
  2026-07-04, Byleth/Ike targets).** A hitbox is an offset circle with its own frame
  window (moves/mod.rs, Brawl-shaped) and the fighter's hurt volume is a separate
  ball, so every sword IS a disjoint by construction -- a hit region with no hurt
  region under it. What "ready for disjoints" actually requires is the already-planned
  half: hurt_shapes() emitting N shapes keyed to the move frame (extended-limb
  hurtboxes when a move WANTS to be hittable), never a new concept.
- **Tether/hookshot = a two-ended stroke: grabbox head + optional arm (directed
  2026-07-04, FOR ANYONE).** Decomposition: the HEAD is a traveling Acquire box (a
  projectile carrying a grab box instead of a hitbox -- the grab RPS rides along, so
  a hookshot head beats shield at range like any command grab). The ARM is a
  1-segment stroke pinned at both ends (owner hand -> head), which is exactly the
  anchored-drawing machinery (InkPath.anchor) with the head as the far anchor; it
  GROWS by construction because the segment is defined by its endpoints. The arm's
  tangibility is rows: strikeable arm (others can hit the tether) or fully opted out
  (Byleth up-B wire sword: no tangibility, pure render fx + grabbox head). On catch:
  a Holds/Pin edge forms and the reel is a constraint -- surface anchor pulls the
  owner (Zelda hookshot, tether recovery), body anchor pulls the victim (Byleth
  up-B, grab-at-range). Byleth arrows are nothing new: SpawnItem projectile with
  pin-on-contact. One decomposition, four moves: hookshot, tether recovery, wire
  grab, zipline.
- **Fracture: two damage channels, one split path.** hp = discrete chip accumulator;
  stress = per-joint impulse from collide() vs StrokeProps.break_impulse (instant break
  on big knockback). Both feed the connectivity split / tear-off event (destructible
  hull, plans/lovers-ship.md). A split claims a free stroke slot (MAX_DRAWN budget).

- **Gravity is a vector, and the discipline is normals-not-components.** Today g is a
  scalar on vel.y and "down" leaks into Floor/Wall slope classification, jump (-y),
  fastfall, max_fall. Vectorize by writing solver math against g_hat/n/dot():
  Floor = dot(normal, -g_hat) > cos(floor_tol), jump = -g_hat * v, fastfall along
  g_hat. Customers already queued: topdown badge (g = ZERO), hull structural support
  ("along the gravity vector"), rotated-gravity wall-walk modes.
  ASSIGNABLE, two levels (directed 2026-07-04): per-body via Gravitable's scale row
  (0 = floats, already listed) x per-MODE via the world's gravity vector itself --
  Zelda topdown is g = ZERO for the whole mode, not a per-entity exemption list. The
  effective force on a body is always mode_gravity * body_scale, so one number chain
  covers floaty items, zero-g modes, and heavy final-smash cutins.
- **Mode interludes are reserved: possession + mode rows, never a second engine.**
  The standing reservation: throw a player into a rail shooter or FPS at any time
  (Snake final smash shape -- one player's controls/camera/physics swap wholesale
  while the match continues). Decomposition: a mode row (gravity vector, blast-zone
  meaning, camera) + possession of a mode-specific body (the targeting reticle IS a
  possessed body with its own MovesetMap) + the intent lanes rerouting exactly as
  ItemRemaps already does. 3D/FPS interludes wait on the 3D swap set below, but the
  TYPE shape is the same one that already runs the ship helm.
- **Grounded is derived, never a special world (directed 2026-07-04).** Air-vs-ground
  stays first-class SMASH semantics (move tables, landing lag, throw rows key on it),
  but the PREDICATE becomes "standing on a contact whose normal opposes gravity":
  grounded = has a supporting contact with dot(normal, -g_hat) > cos(floor_tol). The
  fighter keeps its grounded flag as cached state; what changes is where it comes from
  -- the gravity-relative contact test, not a hardcoded y-floor check. Rotated gravity
  then makes walls into floors for free, and the PM feel bar is preserved because the
  FSM still branches on the flag exactly as Melee does; only its derivation is
  geometry + materials. Acceptance bar for the whole physics arc: replicate PM feel,
  with physics/materials/geometry as the composition underneath.
- **3D-someday is the same discipline.** The trait/enum/struct system, rows, pins,
  fx vocabularies, fold points, and both physics lanes are dimension-free. Swap set is
  known and bounded: Vector2 -> Vector3, rot f32 -> quaternion, scalar cross, polyline
  Surf extraction, parry2d -> parry3d. Code that reasons in normals/projections ports
  mechanically; component special-cases become rewrites.
- **Two physics lanes, decided.** Movement lane (fighters/items) is kinematic game-feel:
  friction/gravity/accel are independent authored constants (Melee tradition), traction
  never derives from normal force -- which is what lets gravity_scale 0 (topdown badge)
  keep full traction. Impulse lane (body x body billiard) is real Coulomb: collide()'s
  tangential impulse capped by mu x normal impulse, so gravity DOES feed grind there.
  Cross-lane seams are exactly Surf.vel (rider inherit) and Reception.grip (stick as
  material policy, never derived mu*N).

## Storage (allowed to disagree with the trait picture, and does)

- Arrays split by shape class for bytes: [Fighter;4], [Item;128] (48 B dots),
  [InkPath;MAX_DRAWN] (carry point arrays). Per-kind data (HurtSet, MovesetMap,
  ItemRemaps, Acquire, MATCHUP) are const/Tune rows; instances store a kind id.
- Item.mount generalizes to Item.pin; Fighter.station generalizes to control: BodyRef.
- Pinned entities skip integration and follow host (stationed_step's early-out pattern).

## Solver order per frame (reads/writes, determinism)

soup collect (Extent) -> intent routing (pilot remaps) -> moves advance (windows fire
fx) -> strikes (Strikeable) -> impulse exchange (Body x Body) -> fracture pass (stress
vs break_impulse) -> integrators (Gravitable; pinned follow hosts) -> deaths (DeathFx,
PinBreak). Uniqueness: one pilot per body, one body per pilot, one pin per entity;
enforced at actuation in handle order.

## Editor tie-in

Every row above is derive-Serialize: the anim/timeline editor (plans/anim-editor.md)
edits moves, statuses, matchup grids, acquire boxes, and remaps alike; outputs = world
asset (put_asset) or pretty-printed Rust const for promotion into the shipped kit.
