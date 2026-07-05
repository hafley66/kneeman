// Engine-agnostic vectors. `Vector2` is kept as the local name (minimal churn from the
// godot original); the shell converts to godot::Vector2 at the render boundary.
pub use glam::Vec2 as Vector2;

use serde::{Deserialize, Serialize};

pub mod state; // ground-truth enums: CharState/Act/ThrowDir + the input-buffer Action/Lane/Slot
pub(crate) use state::{airborne, Lane};
pub use state::{Act, Action, CharState, Slot, ThrowDir};
pub mod fighter; // one fighter as a plain value: the Fighter struct + its impl, plus respawn
pub(crate) use fighter::respawn;
pub use fighter::Fighter;
pub mod fx; // cosmetic event ring: FxKind/Fx + push_fx
pub(crate) use fx::push_fx;
pub use fx::{Fx, FxKind, MAX_FX};
pub mod input; // one frame of sampled input: InputFrame
pub use input::InputFrame;
pub mod body; // the terrain bus: Surf soup + Randall + sweeps + the one refresh site (plans/body-bus.md)
pub mod combat; // one hit ritual: strike + PunchableFace (plans/body-bus.md)
pub use combat::*;
pub(crate) use combat::{ink_hits_fighters, resolve_clank, resolve_combat};
pub mod geo; // deterministic collision geometry, API-shaped to mirror parry2d (swap-in later)
pub mod slice; // reducer trait + combinators: Slice/Never/Then/MapEffect (plans/step-slices.md)
pub mod stage; // all surfaces: static stage geometry + drawn ink paths
pub use stage::*;
pub mod zone; // the live/toggleable blast zone: ZoneRect + zone-maker ink AABB + item exemptions
pub use zone::*;
pub mod physics; // kinematics: DI, drift, dodge, ledge snap, math helpers
pub(crate) use physics::*; // all crate-internal helpers; nothing here is part of the public API
pub mod item; // items + projectiles: pickups, bolts/bombs, spawning, projectile resolution
pub use item::*;
pub mod ac; // the Armored Core overlay: badge-gated boost frame + decoupled arm weapons
mod items; // per-kind item behavior (plans/mod-api.md Tier 0): sealed trait, one file per kind
pub use items::cards::{ItemCard, MENU_ITEMS};
pub mod moves; // moves by kind: shared attack data + special + throw
pub use moves::*;
pub mod tune; // character attributes (CharData) + derived pixel-space feel config (Tune)
pub use tune::*;
mod za_warudo; // the per-fighter state machine (reduce_next_state): freeze, re-derive, resume
use za_warudo::reduce_next_state;
pub mod acts; // actuate a fighter's emitted Act into the SimState: apply_act + footstool
pub(crate) use acts::apply_act;
pub mod ship; // the parked ship: helm steering (who's piloting) + the booster exhaust volume
pub mod station; // ship stations (plans/lovers-ship.md v2): mounted item -> lock a rider to an anchor
pub use station::{nearest_station, spawn_station, station_anchor, SHIP_STATIONS};
pub(crate) use ship::{booster_blast, steer_from_riders};

pub mod world; // v2 mvp: the durable event-sourced world layer (types/fold/bridge/migrate; store gated)

// fixed timestep; the sim never uses wall-clock delta (determinism).
pub const DT: f32 = 1.0 / 60.0;
pub const FPS: f32 = 60.0;

// World->screen scale. Source attributes are world-units; we render pixels.
// Spatial FEEL (jump-height : run-distance ratios, time-to-apex) is scale-invariant,
// so this just sets how big the world reads on screen. Bumped to fit the larger stage.
// Change it and every distance scales together.
pub const PX_PER_UNIT: f32 = 7.0;

// Environment Collision Box: a diamond carried with the fighter, like classic platform fighters.
// `pos` is the BOTTOM vertex (the feet); the other three verts sit a half-height up and to the
// sides. The bottom vert lands on floors; the side verts collide with stage walls.
pub const ECB_HALF_W: f32 = 38.0; // left/right vert offset from center (x)
pub const ECB_HALF_H: f32 = 70.0; // top/bottom vert offset from center (y); body ~140px ≈ 3/4 the
                                  // ground→side-platform gap (185px). Was 42 (jiggly-sized).

/// The four ECB verts in WORLD space for a feet position, ordered [top, right, bottom, left].
pub fn ecb_verts(feet: Vector2) -> [Vector2; 4] {
    let cy = feet.y - ECB_HALF_H; // diamond center y (bottom vert = feet)
    [
        Vector2::new(feet.x, cy - ECB_HALF_H), // top
        Vector2::new(feet.x + ECB_HALF_W, cy), // right
        feet,                                  // bottom (feet)
        Vector2::new(feet.x - ECB_HALF_W, cy), // left
    ]
}

pub const DUMMY_R: f32 = 48.0; // body hurtbox radius (circle), scaled with the taller ECB

/// Fresh shield health. `Fighter::spawn` can't see `Tune` (no param), so the field inits from
/// this const; `Tune.shield_max` defaults to the same value and the regen clamp uses the Tune.
pub const SHIELD_MAX: f32 = 60.0;

/// Max simultaneous items+projectiles on screen. Fixed-size (not a `Vec`): the rollback ring does a
/// raw memcpy of `SimState` and `Mutable::get()` requires `Copy`, so every array here must stay a
/// compile-time-sized field, not grow dynamically. 128 is "no limits" sized honestly, not literally
/// unbounded. See plans/body-bus.md step 10 for the shell-side pressure warn that fires well before
/// a match actually fills this.
pub const MAX_ITEMS: usize = 128;

/// Max fighters in one match. Fixed (not a `Vec`) so `SimState` stays `Copy` and rollback snapshots
/// don't heap-allocate; `SimState::active` says how many of the slots are actually in play. 4 is the
/// canonical platform-fighter cap. See plans/n-player.md.
pub const MAX_PLAYERS: usize = 4;

/// The entire sim state as a plain value: the fighters (slots `0..active`) + the item field. This is
/// what the BehaviorSubject holds, what ggrs saves/rolls back, and what egui renders. `Copy` so
/// snapshots are free.
#[derive(Copy, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimState {
    pub fighters: [Fighter; MAX_PLAYERS],
    pub active: u8, // fighters[0..active] are live; the rest are dormant (not stepped, not drawn)
    // serde's hand-rolled array impls only go up to len 32 (MAX_ITEMS=128 is past that); BigArray
    // is the standard const-generic workaround, same wire shape (a fixed-length tuple) either way.
    #[serde(with = "serde_big_array::BigArray")]
    pub items: [Item; MAX_ITEMS],
    #[serde(with = "serde_big_array::BigArray")] // MAX_DRAWN=48 is past serde's len-32 impls too
    pub paths: [InkPath; MAX_DRAWN], // drawn ink + baked stage strokes; same polyline primitive
    pub tick: u64,                   // global frame counter (drives item spawn cadence)
    pub rng: u64, // deterministic LCG state (item spawn positions/kinds; rolls back with state)
    pub helm: Helm, // the parked ship's engine: aim + throttle, steered by whoever rides the hull
    pub fx: [Fx; MAX_FX], // cosmetic event ring (explosions, muzzle flashes) — see `push_fx`
    pub fx_head: u8, // next fx slot to overwrite
}

impl SimState {
    /// Two fighters facing each other on the main stage (airborne drop-in). The default match size.
    pub fn spawn() -> Self {
        Self::spawn_n(2)
    }

    /// `count` fighters (clamped to `1..=MAX_PLAYERS`) dropped in evenly across the stage, each
    /// facing the stage centre. Dormant slots still hold a valid `Fighter` (so the array is sound)
    /// but `active` excludes them from stepping, combat, and rendering.
    pub fn spawn_n(count: usize) -> Self {
        let count = count.clamp(1, MAX_PLAYERS);
        let mut fighters = [Fighter::spawn(480.0, 1.0); MAX_PLAYERS];
        for (p, f) in fighters.iter_mut().enumerate() {
            let (x, facing) = spawn_slot(p, count);
            *f = Fighter::spawn(x, facing);
            f.char_id = (p % 2) as u8; // default cast alternates (the shell's frog/zombie pair)
        }
        let mut paths = [InkPath::EMPTY; MAX_DRAWN];
        paths[stage::SHIP_SLOT] = stage::bake_ship(); // the parked hull, terrain from frame 0
        paths[stage::PILLAR_SLOT] = stage::bake_pillar(); // walljump-on-ink wall fixture
        paths[stage::MOVER_SLOT] = stage::bake_mover(); // the triangle-wave moving platform
        let mut state = Self {
            fighters,
            active: count as u8,
            items: [Item::EMPTY; MAX_ITEMS],
            paths,
            tick: 0,
            rng: 0x9E37_79B9_7F4A_7C15, // fixed seed: every peer spawns identical items
            helm: Helm::PARKED,
            fx: [Fx::EMPTY; MAX_FX],
            fx_head: 0,
        };
        // The helm station is a FIXTURE, seeded like the hull it's socketed to (2026-07-04
        // playtest: with no station in a live match the ship was unpilotable -- `spawn_station`
        // was only ever called from tests). Walk up + attack/grab occupies; c-stick aims,
        // attack thrusts (`ship::steer_from_riders`).
        station::spawn_station(&mut state, 0).expect("fresh item array always has a free slot");
        state
    }
}

/// Bytes `state` occupies on the wire under the crate's default bincode config -- the same
/// zero-Options `bincode::serialize`/`serialized_size` calls `net`'s checksum/resume snapshot and
/// `world::canon` already use (bincode 1.x default is fixint LE, stable), not a second config.
/// Debug/UI only (the pause-menu world-size chip); never called from `step()`.
pub fn state_size_bytes(s: &SimState) -> u64 {
    bincode::serialized_size(s).expect("SimState always encodes")
}

/// Spawn position + facing for player `p` of `count`. Two players keep the historical 480/720 split
/// (so existing behavior/tests are byte-identical); more players spread evenly over the same band,
/// each turned toward stage centre.
fn spawn_slot(p: usize, count: usize) -> (f32, f32) {
    const CENTER: f32 = 600.0;
    if count <= 2 {
        return if p == 0 { (480.0, 1.0) } else { (720.0, -1.0) };
    }
    const LEFT: f32 = 360.0;
    const RIGHT: f32 = 840.0;
    let t = p as f32 / (count - 1) as f32;
    let x = LEFT + (RIGHT - LEFT) * t;
    (x, if x < CENTER { 1.0 } else { -1.0 })
}

/// PURE scan step: (state, input, tune) -> next state.
/// No engine calls, no IO, no &mut self. Deterministic given the same inputs.
/// `states = inputs.scan(SimState::spawn(), step)`.
/// One tick of the whole sim: advance each fighter from its own input, then resolve combat
/// both directions. Pure value-in/value-out — this is what ggrs calls (possibly N times per
/// frame during rollback). `inputs[k]` drives `fighters[k]`.
pub fn step(s: &SimState, inputs: &[&InputFrame], t: &Tune) -> SimState {
    let mut n = *s;
    n.tick = n.tick.wrapping_add(1);
    // The mover's body is a PURE function of the new tick, re-derived before anything reads
    // terrain this frame (the ink snapshot below, every Soup::collect). Never integrated, so
    // rollback re-simulation can't drift it.
    stage::fixtures::drive_mover(&mut n);
    // Per-fighter view of the config: physics + moveset resolve through each fighter's `char_id`
    // (its `CharSpec` roster row); the match knobs are shared. `char_id` is sim state and can only
    // change on respawn (which preserves it), so a frame-start snapshot stays valid all frame. With
    // every fighter on the same row this array is `t` repeated -- the old single-`Tune` behavior.
    let tunes: [Tune; MAX_PLAYERS] = core::array::from_fn(|p| t.for_char(s.fighters[p].char_id));
    maybe_spawn_item(&mut n, t);
    let np = (n.active as usize).min(inputs.len());

    // helm: who's piloting the parked ship this frame (c-stick aims, attack thrusts -- only the
    // fighter SEATED at the station, `Fighter.station >= 0`; plans/lovers-ship.md "v3
    // simplification"). Runs before the FSM phase so the exhaust below sees this frame's steering.
    steer_from_riders(&mut n, np, inputs);

    // Phase 1: each fighter's FSM scans its raw input and emits a pure "next action" (Act). The input
    // is never mutated. All FSMs run BEFORE any actuation so no fighter's advance sees another's
    // already-applied effect (preserves the old two-then-two ordering for any player count).
    let paths = n.paths; // ink is fixed for the frame (it mutates last, in update_paths); snapshot to collide
                         // frame-start hurtbox snapshot (footstool targets); guarded bodies are already excluded
                         // so the FSM never converts a jump into a footstool on an intangible foe.
    // The frame's effective FIGHTER blast rect, resolved once from this ink snapshot so every
    // fighter's KO check this tick sees the same rect. `None` is `ZoneMode::Off` (fighters never
    // KO at the edges). Items are UNAFFECTED by `zone_mode` -- they always despawn off the static
    // `out_of_bounds` frame (item.rs's despawn sites), never this rect.
    let zone: Option<ZoneRect> = match t.zone_mode {
        ZoneMode::Off => None,
        ZoneMode::Static => Some(ZoneRect::STATIC),
        ZoneMode::InkExtends => Some(ZoneRect::extended(ink_blast_zone(&paths))),
    };
    let mut bodies = [None; MAX_PLAYERS];
    for p in 0..np {
        let f = &n.fighters[p];
        if f.invuln == 0 && !f.intangible {
            bodies[p] = Some(hurtbox(f));
        }
    }
    let mut acts = [Act::None; MAX_PLAYERS];
    for p in 0..np {
        let items = n.items; // read-only snapshot so the FSM decides pickup-vs-jab without borrowing
        let mut foes = bodies;
        foes[p] = None; // you can't footstool yourself
        acts[p] = reduce_next_state(
            &mut n.fighters[p],
            &items,
            &paths,
            &foes,
            inputs[p],
            &tunes[p],
            zone,
        );
    }
    // Phase 2: actuate in handle order (spawns bolts / drops / picks up on the shared item array).
    for p in 0..np {
        apply_act(&mut n, p, acts[p], &tunes[p]);
    }
    // Melee strikes ink: each hitbox sweeps the drawn strokes ON ITS FIRST ACTIVE FRAME only —
    // ink has no per-victim re-hit grid, so the start frame is the one-hit-per-box-per-swing gate.
    // Runs before the fighter pass so this tick's fresh hitlag can't freeze `frame` at `start`
    // and re-trigger; a fighter mid-hitlag from an earlier hit is skipped outright.
    for p in 0..np {
        let f = n.fighters[p];
        if f.hitlag > 0 {
            continue;
        }
        let Some(atk) = attack_for(&tunes[p], f.state) else {
            continue;
        };
        for hb in atk.live_boxes() {
            if f.frame != hb.start {
                continue;
            }
            let (hc, hr) = hitbox_center(&f, hb);
            stage::strike_ink(
                &mut n.paths,
                hc,
                hr,
                hb,
                hb.damage * charge_mult(&f, &tunes[p]),
                f.facing,
                &tunes[p],
            );
        }
    }
    // Clank: two live non-transcendent hitboxes meeting cancels moves before any hit resolves.
    // Within `clank_diff` % both rebound; past it only the weaker move does (the stronger one's
    // box stays live for the combat pass below). Aerials/projectiles author `transcendent`
    // boxes, so only grounded melee trades — the Melee priority rule.
    for a in 0..np {
        for b in (a + 1)..np {
            resolve_clank(&mut n, a, b, &tunes[a], &tunes[b]);
        }
    }
    // Phase 3: pairwise combat + grabs over every ordered (attacker, victim) pair. The victim's stick
    // this frame feeds trajectory DI, so each call passes the defender's aim. `pair_mut` borrows the
    // two distinct fighters at once (generalizes the old hand split).
    for a in 0..np {
        for b in 0..np {
            if a == b {
                continue;
            }
            let aim_b = Vector2::new(inputs[b].dir, inputs[b].aim_y);
            let (fa, fb) = pair_mut(&mut n.fighters, a, b);
            resolve_combat(fa, b, fb, aim_b, &tunes[a], &tunes[b]); // a attacks b (victim b DIs)
        }
    }
    // Items are strikeable bodies (Strikeable, plans/trait-math.md): after fighter-vs-fighter
    // combat, live hitboxes chip item hp + knock items back; a 0-hp item despawns.
    items::hurt::item_strikes(&mut n, np, &tunes);
    for a in 0..np {
        for b in 0..np {
            if a == b {
                continue;
            }
            // a grabs b: the grab kit + pummel + throw are the grabber's character. A Falcon up-B
            // command grab returns the explosion position on its boom frame; paint the fireball there.
            let boom = {
                let (fa, fb) = pair_mut(&mut n.fighters, a, b);
                resolve_grab(fa, fb, a as i8, b as i8, inputs[a], inputs[b], &tunes[a])
            };
            if let Some(pos) = boom {
                push_fx(&mut n, FxKind::Fire, pos); // dedicated cheesy fireball draw
            }
        }
    }
    booster_blast(&mut n, t); // the ship's engine exhaust is a knockback volume

    update_items(&mut n, t); // move bolts, follow held guns, resolve bolt hits
    let snap = n.paths; // frame-start ink snapshot: traveling paths stack onto STILL ink as-of-now
    for i in 0..stage::MAX_DRAWN {
        let mut p = n.paths[i];
        stage::integrate_ink(&mut p, &snap, i, t); // traveling ink arcs + settles/stacks (locks)
        n.paths[i] = p;
    }
    stage::resolve_ink_billiard(&mut n, t); // traveling↔ink impulse: momentum, spin, the un-lock chain
    station::repin_mounted(&mut n); // hull pos/rot final: mounted consoles follow the flying ship
    ink_hits_items(&mut n, t); // flying ink pops bombs, ricochets bolts, shoves ground items
    ink_hits_fighters(&mut n, np, t); // a flying piece is a live hazard — its maker included
    stage::prune_outside(&mut n); // still ink that settled outside the blast zone dies
    stage::update_paths(&mut n, inputs, t); // lay/extend/finalize drawn ink, decay old nodes
    n
}

/// Two distinct fighters (`a != b`) borrowed mutably at once, via one `split_at_mut`. Replaces the
/// old hand-rolled `split_at_mut(1)` now that the pair is dynamic.
fn pair_mut(fs: &mut [Fighter], a: usize, b: usize) -> (&mut Fighter, &mut Fighter) {
    debug_assert_ne!(a, b, "pair_mut needs two distinct fighters");
    if a < b {
        let (l, r) = fs.split_at_mut(b);
        (&mut l[a], &mut r[0])
    } else {
        let (l, r) = fs.split_at_mut(a);
        (&mut r[0], &mut l[b])
    }
}

#[cfg(test)]
mod ac_tests;
#[cfg(test)]
mod art_pass_tests;
#[cfg(test)]
mod charspec_tests;
#[cfg(test)]
mod cmd_grab_tests;
#[cfg(test)]
mod di_tests;
#[cfg(test)]
mod foundations_tests;
#[cfg(test)]
mod geo_wiring_tests;
#[cfg(test)]
mod grab_tests;
#[cfg(test)]
mod item_hurt_tests;
#[cfg(test)]
mod items_land_tests;
#[cfg(test)]
mod land_cancel_tests;
#[cfg(test)]
mod ledge_ink_tests;
#[cfg(test)]
mod mover_tests;
#[cfg(test)]
mod hull_gate_tests;
#[cfg(test)]
mod ship_contain_tests;
#[cfg(test)]
mod ship_tests;
#[cfg(test)]
mod surf_vel_tests;
#[cfg(test)]
mod teleport_tests;
#[cfg(test)]
mod tetris_drop_tests;
#[cfg(test)]
mod wings_wear_tests;
#[cfg(test)]
mod zone_tests;
