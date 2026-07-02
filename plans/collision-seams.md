# Collision seams: PunchableFace + Randall

SUPERSEDED IN PART by plans/body-bus.md (2026-07-02 Q&A): §1 signatures there replace
these (hurt capsules not hurt_circle, one Randall::surfs + gravity-relative classify,
Guard enum not bool, sweep_body not land_sweep). The inventory and Melee research below
stand as reference.

Research + refactor plan for "a shit load of items and collision logic" (2026-07-02).
Sources: doldecomp Melee struct docs, current tree at 8948e62 (post file-split refactor).

The ink-billiards plan ruled "free fns, NOT traits: `CombatTarget` trait only if a 3rd
target appears." Items with hurtboxes ARE the third target (armed throws already whack
ink; bombs blast both). The condition fired, so the trait door opens on that decision's
own terms.

## What Melee actually does (doldecomp findings)

`Fighter` and `Item` are separate structs. Neither is a case of the other. Both embed
the same two subsystems, and everything else per-kind is a table row:

| Field class          | `Fighter`                        | `Item`                                  |
|----------------------|----------------------------------|------------------------------------------|
| Stage collision      | `CollData coll_data`, `ecb_lock` | `CollData x378_itemColl`, `ecb_lock`     |
| Hurt (receives hits) | `FighterHurtCapsule[15]`         | `HurtCapsule xACC_itemHurtbox[2]`        |
| Hit (deals hits)     | `HitCapsule x914[4]` + thrown    | `ItemHitbox x5D4[4]`                     |
| Victim/owner handles | `HSD_GObj*`                      | `HSD_GObj*`                              |
| Per-kind behavior    | character function tables        | `ItemLogicTable` + `ItemStateTable` rows |

- Seam 1, environment collision: one `CollData` + ECB per moving body, swept against one
  line soup of ground/wall/ceiling segments. Moving platforms (Randall) feed the same soup.
- Seam 2, hit interaction: a global pass tests active hit capsules against every
  hurt-capable receiver (fighter hurtboxes, item hurtboxes, shields).
- Sandbag and Brawl's Soccer Ball are the precedent for ink: items with hurt capsules
  that accumulate damage and feed the same knockback formula (weight term included),
  no input, no FSM, no shield. Never promoted to fighter.

Verdict on the "ink is just another fighter" worry: Melee's answer is two capability
seams shared across distinct structs. Ink is another Sandbag.

## Duplication inventory (current tree, file:line)

### A. The launch ritual: 6 copies, +1 per damaging item
Every damage source re-implements: gate victim -> `damage +=` -> `knockback_units` ->
`speed = kb * t.kb_speed * t.knockback_mult` -> angle-to-vel -> `hitstun = kb * t.kb_hitstun`
-> `tumble = speed > t.tumble_speed` -> hitlag.

| Site                                  | Target  | Angle source        | Hitlag  | Extras                          |
|---------------------------------------|---------|---------------------|---------|---------------------------------|
| `core/src/lib.rs:667` resolve_combat  | fighter | hb.angle x facing   | +4 both | DI, state=Launched, autohop     |
| `core/src/lib.rs:570` ink_hits_fighters | fighter | ink vel + up bias | +4      | state=Launched                  |
| `core/src/item.rs:515` apply_item_throw_hit | fighter | atk.angle x facing | +2 | invuln gate                     |
| `core/src/item.rs:755` apply_bolt_hit | fighter | atk.angle x facing  | +2      | invuln gate, autofire scale     |
| `core/src/item.rs:718` explode        | fighter | radial + up bias    | +4      | falloff, invuln gate, arm_hits  |
| `core/src/stage/mod.rs:887` resolve_hit_ink | ink | hb.angle x facing | shake   | mass_as_weight, launch threshold |

### B. Three integrators, three different surface worlds

| Integrator                                   | Body            | Lands on              | Blocked by                   |
|----------------------------------------------|-----------------|-----------------------|------------------------------|
| `core/src/za_warudo.rs:797` integrate_collide | fighter        | PLATFORMS + ink floors | stage walls + ink walls + ledges |
| `core/src/za_warudo.rs:192` hitstun_slide    | launched fighter | GROUND_Y only        | stage side walls only        |
| `core/src/stage/mod.rs:690` integrate_ink    | ink piece       | PLATFORMS + still ink | (none)                       |
| `core/src/item.rs:547` update_items          | items/projectiles | GROUND_Y span only  | (none)                       |

Live gaps these encode: items fall through platforms and drawn ink; launched fighters
ignore ink entirely; the crossed-from-above + bounce-or-settle block is written 3x.

### C. Contact primitives outside geo.rs
- `seg_circle_hit` at `core/src/item.rs:376` (one-liner over `geo::closest_on_seg`)
- circle-vs-circle overlap open-coded 4x: `lib.rs:642`, `item.rs:565,641,684`
- radial falloff `1.0 - 0.5*(dist/blast_r)` twice inside `explode`

### D. Hardcoded 2-player loops
`for fi in 0..2` at `item.rs:560,636,680,706`. `ink_hits_fighters` takes `np` correctly.

### E. Kind dispatch
`update_items` (`item.rs:547`): one match whose arms are behavior classes (armed-throw
ballistic, flat bolt, fuse bomb, ground pickup). Config already rows in Tune
(`t.laser`, `t.bomb`, `t.throw_item`). `ItemCard` (`item.rs:207`) already carries
menu-facing rows. Same shape as the pencil/pen StrokeProps decision: kinds many,
behaviors few.

## 1. Type signatures

Trait rule (the whole point): every impl is a ZST view over an EXISTING struct, and
every method body is a table read or a field read. Monomorphized, zero dyn, zero new
state in SimState, rollback untouched. The trait either IS our table row or references
one.

```rust
// core/src/combat.rs (new file, or moves/mod.rs)

/// What one connect does to one receiver, fully computed before anything mutates.
/// The ritual's output. Copy, throwaway, lives for one call.
pub struct Launch {
    pub dmg: f32,
    pub vel: Vector2,
    pub hitstun: i64,
    pub tumble: bool,
    pub hitlag: i64,
}

/// Where the launch vector comes from. The only thing that varied across the 6 copies.
pub enum Aim {
    Angle { deg: f32, facing: f32 },      // resolve_combat, throws, bolts
    Radial { center: Vector2, up: f32 },  // explode
    Carry { vel: Vector2, up: f32 },      // ink_hits_fighters (impact velocity)
}

/// Anything that takes a hit. Melee precedent: Sandbag (hurt capsules + damage% +
/// weight + KB response, no FSM). Impls: Fighter, InkPath, Item (when items grow hurt).
/// Every method is a field read or a table read; impls carry no state.
pub trait PunchableFace {
    fn hurt_circle(&self) -> (Vector2, f32);
    // fighter: hurtbox(f). ink: bound_circle(). item: (pos, ITEM_R).

    fn percent(&self) -> f32;
    // fighter: self.damage. ink: self.hp. item: gas or a new dmg field.

    fn heft(&self, t: &Tune) -> f32;
    // fighter: t.weight (later per-char roster row). ink: mass_as_weight(self.mass)
    // (StrokeProps row via density). item: its logic row's weight.

    fn guard(&self) -> bool;
    // "does this hit bounce off": fighter: invuln > 0 || intangible.
    // ink: !active || drawing || mass == 0 (baked sentinel). item: !active.

    fn absorb(&mut self, l: Launch, t: &Tune);
    // fighter: damage+=, vel=, hitstun=, tumble=, state=Launched, frame=0, hitlag=.
    // ink: hp+=, launch-vs-shake threshold (ink_launch_speed), unlock or wobble.
    // item: vel= (soccer ball: launch only, no stun).
}

/// One fn replaces the 6 rituals. Free fn, monomorphized per receiver.
pub fn strike<S: PunchableFace>(s: &mut S, hb: &Hitbox, dmg_scale: f32, aim: Aim, t: &Tune);
// {
//   if s.guard() { return; }
//   let dmg = hb.damage * dmg_scale;
//   let kb  = knockback_units(s.percent() + dmg, dmg, s.heft(t), hb);
//   let vel = aim.resolve(kb * t.kb_speed * t.knockback_mult);
//   s.absorb(Launch { dmg, vel, hitstun, tumble, hitlag }, t);
// }
// DI stays in resolve_combat (victim aim is fighter-only input, applied after strike).
```

```rust
// core/src/geo.rs additions

/// One walkable/blocking segment, whoever owns it. The line-soup unit (Melee CollData
/// line, ours is segments from platforms + classified ink).
pub struct Surf {
    pub a: Vector2,
    pub b: Vector2,
    pub solid: bool,     // false = drop-through (soft platform, soft ink)
    pub owner: SurfOwner // Platform(usize) | Ink(usize): who to stand on (ground_plat/ground_ink)
}

/// Anything that contributes terrain. Melee precedent: Randall (a moving platform is
/// still just lines in the soup). Impls: Platform, InkPath. Method bodies read the
/// existing tables: PLATFORMS rows, the SegClass array StrokeRegistry classified.
pub trait Randall {
    fn floors(&self, out: &mut impl FnMut(Surf));
    // platform: its top segment. ink: SegClass::Floor runs via world_seg.

    fn walls(&self, out: &mut impl FnMut(Surf));
    // platform: side faces (stage walls today). ink: SegClass::Wall runs.
}

/// How a falling body reacts to a floor crossing. A row, per body class.
pub struct LandRule {
    pub bounce_over: f32,   // speed above which it bounces (tumble_speed / INK_SETTLE_SPEED)
    pub restitution: f32,   // floor_bounce / props.bounce
    pub drops_soft: bool,   // holding down passes soft surfs (fighter yes, items no)
}

/// The crossed-from-above sweep all 4 integrators re-implement. One home.
pub fn land_sweep(
    prev_y: f32, pos: Vector2, vel: Vector2,
    floors: &[Surf], rule: &LandRule,
) -> Option<Landing>;
// Landing { snap_y, owner, bounced: bool, out_vel } -- caller applies its own
// state change (fighter: Landing state + reset jumps; ink: bake_rotation + lock;
// item: disarm throw / settle pickup).
```

Item rows (cluster E), extending the tables that exist instead of new machinery:

```rust
/// Per-kind physics/hit behavior. Melee's ItemLogicTable, flattened to data.
/// Lives next to ItemCard (menu row) and ItemConfig (tune row).
pub struct ItemLogic {
    pub gravity: bool,
    pub land: LandRule,               // items finally land on platforms/ink via land_sweep
    pub detonate: Detonate,           // Contact | Fuse(frames) | Never
    pub hit: Hitbox,                  // contact damage row (already in Tune per kind)
    pub blast_r: Option<f32>,
    pub hits_ink: bool,               // billiards participation
}
// update_items match arms collapse to reads of ItemLogic; new item = ItemCard row
// + ItemLogic row + sprite.
```

## 2. Instance lifetimes

- `Launch`, `Aim`, `Surf`, `Landing`: stack temporaries inside one `step()` call. Never
  stored, never serialized, never in SimState.
- `PunchableFace`/`Randall` impls: zero-sized trait views over `Fighter`/`InkPath`/`Item`/
  `Platform` which already live in SimState/consts. No new owners.
- `LandRule`/`ItemLogic`: `'static` const rows (like `MENU_ITEMS`, `PLATFORMS`) or Tune
  fields when hot-tunable. Uniqueness: one row per ItemKind, one LandRule per body class.

## 3. Storage layout, reads/writes

- No SimState layout change. No checksum change. No schema bump. (Contrast: the ink
  A0 schema break. This refactor is pure code motion + table rows.)
- Reads: `strike` reads Hitbox rows (Tune), StrokeProps (registry), PLATFORMS.
  Writes: only through `absorb`, same fields each site writes today.
- `land_sweep` collects floors per frame into a fixed-cap stack buffer
  (`[Surf; MAX_SURFS]`, no alloc in step()).

## 4. Sequencing (each step: tests green, one commit)

1. `strike` + `Aim` + `impl PunchableFace for Fighter`: fold the 5 fighter rituals. Fix
   `0..2` -> active count while touching each site (cluster D). Pure refactor,
   existing 120 tests are the gate.
2. `impl PunchableFace for InkPath`: fold `resolve_hit_ink`'s formula half into `strike`
   (keep the launch-vs-shake policy inside `absorb`).
3. geo absorption (cluster C): `seg_circle_hit`, `circle_overlap`, `falloff` -> geo.rs.
4. `Randall` + `land_sweep`: port integrate_collide's two loops first (behavior
   identical, gate = sim tests + SyncTest), then integrate_ink.
5. Behavior change, own tests first: items land via `land_sweep` (items stop falling
   through platforms/ink); decide whether hitstun_slide joins the soup (launched
   fighters vs ink walls is a gameplay call, currently they phase through).
6. `ItemLogic` rows: collapse update_items arms. New items become rows.

## Explicitly out of scope

- One entity type / ECS. Melee got 200 items without it.
- `dyn` anything. Fixed arrays + monomorphized free fns, rollback stays Copy.
- Fighter KO bounds vs ink blast zone unification (gameplay call, parked in
  ink-billiards).
- Hitbox-vs-hitbox clank. If it ever lands, it is a third pass over the same
  Sandbag seam, name reserved: `trait Clank`.
