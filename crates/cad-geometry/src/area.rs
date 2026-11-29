//! Planar area measurement with explicit self-intersection handling (§3.3).
//!
//! Area is only defined for a coplanar, non-self-intersecting ring; anything
//! else is refused rather than returning a meaningless number.

#![allow(unused_imports, unused_macros)]
use cad_domain::{Point3, WorkPlane};
use thiserror::Error;

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    #[test]
    fn unit_square_area() {
        let sq = [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
        assert!((measure_polygon_area(&sq, 1e-6).unwrap() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn bowtie_is_rejected() {
        let bowtie = [p(0.0, 0.0), p(1.0, 1.0), p(1.0, 0.0), p(0.0, 1.0)];
        assert_eq!(
            measure_polygon_area(&bowtie, 1e-6),
            Err(AreaError::SelfIntersecting)
        );
    }

    #[test]
    fn non_planar_ring_is_rejected() {
        let ring = [
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 1.0,
                y: 1.0,
                z: 5.0,
            },
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
        ];
        assert_eq!(measure_polygon_area(&ring, 1e-6), Err(AreaError::NonPlanar));
    }

    // -----------------------------------------------------------------------
    // Bulge-aware ring area (`AREA OBJECT`'s polyline path)
    // -----------------------------------------------------------------------

    const PLANARITY: f64 = 1e-9;

    fn closed(ring: &[Point3], bulges: &[f64]) -> Result<BulgedRingArea, AreaError> {
        measure_bulged_ring_area(ring, bulges, PLANARITY)
    }

    #[test]
    fn flat_bulged_rectangle_equals_its_shoelace_area() {
        // 3 x 4 rectangle, counter-clockwise, no bulges.
        let ring = [p(0.0, 0.0), p(3.0, 0.0), p(3.0, 4.0), p(0.0, 4.0)];
        let measured = closed(&ring, &[0.0; 4]).expect("a flat closed ring");
        assert!((measured.area - 12.0).abs() < 1e-12, "{measured:?}");
        // The reported plane is the ring's own: origin at the first vertex and a
        // right-handed in-plane basis, so u x v is the ring normal (+Z here).
        assert_eq!(measured.plane.origin, p(0.0, 0.0));
        assert!((measured.plane.u.x - 1.0).abs() < 1e-12);
        assert!((measured.plane.v.y - 1.0).abs() < 1e-12);
    }

    #[test]
    fn a_clockwise_ring_reports_the_same_magnitude() {
        let ccw = [p(0.0, 0.0), p(3.0, 0.0), p(3.0, 4.0), p(0.0, 4.0)];
        let cw = [p(0.0, 0.0), p(0.0, 4.0), p(3.0, 4.0), p(3.0, 0.0)];
        let a = closed(&ccw, &[0.0; 4]).unwrap().area;
        let b = closed(&cw, &[0.0; 4]).unwrap().area;
        // The winding must not change a magnitude, and the XY-parallel rule keeps
        // the bulge frame at +Z for both.
        assert!(
            (a - 12.0).abs() < 1e-12 && (b - 12.0).abs() < 1e-12,
            "{a} {b}"
        );
    }

    #[test]
    fn a_semicircular_bulge_cap_adds_the_exact_segment_area() {
        // 3 x 4 rectangle whose first edge (0,0)->(3,0) is a semicircle bulging
        // **outside** the ring's interior: bulge = 1 gives theta = pi over a chord
        // of 3, so r = 1.5 and the segment area is (r^2/2)(pi - sin pi) = pi*2.25/2.
        let ring = [p(0.0, 0.0), p(3.0, 0.0), p(3.0, 4.0), p(0.0, 4.0)];
        let measured = closed(&ring, &[1.0, 0.0, 0.0, 0.0]).expect("a bulged ring");
        let expected = 12.0 + std::f64::consts::PI * 2.25 / 2.0;
        assert!(
            (measured.area - expected).abs() < 1e-12,
            "{} vs {expected}",
            measured.area
        );
        // A negative bulge on the same edge cuts the same area out of the ring.
        let inward = closed(&ring, &[-1.0, 0.0, 0.0, 0.0]).expect("a bulged ring");
        assert!(
            (inward.area - (12.0 - std::f64::consts::PI * 2.25 / 2.0)).abs() < 1e-12,
            "{}",
            inward.area
        );
    }

    #[test]
    fn a_two_segment_circle_ring_is_refused_as_an_undetermined_plane() {
        // Two vertices with bulge 1 each is a circle on screen, but the vertices
        // alone define no plane (and therefore no bulge sign frame).
        assert_eq!(
            closed(&[p(0.0, 0.0), p(2.0, 0.0)], &[1.0, 1.0]),
            Err(AreaError::UndeterminedPlane)
        );
        // Collinear vertices do not determine a plane either.
        assert_eq!(
            closed(&[p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0)], &[0.0; 3]),
            Err(AreaError::UndeterminedPlane)
        );
    }

    #[test]
    fn a_tilted_ring_measures_in_its_own_plane() {
        // The 3 x 4 rectangle in the plane x = 5 (normal +X) has the same area.
        let ring = [
            Point3 {
                x: 5.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 5.0,
                y: 3.0,
                z: 0.0,
            },
            Point3 {
                x: 5.0,
                y: 3.0,
                z: 4.0,
            },
            Point3 {
                x: 5.0,
                y: 0.0,
                z: 4.0,
            },
        ];
        let measured = closed(&ring, &[0.0; 4]).expect("a tilted planar ring");
        assert!((measured.area - 12.0).abs() < 1e-12, "{measured:?}");
        // The plane is the ring's own, not world XY: the normal is +/-X.
        let normal = cross(measured.plane.u, measured.plane.v);
        assert!(
            normal.y.abs() < 1e-12 && normal.z.abs() < 1e-12,
            "{normal:?}"
        );
        assert!((normal.x.abs() - 1.0).abs() < 1e-12, "{normal:?}");
    }

    #[test]
    fn a_non_planar_ring_and_a_bulge_count_mismatch_are_refused() {
        let off_plane = [
            p(0.0, 0.0),
            p(3.0, 0.0),
            Point3 {
                x: 3.0,
                y: 4.0,
                z: 0.5,
            },
            p(0.0, 4.0),
        ];
        assert_eq!(closed(&off_plane, &[0.0; 4]), Err(AreaError::NonPlanar));
        let flat = [p(0.0, 0.0), p(3.0, 0.0), p(3.0, 4.0), p(0.0, 4.0)];
        assert_eq!(
            closed(&flat, &[0.0; 3]),
            Err(AreaError::BulgesMismatch {
                points: 4,
                bulges: 3
            })
        );
        // A ring that crosses itself **and** still has a defined plane (a
        // symmetric bowtie has a zero Newell vector, so it is refused earlier as
        // `UndeterminedPlane` — also honest, since it has no winding to speak of).
        let crossed = [p(0.0, 0.0), p(4.0, 0.0), p(0.0, 3.0), p(3.0, 3.0)];
        assert_eq!(
            closed(&crossed, &[0.0; 4]),
            Err(AreaError::SelfIntersecting)
        );
        let bowtie = [p(0.0, 0.0), p(1.0, 1.0), p(1.0, 0.0), p(0.0, 1.0)];
        assert_eq!(
            closed(&bowtie, &[0.0; 4]),
            Err(AreaError::UndeterminedPlane)
        );
    }

    #[test]
    fn a_tiny_bulge_keeps_its_area_through_the_series_branch() {
        // bulge = 1e-5 is far inside the series threshold; the analytic limit for
        // a small bulge is c^2 * b / 3, so a unit chord adds ~3.3e-6.
        let ring = [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
        let measured = closed(&ring, &[1e-5, 0.0, 0.0, 0.0]).unwrap();
        let expected = 1.0 + 1e-5 / 3.0;
        assert!(
            (measured.area - expected).abs() < 1e-15,
            "{} vs {expected}",
            measured.area
        );
    }
}
mod area_error;
pub(crate) use area_error::{
    bulge_segment_area, cross, dist2, dot, is_coplanar, is_finite, len, normalize, orient,
    properly_cross, ring_basis, ring_normal, self_intersects, sub, BULGE_SEGMENT_SERIES_RADIANS,
    RING_BASIS_PARALLEL_TOLERANCE, RING_PLANE_RELATIVE_AREA_TOLERANCE,
    RING_ZERO_AREA_RELATIVE_TOLERANCE,
};
pub use area_error::{
    measure_bulged_ring_area, measure_polygon_area, signed_area, AreaError, BulgedRingArea,
};
