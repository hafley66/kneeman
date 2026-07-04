//! Contact generation + materials (plans/body-unify.md, rev 2 layering:
//! `contacts -> filters -> generic impulse solve -> overrides`).
//!
//! Step 1 gives every colliding pair ONE `Contact` dialect, produced by ShapeSet-style
//! closest-point queries over the geometry in `geo.rs` (never re-derived here). Today the
//! only live pair class is stroke-vs-stroke (the ink billiard), so `ink_vs_ink` is the one
//! producer; more pair classes emit the SAME `Contact` as they are added.
//!
//! Step 2 adds `Material` (the continuous solve inputs restitution + friction, plus the
//! geometry `SideGate`) lowered from a `StrokeProps` row. Materials carry no behavior
//! verbs -- they are numbers the generic solve reads and a gate the filters read.
//!
//! Dimension-disciplined: normals and dot products, never component special-cases.

use crate::geo;
use crate::stage::{InkPath, StrokeProps, INK_BODY_R, INK_MU};
use crate::Vector2;

/// One collision contact, expressed for the generic impulse solve. Every ShapeSet x
/// ShapeSet query emits this same shape (plans/body-unify.md step 1).
///
/// `normal` is unit, pointing from the first body toward the second (the `a -> b`
/// convention `collide()` expects). `depth` is penetration: positive when the two shape
/// sets overlap within their combined body radius, `<= 0` when merely within reach.
/// `relative_vel` is the second body's velocity minus the first's (informational for
/// filters / override predicates; `collide()` recomputes its own relative velocity that
/// also folds in each body's spin, so the solve does not read this field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub point: Vector2,
    pub normal: Vector2,
    pub depth: f32,
    pub relative_vel: Vector2,
}

/// Which sides of a surface admit a contact at all -- read by the filters (geometry
/// policy) that run BEFORE the solve, not by the solve itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideGate {
    /// Blocks from every side (purple ink wall, stage face).
    Solid,
    /// Soft platform: contact only from the approach side; held-down drops through.
    Soft,
    /// One-way plate: contact only from the gated side (plans/body-unify.md step 5).
    OneWay,
}

/// The continuous inputs the generic solve reads, plus the gate the filters read.
/// Lowered from a `StrokeProps` row (never serialized: derived at contact time, so no
/// SimState field and no bincode positional impact).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub restitution: f32,
    pub friction: f32,
    pub gate: SideGate,
}

/// Lower a stroke's tunable row into the runtime `Material` the solve + filters consume:
/// `bounce -> restitution`, `solid -> gate`, and ink's Coulomb friction (`INK_MU`, which
/// `StrokeProps` has no slider for) as the tangential term.
pub fn material_of(props: &StrokeProps) -> Material {
    Material {
        restitution: props.bounce,
        friction: INK_MU,
        gate: if props.solid {
            SideGate::Solid
        } else {
            SideGate::Soft
        },
    }
}

/// Closest contact between two ink bodies (a capsule chain each, half-thickness
/// `INK_BODY_R`): bounding-circle broadphase cull, then the minimum-distance segment pair
/// across the two chains. Returns a `Contact` when the gap is within the pair's combined
/// body radius; `None` otherwise. The narrowphase reuses `geo::closest_seg_seg`
/// (Ericson) and `geo::circles_touch` -- no geometry is re-derived here.
///
/// Behavior-preserving replacement for the old `ink_pair_contact`: same cull, same
/// segment-pair minimum, same threshold, same crossing-segment normal fallback.
pub(crate) fn ink_vs_ink(first: &InkPath, second: &InkPath) -> Option<Contact> {
    let (first_center, first_radius) = first.bound_circle();
    let (second_center, second_radius) = second.bound_circle();
    if !geo::circles_touch(
        first_center,
        first_radius + INK_BODY_R,
        second_center,
        second_radius + INK_BODY_R,
    ) {
        return None;
    }
    let mut nearest: Option<(Vector2, Vector2, f32)> = None;
    for first_segment in 0..(first.len as usize).saturating_sub(1) {
        let (first_start, first_end) = first.world_seg(first_segment);
        for second_segment in 0..(second.len as usize).saturating_sub(1) {
            let (second_start, second_end) = second.world_seg(second_segment);
            let (on_first, on_second) =
                geo::closest_seg_seg(first_start, first_end, second_start, second_end);
            let gap = (on_second - on_first).length();
            if nearest.as_ref().map_or(true, |(_, _, best_gap)| gap < *best_gap) {
                nearest = Some((on_first, on_second, gap));
            }
        }
    }
    let (on_first, on_second, gap) = nearest?;
    if gap > 2.0 * INK_BODY_R {
        return None;
    }
    let normal = if gap > 1e-3 {
        (on_second - on_first) / gap
    } else {
        // exactly-crossing segments: fall back to the body center line.
        (second.pos - first.pos).normalize_or_zero()
    };
    Some(Contact {
        point: (on_first + on_second) * 0.5,
        normal,
        depth: 2.0 * INK_BODY_R - gap,
        relative_vel: second.vel - first.vel,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A finalized horizontal bar body, built straight from public fields (local node
    /// offsets about `pos`), so the contact tests do not depend on stage internals.
    fn bar(center: Vector2, half_len: f32) -> InkPath {
        let mut path = InkPath::EMPTY;
        path.pos = center;
        path.pts[0] = Vector2::new(-half_len, 0.0);
        path.pts[1] = Vector2::new(half_len, 0.0);
        path.len = 2;
        path.mass = 1.0;
        path
    }

    #[test]
    fn material_lowers_bounce_and_solid() {
        let soft = material_of(&StrokeProps::PEN);
        assert_eq!(soft.restitution, StrokeProps::PEN.bounce);
        assert_eq!(soft.friction, INK_MU);
        assert_eq!(soft.gate, SideGate::Soft);
        let wall = material_of(&StrokeProps {
            solid: true,
            bounce: 0.9,
            ..StrokeProps::PEN
        });
        assert_eq!(wall.gate, SideGate::Solid);
        assert_eq!(wall.restitution, 0.9);
    }

    #[test]
    fn ink_vs_ink_emits_a_contact_for_overlapping_bars() {
        // two horizontal bars stacked within a body radius: they touch.
        let lower = bar(Vector2::new(0.0, 0.0), 30.0);
        let upper = bar(Vector2::new(0.0, INK_BODY_R), 30.0);
        let hit = ink_vs_ink(&lower, &upper).expect("bars within reach touch");
        // normal points from the lower bar toward the upper (which is at +y).
        assert!(hit.normal.dot(Vector2::new(0.0, 1.0)) > 0.9, "normal {:?}", hit.normal);
        assert!(hit.depth > 0.0, "overlapping within radius: positive depth");
    }

    #[test]
    fn ink_vs_ink_culls_far_bars() {
        let here = bar(Vector2::new(0.0, 0.0), 30.0);
        let far = bar(Vector2::new(0.0, 500.0), 30.0);
        assert!(ink_vs_ink(&here, &far).is_none());
    }

    #[test]
    fn contact_relative_vel_is_second_minus_first() {
        let mut lower = bar(Vector2::new(0.0, 0.0), 30.0);
        let mut upper = bar(Vector2::new(0.0, INK_BODY_R), 30.0);
        lower.vel = Vector2::new(1.0, 0.0);
        upper.vel = Vector2::new(4.0, 0.0);
        let hit = ink_vs_ink(&lower, &upper).unwrap();
        assert_eq!(hit.relative_vel, Vector2::new(3.0, 0.0));
    }
}
