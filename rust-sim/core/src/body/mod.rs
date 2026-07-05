//! The terrain bus (plans/body-bus.md §1): everything that contributes surfaces emits
//! `Surf` rows via `Randall`; every falling/flying body resolves against ONE soup via
//! the sweep helpers; and the any-surf resource refresh (`touch_refresh`) lives at this
//! single choke point. A wall is a floor with a different orientation and worse
//! friction — one definition, never a bespoke branch per surface owner.
//!
//! Everything here is a stack temporary inside one `step()` call: nothing is stored,
//! serialized, or checksummed. Rollback untouched.

use crate::stage::{
    InkPath, Platform, SegClass, FLOOR_LEFT, FLOOR_RIGHT, GROUND_Y, MAX_DRAWN, PLATFORMS,
    STAGE_BOTTOM,
};
use crate::{geo, Badge, Fighter, InputFrame, Tune, Vector2, DT, FPS, WALK_THRESH};

/// Contact generation (plans/body-unify.md step 1) + materials (step 2): the one
/// `Contact` dialect every collision pair emits, and the `Material` rows the generic
/// solve reads. Lives next to `collide()` -- the solve those contacts feed.
pub mod contact;
use contact::{gate_admits, segment_gate_normal, SideGate};

/// Whole-displacement swept crossing for solid ink (the fast-diagonal dome tunneling fix), split
/// into its own file to keep this one under the R5 file-line budget (.dl/lint-file-budget.dl).
mod solid_ink;
pub use solid_ink::{apply_lateral_backstops, apply_solid_ink_crossing, sweep_solid_ink_crossing};

/// Lip projection: the grabbable ledge points derived per frame (ledges are ink command grabs).
/// Its own file -- the ledge catch is a distinct surface read, not a Surf sweep.
pub mod lips;
pub(crate) use lips::{lip_world, Lip, LipSoup};

/// Lateral gate sweep tests (dome-shoulder tunneling bug), split into their own file to keep
/// this one under the R5 file-line budget (.dl/lint-file-budget.dl).
#[cfg(test)]
mod gate_tests;

/// Who a surface belongs to: who to stand on, what to credit the contact to.
/// `Item`/`Fighter` are reserved, not emitted yet — an ECB is a surface that became
/// impassible in Ultimate, and items become terrain when their row says so.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurfOwner {
    Platform(u8),
    Ink(u8),
    Item(u8),
    Fighter(u8),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurfKind {
    /// Walkable: endpoints ordered `a.x <= b.x` at emission.
    Floor,
    /// Blocking: endpoints ordered `a.y <= b.y` at emission.
    Wall,
}

/// One collision segment in the soup, whoever owns it.
#[derive(Clone, Copy, Debug)]
pub struct Surf {
    pub a: Vector2,
    pub b: Vector2,
    /// false = drop-through with held down (soft platform, soft ink). Floors only;
    /// walls block regardless (a steep run of a soft stroke still walls you).
    pub solid: bool,
    /// Surface velocity (px/s): a rider standing on it inherits this at landing (the
    /// Randall hook). Every emitter writes ZERO today — dormant until a moving
    /// platform exists.
    pub vel: Vector2,
    pub kind: SurfKind,
    pub owner: SurfOwner,
    /// The filter every mover's sweep checks before treating this row as a block (plans/
    /// body-unify.md step 5): `Solid`/`Soft` behave exactly as `solid` always has (this
    /// field adds nothing for them); `OneWay` can additionally admit a crossing outright.
    pub gate: SideGate,
    /// Gate reference axis, fixed at EMISSION from the surface's own a->b tangent -- NEVER
    /// re-derived from `a`/`b` above, which get reordered per `kind` for the span math and would
    /// silently flip a closed stroke's winding-consistent normal segment to segment (see
    /// `stage::bake_ship`). `Solid`/`Soft` never read it.
    pub gate_normal: Vector2,
}

impl Surf {
    const EMPTY: Self = Self {
        a: Vector2::ZERO,
        b: Vector2::ZERO,
        solid: false,
        vel: Vector2::ZERO,
        kind: SurfKind::Floor,
        owner: SurfOwner::Platform(0),
        gate: SideGate::Solid,
        gate_normal: Vector2::ZERO,
    };
}

/// Anything that contributes terrain. Melee precedent: Randall — a moving platform is
/// still just lines in the soup. The emitter does not know who will sweep it.
pub trait Randall {
    fn surfs(&self, owner: SurfOwner, out: &mut impl FnMut(Surf));
}

/// The ONE seam every moving-surface consumer reads (plans/body-unify.md step 4): a path's
/// this-frame translation, ink-native units (px/frame) — whatever produced it. A KINEMATIC
/// baked fixture (mass 0, the mover) has it written from `SimState.tick` by `drive_mover`,
/// BEFORE the frame's ink snapshot; a live TRAVELING stroke (mass > 0) has it written by
/// `integrate_ink`'s gravity/bounce solve or `resolve_ink_billiard`'s writeback. Either way
/// `vel` already holds this frame's answer by the time `Soup::collect` runs, so this is a
/// pure projection, never a new source of truth — the consumer never asks WHY the surface
/// moved, only reads the seam.
pub(crate) fn path_surface_vel(path: &InkPath) -> Vector2 {
    path.vel
}

/// The armed wall's surface velocity (px/frame) for the wall-cling ride carry; ZERO for
/// platform/stage walls or a dead slot. Same seam as the grounded ride: the cling freeze is
/// RELATIVE to the wall -- clinging to the flying hull follows its translation (both axes),
/// or the hull moves out from under an absolute-space freeze and the cling silently drops
/// (2026-07-05 playtest). A still wall's vel is ZERO, so stage/pillar clings are untouched.
pub(crate) fn cling_wall_vel(n: &Fighter, paths: &[InkPath; crate::stage::MAX_DRAWN]) -> Vector2 {
    if n.wall_ink < 0 {
        return Vector2::ZERO;
    }
    let p = &paths[n.wall_ink as usize];
    if p.active() {
        path_surface_vel(p)
    } else {
        Vector2::ZERO
    }
}

impl Randall for Platform {
    fn surfs(&self, owner: SurfOwner, out: &mut impl FnMut(Surf)) {
        let (a, b) = (Vector2::new(self.left, self.y), Vector2::new(self.right, self.y));
        out(Surf {
            a,
            b,
            solid: self.solid,
            vel: Vector2::ZERO,
            kind: SurfKind::Floor,
            owner,
            gate: if self.solid { SideGate::Solid } else { SideGate::Soft }, // no one-way platforms yet
            gate_normal: segment_gate_normal(a, b), // inert until a platform ever gates
        });
    }
}

impl Randall for InkPath {
    fn surfs(&self, owner: SurfOwner, out: &mut impl FnMut(Surf)) {
        // same gates as ink_floor_y_at / ink_wall_block: mid-draw ink is not terrain,
        // TRAVELING ink still is (you can ride a flying piece — it re-pins under you).
        if !self.active() || self.drawing {
            return;
        }
        // Surface velocity (the Randall hook, px/s): the one seam (`path_surface_vel`,
        // plans/body-unify.md step 4), converted from ink-native px/frame. ANY moving path
        // puts its vel on its Floor rows now — a KINEMATIC baked fixture (the mover, driven
        // from the tick) or a live TRAVELING stroke (still arcing/bouncing) alike — so a
        // rider inherits it at landing regardless of WHY the surface moves. A still stroke's
        // vel is ZERO, so this is a no-op for settled ink, byte-identical to before.
        let vel = path_surface_vel(self) * FPS;
        // One gate for the whole stroke, Floor and Wall sharing it -- EXCEPT a baked fixture's
        // (`owner < 0`, the same key prune/blast exemptions use) Wall rows. Baked walls used to be
        // forced `Solid` both ways; the hull's purple equator is now ONE-WAY out (2026-07-05
        // playtest: "can't pass through purple from inside"). The container-hull is the only SOLID
        // baked stroke (the pillar/mover are soft), so `props.solid` selects it without an owner
        // slot check: its walls become `OneWay { forward: false }`. `gate_normal` points INWARD on
        // the closed hull loop, so `forward: false` (oriented = -gate_normal = OUTWARD) passes a
        // body travelling out and blocks one arriving from outside -- exactly the equator control
        // (`outside_launch_still_blocked_by_the_equator`). The Floor rows keep `gate` (the hull's
        // is `Solid`), so the blue bowl floor + sloped shoulders still contain both ways; only the
        // near-vertical purple band leaks outward. A plain baked wall (the pillar) stays `Solid`;
        // player-drawn one-way walls (owner >= 0) still share the floor gate.
        let gate = contact::material_of(&self.props).gate;
        let wall_gate = if self.owner < 0 {
            if self.props.solid {
                SideGate::OneWay { forward: false }
            } else {
                SideGate::Solid
            }
        } else {
            gate
        };
        for s in 0..(self.len as usize).saturating_sub(1) {
            let (wa, wb) = self.world_seg(s);
            // Fixed BEFORE the per-kind reorder below: the stroke's own drawing-order tangent
            // is the one consistent winding a whole closed loop shares (Surf::gate_normal doc).
            let gate_normal = segment_gate_normal(wa, wb);
            match self.class[s] {
                SegClass::Floor | SegClass::Ledge => {
                    let (a, b) = if wa.x <= wb.x { (wa, wb) } else { (wb, wa) };
                    out(Surf {
                        a,
                        b,
                        solid: self.props.solid,
                        vel,
                        kind: SurfKind::Floor,
                        owner,
                        gate,
                        gate_normal,
                    });
                }
                SegClass::Wall => {
                    let (a, b) = if wa.y <= wb.y { (wa, wb) } else { (wb, wa) };
                    out(Surf {
                        a,
                        b,
                        solid: true,
                        vel: Vector2::ZERO,
                        kind: SurfKind::Wall,
                        owner,
                        gate: wall_gate,
                        gate_normal,
                    });
                }
                SegClass::None => {}
            }
        }
    }
}

/// Worst case: 4 platform tops + 2 stage walls + MAX_DRAWN paths x (MAX_PATH_PTS - 1) segs.
pub const MAX_SURFS: usize = 288;

/// The per-frame surface soup, collected once and swept by every falling body.
/// Fixed-cap stack buffer: no alloc inside step(). Overflow drops the excess
/// (debug-asserted; the shell-side pressure warn is the production tell).
pub struct Soup {
    buf: [Surf; MAX_SURFS],
    len: usize,
}

impl Soup {
    pub fn collect(paths: &[InkPath; MAX_DRAWN]) -> Self {
        let mut soup = Soup {
            buf: [Surf::EMPTY; MAX_SURFS],
            len: 0,
        };
        for (i, p) in PLATFORMS.iter().enumerate() {
            p.surfs(SurfOwner::Platform(i as u8), &mut |s| soup.push(s));
        }
        // the main stage's vertical faces: Platform rows carry no depth, so the solid
        // stage emits its own walls (lip to underside), same span the old branch used.
        for x in [FLOOR_LEFT, FLOOR_RIGHT] {
            let (a, b) = (Vector2::new(x, GROUND_Y), Vector2::new(x, STAGE_BOTTOM));
            soup.push(Surf {
                a,
                b,
                solid: true,
                vel: Vector2::ZERO,
                kind: SurfKind::Wall,
                owner: SurfOwner::Platform(0),
                gate: SideGate::Solid,
                gate_normal: segment_gate_normal(a, b), // inert: Solid never reads it
            });
        }
        for (i, p) in paths.iter().enumerate() {
            p.surfs(SurfOwner::Ink(i as u8), &mut |s| soup.push(s));
        }
        soup
    }

    pub fn surfs(&self) -> &[Surf] {
        &self.buf[..self.len]
    }

    fn push(&mut self, s: Surf) {
        debug_assert!(self.len < MAX_SURFS, "surf soup overflow");
        if self.len < MAX_SURFS {
            self.buf[self.len] = s;
            self.len += 1;
        }
    }
}

/// The 2D rigid-body view a mover projects into the impulse solver. A projection, not
/// an owner: callers copy vel/omega back to their real struct after `collide`.
/// `inv_mass` / `inv_inertia` of 0.0 encodes immovable (still ink pre-unlock, stage).
/// Unit-agnostic: both bodies must simply agree (ink pairs are px/frame).
#[derive(Clone, Copy, Debug)]
pub struct BodyBits {
    pub pos: Vector2,
    pub vel: Vector2,
    pub omega: f32,
    pub inv_mass: f32,
    pub inv_inertia: f32,
}

/// Full rigid impulse exchange at contact point `p` with unit normal `n` (a → b):
/// relative velocity includes each body's spin at the contact (ω×r), the denominator
/// carries the rotational terms, and a Coulomb-clamped tangential impulse transfers
/// spin on glancing blows. No-op when the bodies are separating. Pure and symmetric —
/// conservation tests live below.
pub fn collide(a: &mut BodyBits, b: &mut BodyBits, p: Vector2, n: Vector2, e: f32, mu: f32) {
    let ra = p - a.pos;
    let rb = p - b.pos;
    let rel = (b.vel + rb.perp() * b.omega) - (a.vel + ra.perp() * a.omega);
    let vn = rel.dot(n);
    if vn > 0.0 {
        return; // separating
    }
    let ran = ra.perp_dot(n);
    let rbn = rb.perp_dot(n);
    let denom = a.inv_mass + b.inv_mass + ran * ran * a.inv_inertia + rbn * rbn * b.inv_inertia;
    if denom <= 0.0 {
        return; // two immovables
    }
    let j = -(1.0 + e) * vn / denom;
    a.vel -= n * (j * a.inv_mass);
    b.vel += n * (j * b.inv_mass);
    a.omega -= ran * j * a.inv_inertia;
    b.omega += rbn * j * b.inv_inertia;
    // tangential friction impulse, clamped by the normal impulse (Coulomb): this is what
    // sheds a glancing blow into spin instead of letting surfaces slip freely.
    let tang = rel - n * vn;
    if tang.length_squared() > 1e-8 {
        let td = tang.normalize();
        let rat = ra.perp_dot(td);
        let rbt = rb.perp_dot(td);
        let tden = a.inv_mass + b.inv_mass + rat * rat * a.inv_inertia + rbt * rbt * b.inv_inertia;
        if tden > 0.0 {
            let jt = (-rel.dot(td) / tden).clamp(-mu * j, mu * j);
            a.vel -= td * (jt * a.inv_mass);
            b.vel += td * (jt * b.inv_mass);
            a.omega -= rat * jt * a.inv_inertia;
            b.omega += rbt * jt * b.inv_inertia;
        }
    }
}

pub struct FloorHit {
    pub y: f32,
    /// The surface's own velocity — a landing body adds this (rider inherit).
    pub vel: Vector2,
    pub owner: SurfOwner,
}

/// The crossed-from-above sweep, one home (previously written per-surface-world in
/// integrate_collide x2, the specials branch x2, hitstun_slide, integrate_ink, and
/// update_items). Among Floor surfs spanning `pos.x` whose height the body crossed this
/// frame (prev at-or-above with 1px slop, now at-or-below), the HIGHEST wins — the
/// first surface a falling body meets. `drop_soft` skips non-solid rows (held down).
pub fn sweep_floors(
    prev_y: f32,
    pos: Vector2,
    drop_soft: bool,
    surfs: &[Surf],
) -> Option<FloorHit> {
    let mut best: Option<FloorHit> = None;
    for s in surfs {
        if s.kind != SurfKind::Floor || (drop_soft && !s.solid) {
            continue;
        }
        if pos.x < s.a.x || pos.x > s.b.x {
            continue;
        }
        // one-way filter (plans/body-unify.md step 5): every floor sweep is a DOWNWARD
        // crossing by construction, so `geo::DOWN` is the mover's velocity for the gate check.
        // Deliberately `segment_gate_normal(s.a, s.b)`, NOT `s.gate_normal` (the winding-
        // consistent axis the lateral sweeps need): this LOCAL, per-segment ordering is what
        // keeps gravity landings working on every arc of a closed one-way loop (the hull) -- a
        // single consistent normal always disagrees with world-down on one hemisphere of any
        // convex loop, which would break landings there.
        if gate_admits(s.gate, segment_gate_normal(s.a, s.b), geo::DOWN) {
            continue;
        }
        let span = s.b.x - s.a.x;
        let y = if span < 1e-3 {
            s.a.y.min(s.b.y)
        } else {
            s.a.y + (s.b.y - s.a.y) * (pos.x - s.a.x) / span
        };
        if prev_y <= y + 1.0 && pos.y >= y && best.as_ref().map_or(true, |b| y < b.y) {
            best = Some(FloorHit {
                y,
                vel: s.vel,
                owner: s.owner,
            });
        }
    }
    best
}

pub struct WallHit {
    pub x: f32,
    /// Outward normal x (toward the body's side): -1 = hit a wall on your right.
    pub nx: f32,
    pub owner: SurfOwner,
}

/// Swept horizontal ECB block against every Wall surf (generalized from the old
/// ink_wall_block; the stage's side faces are just two more rows now). For the wall
/// spanning the ECB's center height, returns the corrected feet-x (leading side vert
/// pinned flush) and the outward normal. The prev_x sweep catches tunneling; the
/// overlap case shoves out toward whichever side the body came from.
pub fn sweep_walls(
    prev_x: f32,
    pos: Vector2,
    half_w: f32,
    half_h: f32,
    surfs: &[Surf],
) -> Option<WallHit> {
    let cy = pos.y - half_h; // ECB center height
    for s in surfs {
        if s.kind != SurfKind::Wall {
            continue;
        }
        if cy < s.a.y || cy > s.b.y {
            continue;
        }
        let span = s.b.y - s.a.y;
        // Wall kind guarantees dy dominates, so x(y) along the segment is single-valued.
        let wx = if span < 1e-3 {
            s.a.x.min(s.b.x)
        } else {
            s.a.x + (s.b.x - s.a.x) * (cy - s.a.y) / span
        };
        // Candidate block + its outward normal, found first; the one-way filter below reads
        // `nx` to derive the crossing's travel direction (`-nx`, toward the wall) before
        // deciding whether this surf actually catches it.
        let candidate = if prev_x + half_w <= wx && pos.x + half_w > wx {
            Some((wx - half_w, -1.0))
        } else if prev_x - half_w >= wx && pos.x - half_w < wx {
            Some((wx + half_w, 1.0))
        } else if pos.x - half_w < wx && pos.x + half_w > wx {
            let nx = if prev_x >= wx { 1.0 } else { -1.0 };
            Some((wx + nx * half_w, nx))
        } else {
            None
        };
        let Some((x, nx)) = candidate else {
            continue;
        };
        // one-way filter (plans/body-unify.md step 5): the travel direction crossing INTO
        // the wall is opposite its outward normal.
        let travel = Vector2::new(-nx, 0.0);
        if gate_admits(s.gate, s.gate_normal, travel) {
            continue;
        }
        return Some(WallHit { x, nx, owner: s.owner });
    }
    None
}

pub struct GatedFloorHit {
    pub pos: Vector2,
    /// The gate normal at the catching segment -- caller kills `vel`'s component along it.
    pub normal: Vector2,
    pub owner: SurfOwner,
}

/// Lateral swept crossing for GATED and SOLID-INK Floor segments (the dome-shoulder tunneling
/// bug): `sweep_floors` only catches a DOWNWARD landing crossing; `sweep_walls` only watches
/// Wall-classified segments. A sloped Floor segment has NO lateral collision anywhere else, so
/// a launched body from the side tunnels straight through it.
///
/// CRITICAL FENCE: swept here are `SideGate::OneWay` segments (any owner) and `Solid` Floor
/// segments OWNED BY INK (`SurfOwner::Ink` -- the hull's container rim, a player's solid sloped
/// stroke). `Soft` (every ordinary blue platform stroke) and Platform-owned rows (the main
/// stage, whose lateral entry the stage walls already guard, and whose flat tops the ledge
/// machinery crosses on purpose) are skipped before the test runs, so this fn changes nothing
/// for them. A `Solid` catch never consults `gate_admits` -- solid blocks both directions.
///
/// The mover's one-frame displacement is swept as a CIRCLE of radius `body_r` (`geo::
/// ray_vs_capsule`, the same primitive landings ride on), not a bare line: a fast diagonal launch
/// can cut the convex corner between two adjacent segments without crossing either one's exact
/// bounded span -- the capsule's endpoint discs catch a body-width crossing at a shared vertex.
/// Admitted (`gate_admits` with the mover's velocity) passes through untouched. Denied clamps
/// `pos` flush onto the segment's line along its gate normal and hands that normal back.
pub fn sweep_gated_floor_lateral(
    prev_pos: Vector2,
    pos: Vector2,
    mover_vel: Vector2,
    body_r: f32,
    surfs: &[Surf],
) -> Option<GatedFloorHit> {
    let disp = pos - prev_pos;
    for s in surfs {
        let swept = match s.gate {
            SideGate::OneWay { .. } => true,
            SideGate::Solid => matches!(s.owner, SurfOwner::Ink(_)),
            SideGate::Soft => false,
        };
        if s.kind != SurfKind::Floor || !swept {
            continue;
        }
        if geo::ray_vs_capsule(prev_pos, disp, s.a, s.b, body_r, 1.0).is_none() {
            continue; // this frame's displacement (with body width) never reaches the segment
        }
        // `prev_pos` needs a full body-width of clearance from the line -- a mover that just
        // left this exact segment (one frame after `ground_ink` released it) still sits within
        // `body_r` of it for a few frames, and that's not a genuine approach to block.
        if (prev_pos - s.a).dot(s.gate_normal).abs() < body_r {
            continue;
        }
        if gate_admits(s.gate, s.gate_normal, mover_vel) {
            continue; // admitted: pass through untouched (Solid never admits -- blocks both ways)
        }
        let penetration = (pos - s.a).dot(s.gate_normal);
        return Some(GatedFloorHit {
            pos: pos - s.gate_normal * penetration,
            normal: s.gate_normal,
            owner: s.owner,
        });
    }
    None
}

/// One-line call-site wrapper for `sweep_gated_floor_lateral`: writes back pos/vel and refreshes
/// air resources on a denied crossing, no-op otherwise. Skipped while pinned to an ink floor --
/// that walk already tracks the surface via `ink_floor_y_near`, and this straight-line sweep
/// false-positives at a segment vertex right after `ground_ink` releases (see gate_tests.rs).
/// Keeps both za_warudo.rs call sites (integrate_collide, hitstun_slide) call-site-only.
pub fn apply_gated_floor_lateral(prev_pos: Vector2, n: &mut Fighter, t: &Tune, body_r: f32, surfs: &[Surf]) {
    if n.ground_ink < 0 {
        if let Some(g) = sweep_gated_floor_lateral(prev_pos, n.pos, n.vel, body_r, surfs) {
            n.pos = g.pos;
            n.vel = geo::reflect(n.vel, g.normal, 0.0);
            touch_refresh(n, t);
        }
    }
}

/// THE resource-refresh site (body-bus rule): ANY surface touch resets air resources.
/// Floors, walls, ink, and ledge grabs all route through here — wall-ladder climbing
/// off your own drawn walls is intended play, not an exploit.
pub fn touch_refresh(f: &mut Fighter, t: &Tune) {
    f.air_jumps = t.max_air_jumps as u8;
    f.air_dodges = t.max_air_dodges as u8;
}

/// Stand-on bookkeeping for a floor contact: point the fighter's ground refs at the
/// surface owner (ink landings read as grounded via `ground_plat = 0`, the existing
/// convention).
pub fn set_ground(f: &mut Fighter, owner: SurfOwner) {
    match owner {
        SurfOwner::Platform(i) => {
            f.ground_plat = i as i32;
            f.ground_ink = -1;
        }
        SurfOwner::Ink(i) => {
            f.ground_plat = 0;
            f.ground_ink = i as i8;
        }
        // reserved owners, not emitted yet: read as plain ground if they ever land here
        SurfOwner::Item(_) | SurfOwner::Fighter(_) => {
            f.ground_plat = 0;
            f.ground_ink = -1;
        }
    }
}

/// True if the stick is deflected past `WALK_THRESH` AWAY from a wall whose outward normal is
/// `wall_nx` (queue-2026-07-03 item 1, buttonless walljump): fires the SAME kick a jump press
/// does, no button needed. Lives at the generic wall layer (reads only `wall_nx`, already
/// surface-agnostic between a stage face and a drawn-ink wall) so both work for free.
pub(crate) fn wall_deflect_away(wall_nx: f32, dir_sgn: f32, dir_mag: f32) -> bool {
    wall_nx != 0.0 && dir_sgn == wall_nx && dir_mag >= WALK_THRESH
}

/// True if the stick is deflected past `WALK_THRESH` INTO a wall whose outward normal is
/// `wall_nx`: the wall-cling trigger -- hold your ground on the wall instead of kicking off it.
pub(crate) fn wall_deflect_into(wall_nx: f32, dir_sgn: f32, dir_mag: f32) -> bool {
    wall_nx != 0.0 && dir_sgn == -wall_nx && dir_mag >= WALK_THRESH
}

/// Wall-jump payout for a jump off wall `wall_nx` (za_warudo spends the window, this writes the
/// velocity): a stick deflected past `WALK_THRESH` keeps the PM kick -- horizontal punch off the
/// wall plus the face-away turn. A NEUTRAL stick is the quiet hop: straight up along the wall,
/// facing kept, zero horizontal, so releasing to neutral before jumping out of a cling no longer
/// bounces you off in a sharp turn (2026-07-04: walljump was too touchy for the cling mechanics
/// being stacked on it).
pub(crate) fn wall_jump_apply(n: &mut Fighter, mag: f32, t: &Tune) {
    if mag >= WALK_THRESH {
        if n.wall_nx != 0.0 {
            n.facing = crate::sign(n.wall_nx); // face away from the wall
        }
        n.vel.x = n.wall_nx * t.walljump_h;
    } else {
        n.vel.x = 0.0; // neutral hop: rise along the wall, keep facing
    }
    n.vel.y = t.walljump_v;
    n.fast_falling = false;
    n.cling_used = 0; // fresh airtime cling budget after any wall-jump payout
}

/// Air-state fast-fall + gravity for one frame, OR the wall-cling freeze in its place: while
/// `clinging` (queue-2026-07-03 item 1), vertical motion holds instead of falling -- the caller
/// decides `clinging` from `wall_deflect_into` plus the `Fighter::cling_used` budget vs
/// `Tune::cling_frames` and ticks that budget itself; this fn only pays out the freeze. Split out
/// of `reduce_next_state`'s `CharState::Air` arm so za_warudo.rs doesn't regrow past its ratchet.
pub(crate) fn apply_air_gravity(n: &mut Fighter, i: &InputFrame, t: &Tune, clinging: bool) {
    if clinging {
        n.vel.y = 0.0;
        return;
    }
    // fast fall (instant snap) + gravity. Gate on a STEEP-down stick: aim_y past the threshold
    // AND more vertical than horizontal, so down-forward drifting doesn't accidentally fast fall
    // (digital down alone still triggers: dir=0).
    if !n.fast_falling && n.vel.y > 0.0 && i.aim_y >= t.fastfall_threshold && i.aim_y > i.dir.abs()
    {
        n.fast_falling = true;
    }
    // AC frame: extreme gravity -- the fridge falls hard, boost is what fights it.
    let g_mult = if n.has_badge(Badge::AcCore) {
        t.ac_grav_mult
    } else {
        1.0
    };
    if n.fast_falling {
        n.vel.y = t.fastfall * g_mult.max(1.0);
    } else {
        n.vel.y += t.gravity * g_mult * DT;
        if n.vel.y > t.max_fall * g_mult {
            n.vel.y = t.max_fall * g_mult;
        }
    }
}

/// Continuity guarantee for the grounded-ink/platform pin -- the bug class behind dd91584
/// (ship-hull teleport), 677b8b5 (bowl air-walk), and every future instance: a fighter grounded
/// before AND after one step cannot have its y move by more than one continuity step (`step_max`,
/// plus a small epsilon for float slop). A branch that pins y unconditionally to "the floor at x"
/// instead of "the floor under my feet" reopens this bug; this trips on every native test run
/// (release: `debug_assert!` compiles out, zero cost).
pub(crate) fn assert_grounded_continuity(
    grounded_before: bool,
    grounded_after: bool,
    dy: f32,
    step_max: f32,
) {
    debug_assert!(
        !(grounded_before && grounded_after) || dy.abs() <= step_max + 1.0,
        "grounded-step teleport: y moved {} px in one frame (> {} + 1 continuity bound) while \
         grounded before and after",
        dy.abs(),
        step_max
    );
}

/// True when `pos` sits within `tol` px of SOME real Floor surf spanning its x, across the WHOLE
/// soup (every platform + every ink path). A fighter reported grounded (`ground_plat`/`ground_ink`
/// >= 0) must satisfy this every frame -- catches DRIFT bugs too (677b8b5: y held frozen while x
/// walked past the real surface into open air), not just single-frame teleports, since the real
/// surface and the held y diverge past `tol` within a few frames even with no single big jump.
pub(crate) fn on_real_floor(pos: Vector2, surfs: &[Surf], tol: f32) -> bool {
    surfs.iter().any(|s| {
        if s.kind != SurfKind::Floor {
            return false;
        }
        let (a, b) = if s.a.x <= s.b.x {
            (s.a, s.b)
        } else {
            (s.b, s.a)
        };
        if pos.x < a.x || pos.x > b.x {
            return false;
        }
        let span = b.x - a.x;
        let y = if span < 1e-3 {
            a.y.min(b.y)
        } else {
            a.y + (b.y - a.y) * (pos.x - a.x) / span
        };
        (pos.y - y).abs() <= tol
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn floor(ax: f32, ay: f32, bx: f32, by: f32, solid: bool) -> Surf {
        let (a, b) = (Vector2::new(ax, ay), Vector2::new(bx, by));
        Surf {
            a,
            b,
            solid,
            vel: Vector2::ZERO,
            kind: SurfKind::Floor,
            owner: SurfOwner::Platform(0),
            gate: if solid { SideGate::Solid } else { SideGate::Soft },
            gate_normal: segment_gate_normal(a, b),
        }
    }
    pub(super) fn wall(x: f32, top: f32, bot: f32) -> Surf {
        let (a, b) = (Vector2::new(x, top), Vector2::new(x, bot));
        Surf {
            a,
            b,
            solid: true,
            vel: Vector2::ZERO,
            kind: SurfKind::Wall,
            owner: SurfOwner::Platform(0),
            gate: SideGate::Solid,
            gate_normal: segment_gate_normal(a, b),
        }
    }
    /// Same surf, a different gate -- the one-way tests below only ever vary this.
    pub(super) fn gated(mut s: Surf, gate: SideGate) -> Surf {
        s.gate = gate;
        s
    }

    fn bits(pos: Vector2, vel: Vector2, mass: f32, inertia: f32) -> BodyBits {
        BodyBits {
            pos,
            vel,
            omega: 0.0,
            inv_mass: 1.0 / mass,
            inv_inertia: 1.0 / inertia,
        }
    }

    #[test]
    fn head_on_equal_mass_elastic_swaps_velocities() {
        let mut a = bits(Vector2::new(0.0, 0.0), Vector2::new(10.0, 0.0), 2.0, 5.0);
        let mut b = bits(Vector2::new(10.0, 0.0), Vector2::new(0.0, 0.0), 2.0, 5.0);
        collide(
            &mut a,
            &mut b,
            Vector2::new(5.0, 0.0),
            Vector2::new(1.0, 0.0),
            1.0,
            0.0,
        );
        assert!((a.vel.x - 0.0).abs() < 1e-4 && (b.vel.x - 10.0).abs() < 1e-4);
        assert_eq!((a.omega, b.omega), (0.0, 0.0)); // through both centers: no torque
    }

    #[test]
    fn momentum_is_conserved_off_center_and_spin_appears() {
        let mut a = bits(Vector2::new(0.0, 0.0), Vector2::new(8.0, 0.0), 3.0, 12.0);
        let mut b = bits(Vector2::new(10.0, 4.0), Vector2::ZERO, 5.0, 30.0);
        let before = a.vel * 3.0 + b.vel * 5.0;
        // contact above b's center: the normal impulse torques it
        collide(
            &mut a,
            &mut b,
            Vector2::new(9.0, 0.0),
            Vector2::new(1.0, 0.0),
            0.6,
            0.4,
        );
        let after = a.vel * 3.0 + b.vel * 5.0;
        assert!(
            (before - after).length() < 1e-3,
            "linear momentum conserved"
        );
        assert!(
            b.omega.abs() > 1e-4,
            "off-center contact spins the receiver"
        );
    }

    #[test]
    fn immovable_body_reflects_the_traveler() {
        let mut a = bits(Vector2::new(0.0, 0.0), Vector2::new(6.0, 0.0), 2.0, 5.0);
        let mut wall = BodyBits {
            pos: Vector2::new(8.0, 0.0),
            vel: Vector2::ZERO,
            omega: 0.0,
            inv_mass: 0.0,
            inv_inertia: 0.0,
        };
        collide(
            &mut a,
            &mut wall,
            Vector2::new(4.0, 0.0),
            Vector2::new(1.0, 0.0),
            0.5,
            0.0,
        );
        assert!((a.vel.x + 3.0).abs() < 1e-4, "bounces back at e * speed");
        assert_eq!(wall.vel, Vector2::ZERO, "immovable stays put");
    }

    #[test]
    fn separating_bodies_are_untouched() {
        let mut a = bits(Vector2::new(0.0, 0.0), Vector2::new(-5.0, 0.0), 2.0, 5.0);
        let mut b = bits(Vector2::new(10.0, 0.0), Vector2::new(5.0, 0.0), 2.0, 5.0);
        collide(
            &mut a,
            &mut b,
            Vector2::new(5.0, 0.0),
            Vector2::new(1.0, 0.0),
            1.0,
            0.5,
        );
        assert_eq!(a.vel, Vector2::new(-5.0, 0.0));
        assert_eq!(b.vel, Vector2::new(5.0, 0.0));
    }

    #[test]
    fn sweep_floors_picks_highest_crossed() {
        let surfs = [
            floor(0.0, 100.0, 50.0, 100.0, true),
            floor(0.0, 80.0, 50.0, 80.0, false),
        ];
        // fell from y=70 to y=110: crossed both; the higher (y=80) catches first.
        let hit = sweep_floors(70.0, Vector2::new(10.0, 110.0), false, &surfs).unwrap();
        assert_eq!(hit.y, 80.0);
        // holding down: the soft one is skipped, the solid one catches.
        let hit = sweep_floors(70.0, Vector2::new(10.0, 110.0), true, &surfs).unwrap();
        assert_eq!(hit.y, 100.0);
    }

    #[test]
    fn sweep_floors_interpolates_slopes_and_respects_span() {
        let surfs = [floor(0.0, 100.0, 10.0, 90.0, true)];
        let hit = sweep_floors(80.0, Vector2::new(5.0, 120.0), false, &surfs).unwrap();
        assert!((hit.y - 95.0).abs() < 1e-4);
        assert!(sweep_floors(80.0, Vector2::new(11.0, 120.0), false, &surfs).is_none());
    }

    #[test]
    fn sweep_walls_blocks_catches_tunnel_and_shoves_overlap() {
        let surfs = [wall(100.0, 0.0, 200.0)];
        let (hw, hh) = (8.0, 20.0);
        // approach from the left, ECB right vert crosses the wall
        let h = sweep_walls(80.0, Vector2::new(95.0, 100.0), hw, hh, &surfs).unwrap();
        assert_eq!((h.x, h.nx), (92.0, -1.0));
        // full tunnel in one frame is still caught
        let h = sweep_walls(80.0, Vector2::new(130.0, 100.0), hw, hh, &surfs).unwrap();
        assert_eq!(h.nx, -1.0);
        // already overlapping: shoved back toward the side we came from
        let h = sweep_walls(120.0, Vector2::new(101.0, 100.0), hw, hh, &surfs).unwrap();
        assert_eq!((h.x, h.nx), (108.0, 1.0));
        // above the wall's span: no block
        assert!(sweep_walls(80.0, Vector2::new(95.0, 10.0), hw, hh, &surfs).is_none());
    }

    // ── one-way ink (plans/body-unify.md step 5) ──────────────────────────────────────────────

    #[test]
    fn sweep_floors_one_way_admits_the_pass_direction_and_blocks_the_other() {
        // A flat rightward floor's own tangent.perp() is DOWN (screen convention): forward=true
        // makes DOWN the pass direction, so a falling body (traveling DOWN) is admitted -- passes
        // clean through, no hit at all, just like there's no floor there.
        let passes = gated(floor(0.0, 100.0, 50.0, 100.0, true), SideGate::OneWay { forward: true });
        assert!(
            sweep_floors(70.0, Vector2::new(10.0, 110.0), false, &[passes]).is_none(),
            "falling with the pass direction must pass clean through"
        );
        // forward=false flips the oriented normal to UP: the same falling body now travels
        // AGAINST it, so the gate blocks -- an ordinary floor catch, same y as Solid.
        let blocks = gated(floor(0.0, 100.0, 50.0, 100.0, true), SideGate::OneWay { forward: false });
        let hit = sweep_floors(70.0, Vector2::new(10.0, 110.0), false, &[blocks])
            .expect("against the pass direction: caught like a floor");
        assert_eq!(hit.y, 100.0);
    }

    #[test]
    fn sweep_walls_one_way_admits_the_pass_direction_and_blocks_the_other() {
        let (hw, hh) = (8.0, 20.0);
        // approaching from the left (rightward travel, the existing control's geometry):
        // forward=false makes rightward the pass direction here -- admitted, no WallHit at all.
        let passes = gated(wall(100.0, 0.0, 200.0), SideGate::OneWay { forward: false });
        assert!(
            sweep_walls(80.0, Vector2::new(95.0, 100.0), hw, hh, &[passes]).is_none(),
            "moving with the pass direction must pass clean through the wall"
        );
        // forward=true flips it: the same rightward approach is now AGAINST the pass direction,
        // so it blocks -- identical catch to the plain Solid wall test above.
        let blocks = gated(wall(100.0, 0.0, 200.0), SideGate::OneWay { forward: true });
        let h = sweep_walls(80.0, Vector2::new(95.0, 100.0), hw, hh, &[blocks])
            .expect("against the pass direction: blocked like a Solid wall");
        assert_eq!((h.x, h.nx), (92.0, -1.0));
    }

    #[test]
    fn one_way_gate_never_changes_solid_or_soft_behavior() {
        // (c) Solid unchanged, (d) Soft/drop-through unchanged: gate_admits never admits either,
        // regardless of travel direction -- the two existing surfs' `gate` values (Solid from
        // `wall()`, Soft from `floor(.., false)`) already exercise this on every frame the
        // suite runs; this test just pins the predicate itself against both travel directions.
        for travel in [geo::DOWN, -geo::DOWN, Vector2::new(1.0, 0.0), Vector2::new(-1.0, 0.0)] {
            let n = Vector2::new(0.0, 1.0);
            assert!(!gate_admits(SideGate::Solid, n, travel));
            assert!(!gate_admits(SideGate::Soft, n, travel));
        }
    }

    #[test]
    fn wall_deflect_away_and_into_read_the_outward_normal() {
        // wall on the left (nx = +1, kick right): pushing right is AWAY, left is INTO.
        assert!(wall_deflect_away(1.0, 1.0, 1.0));
        assert!(!wall_deflect_away(1.0, -1.0, 1.0));
        assert!(wall_deflect_into(1.0, -1.0, 1.0));
        assert!(!wall_deflect_into(1.0, 1.0, 1.0));
        // wall on the right (nx = -1, kick left): signs flip.
        assert!(wall_deflect_away(-1.0, -1.0, 1.0));
        assert!(wall_deflect_into(-1.0, 1.0, 1.0));
        // under threshold: neither fires even in the right direction.
        assert!(!wall_deflect_away(1.0, 1.0, WALK_THRESH - 0.01));
        assert!(!wall_deflect_into(1.0, -1.0, WALK_THRESH - 0.01));
        // no armed wall (nx = 0): neither ever fires.
        assert!(!wall_deflect_away(0.0, 1.0, 1.0));
        assert!(!wall_deflect_into(0.0, -1.0, 1.0));
    }
}
