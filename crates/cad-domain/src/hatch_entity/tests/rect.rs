#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> HatchLoop {
    HatchLoop::new(
        vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
        Vec::new(),
        HatchLoopFlags::default(),
    )
}
/// Three concentric rings: region 1 = 0..10 band, 2 = 2..8 band, 3 = centre.
pub(crate) fn three_level() -> Vec<HatchLoop> {
    vec![
        rect(0.0, 0.0, 10.0, 10.0),
        rect(2.0, 2.0, 8.0, 8.0),
        rect(4.0, 4.0, 6.0, 6.0),
    ]
}
/// Two disjoint outer loops.
pub(crate) fn two_disjoint() -> Vec<HatchLoop> {
    vec![rect(0.0, 0.0, 4.0, 4.0), rect(10.0, 10.0, 14.0, 14.0)]
}
pub(crate) fn pattern_fill(scale: f64) -> HatchFill {
    HatchFill::Pattern(HatchPattern {
        name: "USER".into(),
        angle: 0.0,
        scale,
        double: false,
        lines: vec![HatchPatternLine {
            angle: 0.0,
            base_x: 0.0,
            base_y: 1.0,
            offset_x: 0.0,
            offset_y: 1.0,
            dashes: Vec::new(),
        }],
    })
}
pub(crate) fn gradient_fill() -> HatchFill {
    HatchFill::Gradient(HatchGradient::TwoColor {
        name: "LINEAR".into(),
        reserved: 0,
        angle_raw: 0.0,
        shift: 0.0,
        stops: vec![
            GradientStop {
                value: 0.0,
                rgb: [255, 0, 0],
            },
            GradientStop {
                value: 1.0,
                rgb: [0, 0, 255],
            },
        ],
    })
}
pub(crate) fn build(loops: Vec<HatchLoop>, style: HatchStyle, fill: HatchFill) -> HatchGeometry {
    HatchGeometry::new(
        loops,
        HatchPlane::default(),
        style,
        fill,
        Vec::new(),
        None,
        HatchPatternType::UserDefined,
    )
    .expect("valid hatch")
}
pub(crate) fn mesh_area(geometry: &SemanticGeometry) -> f64 {
    let SemanticGeometry::Mesh(mesh) = geometry else {
        return 0.0;
    };
    mesh.triangles
        .iter()
        .map(|t| {
            let a = mesh.vertices[t[0] as usize];
            let b = mesh.vertices[t[1] as usize];
            let c = mesh.vertices[t[2] as usize];
            let ab = [b.x - a.x, b.y - a.y, b.z - a.z];
            let ac = [c.x - a.x, c.y - a.y, c.z - a.z];
            let cross = [
                ab[1] * ac[2] - ab[2] * ac[1],
                ab[2] * ac[0] - ab[0] * ac[2],
                ab[0] * ac[1] - ab[1] * ac[0],
            ];
            (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt() / 2.0
        })
        .sum()
}
pub(crate) fn display_area(hatch: &HatchGeometry) -> f64 {
    hatch.display().iter().map(mesh_area).sum()
}
/// Total length of the pattern polylines (everything after the boundary loops).
pub(crate) fn pattern_length(hatch: &HatchGeometry) -> f64 {
    let boundaries = hatch.loops().len();
    let mut total = 0.0;
    for geometry in hatch.display().iter().skip(boundaries) {
        let SemanticGeometry::Polyline { points, .. } = geometry else {
            panic!("pattern display must be polylines, got {geometry:?}");
        };
        for pair in points.windows(2) {
            let dx = pair[1].x - pair[0].x;
            let dy = pair[1].y - pair[0].y;
            total += (dx * dx + dy * dy).sqrt();
        }
    }
    total
}

// ---------------------------------------------------------------------------
// G.1: style dispatch (solid area, pattern length, gradient region).
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn text_island_loops_are_not_drawn_but_still_cut_the_fill() {
    // A hatch whose outer ring carries a text-box hole: the hole is a *fill*
    // island (DXF group 92 bits 8/128), not boundary geometry the author drew,
    // so the display must not draw its rectangle (ADR 0018 §B.7). The loop
    // itself stays: the fill parity and the export both need it.
    let mut loops = vec![rect(0.0, 0.0, 10.0, 10.0)];
    let hole = rect(4.0, 4.0, 6.0, 6.0);
    loops.push(HatchLoop::new(
        hole.points,
        Vec::new(),
        HatchLoopFlags(HatchLoopFlags::TEXTBOX),
    ));
    let hatch = build(loops, HatchStyle::Normal, HatchFill::Solid);

    // Two loops, one drawn boundary: only the outer rectangle.
    assert_eq!(hatch.loops().len(), 2);
    let boundaries = hatch
        .display()
        .iter()
        .filter(|child| matches!(child, SemanticGeometry::Polyline { .. }))
        .count();
    assert_eq!(boundaries, 1, "{:?}", hatch.display());
    // The hole still punches the fill: 100 - 4 = 96.
    let area = display_area(&hatch);
    assert!((area - 96.0).abs() < 1e-6, "{area}");
}
#[test]
pub(crate) fn solid_style_areas_on_three_concentric_loops() {
    // Regions: 1 = 64, 2 = 32, 3 = 4.
    let cases = [
        (HatchStyle::Normal, 68.0),  // {1,3}
        (HatchStyle::Outer, 64.0),   // {1}
        (HatchStyle::Ignore, 100.0), // {1,2,3}
    ];
    for (style, expected) in cases {
        let hatch = build(three_level(), style, HatchFill::Solid);
        let area = display_area(&hatch);
        assert!(
            (area - expected).abs() < 1e-6,
            "{style:?}: expected {expected}, got {area}"
        );
        // Every boundary loop is still in the display (snap/pick parity).
        assert_eq!(
            hatch.display().len(),
            hatch.loops().len() + 1,
            "{style:?}: boundary loops plus one fill mesh"
        );
    }
}
#[test]
pub(crate) fn solid_style_areas_on_two_disjoint_outer_loops() {
    // Two outer rings are depth 1, so every style fills both (16 + 16).
    for style in [HatchStyle::Normal, HatchStyle::Outer, HatchStyle::Ignore] {
        let hatch = build(two_disjoint(), style, HatchFill::Solid);
        let area = display_area(&hatch);
        assert!(
            (area - 32.0).abs() < 1e-6,
            "{style:?}: expected 32, got {area}"
        );
    }
}
#[test]
pub(crate) fn pattern_line_length_per_style() {
    // The raw base point (y = 1) is scaled with the pattern (scale 2), so the
    // horizontal families land at y = 0, 2, 4, 6, 8 (spacing 2). Rows inside
    // the 2..8 hole band keep only the outer stubs.
    let cases = [
        (HatchStyle::Normal, 34.0), // 10+4+6+4+10
        (HatchStyle::Outer, 32.0),  // 10+4+4+4+10
        (HatchStyle::Ignore, 50.0), // 10*5
    ];
    for (style, expected) in cases {
        let hatch = build(three_level(), style, pattern_fill(2.0));
        let length = pattern_length(&hatch);
        assert!(
            (length - expected).abs() < 1e-6,
            "{style:?}: expected {expected} line length, got {length}"
        );
    }
}
#[test]
pub(crate) fn gradient_bake_region_per_style() {
    let cases = [
        (HatchStyle::Normal, 68.0),
        (HatchStyle::Outer, 64.0),
        (HatchStyle::Ignore, 100.0),
    ];
    for (style, expected) in cases {
        let hatch = build(three_level(), style, gradient_fill());
        let area = display_area(&hatch);
        assert!(
            (area - expected).abs() < 1e-6,
            "{style:?}: expected gradient region {expected}, got {area}"
        );
        let mesh = hatch
            .display()
            .iter()
            .find_map(|g| match g {
                SemanticGeometry::Mesh(mesh) => Some(mesh),
                _ => None,
            })
            .expect("gradient mesh");
        assert_eq!(
            mesh.colors.len(),
            mesh.vertices.len(),
            "{style:?}: every vertex is baked"
        );
    }
}
/// A horizontal user pattern whose rows (`y = 0.5 + k`) never coincide with a
/// loop edge, so the expected lengths do not depend on the half-open crossing
/// rule at a boundary row.
pub(crate) fn interior_pattern_fill() -> HatchFill {
    HatchFill::Pattern(HatchPattern {
        name: "USER".into(),
        angle: 0.0,
        scale: 1.0,
        double: false,
        lines: vec![HatchPatternLine {
            angle: 0.0,
            base_x: 0.0,
            base_y: 0.5,
            offset_x: 0.0,
            offset_y: 1.0,
            dashes: Vec::new(),
        }],
    })
}
#[test]
pub(crate) fn pattern_and_gradient_styles_on_two_disjoint_outer_loops() {
    // The solid case is covered above; the style filter also feeds the pattern
    // and gradient regions, so the disjoint configuration is exercised for
    // those fills too. Both loops are depth 1 (two 4x4 squares), so every style
    // keeps both and no clipping difference is expected.
    for style in [HatchStyle::Normal, HatchStyle::Outer, HatchStyle::Ignore] {
        let hatch = build(two_disjoint(), style, interior_pattern_fill());
        // Four rows per square (y = 0.5/1.5/2.5/3.5 and 10.5/11.5/12.5/13.5),
        // each 4 long: 2 squares * 4 rows * 4 = 32.
        let length = pattern_length(&hatch);
        assert!(
            (length - 32.0).abs() < 1e-6,
            "{style:?}: expected 32 pattern length, got {length}"
        );

        let hatch = build(two_disjoint(), style, gradient_fill());
        let area = display_area(&hatch);
        assert!(
            (area - 32.0).abs() < 1e-6,
            "{style:?}: expected gradient region 32, got {area}"
        );
        let mesh = hatch
            .display()
            .iter()
            .find_map(|g| match g {
                SemanticGeometry::Mesh(mesh) => Some(mesh),
                _ => None,
            })
            .expect("gradient mesh");
        assert_eq!(
            mesh.colors.len(),
            mesh.vertices.len(),
            "{style:?}: every gradient vertex is baked"
        );
    }
}

// ---------------------------------------------------------------------------
// Gradient angle unit (DXF group 460) and the baked ramp direction.
// ---------------------------------------------------------------------------
/// A LINEAR two-colour gradient at `angle` radians: red at stop 0, blue at 1.
pub(crate) fn linear_two_color(angle: f64) -> HatchFill {
    HatchFill::Gradient(HatchGradient::TwoColor {
        name: "LINEAR".into(),
        reserved: 0,
        angle_raw: angle,
        shift: 0.0,
        stops: vec![
            GradientStop {
                value: 0.0,
                rgb: [255, 0, 0],
            },
            GradientStop {
                value: 1.0,
                rgb: [0, 0, 255],
            },
        ],
    })
}
/// The baked gradient mesh a hatch's display carries.
pub(crate) fn gradient_mesh(hatch: &HatchGeometry) -> &Mesh {
    hatch
        .display()
        .iter()
        .find_map(|geometry| match geometry {
            SemanticGeometry::Mesh(mesh) => Some(mesh),
            _ => None,
        })
        .expect("gradient mesh")
}
/// Recover the baked linear ramp direction (degrees in `0..180`) from the
/// per-vertex colours instead of comparing pixels.
///
/// Stop 0 is pure red and stop 1 pure blue, so the ramp parameter is
/// `t = 1 - red/255`, and a linear ramp makes it affine in the hatch plane:
/// `t = a + u*x + v*y`, with `atan2(v, u)` the ramp direction (the positive
/// projection scale cancels out of the angle). `mesh` must be expressed in the
/// hatch plane's own coordinates.
pub(crate) fn baked_ramp_direction(mesh: &Mesh) -> f64 {
    assert_eq!(
        mesh.colors.len(),
        mesh.vertices.len(),
        "every vertex must be baked"
    );
    let samples: Vec<([f64; 2], f64)> = mesh
        .vertices
        .iter()
        .zip(&mesh.colors)
        .map(|(p, color)| ([p.x, p.y], 1.0 - color[0] as f64 / 255.0))
        .collect();
    let count = samples.len() as f64;
    let mean_x = samples.iter().map(|(p, _)| p[0]).sum::<f64>() / count;
    let mean_y = samples.iter().map(|(p, _)| p[1]).sum::<f64>() / count;
    let mean_t = samples.iter().map(|(_, t)| *t).sum::<f64>() / count;
    let (mut sxx, mut syy, mut sxy, mut sxt, mut syt) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for ([x, y], t) in &samples {
        let (dx, dy, dt) = (x - mean_x, y - mean_y, t - mean_t);
        sxx += dx * dx;
        syy += dy * dy;
        sxy += dx * dy;
        sxt += dx * dt;
        syt += dy * dt;
    }
    let determinant = sxx * syy - sxy * sxy;
    assert!(
        determinant > 1e-12,
        "the fill must span two dimensions to recover a direction"
    );
    let u = (sxt * syy - syt * sxy) / determinant;
    let v = (syt * sxx - sxt * sxy) / determinant;
    v.atan2(u).to_degrees().rem_euclid(180.0)
}
#[test]
pub(crate) fn gradient_angle_is_stored_in_radians_not_degrees() {
    // Group 460 is the gradient angle **in radians** (acadrust's field doc and
    // the DXF reference). A hatch storing 30 degrees as `FRAC_PI_6` must bake a
    // ramp whose direction is 30 degrees; reading the same number as degrees
    // would put the ramp at ~0.52 degrees instead, so this pins the unit.
    let hatch = build(
        vec![rect(0.0, 0.0, 1.0, 1.0)],
        HatchStyle::Normal,
        linear_two_color(std::f64::consts::FRAC_PI_6),
    );
    let direction = baked_ramp_direction(gradient_mesh(&hatch));
    assert!(
        (direction - 30.0).abs() < 1.0,
        "a stored FRAC_PI_6 must bake a 30 degree ramp, got {direction} degrees"
    );
}

// ---------------------------------------------------------------------------
// Pattern definition composite (ADR U-1/U-7 fix).
// ---------------------------------------------------------------------------
