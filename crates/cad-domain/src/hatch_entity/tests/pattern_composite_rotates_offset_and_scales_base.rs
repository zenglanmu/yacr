#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pattern_composite_rotates_offset_and_scales_base() {
    let pattern = HatchPattern {
        name: "USER".into(),
        angle: std::f64::consts::FRAC_PI_2,
        scale: 2.0,
        double: false,
        lines: vec![HatchPatternLine {
            angle: 0.0,
            base_x: 1.0,
            base_y: 0.0,
            offset_x: 0.0,
            offset_y: 1.0,
            dashes: vec![0.5],
        }],
    };
    let families = pattern.families();
    assert_eq!(families.len(), 1);
    let family = &families[0];
    // Base: scale 2 then rotate +90 degrees: (1,0) -> (2,0) -> (0,2).
    assert!((family.base[0] - 0.0).abs() < 1e-12, "{:?}", family.base);
    assert!((family.base[1] - 2.0).abs() < 1e-12, "{:?}", family.base);
    // Offset: (0,1) -> (0,2) -> (-2,0); perpendicular to the line direction.
    assert!(
        (family.offset[0] + 2.0).abs() < 1e-12,
        "{:?}",
        family.offset
    );
    assert!(
        (family.offset[1] - 0.0).abs() < 1e-12,
        "{:?}",
        family.offset
    );
    assert!(
        (family.angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12,
        "{}",
        family.angle
    );
    assert!((family.dashes[0] - 1.0).abs() < 1e-12);
}
/// The hatch-level similarity `scale * (x + iy) * exp(i * angle)`, written here
/// as plain complex multiplication so the expectation does not reuse
/// [`HatchPattern::families`]'s own expression.
pub(crate) fn hatch_similarity(scale: f64, angle: f64, x: f64, y: f64) -> [f64; 2] {
    let (sin, cos) = angle.sin_cos();
    [scale * (cos * x - sin * y), scale * (sin * x + cos * y)]
}
#[test]
pub(crate) fn pattern_families_are_the_similarity_transform_of_the_raw_rows() {
    // A non-axis-aligned hatch angle so a rotation-sign or rotation-direction
    // error cannot cancel, and rows that carry both a base and an offset so the
    // comparison is not fixed by a single degree of freedom.
    let hatch_angle = std::f64::consts::FRAC_PI_6; // 30 degrees
    let scale = 1.5;
    let rows = [
        HatchPatternLine {
            angle: std::f64::consts::FRAC_PI_4,
            base_x: 2.0,
            base_y: -1.0,
            offset_x: 1.0,
            offset_y: 3.0,
            dashes: vec![2.0, -1.0],
        },
        HatchPatternLine {
            angle: -1.0,
            base_x: 0.5,
            base_y: 4.0,
            offset_x: -2.0,
            offset_y: 0.5,
            dashes: Vec::new(),
        },
    ];
    let pattern = HatchPattern {
        name: "ARBITRARY".into(),
        angle: hatch_angle,
        scale,
        double: false,
        lines: rows.to_vec(),
    };
    let families = pattern.families();
    assert_eq!(families.len(), rows.len(), "one family per raw row");

    for (row, family) in rows.iter().zip(&families) {
        // The line direction is the raw row angle turned by the hatch angle.
        let want_angle = row.angle + hatch_angle;
        assert!(
            (family.angle - want_angle).abs() < 1e-12,
            "{:?}: angle {} != raw {} + hatch {}",
            row,
            family.angle,
            row.angle,
            hatch_angle
        );
        // Dashes are pattern-space lengths, so only the scale applies.
        assert_eq!(family.dashes.len(), row.dashes.len());
        for (got, dash) in family.dashes.iter().zip(&row.dashes) {
            assert!(
                (got - dash * scale).abs() < 1e-12,
                "{:?}: dash {got} != raw {dash} * {scale}",
                row
            );
        }
        // Line `k` of a family is `base + k * offset`. The raw row defines the
        // same lines in pattern space, so the similarity transform of
        // `raw_base + k * raw_offset` must be exactly `base + k * offset`:
        // `k = 0` pins the base, `k = 1` pins the offset, and the remaining
        // samples pin the direction. Comparing transformed *points* keeps the
        // expectation independent of how `families()` splits base and offset
        // (and would fail if it applied the similarity twice).
        for k in -2..=2 {
            let raw = [
                row.base_x + row.offset_x * k as f64,
                row.base_y + row.offset_y * k as f64,
            ];
            let want = hatch_similarity(scale, hatch_angle, raw[0], raw[1]);
            let got = [
                family.base[0] + family.offset[0] * k as f64,
                family.base[1] + family.offset[1] * k as f64,
            ];
            assert!(
                (got[0] - want[0]).abs() < 1e-12 && (got[1] - want[1]).abs() < 1e-12,
                "{:?}: line {k} point {got:?} != similarity transform {want:?}",
                row
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Transforms (ADR E).
// ---------------------------------------------------------------------------
pub(crate) fn first_boundary_point(hatch: &HatchGeometry) -> Point3 {
    match &hatch.display()[0] {
        SemanticGeometry::Polyline { points, .. } => points[0],
        other => panic!("expected boundary polyline, got {other:?}"),
    }
}
#[test]
pub(crate) fn transform_translates_loops_plane_seeds_and_rebuilds_display() {
    let mut hatch = build(three_level(), HatchStyle::Normal, HatchFill::Solid);
    hatch.seeds.push([1.0, 2.0]);
    let moved = hatch
        .transformed(&Transform3::translation(Point3 {
            x: 5.0,
            y: -2.0,
            z: 3.0,
        }))
        .expect("translate");
    let p = first_boundary_point(&moved);
    assert!((p.x - 5.0).abs() < 1e-9, "{p:?}");
    assert!((p.y + 2.0).abs() < 1e-9, "{p:?}");
    assert!((p.z - 3.0).abs() < 1e-9, "{p:?}");
    assert!((moved.plane().elevation - 3.0).abs() < 1e-9);
    assert_eq!(moved.seeds(), &[[6.0, 0.0]]);
    // The rebuilt display covers exactly the same area.
    assert!((display_area(&moved) - 68.0).abs() < 1e-6);
}
#[test]
pub(crate) fn transform_rotates_loops_and_pattern_direction() {
    let hatch = build(three_level(), HatchStyle::Normal, pattern_fill(2.0));
    let rotated = hatch
        .transformed(&rotation_z(std::f64::consts::FRAC_PI_2))
        .expect("rotate");
    match &rotated.display()[0] {
        SemanticGeometry::Polyline { points, .. } => {
            // (10,0) -> (0,10).
            assert!((points[1].x).abs() < 1e-9, "{:?}", points[1]);
            assert!((points[1].y - 10.0).abs() < 1e-9, "{:?}", points[1]);
        }
        other => panic!("expected boundary polyline, got {other:?}"),
    }
    let HatchFill::Pattern(pattern) = rotated.fill() else {
        panic!("pattern fill expected");
    };
    assert!(
        (pattern.angle - std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "pattern angle must follow the in-plane rotation: {}",
        pattern.angle
    );
}
#[test]
pub(crate) fn transform_rotates_the_gradient_ramp_with_the_geometry() {
    // A gradient hatch starts at angle 0 (ramp along +X) and is rotated +30°
    // about Z. The ramp must follow the loops. Pre-fix this test recovered 0°
    // (the geometry turned, the ramp stayed behind); rotating by `-delta`
    // instead would recover -30° (i.e. 150° after `rem_euclid(180)`), and doing
    // nothing would recover 0°, so the 30° assertion fails both wrong signs.
    let hatch = build(
        vec![rect(0.0, 0.0, 1.0, 1.0)],
        HatchStyle::Normal,
        linear_two_color(0.0),
    );
    let before = baked_ramp_direction(gradient_mesh(&hatch));
    assert!((before - 0.0).abs() < 1.0, "unrotated ramp: {before}°");

    let rotated = hatch
        .transformed(&rotation_z(std::f64::consts::FRAC_PI_6))
        .expect("rotate");
    let HatchFill::Gradient(gradient) = rotated.fill() else {
        panic!("gradient fill expected");
    };
    let angle_raw = match gradient {
        HatchGradient::TwoColor { angle_raw, .. }
        | HatchGradient::SingleColor { angle_raw, .. } => *angle_raw,
    };
    assert!(
        (angle_raw - std::f64::consts::FRAC_PI_6).abs() < 1e-9,
        "the stored angle must follow the +30° in-plane rotation: {angle_raw}"
    );

    // ...and the bake agrees. A Z rotation keeps the hatch plane equal to world
    // XY, so the display vertices are already the plane coordinates.
    let after = baked_ramp_direction(gradient_mesh(&rotated));
    assert!(
        (after - 30.0).abs() < 1.0,
        "a +30° hatch rotation must move the baked ramp to 30°, got {after}°"
    );
}
#[test]
pub(crate) fn gradient_rotation_applies_to_both_colour_modes() {
    // `rotated` has one arm per DXF colour mode; a copy-paste slip in either
    // would leave that mode's ramp behind on a rotated hatch.
    let delta = std::f64::consts::FRAC_PI_3;
    let stops = vec![GradientStop {
        value: 0.0,
        rgb: [1, 2, 3],
    }];
    let two = HatchGradient::TwoColor {
        name: "LINEAR".into(),
        reserved: 7,
        angle_raw: 0.25,
        shift: 0.5,
        stops: stops.clone(),
    };
    let single = HatchGradient::SingleColor {
        name: "LINEAR".into(),
        reserved: 7,
        angle_raw: 0.25,
        shift: 0.5,
        tint: -0.5,
        stops,
    };

    let HatchGradient::TwoColor {
        angle_raw,
        shift,
        reserved,
        ..
    } = two.rotated(delta)
    else {
        panic!("two-colour gradient expected");
    };
    assert!((angle_raw - (0.25 + delta)).abs() < 1e-12, "{angle_raw}");
    assert_eq!(shift, 0.5);
    assert_eq!(reserved, 7);

    let HatchGradient::SingleColor {
        angle_raw,
        shift,
        reserved,
        tint,
        ..
    } = single.rotated(delta)
    else {
        panic!("single-colour gradient expected");
    };
    assert!((angle_raw - (0.25 + delta)).abs() < 1e-12, "{angle_raw}");
    assert_eq!(shift, 0.5);
    assert_eq!(reserved, 7);
    assert_eq!(tint, -0.5);
}
#[test]
pub(crate) fn transform_uniform_scale_scales_loops_and_pattern() {
    let hatch = build(three_level(), HatchStyle::Normal, pattern_fill(2.0));
    let scaled = hatch.transformed(&Transform3::scale(2.0)).expect("scale");
    match &scaled.display()[0] {
        SemanticGeometry::Polyline { points, .. } => {
            assert!((points[1].x - 20.0).abs() < 1e-9, "{:?}", points[1]);
            assert!((points[2].y - 20.0).abs() < 1e-9, "{:?}", points[2]);
        }
        other => panic!("expected boundary polyline, got {other:?}"),
    }
    let HatchFill::Pattern(pattern) = scaled.fill() else {
        panic!("pattern fill expected");
    };
    assert!((pattern.scale - 4.0).abs() < 1e-9, "{}", pattern.scale);
}
#[test]
pub(crate) fn transform_refuses_non_uniform_and_mirror() {
    let hatch = build(two_disjoint(), HatchStyle::Normal, HatchFill::Solid);
    let non_uniform = Transform3::from_basis(
        Point3 {
            x: 2.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    assert!(matches!(
        hatch.transformed(&non_uniform),
        Err(CadError::Unsupported(_))
    ));
    let mirror = Transform3::scale(-1.0);
    assert!(matches!(
        hatch.transformed(&mirror),
        Err(CadError::Unsupported(_))
    ));
}
pub(crate) fn rotation_z(angle: f64) -> Transform3 {
    let (sin, cos) = angle.sin_cos();
    Transform3::from_basis(
        Point3 {
            x: cos,
            y: sin,
            z: 0.0,
        },
        Point3 {
            x: -sin,
            y: cos,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    )
}

// ---------------------------------------------------------------------------
// Creation-path rejections (ADR A.3; the import path never rejects).
// ---------------------------------------------------------------------------
pub(crate) fn creation(loops: Vec<HatchLoop>) -> CadResult<HatchGeometry> {
    HatchGeometry::new(
        loops,
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::UserDefined,
    )
}
#[test]
pub(crate) fn creation_rejects_self_intersecting_loop() {
    let bowtie = HatchLoop::new(
        vec![[0.0, 0.0], [10.0, 10.0], [10.0, 0.0], [0.0, 10.0]],
        Vec::new(),
        HatchLoopFlags::default(),
    );
    assert!(matches!(
        creation(vec![bowtie]),
        Err(CadError::InvalidInput(_))
    ));
}
#[test]
pub(crate) fn creation_rejects_touching_and_duplicate_loops() {
    let touching = vec![rect(0.0, 0.0, 10.0, 10.0), rect(10.0, 0.0, 20.0, 10.0)];
    assert!(matches!(creation(touching), Err(CadError::InvalidInput(_))));
    let duplicate = vec![rect(0.0, 0.0, 10.0, 10.0), rect(0.0, 0.0, 10.0, 10.0)];
    assert!(matches!(
        creation(duplicate),
        Err(CadError::InvalidInput(_))
    ));
}
