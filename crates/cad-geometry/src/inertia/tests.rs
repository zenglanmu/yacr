#![allow(unused_imports, unused_macros)]
use super::*;

use super::*;

const TOLERANCE: f64 = 1e-12;

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= TOLERANCE * expected.abs().max(1.0),
        "{what}: {actual} vs {expected}"
    );
}

/// A rectangle `width × height` with its lower-left corner at `(x, y)`,
/// counter-clockwise.
fn rectangle(x: f64, y: f64, width: f64, height: f64) -> Vec<[f64; 2]> {
    vec![
        [x, y],
        [x + width, y],
        [x + width, y + height],
        [x, y + height],
    ]
}

#[test]
fn a_rectangle_has_bh_cubed_over_twelve_about_its_centroid() {
    let ring = rectangle(0.0, 0.0, 3.0, 4.0);
    let raw = polygon_moments(&ring);
    assert_close(raw.area, 12.0, "area");
    // About the frame origin (the lower-left corner): ∫y² = b·h³/3.
    assert_close(raw.second_y, 3.0 * 64.0 / 3.0, "∫y² about the origin");
    assert_close(raw.second_x, 4.0 * 27.0 / 3.0, "∫x² about the origin");
    assert_close(raw.second_xy, 36.0, "∫xy about the origin");
    let inertia = raw.centroidal().expect("a real rectangle");
    assert_close(inertia.centroid[0], 1.5, "xc");
    assert_close(inertia.centroid[1], 2.0, "yc");
    // Parallel axis: 64 - 12·4 = 16 and 27 - 12·2.25 = 9.
    assert_close(inertia.inertia_x, 3.0 * 64.0 / 12.0, "Ix = bh³/12");
    assert_close(inertia.inertia_y, 4.0 * 27.0 / 12.0, "Iy = hb³/12");
    assert_close(inertia.product_xy, 0.0, "Ixy");
    assert_close(inertia.polar(), 25.0, "J = Ix + Iy");
    assert_close(inertia.gyration_x().unwrap(), (16.0f64 / 12.0).sqrt(), "kx");
    assert_close(inertia.gyration_y().unwrap(), (9.0f64 / 12.0).sqrt(), "ky");
    assert_close(
        inertia.gyration_polar().unwrap(),
        (25.0f64 / 12.0).sqrt(),
        "kz",
    );
}

#[test]
fn a_right_triangle_has_its_closed_form_moments() {
    // Legs b along x and h along y from the origin; counter-clockwise.
    let (b, h) = (3.0, 4.0);
    let ring = vec![[0.0, 0.0], [b, 0.0], [0.0, h]];
    let raw = polygon_moments(&ring);
    assert_close(raw.area, b * h / 2.0, "area");
    assert_close(raw.first_x, b * b * h / 6.0, "∫x");
    assert_close(raw.first_y, b * h * h / 6.0, "∫y");
    assert_close(raw.second_x, h * b.powi(3) / 12.0, "∫x²");
    assert_close(raw.second_y, b * h.powi(3) / 12.0, "∫y²");
    assert_close(raw.second_xy, b * b * h * h / 24.0, "∫xy");
    let inertia = raw.centroidal().unwrap();
    assert_close(inertia.centroid[0], b / 3.0, "xc");
    assert_close(inertia.centroid[1], h / 3.0, "yc");
    assert_close(inertia.inertia_x, b * h.powi(3) / 36.0, "Ix = bh³/36");
    assert_close(inertia.inertia_y, h * b.powi(3) / 36.0, "Iy = hb³/36");
    // Ixy − A·xc·yc = b²h²/24 − (bh/2)(b/3)(h/3) = −b²h²/72.
    assert_close(inertia.product_xy, -b * b * h * h / 72.0, "Ixy = −b²h²/72");
}

#[test]
fn a_translated_rectangle_shifts_only_the_origin_moments() {
    let base = polygon_moments(&rectangle(0.0, 0.0, 3.0, 4.0));
    let moved = polygon_moments(&rectangle(7.0, -3.0, 3.0, 4.0));
    let (dx, dy) = (7.0, -3.0);
    assert_close(moved.area, base.area, "area is translation invariant");
    assert_close(moved.first_x, base.first_x + dx * base.area, "∫x");
    assert_close(moved.first_y, base.first_y + dy * base.area, "∫y");
    // Parallel axis on every second moment: I(+d) = I + 2d·S + A·d².
    assert_close(
        moved.second_x,
        base.second_x + 2.0 * dx * base.first_x + dx * dx * base.area,
        "∫x²",
    );
    assert_close(
        moved.second_y,
        base.second_y + 2.0 * dy * base.first_y + dy * dy * base.area,
        "∫y²",
    );
    assert_close(
        moved.second_xy,
        base.second_xy + dx * base.first_y + dy * base.first_x + dx * dy * base.area,
        "∫xy",
    );
    let a = base.centroidal().unwrap();
    let b = moved.centroidal().unwrap();
    assert_close(b.centroid[0], a.centroid[0] + dx, "centroid x");
    assert_close(b.centroid[1], a.centroid[1] + dy, "centroid y");
    assert_close(b.inertia_x, a.inertia_x, "centroidal Ix");
    assert_close(b.inertia_y, a.inertia_y, "centroidal Iy");
    assert_close(b.product_xy, a.product_xy, "centroidal Ixy");
}

#[test]
fn a_clockwise_ring_normalises_to_the_same_geometric_moments() {
    let mut reversed = rectangle(0.0, 0.0, 3.0, 4.0);
    reversed.reverse();
    let raw = polygon_moments(&reversed);
    assert!(raw.area < 0.0, "a clockwise ring has negative signed area");
    let normalised = raw.with_positive_area();
    let ccw = polygon_moments(&rectangle(0.0, 0.0, 3.0, 4.0));
    assert_close(normalised.area, ccw.area, "area");
    assert_close(normalised.second_y, ccw.second_y, "∫y²");
    assert_close(normalised.second_xy, ccw.second_xy, "∫xy");
    let a = normalised.centroidal().unwrap();
    assert_close(a.centroid[0], 1.5, "xc");
    assert_close(a.inertia_x, 16.0, "Ix");
}

#[test]
fn a_circle_written_as_four_quarter_arcs_has_pi_r4_over_4() {
    // The four vertices of a radius-1 circle with a quarter-arc bulge per
    // edge: each segment is a quarter disc, so the exact answer is
    // A = π, ∫x² = ∫y² = π/4 and ∫xy = 0 about the centre.
    let r: f64 = 1.0;
    let ring = vec![[r, 0.0], [0.0, r], [-r, 0.0], [0.0, -r]];
    let bulges = vec![std::f64::consts::FRAC_PI_8.tan(); 4];
    let moments = bulged_ring_moments(&ring, &bulges).expect("four exact quarter arcs");
    let pi = std::f64::consts::PI;
    assert_close(moments.area, pi * r * r, "area");
    assert_close(moments.first_x, 0.0, "∫x");
    assert_close(moments.first_y, 0.0, "∫y");
    assert_close(moments.second_x, pi * r.powi(4) / 4.0, "∫x² = πr⁴/4");
    assert_close(moments.second_y, pi * r.powi(4) / 4.0, "∫y² = πr⁴/4");
    assert_close(moments.second_xy, 0.0, "∫xy");
    let inertia = moments.centroidal().unwrap();
    assert_close(inertia.inertia_x, pi / 4.0, "centroidal Ix");
    assert_close(inertia.gyration_x().unwrap(), 0.5, "kx = r/2");
}

#[test]
fn a_circle_written_as_many_equal_arcs_is_exact_on_both_series_branches() {
    // A regular N-gon whose every edge carries the matching bulge is exactly
    // the circle, so its moments must be πr⁴/4 whatever N is. N = 180 puts
    // the half-angle (π/180 ≈ 1.7e-2) above the second-moment series cutover;
    // N = 360 puts it below (π/360 ≈ 8.7e-3), i.e. the shallow-cap branch.
    let pi = std::f64::consts::PI;
    for sides in [180_usize, 360] {
        let r: f64 = 2.0;
        let ring: Vec<[f64; 2]> = (0..sides)
            .map(|index| {
                let angle = std::f64::consts::TAU * index as f64 / sides as f64;
                [r * angle.cos(), r * angle.sin()]
            })
            .collect();
        let bulges = vec![(std::f64::consts::TAU / sides as f64 / 4.0).tan(); sides];
        let moments =
            bulged_ring_moments(&ring, &bulges).unwrap_or_else(|| panic!("{sides} exact arcs"));
        assert_close(moments.area, pi * r * r, &format!("{sides} area"));
        assert_close(
            moments.second_x,
            pi * r.powi(4) / 4.0,
            &format!("{sides} x"),
        );
        assert_close(
            moments.second_y,
            pi * r.powi(4) / 4.0,
            &format!("{sides} y"),
        );
        assert_close(moments.second_xy, 0.0, &format!("{sides} xy"));
        let inertia = moments.centroidal().expect("a disc");
        assert_close(
            inertia.inertia_x,
            pi * r.powi(4) / 4.0,
            &format!("{sides} Ix"),
        );
        assert_close(
            inertia.gyration_x().unwrap(),
            r / 2.0,
            &format!("{sides} kx"),
        );
    }
}

#[test]
fn a_semicircular_cap_adds_the_exact_segment_moments() {
    // The 3x4 rectangle with its bottom edge replaced by a semicircular cap
    // bowing outwards (bulge +1), i.e. the exact `MASSPROP` bulged fixture.
    let (b, h, r) = (3.0, 4.0, 1.5);
    let ring = vec![[0.0, 0.0], [b, 0.0], [b, h], [0.0, h]];
    let moments = bulged_ring_moments(&ring, &[1.0, 0.0, 0.0, 0.0]).expect("one semicircular cap");
    let pi = std::f64::consts::PI;
    let cap = pi * r * r / 2.0;
    // ∫y²: the rectangle's own 3·4³/3 = 64 plus the half disc's πr⁴/8 about
    // its diameter y = 0 (y² is even, so the side does not matter).
    let expected_second_y = b * h.powi(3) / 3.0 + pi * r.powi(4) / 8.0;
    // ∫x²: the rectangle's 4·3³/3 = 36 plus the half disc's own πr⁴/8 about
    // its centroidal axis plus cap·(r)² for the half disc's centre at x = r.
    let expected_second_x = h * b.powi(3) / 3.0 + pi * r.powi(4) / 8.0 + cap * r * r;
    // ∫xy: the rectangle's 36 plus x·y over the half disc. The half disc is
    // symmetric about x = r, so only r·∫y survives, and its centroid is
    // y = −4r/3π below the diameter.
    let expected_second_xy = (b * b / 2.0) * (h * h / 2.0) + r * cap * (-4.0 * r / (3.0 * pi));
    assert_close(moments.area, b * h + cap, "area");
    assert_close(moments.second_y, expected_second_y, "∫y²");
    assert_close(moments.second_x, expected_second_x, "∫x²");
    assert_close(moments.second_xy, expected_second_xy, "∫xy");
    // The cap pulls the centroid below the rectangle's own y = 2.
    let inertia = moments.centroidal().unwrap();
    assert_close(inertia.centroid[0], r, "xc");
    let expected_y = (b * h * h / 2.0 + cap * (-4.0 * r / (3.0 * pi))) / (b * h + cap);
    assert_close(inertia.centroid[1], expected_y, "yc");
    assert_close(
        inertia.inertia_x,
        expected_second_y - (b * h + cap) * expected_y * expected_y,
        "Ix about the centroid",
    );
}

#[test]
fn a_reexpressed_ring_matches_a_direct_integration() {
    // The 3x4 rectangle whose own plane frame starts at the world point
    // (1, 2), so `ring` holds its local coordinates.
    let ring = rectangle(0.0, 0.0, 3.0, 4.0);
    let from = WorkPlane {
        origin: Point3 {
            x: 1.0,
            y: 2.0,
            z: 0.0,
        },
        u: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        v: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
    };
    // A quarter-turn about +Z with a different origin: x' = y, y' = −x.
    let to = WorkPlane {
        origin: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        u: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        v: Point3 {
            x: -1.0,
            y: 0.0,
            z: 0.0,
        },
    };
    let source = polygon_moments(&ring);
    let moved = reexpress(source, from, to).expect("orthonormal coplanar frames");
    // The same rectangle, integrated directly in the target frame: local
    // (X, Y) is the world point (1 + X, 2 + Y), whose target coordinates are
    // (y, −x).
    let direct: Vec<[f64; 2]> = ring
        .iter()
        .map(|point| [2.0 + point[1], -1.0 - point[0]])
        .collect();
    let expected = polygon_moments(&direct);
    assert_close(moved.area, expected.area, "area");
    assert_close(moved.first_x, expected.first_x, "∫x");
    assert_close(moved.first_y, expected.first_y, "∫y");
    assert_close(moved.second_x, expected.second_x, "∫x²");
    assert_close(moved.second_y, expected.second_y, "∫y²");
    assert_close(moved.second_xy, expected.second_xy, "∫xy");
    let a = moved.centroidal().unwrap();
    let b = expected.centroidal().unwrap();
    assert_close(a.centroid[0], b.centroid[0], "xc");
    assert_close(a.centroid[1], b.centroid[1], "yc");
    assert_close(a.inertia_x, b.inertia_x, "Ix");
    assert_close(a.inertia_y, b.inertia_y, "Iy");
    assert_close(a.product_xy, b.product_xy, "Ixy");
}

#[test]
fn a_reexpression_across_a_flipped_normal_keeps_the_geometric_moments() {
    let ring = rectangle(0.0, 0.0, 3.0, 4.0);
    let from = WorkPlane {
        origin: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        u: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        v: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
    };
    // The same basis with `v` mirrored: u × v is now −Z, so the map includes
    // a reflection and the signed moments change sign.
    let mirrored = WorkPlane {
        origin: from.origin,
        u: from.u,
        v: Point3 {
            x: 0.0,
            y: -1.0,
            z: 0.0,
        },
    };
    let source = polygon_moments(&ring);
    let flipped = reexpress(source, from, mirrored).expect("a reflection is still |det| = 1");
    assert!(flipped.area < 0.0, "the reflection flips the signed area");
    let inertia = flipped
        .with_positive_area()
        .centroidal()
        .expect("still a real region");
    assert_close(inertia.area, 12.0, "area");
    assert_close(inertia.inertia_x, 16.0, "Ix");
    assert_close(inertia.inertia_y, 9.0, "Iy");
    assert_close(inertia.product_xy, 0.0, "Ixy");
    // A non-coplanar/orthonormality violation is refused, never guessed.
    let skew = WorkPlane {
        origin: from.origin,
        u: Point3 {
            x: 0.6,
            y: 0.8,
            z: 0.0,
        },
        v: Point3 {
            x: 0.8,
            y: 0.6,
            z: 0.0,
        },
    };
    assert!(reexpress(source, from, skew).is_none(), "{skew:?}");
}

#[test]
fn a_rotated_rectangle_has_the_expected_product_and_principal_angle() {
    // The 3x4 rectangle rotated by +45° about its own centre. Its body-frame
    // moments are ∫ξ² = 9 and ∫η² = 16, so the rotated ones are
    // Ix = Iy = (9+16)/2 and Ixy = (9−16)·sin(90°)/2 = −3.5.
    let theta = std::f64::consts::FRAC_PI_4;
    let (b, h) = (3.0, 4.0);
    let (cos, sin) = (theta.cos(), theta.sin());
    let corners = [
        [-b / 2.0, -h / 2.0],
        [b / 2.0, -h / 2.0],
        [b / 2.0, h / 2.0],
        [-b / 2.0, h / 2.0],
    ];
    let ring: Vec<[f64; 2]> = corners
        .iter()
        .map(|point| {
            [
                point[0] * cos - point[1] * sin,
                point[0] * sin + point[1] * cos,
            ]
        })
        .collect();
    let inertia = polygon_moments(&ring)
        .centroidal()
        .expect("the rotated rectangle");
    assert_close(inertia.centroid[0], 0.0, "xc");
    assert_close(inertia.centroid[1], 0.0, "yc");
    assert_close(inertia.inertia_x, 12.5, "Ix");
    assert_close(inertia.inertia_y, 12.5, "Iy");
    assert_close(inertia.product_xy, -3.5, "Ixy");
    let principal = inertia.principal().expect("finite tensor");
    assert_close(principal.major, 16.0, "the larger principal moment");
    assert_close(principal.minor, 9.0, "the smaller principal moment");
    assert_close(principal.major + principal.minor, 25.0, "J is invariant");
    // The principal axis of the larger moment is a quarter turn from the long
    // side, i.e. along +45° for a rectangle rotated by +45°.
    assert_close(principal.angle.to_degrees(), 45.0, "principal angle");
    assert_close(
        principal.major_axis[0],
        std::f64::consts::FRAC_1_SQRT_2,
        "axis x",
    );
    assert_close(
        principal.major_axis[1],
        std::f64::consts::FRAC_1_SQRT_2,
        "axis y",
    );
    let minor_axis = principal.minor_axis();
    assert_close(
        minor_axis[0],
        -std::f64::consts::FRAC_1_SQRT_2,
        "minor axis x",
    );
    assert_close(
        minor_axis[1],
        std::f64::consts::FRAC_1_SQRT_2,
        "minor axis y",
    );
}

#[test]
fn the_axis_aligned_principal_axes_are_the_frame_axes() {
    let inertia = polygon_moments(&rectangle(0.0, 0.0, 3.0, 4.0))
        .centroidal()
        .unwrap();
    let principal = inertia.principal().unwrap();
    assert_close(principal.major, 16.0, "major = Ix");
    assert_close(principal.minor, 9.0, "minor = Iy");
    assert_close(principal.angle, 0.0, "the major axis is +x");
    // A square is isotropic: both principal moments coincide and the polar
    // moment is the invariant that still discriminates it.
    let square = polygon_moments(&rectangle(0.0, 0.0, 2.0, 2.0))
        .centroidal()
        .unwrap();
    let square_principal = square.principal().unwrap();
    assert_close(square_principal.major, square_principal.minor, "square");
    assert_close(square.polar(), 8.0 / 3.0, "square polar moment");
}

#[test]
fn a_degenerate_ring_is_refused_instead_of_guessed() {
    // Fewer than three vertices, a bulge count mismatch, a zero-length chord
    // and a non-finite coordinate are all refusals.
    assert!(bulged_ring_moments(&[[0.0, 0.0], [1.0, 0.0]], &[0.0, 0.0]).is_none());
    assert!(bulged_ring_moments(&rectangle(0.0, 0.0, 1.0, 1.0), &[0.0; 3]).is_none());
    assert!(bulged_ring_moments(&[[0.0, 0.0], [0.0, 0.0], [1.0, 1.0]], &[1.0, 0.0, 0.0]).is_none());
    assert!(
        bulged_ring_moments(&[[0.0, 0.0], [f64::INFINITY, 0.0], [1.0, 1.0]], &[0.0; 3]).is_none()
    );
    // A zero-area ring has no centroid, so no inertia can be shifted onto it.
    let collinear = polygon_moments(&[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]]);
    assert!(collinear.centroid().is_none());
    assert!(collinear.centroidal().is_none());
}

#[test]
fn a_non_positive_semidefinite_tensor_is_reported_invalid() {
    let valid = polygon_moments(&rectangle(0.0, 0.0, 3.0, 4.0))
        .centroidal()
        .unwrap();
    assert!(valid.is_finite_and_valid());
    // A product of inertia larger than sqrt(Ix·Iy) cannot come from a region.
    let impossible = PlanarInertia {
        product_xy: 100.0,
        ..valid
    };
    assert!(!impossible.is_finite_and_valid());
    let nan = PlanarInertia {
        inertia_x: f64::NAN,
        ..valid
    };
    assert!(!nan.is_finite_and_valid());
}
