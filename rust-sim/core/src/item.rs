//! Items + projectiles: pickups (guns, pen), the things they fire (bolts, bombs), spawning, the
//! held-tool follow, and projectile resolution (bolt hits, bomb blast). `Item` is the single home
//! for the slot type carried in `SimState.items`. Pure; re-exported at the crate root.

use crate::body::{sweep_floors, sweep_walls, FloorHit, Soup};
use crate::combat::{blast_falloff, strike, Aim, Swing};
use crate::{
    airborne, geo, hurtbox, out_of_bounds, push_fx, resolve_hit_ink, strike_ink, tetromino_path,
    Fighter, FxKind, Hitbox, SimState, StrokeId, ThrowDir, ToolKind, Tune, Vector2, DT, FLOOR_LEFT,
    FLOOR_RIGHT, GROUND_Y, MAX_ITEMS, MAX_PLAYERS, TETROMINO_SHAPES,
};
use serde::{Deserialize, Serialize};

/// Per-item-kind config (spawn rate + behavior + model). Lives in Tune so the panel edits it live.
/// `hit` reuses AttackData for the projectile's damage/knockback (startup/active/recovery unused).
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct ItemConfig {
    pub spawn_weight: f32, // relative spawn chance vs other kinds (0 = never spawns)
    pub ammo: i64,         // shots a fresh gun carries
    pub cooldown: i64,     // frames between shots (a clean tap)
    pub autofire_cd: i64,  // frames between shots while holding (shorter = drains faster)
    pub autofire_dmg: f32, // damage multiplier for held auto-fire bolts (< 1 = weaker)
    pub speed: f32,        // projectile speed (px/s)
    pub range: i64, // projectile lifetime in frames before it fizzles (for the bomb = its fuse)
    pub proj_gravity: f32, // px/s^2 pulling the projectile down (0 = straight laser; >0 = arcing lob)
    pub blast_r: f32,      // explosion radius on detonation (0 = single-target bolt, no AoE)
    pub model_id: u8,      // shell sprite key (rendering only; sim ignores it)
    pub hit: Hitbox,       // projectile / explosion damage + knockback (one box; transcendent)
}

impl ItemConfig {
    pub const LASER: Self = Self {
        spawn_weight: 1.0,
        ammo: 16,
        cooldown: 6,       // ~10 shots/sec on clean taps
        autofire_cd: 4,    // ~15 shots/sec while held — drains the mag faster
        autofire_dmg: 0.6, // held spray is weaker per bolt (the funny tax)
        speed: 1400.0,
        range: 70,
        proj_gravity: 0.0, // dead-straight
        blast_r: 0.0,      // single-target
        model_id: 0,
        hit: Hitbox {
            r: 12.0,
            damage: 2.5,
            angle: 12.0, // near-flat: lasers push, don't launch
            bkb: 10.0,
            kbg: 18.0,
            transcendent: true,
            ..Hitbox::NONE
        },
    };

    /// The AC energy cannon's round (and any future cannon's): slow, fat, hits like a truck.
    /// Cadence/speed/lifetime live in `ac::arm_spec` (the trigger); this row is the ROUND —
    /// spawn_weight/ammo/cooldown unused until a hand-held cannon item exists.
    pub const PLASMA: Self = Self {
        spawn_weight: 0.0,
        ammo: 0,
        cooldown: 0,
        autofire_cd: 0,
        autofire_dmg: 1.0,
        speed: 380.0,
        range: 90,
        proj_gravity: 0.0,
        blast_r: 0.0,
        model_id: 0,
        hit: Hitbox {
            r: 30.0,
            damage: 14.0,
            angle: 42.0,
            bkb: 46.0,
            kbg: 80.0,
            transcendent: true,
            ..Hitbox::NONE
        },
    };

    /// Tetris gun: lobs a whole closed tetromino INK BODY per shot (no Item projectile — the piece
    /// claims a path slot and is the plan's "fired ink": Traveling from birth, stacks on still ink,
    /// standable + strikeable the moment it locks). `speed` is the lob px/s; `hit` unused for now
    /// (piece-vs-fighter impact is the traveling-ink→fighter follow-up).
    pub const TETRIS: Self = Self {
        spawn_weight: 0.6,
        ammo: 8,      // eight pieces per gun
        cooldown: 30, // deliberate lob, ~2/sec
        autofire_cd: 30,
        autofire_dmg: 1.0,
        speed: 950.0,      // lobbed up-and-forward; ink gravity arcs it down
        range: 0,          // unused: the piece is ink, not a timed projectile
        proj_gravity: 0.0, // unused: integrate_ink owns the arc
        blast_r: 0.0,
        model_id: 2,
        hit: Hitbox::NONE,
    };

    /// Red gun: low ammo, lobs a slow arcing bomb that detonates on contact or fuse and blasts
    /// everyone nearby (the funny "shoot it at your homies" weapon). Big radial knockback = a kill.
    pub const BOMB: Self = Self {
        spawn_weight: 0.7, // a bit rarer than the laser
        ammo: 4,           // four lobs and the gun is spent
        cooldown: 28,      // deliberate, ~2 shots/sec; no real autofire
        autofire_cd: 28,
        autofire_dmg: 1.0, // no auto-fire weakness; every lob is full power
        speed: 900.0,      // lobbed forward, gravity drags it into an arc
        range: 110,        // ~1.8s fuse if it never touches anyone
        proj_gravity: 2400.0,
        blast_r: 170.0, // generous splash
        model_id: 1,    // red model key (shell)
        hit: Hitbox {
            r: 22.0, // contact radius of the bomb body
            damage: 16.0,
            angle: 55.0, // up-and-out pop
            bkb: 28.0,
            kbg: 88.0,
            transcendent: true,
            ..Hitbox::NONE // launches hard -> kills at mid %
        },
    };
}

/// Directional item-throw config (Smash-style): the launch speed per stick direction plus the
/// `hit` the armed item deals to a non-thrower it touches. Lives in Tune so the panel edits it live.
/// Knockback runs through the same `knockback_units` formula as a fighter's hitboxes, so the box's
/// `bkb`/`kbg`/`angle` give "any amount of knockback" the user wants.
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct ThrowItem {
    pub fwd_speed: f32,  // px/s launched forward (toward facing)
    pub back_speed: f32, // px/s launched behind
    pub up_speed: f32,   // px/s launched up
    pub down_speed: f32, // px/s launched down (a spike toss)
    pub hit: Hitbox,     // damage + knockback the flying item deals on contact (transcendent)
}

impl ThrowItem {
    /// Strong default: a fast toss that launches hard. Panel-editable per field.
    pub const DEFAULT: Self = Self {
        fwd_speed: 1500.0,
        back_speed: 1200.0,
        up_speed: 2400.0, // fights gravity the whole way up: needs the headroom to read as a move
        down_speed: 1700.0,
        hit: Hitbox {
            r: 34.0,
            damage: 9.0,
            angle: 45.0, // up-and-out pop
            bkb: 42.0,
            kbg: 92.0,
            transcendent: true,
            ..Hitbox::NONE // launches hard = a kill at mid %
        },
    };
}

/// What an item slot is. `None` = empty slot. Add kinds freely; behavior dispatches by `match`
/// (the "trait methods" are functions keyed on kind), config lives per-kind in Tune.
#[derive(Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemKind {
    None,
    LaserGun,  // pickup weapon: hold + attack to fire LaserBolts until ammo runs out
    LaserBolt, // the projectile a LaserGun fires
    BobGun,    // red pickup weapon: lobs an arcing explosive (Bob-omb-ish) per shot
    Bomb, // the arcing explosive a BobGun fires; detonates on contact or fuse with radial knockback
    Pen,  // drawing tool: hold + attack to lay down an ink path (the tool is in `Item.tool`)
    TetrisGun, // lobs a whole closed tetromino ink body — instantly standable, strikeable terrain
    InkGun, // drawn-shot gun: c-stick aims the anchor, hold A to draw a shape riding the hand,
    // release to fire it as an impulsed ink body (plans/body-bus.md step 8)
    WingsBadge, // badge: attaches on pickup (no hand slot, no drop/throw) — infinite air jumps
    AcCore, // AUTO-attaches on touch: body replaced by an Armored Core (boost + c-stick arm gun)
    Rocket, // straight-flying explosive (a bazooka round); detonates like a Bomb (shared blast)
    PlasmaBall, // slow fat energy shot (the AC cannon's round; any future cannon fires it too)
}

/// A passive character mod, granted by picking up a badge item. Bitmask bits in
/// `Fighter.badges`: attaching is `|=`, checking is `has_badge`. A badge never occupies the
/// hand, so it is structurally undropable and unthrowable; respawns keep it (it belongs to
/// the player now, not the stock).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Badge {
    Wings = 1 << 0, // air jumps never run out
    /// Body replaced by an Armored Core: extreme gravity + held-jump boost thrust, jump-tap
    /// quick boost on a cooldown, c-stick fires the rolled arm weapon (`Fighter.arm`).
    /// Attach is touch-based (see the AcCore arm in `update_items`), never a button.
    AcCore = 1 << 1,
}

impl ItemKind {
    /// Projectiles are transient hit-effects, not pickups: they don't count toward the field's
    /// pickup cap and can never be grabbed. Every new emitted-hit kind goes here.
    pub fn is_projectile(self) -> bool {
        matches!(
            self,
            ItemKind::LaserBolt | ItemKind::Bomb | ItemKind::Rocket | ItemKind::PlasmaBall
        )
    }

    /// A held weapon that fires on the attack button. Guns count toward the one-pickup cap.
    pub fn is_gun(self) -> bool {
        matches!(
            self,
            ItemKind::LaserGun | ItemKind::BobGun | ItemKind::TetrisGun
        )
    }

    /// A held drawing tool: attack lays ink instead of firing. Counts toward the pickup cap, follows
    /// the hand, and drops like a gun.
    pub fn is_pen(self) -> bool {
        matches!(self, ItemKind::Pen)
    }

    /// Held in hand on pickup (gun or pen): follows the hand, drops on grab/death.
    pub fn is_held_tool(self) -> bool {
        self.is_gun() || self.is_pen() || self == ItemKind::InkGun
    }

    /// The badge this kind grants on pickup, if it IS a badge. Badge pickups consume the
    /// item and set the fighter's bit instead of taking the hand slot.
    pub fn badge(self) -> Option<Badge> {
        match self {
            ItemKind::WingsBadge => Some(Badge::Wings),
            _ => None,
        }
    }
}

/// One item OR projectile. Plain Copy data so it rolls back. `owner`: -1 = unowned ground item;
/// else the fighter index that holds it (gun) or fired it (bolt). `timer`: gun = fire cooldown,
/// `gas` is the item's first-dimension use measure (float, covers every kind): gun shots left, a
/// pen's remaining ink length, a bolt's weak-flag. `gas_max` is the spawn value, so a HUD can show
/// gas/gas_max as 0..1. `timer` is the projectile lifetime / gun cooldown.
#[derive(Copy, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub kind: ItemKind,
    pub pos: Vector2,
    pub vel: Vector2,
    pub owner: i8,
    pub gas: f32,
    pub gas_max: f32,
    pub timer: i64,
    pub facing: f32,
    pub tool: ToolKind, // which drawing tool, when `kind == Pen` (ignored otherwise)
    pub stroke: StrokeId, // which StrokeRegistry preset this pen stamps (row 0 = default)
    pub thrown: bool, // armed in flight from a directional throw: deals `throw_item.hit` to non-throwers.
                      // While thrown, `owner` still holds the thrower idx (skips self); disarms to a
                      // normal unowned ground item (owner -1, thrown false) once it settles.
}

impl Item {
    pub const EMPTY: Self = Self {
        kind: ItemKind::None,
        pos: Vector2::ZERO,
        vel: Vector2::ZERO,
        owner: -1,
        gas: 0.0,
        gas_max: 0.0,
        timer: 0,
        facing: 1.0,
        tool: ToolKind::TrailPen,
        stroke: 0,
        thrown: false,
    };
    pub fn active(&self) -> bool {
        !matches!(self.kind, ItemKind::None)
    }
}

/// A menu-facing description of a spawnable item: which kind, plus the name + one-line blurb the
/// item screen shows, plus the pen loadout (`tool` + `stroke` registry row — two cards can share
/// `ItemKind::Pen` and differ only in material, per the anti-bespoke rule). Host-independent so
/// the shell renders the roster without knowing the kinds.
pub struct ItemCard {
    pub kind: ItemKind,
    pub name: &'static str,
    pub blurb: &'static str,
    pub how: &'static str, // one-line usage tell, shown in the pickup-reach tooltip
    pub tool: ToolKind,
    pub stroke: StrokeId,
}

/// The items the menu offers to spawn. Order here is the order the screen lists them.
pub const MENU_ITEMS: &[ItemCard] = &[
    ItemCard {
        kind: ItemKind::LaserGun,
        name: "Laser Gun",
        blurb: "hold attack to spray flat bolts",
        how: "hold attack: spray bolts",
        tool: ToolKind::TrailPen,
        stroke: 0,
    },
    ItemCard {
        kind: ItemKind::BobGun,
        name: "Bob Gun",
        blurb: "lobs an arcing bomb that blasts",
        how: "attack: lob a bomb",
        tool: ToolKind::TrailPen,
        stroke: 0,
    },
    ItemCard {
        kind: ItemKind::Pen,
        name: "Pen",
        blurb: "tap attack to paint terrain as you move, tap again to set it",
        how: "attack: draw ink, release: done",
        tool: ToolKind::TrailPen,
        stroke: 0,
    },
    ItemCard {
        kind: ItemKind::InkGun,
        name: "Ink Gun",
        blurb: "tap attack to paint (stick draws), tap again to fire the shape",
        how: "attack: draw a shape, tap again: fire it",
        tool: ToolKind::TrailPen, // unused: anchored drawing has its own cursor
        stroke: 0,
    },
    ItemCard {
        kind: ItemKind::TetrisGun,
        name: "Tetris Gun",
        blurb: "lobs a big blocky boy — stand on it, smack it away",
        how: "attack: lob a block",
        tool: ToolKind::TrailPen, // unused: it's a gun
        stroke: crate::StrokeRegistry::TETRIS_ROW,
    },
    ItemCard {
        kind: ItemKind::WingsBadge,
        name: "Wings",
        blurb: "grab it and it's part of you: air jumps never run out",
        how: "walk up + attack: attach",
        tool: ToolKind::TrailPen, // unused: badges aren't tools
        stroke: 0,
    },
    ItemCard {
        kind: ItemKind::AcCore,
        name: "AC Core",
        blurb: "touch it: body replaced by a mech — boost frame + c-stick arm gun",
        how: "touch it: transform",
        tool: ToolKind::TrailPen, // unused
        stroke: 0,
    },
];

// --- items ---------------------------------------------------------------------------------------

const HOLD_OFFSET: Vector2 = Vector2::new(34.0, -56.0); // held item position relative to fighter feet
const BOLT_R: f32 = 12.0; // laser bolt collision radius
const ITEM_R: f32 = 30.0; // pickup reach: ground item within this of the body is grabbable
const DROP_TOSS_X: f32 = 180.0; // forward velocity given to a dropped item
const DROP_TOSS_Y: f32 = -120.0; // small upward pop on drop (negative = up); gravity arcs it down

/// Deterministic LCG step (same constants as the SyncTest's generator). Advances `state` and
/// returns the high bits. Pure + integer, so both peers stay in lockstep.
fn next_rng(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state >> 33
}

/// Every `item_spawn_interval` ticks, drop a weighted-random item into a free slot. Position is
/// chosen from the LCG so it is identical on both peers.
pub(crate) fn maybe_spawn_item(n: &mut SimState, t: &Tune) {
    if !t.items_on || t.item_spawn_interval <= 0 || n.tick == 0 {
        return;
    }
    if n.tick % (t.item_spawn_interval as u64) != 0 {
        return;
    }
    // one item at a time (default on): skip the drop if any pickup already exists (ground OR held).
    // Projectiles don't count, so a bolt in flight never blocks the next gun. Generic over kinds.
    if t.one_item_at_a_time
        && n.items
            .iter()
            .any(|it| it.active() && !it.kind.is_projectile())
    {
        return;
    }
    let Some(slot) = n.items.iter().position(|it| !it.active()) else {
        return; // field full
    };
    // weighted kind pick across the gun table. Add kinds here as they land.
    let table = [
        (ItemKind::LaserGun, t.laser.spawn_weight),
        (ItemKind::BobGun, t.bomb.spawn_weight),
        (ItemKind::Pen, t.ink_spawn_weight),
        (ItemKind::TetrisGun, t.tetris.spawn_weight),
        (ItemKind::InkGun, t.ink_spawn_weight), // drawn-shot gun spawns like the pen for now
        (ItemKind::WingsBadge, t.badge_spawn_weight),
        (ItemKind::AcCore, t.ac_spawn_weight),
    ];
    let total: f32 = table.iter().map(|&(_, w)| w.max(0.0)).sum();
    if total <= 0.0 {
        return;
    }
    let roll = (next_rng(&mut n.rng) % 100_000) as f32 / 100_000.0 * total;
    let mut acc = 0.0;
    let mut kind = table[0].0;
    for &(k, w) in &table {
        acc += w.max(0.0);
        if roll < acc {
            kind = k;
            break;
        }
    }
    let gas = fresh_gas(kind, t);

    let span = (FLOOR_RIGHT - FLOOR_LEFT - 120.0).max(0.0);
    let frac = (next_rng(&mut n.rng) % 1000) as f32 / 1000.0;
    let x = FLOOR_LEFT + 60.0 + frac * span;
    n.items[slot] = Item {
        kind,
        pos: Vector2::new(x, GROUND_Y - 240.0), // drop in from above
        vel: Vector2::ZERO,
        owner: -1,
        gas,
        gas_max: gas,
        timer: 0,
        facing: 1.0,
        tool: ToolKind::TrailPen, // todo: roll a random tool when more than one pen ships
        stroke: 0,                // default preset; roll/assign a StrokeId when more materials ship
        thrown: false,
    };
}

/// A fresh item's starting `gas` -- the general first-dimension use measure: gun shots, or a pen's
/// ink-length budget. Spawn sets both `gas` and `gas_max` to this so a HUD can normalize gas/gas_max.
fn fresh_gas(kind: ItemKind, t: &Tune) -> f32 {
    match kind {
        ItemKind::BobGun => t.bomb.ammo as f32,
        ItemKind::TetrisGun => t.tetris.ammo as f32,
        ItemKind::Pen | ItemKind::InkGun => t.ink_budget,
        ItemKind::WingsBadge | ItemKind::AcCore => 1.0, // consumed whole on attach
        _ => t.laser.ammo as f32,
    }
}

/// Force-drop one item of a chosen kind into a free slot (the menu's debug spawn). Lands mid-stage,
/// dropping in from above like a natural spawn. `tool`/`stroke` are the pen loadout off the menu
/// card (guns ignore them). No-op when the field is full.
pub fn spawn_kind(n: &mut SimState, kind: ItemKind, tool: ToolKind, stroke: StrokeId, t: &Tune) {
    let Some(slot) = n.items.iter().position(|it| !it.active()) else {
        return;
    };
    let gas = fresh_gas(kind, t);
    let x = (FLOOR_LEFT + FLOOR_RIGHT) * 0.5;
    n.items[slot] = Item {
        kind,
        pos: Vector2::new(x, GROUND_Y - 240.0),
        vel: Vector2::ZERO,
        owner: -1,
        gas,
        gas_max: gas,
        timer: 0,
        facing: 1.0,
        tool,
        stroke,
        thrown: false,
    };
}

/// Clear every item slot and unhand both fighters (the menu's "clear field" button).
pub fn clear_items(n: &mut SimState) {
    n.items = [Item::EMPTY; MAX_ITEMS];
    for f in &mut n.fighters {
        f.holding = -1;
    }
}

/// Nearest unowned ground pickup (gun OR pen) reachable by a grounded, actionable fighter via a
/// forward capsule (PM/Ultimate feel: generous cone ahead of the body, not just a tight circle at
/// the feet). None in the air / during hitstun so attack stays an aerial.
pub fn nearest_pickup(f: &Fighter, items: &[Item; MAX_ITEMS], t: &Tune) -> Option<usize> {
    if airborne(f.state) || f.hitstun != 0 || f.hitlag != 0 {
        return None;
    }
    let (bc, _br) = hurtbox(f);
    let facing = Vector2::new(f.facing, 0.0);
    let end = bc + facing * t.pickup_reach;
    items.iter().position(|it| {
        it.active()
            && it.owner < 0
            && (it.kind.is_held_tool() || it.kind.badge().is_some())
            && geo::seg_circle_hit(bc, end, it.pos, t.pickup_r + ITEM_R)
    })
}

/// Held gun + fire intent: spawn the gun's projectile if off cooldown with ammo, decrement, vanish
/// when spent. Laser fires a bolt (auto-fire = weak); the red gun lobs an arcing bomb.
/// `auto` (held, not a fresh tap) marks a laser bolt weak via its `ammo` slot. `aim` is the
/// unit c-stick direction from the intent scan (ItemLogic.aims), ZERO = fire along facing.
pub(crate) fn fire_gun(n: &mut SimState, idx: usize, auto: bool, aim: Vector2, t: &Tune) {
    let holding = n.fighters[idx].holding;
    if holding < 0 {
        return;
    }
    let k = holding as usize;
    let gun = n.items[k].kind;
    if !gun.is_gun() || n.items[k].timer > 0 || n.items[k].gas < 1.0 {
        return; // wrong item, on cooldown, or empty — the intent fired but nothing comes out
    }
    let cfg = match gun {
        ItemKind::BobGun => &t.bomb,
        ItemKind::TetrisGun => &t.tetris,
        _ => &t.laser,
    };
    let f = n.fighters[idx];
    // shot direction: the aim stick, falling back to facing on neutral. Aim never turns
    // the character — only the shot.
    let dir = if aim.length_squared() > 0.01 {
        aim.normalize_or_zero()
    } else {
        Vector2::new(f.facing, 0.0)
    };
    // facing sign for the projectile's hit-angle mirror (and sprite flip)
    let dir_facing = if dir.x == 0.0 {
        f.facing
    } else if dir.x > 0.0 {
        1.0
    } else {
        -1.0
    };
    let muzzle = f.pos + Vector2::new((HOLD_OFFSET.x + 20.0) * f.facing, HOLD_OFFSET.y);
    if gun == ItemKind::TetrisGun {
        // the shot IS ink: the piece claims a path slot (not an item slot) and is Traveling from
        // birth — integrate_ink arcs it, stacks it, locks it into standable/strikeable terrain.
        // Shape rolls off the sim's LCG so both peers lob the same piece. Spawn a bit above the
        // muzzle so a tall piece's bottom edge starts clear of the floor it must cross to settle.
        // A full board evicts the OLDEST settled player stroke (never a baked stage stroke, never
        // ink mid-draw or in flight); if even that fails, keep the ammo — the shot never happened.
        let slot = n
            .paths
            .iter()
            .position(|p| !p.active() && !p.drawing)
            .or_else(|| {
                n.paths
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.active() && !p.drawing && !p.traveling() && p.owner >= 0)
                    .min_by_key(|(_, p)| p.born[0])
                    .map(|(i, _)| i)
            });
        let Some(slot) = slot else { return };
        let shape = (next_rng(&mut n.rng) % TETROMINO_SHAPES as u64) as u8;
        let props = t.strokes.get(n.items[k].stroke);
        // steep mortar lob (ink vel is px/frame); aimed fire tilts the lob, neutral matches
        // the classic up-and-forward. Birth spin toward travel = the tumbling ball.
        let vel = (dir * 0.8 + Vector2::new(0.0, -1.0)) * cfg.speed * DT;
        let at = muzzle + Vector2::new(0.0, -40.0);
        n.paths[slot] = tetromino_path(shape, at, vel, props, idx as i8, n.tick);
        n.paths[slot].omega = dir_facing * 0.12;
    } else if let Some(slot) = n.items.iter().position(|x| !x.active()) {
        let (kind, vel) = if gun == ItemKind::BobGun {
            // lob along the aim with the same up bias; gravity bends it into an arc.
            // Neutral (dir = facing) reproduces the classic up-and-forward exactly.
            (
                ItemKind::Bomb,
                dir * cfg.speed + Vector2::new(0.0, -cfg.speed * 0.5),
            )
        } else {
            (ItemKind::LaserBolt, dir * cfg.speed) // bolts fly angled now
        };
        n.items[slot] = Item {
            kind,
            pos: muzzle,
            vel,
            owner: idx as i8,
            gas: auto as i64 as f32, // laser: 1 = auto-fire (weak), 0 = full power; bomb ignores this
            gas_max: 1.0,
            timer: cfg.range,
            facing: f.facing,
            tool: ToolKind::TrailPen,
            stroke: 0,
            thrown: false,
        };
    }
    n.items[k].gas -= 1.0;
    n.items[k].timer = if auto { cfg.autofire_cd } else { cfg.cooldown };
    if n.items[k].gas < 1.0 {
        n.items[k] = Item::EMPTY; // spent gun vanishes
        n.fighters[idx].holding = -1;
    }
}

/// Drop intent: detach the held item to the ground with a small forward toss (update_items arcs it).
pub(crate) fn drop_item(n: &mut SimState, idx: usize) {
    let holding = n.fighters[idx].holding;
    if holding < 0 {
        return;
    }
    let k = holding as usize;
    let f = n.fighters[idx];
    n.items[k].owner = -1;
    n.items[k].vel = Vector2::new(f.facing * DROP_TOSS_X, DROP_TOSS_Y) + f.vel;
    n.fighters[idx].holding = -1;
}

/// Throw intent (directional grab): launch the held item as a live projectile in the stick
/// direction. `owner` stays the thrower so the armed item skips its own body; `thrown` arms it.
/// Speeds + the contact hitbox are `Tune.throw_item` (panel-editable, generous by default).
pub(crate) fn throw_item(n: &mut SimState, idx: usize, dir: ThrowDir, t: &Tune) {
    let holding = n.fighters[idx].holding;
    if holding < 0 {
        return;
    }
    let k = holding as usize;
    let f = n.fighters[idx];
    let ti = t.throw_item;
    let vel = match dir {
        ThrowDir::Up => Vector2::new(0.0, -ti.up_speed),
        ThrowDir::Down => Vector2::new(0.0, ti.down_speed),
        ThrowDir::Forward => Vector2::new(f.facing * ti.fwd_speed, 0.0),
        ThrowDir::Back => Vector2::new(-f.facing * ti.back_speed, 0.0),
    } + f.vel; // momentum transfer: a dash-throw carries the run (glide toss)
    n.items[k].vel = vel;
    // the armed hit launches along the item's travel, so facing follows the throw,
    // not the thrower (a back throw hits backward).
    n.items[k].facing = if vel.x.abs() > 1.0 {
        vel.x.signum()
    } else {
        f.facing
    };
    n.items[k].thrown = true; // owner kept = thrower: the armed item passes through its own thrower
    n.fighters[idx].holding = -1;
}

/// An armed thrown item connecting with a non-thrower: damage + knockback from `throw_item.hit`,
/// launched along the item's actual travel (Carry) so an up throw pops the victim UP and a down
/// throw spikes — the box's `angle` only covers the near-stationary fallback. Mirrors
/// `apply_bolt_hit`. No interrupt: item hits historically don't cancel the victim's mid-swing move.
fn apply_item_throw_hit(b: &mut Fighter, vel: Vector2, facing: f32, t: &Tune) {
    let atk = t.throw_item.hit;
    let aim = if vel.length() > 1.0 {
        Aim::Carry { vel, up: 0.15 }
    } else {
        Aim::Angle {
            deg: atk.angle,
            facing,
        }
    };
    strike(
        b,
        &Swing {
            hb: &atk,
            dmg: atk.damage,
            kb_scale: 1.0,
            hitlag_bonus: 2,
            interrupt: false,
            aim,
        },
        hurtbox(b).0,
        t,
    );
}

/// Pickup intent: claim the nearest reachable unowned ground item. A badge attaches
/// instead of being held: the item is consumed on the spot and the fighter's badge bit
/// turns on — no hand slot, so it can never be dropped, thrown, or knocked loose.
pub(crate) fn pickup_item(n: &mut SimState, idx: usize, t: &Tune) {
    let f = n.fighters[idx];
    if let Some(k) = nearest_pickup(&f, &n.items, t) {
        if let Some(b) = n.items[k].kind.badge() {
            n.fighters[idx].badges |= b as u8;
            n.items[k] = Item::EMPTY;
            return;
        }
        n.items[k].owner = idx as i8;
        n.fighters[idx].holding = k as i8;
        // the press that claimed it must be RELEASED before it can fire/draw (no
        // auto-trigger on pickup); cleared in the scan once attack is fully up.
        n.fighters[idx].pickup_hold = true;
    }
}

/// What a free item's floor contact does. Armed throws disarm on landing regardless of
/// kind — that's throw-state policy, not kind policy.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Land {
    Settle,   // rest on the surface, become a ground pickup
    Detonate, // bombs
    Ignore,   // bolts: terrain never stops them (ricochet is a later body-bus step)
}

/// Per-kind physics/contact rows: Melee's ItemLogicTable, flattened to data
/// (plans/body-bus.md). `punchable` / `aims` / `draws` join in later steps; a new item
/// should be an ItemCard row + a row here + a sprite, not a new match arm.
#[derive(Copy, Clone)]
pub struct ItemLogic {
    pub gravity: bool,
    pub land: Land,
    /// C-stick aims this held weapon (arrow tell + directional fire); suppresses c-attacks.
    pub aims: bool,
    /// The attack button draws ink instead of firing (pen-style hold semantics).
    pub draws: bool,
    /// Ink slam reflects it across the incident normal instead of shoving it (bolts).
    pub ricochet: bool,
    /// Ink slam detonates it on the spot (bombs).
    pub boom_on_hit: bool,
}

pub const fn item_logic(k: ItemKind) -> ItemLogic {
    match k {
        ItemKind::LaserGun | ItemKind::BobGun | ItemKind::TetrisGun => ItemLogic {
            gravity: true,
            land: Land::Settle,
            aims: true,
            draws: false,
            ricochet: false,
            boom_on_hit: false,
        },
        ItemKind::Pen => ItemLogic {
            gravity: true,
            land: Land::Settle,
            aims: false,
            draws: true,
            ricochet: false,
            boom_on_hit: false,
        },
        // ground physics only: a badge exists as an item just long enough to be grabbed.
        // AcCore shares the row — it settles like a badge, but attach is touch (its own arm).
        ItemKind::WingsBadge | ItemKind::AcCore => ItemLogic {
            gravity: true,
            land: Land::Settle,
            aims: false,
            draws: false,
            ricochet: false,
            boom_on_hit: false,
        },
        // a bazooka round: no arc (self-propelled), pops on anything it meets
        ItemKind::Rocket => ItemLogic {
            gravity: false,
            land: Land::Detonate,
            aims: false,
            draws: false,
            ricochet: false,
            boom_on_hit: true,
        },
        // fat energy shot: flies straight, spent on the first body it burns
        ItemKind::PlasmaBall => ItemLogic {
            gravity: false,
            land: Land::Ignore,
            aims: false,
            draws: false,
            ricochet: false,
            boom_on_hit: false,
        },
        // aims AND draws = the anchored drawn-shot mode (update_paths)
        ItemKind::InkGun => ItemLogic {
            gravity: true,
            land: Land::Settle,
            aims: true,
            draws: true,
            ricochet: false,
            boom_on_hit: false,
        },
        ItemKind::Bomb => ItemLogic {
            gravity: true,
            land: Land::Detonate,
            aims: false,
            draws: false,
            ricochet: false,
            boom_on_hit: true,
        },
        ItemKind::LaserBolt => ItemLogic {
            gravity: false,
            land: Land::Ignore,
            aims: false,
            draws: false,
            ricochet: true,
            boom_on_hit: false,
        },
        ItemKind::None => ItemLogic {
            gravity: false,
            land: Land::Ignore,
            aims: false,
            draws: false,
            ricochet: false,
            boom_on_hit: false,
        },
    }
}

/// The one crossed-from-above check for every item arc (thrown, unowned, bomb): sweep
/// the shared soup while descending. `Land::Ignore` rows never land.
fn item_landing(it: &Item, pos: Vector2, vel: Vector2, soup: &Soup) -> Option<FloorHit> {
    if item_logic(it.kind).land == Land::Ignore || vel.y < 0.0 {
        return None;
    }
    sweep_floors(it.pos.y, pos, false, soup.surfs())
}

/// Post-step item physics: ground guns fall + rest, held guns follow their owner (dropping if the
/// owner died/respawned), bolts fly + hit + expire.
pub(crate) fn update_items(n: &mut SimState, t: &Tune) {
    let np = (n.active as usize).min(MAX_PLAYERS);
    let soup = Soup::collect(&n.paths); // items sweep the same soup as fighters (body-bus)
    for k in 0..MAX_ITEMS {
        let it = n.items[k];
        if !it.active() {
            continue;
        }
        match it.kind {
            ItemKind::LaserGun
            | ItemKind::BobGun
            | ItemKind::TetrisGun
            | ItemKind::Pen
            | ItemKind::InkGun
                if it.thrown =>
            {
                // armed throw in flight: arc under gravity, damage the first non-thrower it grazes,
                // then despawn. Landing without a hit disarms it into a normal unowned ground pickup.
                let mut v = it.vel;
                v.y += t.gravity * DT;
                let p = it.pos + v * DT;
                n.items[k].pos = p;
                n.items[k].vel = v;
                let landing = item_landing(&it, p, v, &soup);
                let mut hit_someone = false;
                for fi in 0..np {
                    if fi as i8 == it.owner {
                        continue; // your own throw passes through you
                    }
                    let (bc, br) = hurtbox(&n.fighters[fi]);
                    if geo::circles_touch(p, t.throw_item.hit.r, bc, br) {
                        apply_item_throw_hit(&mut n.fighters[fi], v, it.facing, t);
                        hit_someone = true;
                    }
                }
                // an armed throw whacks ink bodies too (billiards): same contact box, spent on impact
                let ti = t.throw_item.hit;
                if strike_ink(&mut n.paths, p, ti.r, &ti, ti.damage, it.facing, t) {
                    hit_someone = true;
                }
                if out_of_bounds(p) {
                    n.items[k] = Item::EMPTY; // crossed a blast zone: quiet despawn
                } else if hit_someone {
                    n.items[k] = Item::EMPTY; // spent on impact
                } else if let Some(h) = landing {
                    // landed harmlessly (platform, ink, or the main floor — one sweep):
                    // disarm back into a normal unowned ground item
                    n.items[k].pos = Vector2::new(p.x, h.y);
                    n.items[k].vel = Vector2::ZERO;
                    n.items[k].thrown = false;
                    n.items[k].owner = -1;
                }
            }
            ItemKind::LaserGun
            | ItemKind::BobGun
            | ItemKind::TetrisGun
            | ItemKind::Pen
            | ItemKind::InkGun
                if it.owner >= 0 =>
            {
                let o = it.owner as usize;
                if n.fighters[o].holding != k as i8 {
                    n.items[k].owner = -1; // owner let go / died: drop to the ground where it is
                } else {
                    let f = n.fighters[o];
                    n.items[k].pos = f.pos + Vector2::new(HOLD_OFFSET.x * f.facing, HOLD_OFFSET.y);
                    n.items[k].facing = f.facing;
                    if n.items[k].timer > 0 {
                        n.items[k].timer -= 1; // tick the fire cooldown while held
                    }
                }
            }
            ItemKind::AcCore => {
                // falls/settles like a badge, but attach is TOUCH, not a button: the first
                // hurtbox that overlaps it (falling or resting) gets body-replaced. Rolls
                // the arm weapon off the sim LCG; touching a second core re-rolls the arm.
                let mut p = it.pos;
                let mut v = it.vel;
                p += v * DT;
                if let Some(h) = item_landing(&it, p, v, &soup) {
                    p.y = h.y;
                    v = Vector2::ZERO;
                } else {
                    v.y += t.gravity * DT;
                }
                n.items[k].pos = p;
                n.items[k].vel = v;
                if out_of_bounds(p) {
                    n.items[k] = Item::EMPTY;
                    continue;
                }
                for fi in 0..np {
                    let f = &n.fighters[fi];
                    if f.invuln > 0 || f.intangible {
                        continue; // ghosts don't get drafted
                    }
                    let (bc, br) = hurtbox(f);
                    if geo::circles_touch(p, ITEM_R + 6.0, bc, br) {
                        let roll = (next_rng(&mut n.rng) % crate::ac::ARM_WEAPONS as u64) as u8;
                        let f = &mut n.fighters[fi];
                        f.badges |= Badge::AcCore as u8;
                        f.arm = roll;
                        f.arm_cd = 0;
                        f.qb_cd = 0;
                        n.items[k] = Item::EMPTY;
                        push_fx(n, FxKind::Transform, bc);
                        break;
                    }
                }
            }
            ItemKind::LaserGun
            | ItemKind::BobGun
            | ItemKind::TetrisGun
            | ItemKind::Pen
            | ItemKind::InkGun
            | ItemKind::WingsBadge => {
                // unowned: gravity, settle on whatever floor catches it — platforms and drawn
                // ink included now, not just the main span. Off every edge there is no floor,
                // so it keeps falling and despawns at the blast zone. (A badge only ever runs
                // this arm: pickup consumes it, so it can't be held or thrown.)
                let mut p = it.pos;
                let mut v = it.vel;
                p += v * DT;
                let mut rested = false;
                if let Some(h) = item_landing(&it, p, v, &soup) {
                    p.y = h.y;
                    v = Vector2::ZERO;
                    rested = true;
                } else {
                    v.y += t.gravity * DT; // no floor under us: keep falling
                }
                n.items[k].pos = p;
                n.items[k].vel = v;
                if out_of_bounds(p) {
                    n.items[k] = Item::EMPTY; // crossed a blast zone: quiet despawn
                } else if rested
                    && matches!(it.kind, ItemKind::Pen | ItemKind::InkGun)
                    && it.gas < 1.0
                {
                    // an empty pen's "unload": once it's idle on the ground with no ink left it
                    // despawns (unlike a spent gun, which vanishes the instant it empties). It stays
                    // pickup-able while it falls/settles; guns keep resting here forever.
                    n.items[k] = Item::EMPTY;
                }
            }
            ItemKind::LaserBolt => {
                let p = it.pos + it.vel * DT;
                n.items[k].pos = p;
                n.items[k].timer -= 1;
                let mut spent = n.items[k].timer <= 0
                    || p.x < FLOOR_LEFT - 400.0
                    || p.x > FLOOR_RIGHT + 400.0
                    || out_of_bounds(p);
                for fi in 0..np {
                    if fi as i8 == it.owner {
                        continue; // your own bolts pass through you
                    }
                    let (bc, br) = hurtbox(&n.fighters[fi]);
                    if geo::circles_touch(p, BOLT_R, bc, br) {
                        apply_bolt_hit(&mut n.fighters[fi], &it, t);
                        spent = true;
                    }
                }
                // bolts chip ink bodies (weak: shakes + builds hp, rarely launches). Bolt is spent.
                let scale = if it.gas == 1.0 {
                    t.laser.autofire_dmg
                } else {
                    1.0
                };
                if strike_ink(
                    &mut n.paths,
                    p,
                    BOLT_R,
                    &t.laser.hit,
                    t.laser.hit.damage * scale,
                    it.facing,
                    t,
                ) {
                    spent = true;
                }
                if spent {
                    n.items[k] = Item::EMPTY;
                }
            }
            ItemKind::Bomb => {
                // Arc: gravity drags the lob into a parabola. Detonate on fuse-out, touching the
                // floor, or grazing any non-owner fighter. Then blast everyone in radius.
                let mut v = it.vel;
                v.y += t.bomb.proj_gravity * DT;
                let p = it.pos + v * DT;
                n.items[k].pos = p;
                n.items[k].vel = v;
                n.items[k].timer -= 1;
                // fuse out, or touched any floor — platforms and drawn ink detonate it too now.
                let mut boom = n.items[k].timer <= 0 || item_landing(&it, p, v, &soup).is_some();
                for fi in 0..np {
                    if fi as i8 == it.owner {
                        continue; // doesn't detonate on its own thrower's body in flight
                    }
                    let (bc, br) = hurtbox(&n.fighters[fi]);
                    if geo::circles_touch(p, t.bomb.hit.r, bc, br) {
                        boom = true;
                    }
                }
                if out_of_bounds(p) {
                    n.items[k] = Item::EMPTY; // fell past a blast zone: quiet despawn, NO explosion
                } else if boom {
                    explode(n, p, t);
                    n.items[k] = Item::EMPTY;
                }
            }
            ItemKind::Rocket => {
                // self-propelled bomb: straight line (no gravity), same detonation triggers
                // as the lob — fuse-out, terrain, or grazing any non-owner — same blast.
                let p = it.pos + it.vel * DT;
                n.items[k].pos = p;
                n.items[k].timer -= 1;
                // terrain pops it: a floor crossed from above (the shared landing sweep) OR any
                // wall face the flight line crosses (the same swept-ECB walls fighters block on).
                let hit_wall = sweep_walls(
                    it.pos.x,
                    Vector2::new(p.x, p.y + 8.0),
                    8.0,
                    8.0,
                    soup.surfs(),
                )
                .is_some();
                let mut boom = n.items[k].timer <= 0
                    || hit_wall
                    || item_landing(&it, p, it.vel, &soup).is_some();
                for fi in 0..np {
                    if fi as i8 == it.owner {
                        continue;
                    }
                    let (bc, br) = hurtbox(&n.fighters[fi]);
                    if geo::circles_touch(p, t.bomb.hit.r, bc, br) {
                        boom = true;
                    }
                }
                if out_of_bounds(p) {
                    n.items[k] = Item::EMPTY;
                } else if boom {
                    explode(n, p, t);
                    n.items[k] = Item::EMPTY;
                }
            }
            ItemKind::PlasmaBall => {
                // fat slow bolt: flies straight, burns the first non-owner it touches with its
                // own hit row (t.plasma), chips ink like everything else, fizzles at range.
                let p = it.pos + it.vel * DT;
                n.items[k].pos = p;
                n.items[k].timer -= 1;
                let mut spent = n.items[k].timer <= 0 || out_of_bounds(p);
                for fi in 0..np {
                    if fi as i8 == it.owner {
                        continue;
                    }
                    let (bc, br) = hurtbox(&n.fighters[fi]);
                    if geo::circles_touch(p, t.plasma.hit.r, bc, br) {
                        let hit = strike(
                            &mut n.fighters[fi],
                            &Swing {
                                hb: &t.plasma.hit,
                                dmg: t.plasma.hit.damage,
                                kb_scale: 1.0,
                                hitlag_bonus: 3,
                                interrupt: false,
                                aim: Aim::Carry {
                                    vel: it.vel,
                                    up: 0.25,
                                },
                            },
                            bc,
                            t,
                        );
                        if hit.is_some() {
                            push_fx(n, FxKind::Explosion, p);
                        }
                        spent = true;
                    }
                }
                if strike_ink(
                    &mut n.paths,
                    p,
                    t.plasma.hit.r,
                    &t.plasma.hit,
                    t.plasma.hit.damage,
                    it.facing,
                    t,
                ) {
                    spent = true;
                }
                if spent {
                    n.items[k] = Item::EMPTY;
                }
            }
            ItemKind::None => {}
        }
    }
}

/// Item's effective body radius when a flying ink line slams it (contact + impulse).
const ITEM_BODY_R: f32 = 16.0;
/// Point-mass an item presents to the billiard solver. Light next to a drawn line's
/// hundreds of mass units: big pieces send items flying.
const ITEM_MASS: f32 = 150.0;

/// Traveling ink slams items (plans/body-bus.md step 6): per the kind's row, a bomb
/// detonates on the spot, a bolt ricochets across the incident normal ("shoot the
/// flying piece and eat your own laser"), everything else takes a rigid impulse and
/// flies. Held items are pinned to hands and skip the pass; the same truck-speed gate
/// as fighters keeps a slow drift from popping bombs.
pub(crate) fn ink_hits_items(n: &mut SimState, t: &Tune) {
    for pi in 0..crate::stage::MAX_DRAWN {
        let p = n.paths[pi];
        if !p.traveling() || p.vel.length() < crate::stage::INK_TRUCK_SPEED {
            continue;
        }
        for k in 0..MAX_ITEMS {
            let it = n.items[k];
            if !it.active() {
                continue;
            }
            let held = it.kind.is_held_tool() && it.owner >= 0 && !it.thrown;
            if held {
                continue;
            }
            let logic = item_logic(it.kind);
            let r = if it.kind == ItemKind::LaserBolt {
                BOLT_R
            } else {
                ITEM_BODY_R
            };
            // closest ink segment point to the item's body
            let mut best: Option<(Vector2, f32)> = None;
            for s in 0..(p.len as usize).saturating_sub(1) {
                let (a, b) = p.world_seg(s);
                let q = geo::closest_on_seg(it.pos, a, b);
                let d = (it.pos - q).length();
                if best.map_or(true, |(_, bd)| d < bd) {
                    best = Some((q, d));
                }
            }
            let Some((q, d)) = best else { continue };
            if d > r + crate::stage::INK_BODY_R {
                continue;
            }
            let normal = if d > 1e-3 {
                (it.pos - q) / d
            } else {
                Vector2::new(0.0, -1.0)
            };
            if logic.boom_on_hit {
                explode(n, it.pos, t);
                n.items[k] = Item::EMPTY;
            } else if logic.ricochet {
                // full-restitution reflection: the bolt keeps its speed, flips course
                n.items[k].vel = geo::reflect(it.vel, normal, 1.0);
                n.items[k].facing = if n.items[k].vel.x >= 0.0 { 1.0 } else { -1.0 };
            } else {
                // rigid shove, item as a point mass (px/frame inside the solver)
                let mut ink_bits = p.body_bits();
                let mut item_bits = crate::body::BodyBits {
                    pos: it.pos,
                    vel: it.vel * DT,
                    omega: 0.0,
                    inv_mass: 1.0 / ITEM_MASS,
                    inv_inertia: 0.0,
                };
                // normal from ink toward the item = a→b with the ink as a
                crate::body::collide(&mut ink_bits, &mut item_bits, q, normal, 0.5, 0.2);
                crate::stage::write_billiard(&mut n.paths[pi], &ink_bits);
                n.items[k].vel = item_bits.vel / DT;
            }
        }
    }
}

/// Detonate the bomb: every fighter inside `blast_r` takes damage + radial knockback (away from the
/// center, biased upward so it pops), scaled by `knockback_mult` and distance falloff. Spawn i-frames
/// and active dodges shrug it off. Hits the thrower too -- standing in your own blast is on you.
fn explode(n: &mut SimState, center: Vector2, t: &Tune) {
    push_fx(n, FxKind::Explosion, center); // the shell paints the funni fireball here
    let atk = t.bomb.hit;
    let np = (n.active as usize).min(MAX_PLAYERS);
    for fi in 0..np {
        let (bc, _) = hurtbox(&n.fighters[fi]);
        let dist = (bc - center).length();
        if dist > t.bomb.blast_r {
            continue;
        }
        let falloff = blast_falloff(dist, t.bomb.blast_r); // full at center, ~half at the rim
                                                           // falloff scales the formula OUTPUT too (kb_scale), not just the damage.
                                                           // No interrupt: blast hits historically don't cancel the victim's mid-swing move.
        let hit = strike(
            &mut n.fighters[fi],
            &Swing {
                hb: &atk,
                dmg: atk.damage * falloff,
                kb_scale: falloff,
                hitlag_bonus: 4,
                interrupt: false,
                aim: Aim::Radial { center, up: 0.4 }, // up-biased pop
            },
            bc,
            t,
        );
        if hit.is_some() {
            n.fighters[fi].arm_hits();
        }
    }
    // the blast shoves ink bodies too: radial-ish (the box's up-and-out angle, signed away from the
    // center), damage falls off by distance to the body's rim like the fighter hit does.
    for ink in n.paths.iter_mut() {
        if !ink.active() || ink.mass <= 0.0 || ink.drawing {
            continue;
        }
        let (c, br) = ink.bound_circle();
        let d = c - center;
        let dist = (d.length() - br).max(0.0);
        if dist > t.bomb.blast_r {
            continue;
        }
        let falloff = blast_falloff(dist, t.bomb.blast_r);
        let facing = if d.x >= 0.0 { 1.0 } else { -1.0 };
        // contact = the rim point facing the blast, so an off-center blast also torques the body
        let contact = c - d.normalize_or_zero() * br;
        resolve_hit_ink(&atk, atk.damage * falloff, facing, contact, ink, t);
    }
}

/// A laser bolt connecting: damage + flat push + brief hitstun/hitlag. Mirrors `resolve_combat`'s
/// tail but sourced from a projectile (launch direction = the bolt's travel direction).
/// No interrupt: item hits historically don't cancel the victim's mid-swing move.
fn apply_bolt_hit(b: &mut Fighter, bolt: &Item, t: &Tune) {
    let atk = t.laser.hit;
    let scale = if bolt.gas == 1.0 {
        t.laser.autofire_dmg
    } else {
        1.0
    }; // auto-fire bolts are weaker
    strike(
        b,
        &Swing {
            hb: &atk,
            dmg: atk.damage * scale,
            kb_scale: 1.0,
            hitlag_bonus: 2,
            interrupt: false,
            aim: Aim::Angle {
                deg: atk.angle,
                facing: bolt.facing,
            },
        },
        hurtbox(b).0,
        t,
    );
}
