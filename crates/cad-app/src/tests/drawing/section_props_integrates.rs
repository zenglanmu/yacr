
fn bulged_circle(cx: f64, cy: f64, radius: f64, external: bool) -> HatchLoop {
    let k = radius / 2.0f64.sqrt();
    let mut flags = HatchLoopFlags::POLYLINE;
    if external {
        flags |= HatchLoopFlags::EXTERNAL;
    }
    HatchLoop::new(
        vec![
            [cx - k, cy - k],
            [cx + k, cy - k],
            [cx + k, cy + k],
            [cx - k, cy + k],
        ],
        vec![std::f64::consts::FRAC_PI_8.tan(); 4],
        HatchLoopFlags(flags),
    )
}

#[test]
fn section_props_integrates_an_arc_bounded_hatch_exactly() {
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![bulged_circle(0.0, 0.0, 5.0, true)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=78.539816",
        "Sx=98.174770",
        "Sy=98.174770",
        "S1=98.174770",
        "S2=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
        "Z1=166.666667",
        "Z2=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a circle made of exact arcs has exact S/Z: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("arc-bounded hatch"),
        "{}",
        exact.message
    );
}

#[test]
fn section_props_integrates_an_arc_hole_exactly() {
    let square = |min: f64, max: f64, external: bool| {
        let mut flags = HatchLoopFlags::POLYLINE;
        if external {
            flags |= HatchLoopFlags::EXTERNAL;
        }
        HatchLoop::new(
            vec![[min, min], [max, min], [max, max], [min, max]],
            vec![0.0; 4],
            HatchLoopFlags(flags),
        )
    };
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![square(0.0, 10.0, true), bulged_circle(5.0, 5.0, 2.0, false)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=87.433629",
        "Ix=820.766963",
        "Sx=164.153393",
        "Sy=164.153393",
        "Zx=239.333333",
        "Zy=239.333333",
        "Z1=239.333333",
        "Z2=239.333333",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the square-with-round-hole S/Z is exact: {}",
        summary.message
    );
}

#[test]
fn section_props_unifies_a_conic_and_an_arc_hatch_exactly() {
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![bulged_circle(20.0, 0.0, 5.0, true)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let (mut app, mut session) = app_with(vec![
        circle(10, 5.0),
        ent(20, SemanticGeometry::Hatch(Box::new(hatch)), 20),
    ]);
    session.selection.replace(vec![
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(10),
            instance: InstancePath::default(),
            sub_element: None,
        },
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(20),
            instance: InstancePath::default(),
            sub_element: None,
        },
    ]);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=157.079633",
        "centroid=(10.000000, 0.000000)",
        "Sx=196.349541",
        "Sy=1112.647398",
        "Zx=333.333333",
        "Zy=1570.796327",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the mixed conic/arc selection is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("conic and arc-boundary regions"),
        "{}",
        exact.message
    );
}

fn full_ellipse_loop(center: [f64; 2], major: [f64; 2], ratio: f64, external: bool) -> HatchLoop {
    let major_len = major[0].hypot(major[1]);
    let u = [major[0] / major_len, major[1] / major_len];
    let minor = [-u[1] * major_len * ratio, u[0] * major_len * ratio];
    let points: Vec<[f64; 2]> = (0..64)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / 64.0;
            [
                center[0] + u[0] * major_len * angle.cos() + minor[0] * angle.sin(),
                center[1] + u[1] * major_len * angle.cos() + minor[1] * angle.sin(),
            ]
        })
        .collect();
    let bulges = vec![0.0; points.len()];
    let mut flags = HatchLoopFlags::POLYLINE;
    if external {
        flags |= HatchLoopFlags::EXTERNAL;
    }
    let mut loop_ = HatchLoop::new(points, bulges, HatchLoopFlags(flags));
    loop_.source_edges = Some(vec![BoundaryEdge::EllipticArc {
        center,
        major_axis: major,
        ratio,
        start_angle: 0.0,
        end_angle: std::f64::consts::TAU,
        ccw: true,
    }]);
    loop_
}

fn full_ellipse_hatch(center: [f64; 2], major: [f64; 2], ratio: f64) -> HatchGeometry {
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![full_ellipse_loop(center, major, ratio, true)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    hatch
}

#[test]
fn section_props_integrates_a_sampled_ellipse_hatch_exactly() {
    let hatch = full_ellipse_hatch([0.0, 0.0], [5.0, 0.0], 0.4);
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=31.415927",
        "Ix=31.415927",
        "Iy=196.349541",
        "Sx=15.707963",
        "Sy=39.269908",
        "S1=39.269908",
        "S2=15.707963",
        "Zx=26.666667",
        "Zy=66.666667",
        "Z1=66.666667",
        "Z2=26.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a full-ellipse hatch is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("arc-bounded hatch"),
        "{}",
        exact.message
    );
}

#[test]
fn section_props_integrates_a_sampled_ellipse_hole_exactly() {
    let square = |min: f64, max: f64, external: bool| {
        let mut flags = HatchLoopFlags::POLYLINE;
        if external {
            flags |= HatchLoopFlags::EXTERNAL;
        }
        HatchLoop::new(
            vec![[min, min], [max, min], [max, max], [min, max]],
            vec![0.0; 4],
            HatchLoopFlags(flags),
        )
    };
    let loops = vec![
        square(0.0, 10.0, true),
        full_ellipse_loop([5.0, 5.0], [2.0, 0.0], 0.5, false),
    ];
    let (hatch, reasons) = HatchGeometry::from_import(
        loops,
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=93.716815",
        "centroid=(5.000000, 5.000000)",
        "Ix=831.762537",
        "Iy=827.050148",
        "Sx=166.352507",
        "Sy=165.410030",
        "Zx=247.333333",
        "Zy=244.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a square with a sampled ellipse hole is exact: {}",
        summary.message
    );
}

fn half_ellipse_hatch() -> HatchGeometry {
    let mut points: Vec<[f64; 2]> = (0..=32)
        .map(|index| {
            let angle = std::f64::consts::PI * index as f64 / 32.0;
            [5.0 * angle.cos(), 2.0 * angle.sin()]
        })
        .collect();
    // The diameter closes the loop from (-5, 0) back to (5, 0).
    let bulges = vec![0.0; points.len()];
    let mut loop_ = HatchLoop::new(
        std::mem::take(&mut points),
        bulges,
        HatchLoopFlags(HatchLoopFlags::EXTERNAL | HatchLoopFlags::POLYLINE),
    );
    loop_.source_edges = Some(vec![
        BoundaryEdge::EllipticArc {
            center: [0.0, 0.0],
            major_axis: [5.0, 0.0],
            ratio: 0.4,
            start_angle: 0.0,
            end_angle: std::f64::consts::PI,
            ccw: true,
        },
        BoundaryEdge::Line {
            start: [-5.0, 0.0],
            end: [5.0, 0.0],
        },
    ]);
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    hatch
}

#[test]
fn section_props_integrates_a_partial_ellipse_hatch_exactly() {
    let hatch = half_ellipse_hatch();
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=15.707963",
        "centroid=(0.000000, 0.848826)",
        "Ix=4.390278",
        "Iy=98.174770",
        "Sx=3.813741",
        "Sy=19.634954",
        "S1=19.634954",
        "S2=3.813741",
        "Zx=7.079624",
        "Zy=33.333333",
        "Z1=33.333333",
        "Z2=7.079624",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a partial-ellipse hatch is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("arc-bounded hatch"),
        "{}",
        exact.message
    );
}

fn mixed_arc_hatch() -> HatchGeometry {
    let mut points: Vec<[f64; 2]> = (0..=32)
        .map(|index| {
            let angle = std::f64::consts::PI * index as f64 / 32.0;
            [5.0 * angle.cos(), 2.0 * angle.sin()]
        })
        .collect();
    // Lower semicircle from (-5, 0) back to (5, 0); skip the shared endpoint.
    for index in 1..32 {
        let angle = std::f64::consts::PI + std::f64::consts::PI * index as f64 / 32.0;
        points.push([5.0 * angle.cos(), 5.0 * angle.sin()]);
    }
    let bulges = vec![0.0; points.len()];
    let mut loop_ = HatchLoop::new(
        points,
        bulges,
        HatchLoopFlags(HatchLoopFlags::EXTERNAL | HatchLoopFlags::POLYLINE),
    );
    loop_.source_edges = Some(vec![
        BoundaryEdge::EllipticArc {
            center: [0.0, 0.0],
            major_axis: [5.0, 0.0],
            ratio: 0.4,
            start_angle: 0.0,
            end_angle: std::f64::consts::PI,
            ccw: true,
        },
        BoundaryEdge::CircularArc {
            center: [0.0, 0.0],
            radius: 5.0,
            start_angle: std::f64::consts::PI,
            end_angle: std::f64::consts::TAU,
            ccw: true,
        },
    ]);
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    hatch
}
