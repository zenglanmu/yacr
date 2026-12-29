
#[test]
fn axis_edge_distance_refuses_degenerate_and_non_parallel_pairs_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 103, 200, 201, 202, 204];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let cases: [DistanceRefsCase<'_>; 8] = [
        (
            [(100, Some(CYL)), (202, Some(EDGE))],
            5.0,
            "collinear axis-edge",
        ),
        (
            [(202, Some(EDGE)), (100, Some(CYL))],
            5.0,
            "collinear edge-axis",
        ),
        (
            [(100, Some(CYL)), (202, Some(EDGE))],
            0.0,
            "collinear axis-edge at zero",
        ),
        (
            [(202, Some(EDGE)), (100, Some(CYL))],
            0.0,
            "collinear edge-axis at zero",
        ),
        (
            [(204, Some(FACE)), (201, Some(EDGE))],
            5.0,
            "plane + non-parallel edge",
        ),
        (
            [(201, Some(EDGE)), (204, Some(FACE))],
            5.0,
            "non-parallel edge + plane",
        ),
        (
            [(204, Some(FACE)), (100, Some(CYL))],
            5.0,
            "plane + non-parallel axis",
        ),
        (
            [(100, Some(CYL)), (204, Some(FACE))],
            5.0,
            "non-parallel axis + plane",
        ),
    ];
    for (refs, value, label) in cases {
        select(&mut controller, &refs);
        let error = distance(&mut controller, value).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.distance_reference")
            ),
            "{label}: {error}"
        );
        assert!(
            controller.session.assembly_mates.is_empty(),
            "{label}: no mate row is recorded"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused distance writes no undo record"
        );
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id} is untouched"),
            );
        }
    }
}

#[test]
fn axis_edge_distance_keeps_the_value_and_element_rejections() {
    let mut controller = controller_with(database());
    let before_axis = body_placement(&controller, 100);
    let before_edge = body_placement(&controller, 200);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(CYL)), (200, Some(EDGE))]);
    for (value, label) in [
        (None, "missing value"),
        (Some(-5.0), "negative value"),
        (Some(f64::NAN), "NaN value"),
        (Some(f64::INFINITY), "infinite value"),
    ] {
        let error = mate(&mut controller, MateKind::Distance, value).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.invalid_value")
            ),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(undo_depth(&controller), depth_before, "{label}");
    }
    select(
        &mut controller,
        &[(100, Some(CYL)), (200, Some(EDGE)), (201, Some(EDGE))],
    );
    let error = distance(&mut controller, 5.0).expect_err("three elements");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("assembly.mate.needs_two_components")
        ),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    assert_same_placement(
        &before_axis,
        &body_placement(&controller, 100),
        "body 100 untouched",
    );
    assert_same_placement(
        &before_edge,
        &body_placement(&controller, 200),
        "body 200 untouched",
    );
}
