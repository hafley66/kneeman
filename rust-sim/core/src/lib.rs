// Engine-agnostic vectors. `Vector2` is kept as the local name (minimal churn from the
// godot original); the shell converts to godot::Vector2 at the render boundary.
pub use glam::Vec2 as Vector2;

use serde::{Deserialize, Serialize};

pub mod body; // the terrain bus: Surf soup + Randall + sweeps + the one refresh site (plans/body-bus.md)
pub mod combat; // one hit ritual: strike + PunchableFace (plans/body-bus.md)
pub use combat::*;
pub mod geo; // deterministic collision geometry, API-shaped to mirror parry2d (swap-in later)
pub mod slice; // reducer trait + combinators: Slice/Never/Then/MapEffect (plans/step-slices.md)
pub mod stage; // all surfaces: static stage geometry + drawn ink paths
pub use stage::*;
pub mod physics; // kinematics: DI, drift, dodge, ledge snap, math helpers
pub(crate) use physics::*; // all crate-internal helpers; nothing here is part of the public API
pub mod item; // items + projectiles: pickups, bolts/bombs, spawning, projectile resolution
pub use item::*;
pub mod ac; // the Armored Core overlay: badge-gated boost frame + decoupled arm weapons
mod items; // per-kind item behavior (plans/mod-api.md Tier 0): sealed trait, one file per kind
pub mod moves; // moves by kind: shared attack data + special + throw
pub use moves::*;
pub mod tune; // character attributes (CharData) + derived pixel-space feel config (Tune)
pub use tune::*;
mod za_warudo; // the per-fighter state machine (reduce_next_state): freeze, re-derive, resume
use za_warudo::reduce_next_state;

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

/// Ground/air/ledge action states. `frame` (in SimState) is the per-state timer that resets on
/// every transition, mirroring an animation frame — it gates the dash window, jumpsquat takeoff,
/// pivot, dodge length, landing lag, ledge intangibility, and getup.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum CharState {
    Stand,       // idle, grounded
    Walk,        // tilt-speed ground move
    Dash,        // initial dash (frame-windowed burst)
    Run,         // full-speed run (dash accelerates into this)
    Turn,        // standing pivot
    Skid,        // run brake / slide to a stop
    Crouch,      // hold down, grounded
    JumpSquat,   // jump startup (universal 3f, shorthop decided here)
    Air,         // airborne: rising or falling
    Landing,     // touchdown lag
    Shield,      // guard
    SpotDodge,   // dodge in place (intangible)
    Roll,        // rolling dodge (intangible)
    AirDodge,    // directional air dodge (intangible; into ground = wavedash)
    LedgeHold,   // hanging on a ledge
    LedgeClimb,  // ledge getup
    Jab,         // grounded quick attack
    Nair,        // neutral aerial
    Fair,        // forward aerial (stick toward facing at the press)
    Bair,        // back aerial (stick behind facing; facing does NOT flip)
    Uair,        // up aerial: the juggle flip above the head
    Dair,        // down aerial: steep spike, drives the opponent down
    Dtilt,       // down-tilt (down + attack, grounded): low pothole poke that pops them up
    Ftilt,       // forward-tilt (held direction + attack): mid kick, faces the stick
    Utilt,       // up-tilt (held up + attack): anti-air swipe over the head
    Fsmash,      // forward smash (fresh flick + attack, or c-stick): plants and swings hard
    Usmash,      // up smash (up-flick + attack, c-stick up, or jump-cancel): vertical kill
    Dsmash,      // down smash (down-flick + attack, or c-stick down): low hit on both sides
    DashAttack,  // attack out of dash/run: lunges forward, keeps momentum
    Grab,        // grab attempt: short reach, heavy whiff recovery on miss
    GrabHold,    // holding a grabbed opponent (pummel / throw / they mash out)
    Grabbed,     // being held: frozen, mash inputs to break free
    Knockdown,   // floored after a hard launch (missed tech): lie, then get up
    Getup,       // rising from knockdown (intangible) -> Stand
    TechInPlace, // teched a landing in place (intangible recovery)
    TechRoll,    // teched/getup with a directional roll (intangible, moves)
    SpecialN,    // neutral-B
    SpecialS,    // side-B
    SpecialU,    // up-B (recovery; ends in Helpless if it finishes airborne)
    SpecialD,    // down-B
    Helpless,    // special-fall after an up-B: drift only, no actions until you land/ledge
    Launched,    // taking a hit: knockback slide + hitstun. Forced on connect so the interrupted
    // attacker's remaining hitbox windows never fire (attack_for(Launched) == None).
    Crawl,       // crouched creep (hold down + a direction); attacks from here read as dtilt
    LedgeAttack, // ledge getup attack: planted on the lip swinging inward (intangible startup)
    LedgeRoll,   // ledge getup roll: onto the stage at tech-roll speed, intangible throughout
    GetupAttack, // rising swing off the floor: front then back hit (intangible startup)
    Rebound,     // clank recoil: the cancelled move staggers back, unactionable briefly
    ShieldBreak, // shield shattered: long dizzy, fully punishable; hp restores when it ends
}

/// The "next action" a fighter's state machine emits each frame: a pure descriptor of an effect it
/// can't apply alone because it needs the whole `SimState` (the item array). `reduce_next_state` returns one;
/// `step` actuates it via `apply_act`. The input stream is never mutated — the FSM just describes.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Act {
    None,
    /// held gun + attack: spawn its projectile. `auto` = held, not a fresh tap (weaker).
    /// `aim` = unit c-stick direction when the gun aims (ItemLogic.aims) and the stick is
    /// deflected; ZERO = fire along facing.
    Fire {
        auto: bool,
        aim: Vector2,
    },
    Drop,   // held item + neutral grab: detach to the ground (the gentle toss)
    Pickup, // empty hands + attack over an item: claim it (else attack jabs)
    Draw,   // held pen + attack: lay a node on the owner's ink path this frame
    Throw {
        dir: ThrowDir,
    }, // held item + directional grab: launch it as a live projectile
    /// airborne jump press directly above another body: hop off their head. Cross-fighter,
    /// so the FSM only describes it; `apply_act` pops the jumper and staggers the victim.
    Footstool {
        victim: i8,
    },
    /// AC'd + c-stick deflected + arm off cooldown: fire the rolled arm weapon along `aim`.
    /// Spawns into the shared item array, so the FSM only describes it (like Fire).
    ArmFire {
        aim: Vector2,
    },
}

/// Directional item throw (Smash-style). Neutral grab is the soft toss (`Act::Drop`); a real stick
/// direction routes here so the item flies as an armed projectile keyed to this direction.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ThrowDir {
    Up,
    Down,
    Forward,
    Back,
}

fn airborne(st: CharState) -> bool {
    matches!(
        st,
        CharState::Air
            | CharState::AirDodge
            | CharState::Nair
            | CharState::Fair
            | CharState::Bair
            | CharState::Uair
            | CharState::Dair
            | CharState::Helpless
    )
}

/// The five aerial-attack states (drift + gravity while swinging, land-cancelable).
pub(crate) fn is_aerial_attack(st: CharState) -> bool {
    matches!(
        st,
        CharState::Nair | CharState::Fair | CharState::Bair | CharState::Uair | CharState::Dair
    )
}

/// Every input edge that can be buffered, as one type. Recorded on the button edge with the aim at
/// that moment, consumed when the state machine reaches a point where it can act — this is what
/// makes wavedash / jump-out-of-lag / the down-diagonal feel reliable instead of frame-perfect.
/// `window` is the only place a buffer length is decided, dispatched by a match (the enum's job —
/// no bit tricks): the lookahead edges share the live Tune window; `Grab` is 0 (press-frame only,
/// as today) but expressible, the seam to give it a real buffer later.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Action {
    #[default]
    None,
    Jump,
    ShortHop,
    AirDodge,
    Aerial,
    Attack,
    Strong, // c-stick flick on the ground: a smash in the flicked direction
    Grab,
    Special,
}

impl Action {
    /// Display label for the debug panel.
    pub fn name(self) -> &'static str {
        match self {
            Action::None => "—",
            Action::Jump => "JUMP",
            Action::ShortHop => "SHORTHOP",
            Action::AirDodge => "AIRDODGE",
            Action::Aerial => "AERIAL",
            Action::Attack => "ATTACK",
            Action::Strong => "STRONG",
            Action::Grab => "GRAB",
            Action::Special => "SPECIAL",
        }
    }

    fn window(self, t: &Tune) -> i64 {
        match self {
            Action::None | Action::Grab => 0,
            Action::Jump
            | Action::ShortHop
            | Action::AirDodge
            | Action::Aerial
            | Action::Attack
            | Action::Strong
            | Action::Special => t.buffer_frames,
        }
    }
}

/// Buffer lanes. Each lane holds at most one pending action and lanes coexist, so a jump and an
/// aerial pressed together for the auto-short-hop both survive. The `Movement` lane carries
/// whichever of jump / short-hop / air-dodge was pressed most recently (they're mutually-exclusive
/// intents — newest wins); the rest are single-action.
#[repr(usize)]
#[derive(Copy, Clone)]
enum Lane {
    Movement,
    Aerial,
    Attack,
    Strong, // grounded c-stick: pending smash, aim = the c-stick at the flick
    Grab,
    Special,
}
const N_LANE: usize = 6;

/// One lane's pending action. `timer == 0` (or `action == None`) means empty; while live, `aim` is
/// the stick captured at the press and, on the movement lane, refreshed within the window — the
/// diagonal that lets a buffered air-dodge keep its latest direction.
#[derive(Copy, Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
pub struct Slot {
    pub action: Action,
    pub timer: i64,
    pub aim: Vector2,
}

/// One fighter as a plain value. Two of these make a `SimState`. Everything here is
/// per-fighter (the old single-player SimState fields); `damage`/`hitstun` were the old
/// `dummy_*` fields, now owned by every fighter (each can take and deal hits).
/// `frame` is the per-fighter STATE timer (reset on every transition), not a global clock.
#[derive(Copy, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fighter {
    pub frame: i64,
    pub pos: Vector2,
    pub vel: Vector2,
    pub state: CharState,
    pub facing: f32,    // +1 right, -1 left
    pub air_jumps: u8,  // remaining air jumps (refreshed on ground/ledge contact)
    pub air_dodges: u8, // remaining air dodges
    pub fast_falling: bool,
    pub full_hop: bool, // decided during JumpSquat (jump still held at takeoff)
    pub buf: [Slot; N_LANE], // input buffer, one lane each (Movement/Aerial/Attack/Grab); see Lane
    pub autohop_aerial: bool, // current aerial came from the jump+attack auto-short-hop (reduced dmg)
    pub intangible: bool,     // dodge / ledge i-frames (drives the debug color)
    pub regrab_lock: i64,     // frames before a ledge can be re-grabbed
    pub ground_plat: i32,     // index into PLATFORMS the fighter stands on (-1 = airborne)
    pub ground_ink: i8, // index into SimState.paths when standing on drawn ink (-1 = not on ink)
    // Per-hitbox, per-victim re-hit countdown: `hit_cd[box][victim] > 0` means that box of THIS
    // fighter's current move can't hit that victim yet (it just connected, or is mid-window). A box
    // re-arms after its `refresh`; a fresh swing zeroes the whole grid (`arm_hits`). Replaces the old
    // `attack_hit: bool` so a 3-box jab combo / multi-hit stomp each land their own sequenced hits,
    // and a wide box hits every overlapping victim once.
    pub hit_cd: [[i16; MAX_PLAYERS]; MAX_HB],
    pub hitlag: i64,     // impact freeze on connect (this fighter held)
    pub damage: f32,     // accumulated % (knockback scales with this)
    pub hitstun: i64,    // frames launched/can't act (drives the hit flash + knockback slide)
    pub holding: i8,     // index into SimState.items of the held item, or -1 (empty-handed)
    pub coyote: u8,      // grace frames after walking off an edge where jump = full grounded jump
    pub invuln: u8,      // spawn/respawn i-frames: ignore incoming hits while > 0
    pub grab_link: i8,   // grab partner index (victim if GrabHold, grabber if Grabbed), else -1
    pub grab_timer: i64, // hold countdown: ticks down + victim mash chips it; <= 0 = break free
    pub tech_buf: u8,    // tech window: a shield press during hitstun arms a tech for N frames
    pub tumble: bool,    // this launch is hard enough to knock down (or be teched) on landing
    pub wall_hit: i64, // frames left in the wall-bounce tilt window (cosmetic: shell tilts + swaps clip)
    pub drop_buf: i64, // soft-platform drop tilt-window: a Down tap arms it; an attack in-window
    // converts to Dtilt + cancels; expires -> drop through. 0 = no pending drop.
    // smash-input flick memory: frames since the stick last crossed into the hard zone (255 = stale).
    // An attack press while the matching age is fresh reads as a smash, not a tilt — the classic
    // flick-vs-hold split that works on both analog sticks and digital keyboards.
    pub flick_x_age: u8,        // horizontal flick age
    pub flick_y_age: u8,        // vertical flick age (sign read off the live stick at the press)
    pub stick_was_hard_x: bool, // |dir| was past DASH_THRESH last frame (edge detector state)
    pub stick_was_hard_y: bool, // |aim_y| was past DASH_THRESH last frame
    pub cstick_held: bool, // c-stick was deflected last frame (edge detector for Strong/Aerial)
    pub b_reversed: bool,  // this special already spent its one B-reverse (reset on entry)
    /// The attack press that picked an item up is still down: suppress Fire/Draw until it is
    /// released, so grabbing a gun off the ground never auto-shoots (Smash pickup feel).
    pub pickup_hold: bool,
    pub shield_hp: f32, // shield health: drains while up / on a block, regens while down; 0 = break
    pub shield_stun: i64, // frames locked in Shield after a block (guard hitstun)
    pub charge: i64,    // smash-charge frames banked while the swing's clock is pinned
    pub wall_touch: u8, // frames left in the walljump window after an airborne wall contact
    pub wall_nx: f32,   // outward normal x of that wall (+1 = wall on the left, kick right)
    /// Attached badges (bitmask of `Badge` bits): passive character mods from badge item
    /// pickups. No hand slot, no drop, no throw; respawns keep them.
    pub badges: u8,
    pub arm: u8, // AC arm weapon id (`ac::ArmWeapon`); meaningless without Badge::AcCore
    pub arm_cd: u8, // frames until the arm gun can fire again (set by ac_fire, ticked in FSM)
    pub qb_cd: u8, // frames until the next quick boost (jump tap while AC'd)
    /// WHICH character this fighter is — sim state, not shell cosmetics: it rolls back,
    /// folds into the checksum, and respawn keeps it. The shell paints sprites FROM this
    /// (never the other way), so in-map character-switch mechanics just mutate it here.
    /// Menu picks enter via the state cell offline / a session-start stamp in netplay.
    pub char_id: u8,
    /// Air-catch latch: frames left in which a thrown in-flight item touching this fighter is
    /// caught instead of hitting. Armed by an airborne, empty-handed GRAB press (za_warudo's
    /// input scan, `CATCH_WINDOW` frames) so the catch isn't frame-perfect; ticked with the
    /// other per-frame timers; zeroed by a successful catch so one press can't catch twice.
    /// Appended at the struct's END: bincode is positional (never reorder).
    pub catch_win: i64,
    /// AC fuel meter (plans/ac-ship-backlog.md item 1): frames of mech wear left, armed to
    /// `ac::AC_GAS_FRAMES` on `Badge::AcCore` attach (`items::behavior::attach_badge`), ticked
    /// down once per active frame in `item::update_items`, and at 0 clears only the `AcCore`
    /// bit -- the only way out of the armored core today. 0 = no badge / expired; meaningless
    /// otherwise. Also zeroed on respawn (the mech doesn't ride a KO). Appended at the
    /// struct's END: bincode is positional (never reorder/insert mid-struct).
    pub ac_gas: i64,
}

/// Max simultaneous items+projectiles on screen (fixed so SimState stays Copy + checksums cheaply).
pub const MAX_ITEMS: usize = 8;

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
    pub items: [Item; MAX_ITEMS],
    pub paths: [InkPath; MAX_DRAWN], // drawn ink + baked stage strokes; same polyline primitive
    pub tick: u64,                   // global frame counter (drives item spawn cadence)
    pub rng: u64, // deterministic LCG state (item spawn positions/kinds; rolls back with state)
    pub helm: Helm, // the parked ship's engine: aim + throttle, steered by whoever rides the hull
    pub fx: [Fx; MAX_FX], // cosmetic event ring (explosions, muzzle flashes) — see `push_fx`
    pub fx_head: u8, // next fx slot to overwrite
}

/// Cosmetic event slots in the ring. Small on purpose: an fx is a note to the renderer,
/// not gameplay.
pub const MAX_FX: usize = 16;

/// What kind of cosmetic burst happened. The shell picks the visual per kind — vector
/// scribbles today, PNG/AnimatedSprite2D placement later. Adding a kind is one enum row
/// plus one shell draw arm; the sim only ever records (kind, where, when).
#[derive(Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FxKind {
    None,
    Explosion, // bomb/rocket blast, plasma burn
    Muzzle,    // arm-gun shot flash
    Transform, // AC core attach poof
}

/// One cosmetic event: where and on which tick. The shell derives age (`state.tick - fx.tick`)
/// and draws anything young enough; stale slots just stop rendering — nothing expires them.
#[derive(Copy, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fx {
    pub kind: FxKind,
    pub pos: Vector2,
    pub tick: u64,
}

impl Fx {
    pub const EMPTY: Self = Self {
        kind: FxKind::None,
        pos: Vector2::ZERO,
        tick: 0,
    };
}

/// Record a cosmetic event for the renderer. Ring overwrite, no failure mode. This is the
/// "tell godot where to put the pngs" seam: the pure scan step emits WHAT/WHERE/WHEN as
/// plain state; everything about how it looks lives outside the loop. Deterministic (event-
/// driven), so it rolls back like any state; deliberately NOT folded into the net checksum —
/// cosmetics can't desync a match, so they don't get to fail one.
pub(crate) fn push_fx(n: &mut SimState, kind: FxKind, pos: Vector2) {
    n.fx[n.fx_head as usize % MAX_FX] = Fx {
        kind,
        pos,
        tick: n.tick,
    };
    n.fx_head = (n.fx_head + 1) % MAX_FX as u8;
}

impl Fighter {
    /// One fighter spawned airborne above the stage at `x`, facing `facing` (+1/-1).
    pub fn spawn(x: f32, facing: f32) -> Self {
        Self {
            frame: 0,
            pos: Vector2::new(x, 250.0),
            vel: Vector2::ZERO,
            state: CharState::Air,
            facing,
            air_jumps: 1,
            air_dodges: 1,
            fast_falling: false,
            full_hop: true,
            buf: [Slot::default(); N_LANE],
            autohop_aerial: false,
            intangible: false,
            regrab_lock: 0,
            ground_plat: -1,
            ground_ink: -1,
            hit_cd: [[0; MAX_PLAYERS]; MAX_HB],
            hitlag: 0,
            damage: 0.0,
            hitstun: 0,
            holding: -1,
            coyote: 0,
            invuln: 0,
            grab_link: -1,
            grab_timer: 0,
            tech_buf: 0,
            tumble: false,
            wall_hit: 0,
            drop_buf: 0,
            flick_x_age: u8::MAX,
            flick_y_age: u8::MAX,
            stick_was_hard_x: false,
            stick_was_hard_y: false,
            cstick_held: false,
            b_reversed: false,
            pickup_hold: false,
            shield_hp: SHIELD_MAX,
            shield_stun: 0,
            charge: 0,
            wall_touch: 0,
            wall_nx: 0.0,
            badges: 0,
            char_id: 0,
            arm: 0,
            arm_cd: 0,
            qb_cd: 0,
            catch_win: 0,
            ac_gas: 0,
        }
    }

    /// Is a badge's passive mod active on this fighter?
    #[inline]
    pub fn has_badge(&self, b: Badge) -> bool {
        self.badges & b as u8 != 0
    }

    /// The action currently buffered in a lane, or `None` if the lane is empty/expired.
    #[inline]
    fn live(&self, l: Lane) -> Action {
        let s = &self.buf[l as usize];
        if s.timer > 0 {
            s.action
        } else {
            Action::None
        }
    }

    /// Record an edge into its lane: timer = the action's window + 1 (so the press frame always
    /// counts, since aging has already run this frame). Newer presses overwrite the lane.
    #[inline]
    fn record(&mut self, l: Lane, a: Action, aim: Vector2, t: &Tune) {
        self.buf[l as usize] = Slot {
            action: a,
            timer: a.window(t) + 1,
            aim,
        };
    }

    #[inline]
    fn clear_lane(&mut self, l: Lane) {
        self.buf[l as usize] = Slot::default();
    }

    /// Re-arm every hitbox of a fresh swing: zero the per-box, per-victim re-hit grid so the new
    /// move's boxes can all connect. Called on entering any attack state (replaces `attack_hit=false`).
    #[inline]
    pub(crate) fn arm_hits(&mut self) {
        self.hit_cd = [[0; MAX_PLAYERS]; MAX_HB];
    }

    /// Tick the re-hit grid down one frame (called once per active frame in `reduce_next_state`).
    #[inline]
    fn tick_hit_cd(&mut self) {
        for row in &mut self.hit_cd {
            for c in row {
                if *c > 0 {
                    *c -= 1;
                }
            }
        }
    }

    /// Debug/inspection accessors (the panel reads these; nothing else needs the lane indices).
    pub fn move_buffer(&self) -> Slot {
        self.buf[Lane::Movement as usize]
    }
    pub fn aerial_buffer_frames(&self) -> i64 {
        self.buf[Lane::Aerial as usize].timer
    }
    pub fn attack_buffer_frames(&self) -> i64 {
        self.buf[Lane::Attack as usize].timer
    }

    pub fn state_name(&self) -> &'static str {
        match self.state {
            CharState::Stand => "STAND",
            CharState::Walk => "WALK",
            CharState::Dash => "DASH",
            CharState::Run => "RUN",
            CharState::Turn => "TURN",
            CharState::Skid => "SKID",
            CharState::Crouch => "CROUCH",
            CharState::JumpSquat => "JUMPSQUAT",
            CharState::Air => "AIR",
            CharState::Landing => "LANDING",
            CharState::Shield => "SHIELD",
            CharState::SpotDodge => "SPOTDODGE",
            CharState::Roll => "ROLL",
            CharState::AirDodge => "AIRDODGE",
            CharState::LedgeHold => "LEDGE_HOLD",
            CharState::LedgeClimb => "LEDGE_CLIMB",
            CharState::Jab => "JAB",
            CharState::Nair => "NAIR",
            CharState::Fair => "FAIR",
            CharState::Bair => "BAIR",
            CharState::Uair => "UAIR",
            CharState::Dair => "DAIR",
            CharState::Dtilt => "DTILT",
            CharState::Ftilt => "FTILT",
            CharState::Utilt => "UTILT",
            CharState::Fsmash => "FSMASH",
            CharState::Usmash => "USMASH",
            CharState::Dsmash => "DSMASH",
            CharState::DashAttack => "DASHATK",
            CharState::Grab => "GRAB",
            CharState::GrabHold => "GRAB_HOLD",
            CharState::Grabbed => "GRABBED",
            CharState::Knockdown => "KNOCKDOWN",
            CharState::Getup => "GETUP",
            CharState::TechInPlace => "TECH",
            CharState::TechRoll => "TECH_ROLL",
            CharState::SpecialN => "SPECIAL_N",
            CharState::SpecialS => "SPECIAL_S",
            CharState::SpecialU => "SPECIAL_U",
            CharState::SpecialD => "SPECIAL_D",
            CharState::Helpless => "HELPLESS",
            CharState::Launched => "LAUNCHED",
            CharState::Crawl => "CRAWL",
            CharState::LedgeAttack => "LEDGE_ATK",
            CharState::LedgeRoll => "LEDGE_ROLL",
            CharState::GetupAttack => "GETUP_ATK",
            CharState::Rebound => "REBOUND",
            CharState::ShieldBreak => "SHIELD_BREAK",
        }
    }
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
        Self {
            fighters,
            active: count as u8,
            items: [Item::EMPTY; MAX_ITEMS],
            paths,
            tick: 0,
            rng: 0x9E37_79B9_7F4A_7C15, // fixed seed: every peer spawns identical items
            helm: Helm::PARKED,
            fx: [Fx::EMPTY; MAX_FX],
            fx_head: 0,
        }
    }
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

/// One frame of input, sampled at the edge and fed to the pure step.
#[derive(Copy, Clone, Default)]
pub struct InputFrame {
    pub dir: f32,             // stick x, -1..1
    pub aim_y: f32,           // stick y, -1 up .. +1 down (air-dodge / wavedash aim)
    pub cx: f32,              // c-stick x, -1..1 (smash on the ground, aerial in the air)
    pub cy: f32,              // c-stick y, -1 up .. +1 down (same convention as aim_y)
    pub jump: bool,           // jump pressed THIS frame (rising edge) -> full hop
    pub jump_held: bool,      // jump currently held (release before takeoff = short hop)
    pub shorthop: bool,       // dedicated short-hop pressed THIS frame
    pub shield_held: bool,    // shield button held (grounded -> Shield)
    pub shield_pressed: bool, // shield pressed THIS frame (airborne -> AirDodge)
    pub down: bool,           // down held (fast fall / spot dodge / soft-platform drop)
    pub down_pressed: bool,   // down pressed THIS frame (deliberate ledge drop)
    pub attack: bool,         // attack pressed THIS frame (jab / aerial / pickup / fire)
    pub attack_held: bool,    // attack currently held (full-auto gun fire)
    pub grab: bool,           // grab pressed THIS frame (drop a held item)
    pub special: bool,        // special (B) pressed THIS frame; stick at press picks N/Side/Up/Down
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
    // Per-fighter view of the config: physics + moveset resolve through each fighter's `char_id`
    // (its `CharSpec` roster row); the match knobs are shared. `char_id` is sim state and can only
    // change on respawn (which preserves it), so a frame-start snapshot stays valid all frame. With
    // every fighter on the same row this array is `t` repeated -- the old single-`Tune` behavior.
    let tunes: [Tune; MAX_PLAYERS] = core::array::from_fn(|p| t.for_char(s.fighters[p].char_id));
    maybe_spawn_item(&mut n, t);
    let np = (n.active as usize).min(inputs.len());

    // ── helm: the hull is a station. The lowest-index fighter standing ON the ship
    // (ground_ink == SHIP_SLOT) with a deflected c-stick pilots this frame: c-stick direction is
    // desired travel, deflection is throttle. Aim survives idle frames (the engine marker stays
    // where you left it); thrust does not. Runs before the FSM phase so the exhaust below and the
    // za_warudo Strong-lane gate both see this frame's steering.
    n.helm.thrust = 0.0;
    for p in 0..np {
        let f = &n.fighters[p];
        if airborne(f.state) || f.ground_ink != stage::SHIP_SLOT as i8 {
            continue;
        }
        let c = Vector2::new(inputs[p].cx, inputs[p].cy);
        let len = c.length();
        if len < 0.4 {
            continue;
        }
        n.helm.aim = c / len;
        n.helm.thrust = len.min(1.0);
        break;
    }

    // Phase 1: each fighter's FSM scans its raw input and emits a pure "next action" (Act). The input
    // is never mutated. All FSMs run BEFORE any actuation so no fighter's advance sees another's
    // already-applied effect (preserves the old two-then-two ordering for any player count).
    let paths = n.paths; // ink is fixed for the frame (it mutates last, in update_paths); snapshot to collide
                         // frame-start hurtbox snapshot (footstool targets); guarded bodies are already excluded
                         // so the FSM never converts a jump into a footstool on an intangible foe.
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
    for a in 0..np {
        for b in 0..np {
            if a == b {
                continue;
            }
            let (fa, fb) = pair_mut(&mut n.fighters, a, b);
            // a grabs b: the grab kit + pummel + throw are the grabber's character.
            resolve_grab(fa, fb, a as i8, b as i8, inputs[a], inputs[b], &tunes[a]);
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
    ink_hits_items(&mut n, t); // flying ink pops bombs, ricochets bolts, shoves ground items
    ink_hits_fighters(&mut n, np, t); // a flying piece is a live hazard — its maker included
    stage::prune_outside(&mut n); // still ink that settled outside the blast zone dies
    stage::update_paths(&mut n, inputs, t); // lay/extend/finalize drawn ink, decay old nodes
    n
}

/// Traveling ink slams fighters: any body moving at least `INK_TRUCK_SPEED` that overlaps a
/// hurtbox hits like a truck — no owner exemption, you CAN eat your own lob on the ricochet.
/// Mirrors `apply_bolt_hit`'s tail, but the launch direction is the body's travel direction
/// (up-biased) and damage scales with impact speed. Hitstun/hitlag/i-frames gate the re-hit:
/// a fighter already reeling can't be ground into paste by the same flyby.
fn ink_hits_fighters(n: &mut SimState, np: usize, t: &Tune) {
    for pi in 0..stage::MAX_DRAWN {
        let p = n.paths[pi];
        if !p.traveling() {
            continue;
        }
        let sp = p.vel.length();
        if sp < stage::INK_TRUCK_SPEED {
            continue;
        }
        for f in n.fighters[..np].iter_mut() {
            if f.invuln > 0 || f.intangible || f.hitlag > 0 || f.hitstun > 0 {
                continue;
            }
            let (c, r) = hurtbox(f);
            let (bc, br) = p.bound_circle();
            if !geo::circles_touch(c, r, bc, br) {
                continue;
            }
            let nseg = p.len as usize;
            let touched = (0..nseg.saturating_sub(1)).any(|s| {
                let (a, b) = p.world_seg(s);
                (c - geo::closest_on_seg(c, a, b)).length() <= r
            });
            if !touched {
                continue;
            }
            // truck-grade box: heavy base + growth so it kills at high percent like a real hazard
            let hb = Hitbox {
                bkb: 50.0,
                kbg: 85.0,
                ..Hitbox::NONE
            };
            let dmg = (6.0 + sp * 0.5).min(18.0); // impact speed feeds the damage
            strike(
                f,
                &Swing {
                    hb: &hb,
                    dmg,
                    kb_scale: 1.0,
                    hitlag_bonus: 4,
                    interrupt: true,
                    aim: Aim::Carry {
                        vel: p.vel,
                        up: 0.5,
                    },
                },
                c,
                t,
            );
        }
    }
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

/// Which side to respawn on after a blast-zone KO (keep the fighter on its half of the stage).
fn spawn_x(x: f32) -> f32 {
    if x < 600.0 {
        480.0
    } else {
        720.0
    }
}

/// Fresh fighter after a KO: clean spawn (0%) plus a window of i-frames so the player isn't combo'd
/// off the respawn point. `t.spawn_iframes` sizes the window. Badges and the character tag carry
/// over — they attached to the player, not the stock — with one exception: `Badge::AcCore` does
/// NOT survive (plans/ac-ship-backlog.md item 1). The mech is a wear item, not a permanent mod, so
/// a KO is the other way out of it. `arm`/`arm_cd`/`qb_cd`/`ac_gas` are meaningless without the
/// badge and `Fighter::spawn` already zeroes them; a fresh attach later rolls a new arm.
fn respawn(old: &Fighter, t: &Tune) -> Fighter {
    let mut f = Fighter::spawn(spawn_x(old.pos.x), old.facing);
    f.invuln = t.spawn_iframes as u8;
    f.badges = old.badges & !(Badge::AcCore as u8);
    f.char_id = old.char_id;
    f
}

/// Cross-fighter combat: `a`'s live hitboxes vs `b`'s hurtbox (circle/circle). `vb` is `b`'s slot
/// index (keys the per-box re-hit grid). Among `a`'s boxes live this frame, off cooldown for `b`,
/// and overlapping, the LOWEST id wins (sweetspot beats sourspot). On connect: damage + community/PM
/// knockback + hitstun to `b`, impact freeze (hitlag) to BOTH, and the hit forces `b` into
/// `Launched` (cancels any move `b` was mid-swing — the interrupt). `b` re-hittable per box per
/// `refresh`, so a 3-box jab combo / multi-hit stomp each land their own pops.
fn resolve_combat(
    a: &mut Fighter,
    vb: usize,
    b: &mut Fighter,
    b_aim: Vector2,
    ta: &Tune,
    tb: &Tune,
) {
    if b.invuln > 0 || b.intangible {
        return; // spawn i-frames / active dodge: no hit lands
    }
    let Some(atk) = attack_for(ta, a.state) else {
        return;
    };
    let (bc, br) = hurtbox(b);
    // id-priority pick: lowest-id live box that is off this victim's cooldown AND overlaps.
    let mut chosen: Option<usize> = None;
    let mut best_id = u8::MAX;
    for (bi, hb) in atk.live_boxes().iter().enumerate() {
        if !hb.live_at(a.frame) || a.hit_cd[bi][vb] > 0 {
            continue;
        }
        let (hc, hr) = hitbox_center(a, hb);
        if !geo::circles_touch(hc, hr, bc, br) {
            continue; // no overlap
        }
        if hb.id < best_id {
            best_id = hb.id;
            chosen = Some(bi);
        }
    }
    let Some(bi) = chosen else { return };
    let hb = atk.boxes[bi];
    // re-arm: a box can't re-hit this victim until `refresh` frames pass; with refresh 0 it locks for
    // the rest of its own window (one hit per box per swing). A later box (different index) still hits.
    let cd = if hb.refresh > 0 {
        hb.refresh
    } else {
        (hb.start + hb.len) - a.frame
    };
    a.hit_cd[bi][vb] = cd.max(1) as i16;

    let base = if is_aerial_attack(a.state) && a.autohop_aerial {
        hb.damage * ta.autohop_dmg // auto short-hop aerial: reduced damage (Ultimate)
    } else {
        hb.damage
    };
    let dmg = base * charge_mult(a, ta); // banked smash charge pays out here (kb follows dmg)
                                         // community / Project-M knockback via the shared ritual; interrupt launches the victim,
                                         // cancelling whatever move it was mid-swing (attack_for(Launched) is None).
    let Some(l) = strike(
        b,
        &Swing {
            hb: &hb,
            dmg,
            kb_scale: 1.0,
            hitlag_bonus: 4,
            interrupt: true,
            aim: Aim::Angle {
                deg: hb.angle,
                facing: a.facing,
            },
        },
        bc,
        tb, // victim's config: weight + shield-block stats come off b's character
    ) else {
        return;
    };
    if !l.blocked {
        b.vel = apply_di(b.vel, b_aim, tb.di_max_angle); // victim angles the trajectory (survival DI)
    }
    a.hitlag = l.hitlag; // both fighters pop on impact (blocked hits included)
}

/// Hitbox-vs-hitbox clank check for one fighter pair, run before hits resolve. The first live
/// non-transcendent box overlap decides it; damages compare charge-scaled (a charged smash
/// out-prioritizes what its raw damage would tie with).
fn resolve_clank(n: &mut SimState, a: usize, b: usize, ta: &Tune, tb: &Tune) {
    let (fa, fb) = (n.fighters[a], n.fighters[b]);
    if fa.hitlag > 0 || fb.hitlag > 0 {
        return;
    }
    let (Some(da), Some(db)) = (attack_for(ta, fa.state), attack_for(tb, fb.state)) else {
        return;
    };
    let mut met: Option<(f32, f32)> = None; // (a's box damage, b's box damage)
    'boxes: for ha in da.live_boxes() {
        if !ha.live_at(fa.frame) || ha.transcendent {
            continue;
        }
        for hb in db.live_boxes() {
            if !hb.live_at(fb.frame) || hb.transcendent {
                continue;
            }
            let (ca, ra) = hitbox_center(&fa, ha);
            let (cb, rb) = hitbox_center(&fb, hb);
            if geo::circles_touch(ca, ra, cb, rb) {
                met = Some((
                    ha.damage * charge_mult(&fa, ta),
                    hb.damage * charge_mult(&fb, tb),
                ));
                break 'boxes;
            }
        }
    }
    let Some((dmg_a, dmg_b)) = met else { return };
    let away = sign(fa.pos.x - fb.pos.x); // each staggers away from the other
    let diff = dmg_a - dmg_b;
    if diff.abs() <= ta.clank_diff {
        rebound(&mut n.fighters[a], away, ta);
        rebound(&mut n.fighters[b], -away, tb);
    } else if diff < 0.0 {
        rebound(&mut n.fighters[a], away, ta); // outdamaged: only the weaker move cancels
    } else {
        rebound(&mut n.fighters[b], -away, tb);
    }
}

/// Cancel a clanked move: brief stagger shoved `away` (+1 = right), then Stand (the Rebound arm).
fn rebound(f: &mut Fighter, away: f32, t: &Tune) {
    f.state = CharState::Rebound;
    f.frame = 0;
    f.vel.x = away * t.rebound_push;
}

/// Actuate one fighter's emitted `Act` into the SimState. The only place item intents become item
/// effects; `reduce_next_state` decided WHAT to do (purely), this carries it out on the shared item array.
fn apply_act(n: &mut SimState, idx: usize, act: Act, t: &Tune) {
    match act {
        Act::None => {}
        Act::Fire { auto, aim } => fire_gun(n, idx, auto, aim, t),
        Act::Drop => drop_item(n, idx),
        Act::Throw { dir } => throw_item(n, idx, dir, t),
        Act::Pickup => pickup_item(n, idx, t),
        // node-laying needs the raw stick (cursor/ruler aim), which apply_act doesn't have — it runs
        // in `update_paths`. Act::Draw exists only so `reduce_next_state` suppressed the jab; nothing to do here.
        Act::Draw => {}
        Act::Footstool { victim } => footstool(n, idx, victim as usize, t),
        Act::ArmFire { aim } => ac::ac_fire(n, idx, aim, t),
    }
}

/// Hop off another fighter's head: the jumper pops up (no air jump spent — the FSM never
/// consumed one), the victim staggers. Airborne victims get shoved down as well; grounded
/// ones just flinch in place. Bails if the victim turned guarded since the FSM's snapshot.
fn footstool(n: &mut SimState, idx: usize, victim: usize, t: &Tune) {
    if victim >= n.active as usize || victim == idx {
        return;
    }
    let (fa, fv) = pair_mut(&mut n.fighters, idx, victim);
    if fv.invuln > 0 || fv.intangible {
        return;
    }
    fa.vel.y = t.footstool_v;
    fa.fast_falling = false;
    if fv.ground_plat < 0 && fv.ground_ink < 0 {
        fv.vel.y = fv.vel.y.max(t.footstool_spike); // shoved down, never popped up
        fv.hitstun = fv.hitstun.max(t.footstool_stun);
        fv.tumble = false; // a footstool never knocks down on landing
    } else {
        fv.hitstun = fv.hitstun.max(t.footstool_stun / 2);
    }
}

/// The engine exhaust is a knockback volume: an arc sector off the rim opposite `helm.aim`
/// (the flame is at the BACK — steer right, fire blows left). Any fighter caught in it while
/// the engine burns is launched down the exhaust axis. `hitstun > 0` skips give it a pulse
/// cadence instead of a stunlock; dodges (intangible) sail through. When the hull unparks,
/// the reaction to this impulse on the stroke body is the ship's flight — the engine really
/// is "just knockback".
fn booster_blast(n: &mut SimState, t: &Tune) {
    if n.helm.thrust <= 0.0 {
        return;
    }
    let hull = &n.paths[stage::SHIP_SLOT];
    if hull.len == 0 {
        return;
    }
    let center = hull.pos;
    let ex = -n.helm.aim; // exhaust axis, unit
    for p in 0..(n.active as usize) {
        let f = &mut n.fighters[p];
        if f.hitstun > 0 || f.hitlag > 0 || f.intangible || f.invuln > 0 {
            continue;
        }
        let (c, r) = hurtbox(f);
        let v = c - center;
        let d = v.length();
        // inside the annulus [rim, rim + reach] (hurtbox radius counts) and within the
        // sector: v·ex >= cos(half-angle) · |v|, no trig at runtime.
        if d + r < stage::SHIP_R || d - r > stage::SHIP_R + t.booster_len {
            continue;
        }
        if v.dot(ex) < t.booster_cos * d {
            continue;
        }
        f.vel = ex * (t.booster_kb * n.helm.thrust);
        f.hitstun = t.booster_stun;
        f.tumble = false;
        f.state = CharState::Launched;
        f.frame = 0;
    }
}

#[cfg(test)]
mod ac_tests;
#[cfg(test)]
mod art_pass_tests;
#[cfg(test)]
mod charspec_tests;
#[cfg(test)]
mod di_tests;
#[cfg(test)]
mod foundations_tests;
#[cfg(test)]
mod geo_wiring_tests;
#[cfg(test)]
mod grab_tests;
#[cfg(test)]
mod ship_tests;
