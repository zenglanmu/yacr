#[test]
fn axis_edge_angle_and_perpendicular_refuse_invalid_and_mixed_pairs_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 103, 104, 200, 202, 203, 204];
    let placements_before: Vec<_> = bodies
        .iter()
        .map(|id| (*id, body_placement(&controller, *id)))
        .collect();
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    for value in [None, Some(-1.0), Some(180.5), Some(f64::NAN)] {
        let error = angle_mate_with_value(&mut controller, value).expect_err("invalid value");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.invalid_value")
            ),
            "{value:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{value:?}");
        assert_eq!(undo_depth(&controller), depth, "{value:?}");
    }
    let concentric_cases: [[(u128, Option<&str>); 2]; 6] = [
        [(204, Some(FACE0)), (100, Some(FACE0))],
        [(100, Some(FACE0)), (204, Some(FACE0))],
        [(104, Some(FACE0)), (100, Some(FACE0))],
        [(100, Some(FACE0)), (104, Some(FACE0))],
        [(104, Some(FACE0)), (200, Some(EDGE))],
        [(200, Some(EDGE)), (104, Some(FACE0))],
    ];
    let mixed_cases: [[(u128, Option<&str>); 2]; 2] = [
        [(100, Some("brep:face:0/1")), (200, Some(EDGE))],
        [(200, Some(EDGE)), (100, Some("brep:face:0/1"))],
    ];
    for (kind, value) in [
        (MateKind::Angle, Some(30.0)),
        (MateKind::Perpendicular, None),
    ] {
        for refs in concentric_cases {
            select(&mut controller, &refs);
            let error = mate_with_value(&mut controller, kind, value).expect_err("mixed pair");
            assert!(
                matches!(
                    error,
                    CadError::InvalidInput(ref message)
                        if message.contains("assembly.mate.concentric_reference")
                ),
                "{kind:?} {refs:?}: {error}"
            );
            assert!(controller.session.assembly_mates.is_empty());
            assert_eq!(undo_depth(&controller), depth);
        }
        for refs in mixed_cases {
            select(&mut controller, &refs);
            let error = mate_with_value(&mut controller, kind, value).expect_err("face+edge");
            assert!(
                matches!(
                    error,
                    CadError::InvalidInput(ref message)
                        if message.contains("assembly.mate.reference_mix")
                ),
                "{kind:?} {refs:?}: {error}"
            );
            assert!(controller.session.assembly_mates.is_empty());
            assert_eq!(undo_depth(&controller), depth);
        }
    }
    select(
        &mut controller,
        &[(100, Some(FACE0)), (202, Some(EDGE)), (200, Some(EDGE))],
    );
    for (kind, value) in [
        (MateKind::Angle, Some(30.0)),
        (MateKind::Perpendicular, None),
    ] {
        let error = mate_with_value(&mut controller, kind, value).expect_err("three elements");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.needs_two_components")
            ),
            "{kind:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty());
        assert_eq!(undo_depth(&controller), depth);
    }
    for (id, before) in &placements_before {
        assert_same_placement(
            before,
            &body_placement(&controller, *id),
            &format!("body {id} untouched"),
        );
    }
}
#[test]
fn mateflip_refuses_degenerate_axis_edge_angle_flips_without_writing() {
    for degrees in [0.0_f64, 180.0] {
        let mut controller = controller_with(database());
        select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
        angle_mate(&mut controller, degrees)
            .unwrap_or_else(|error| panic!("MATE ANGLE {degrees}: {error}"));
        let (anchor_before, before) = body_edge(&controller, 200);
        let depth_before = undo_depth(&controller);
        let error = mateflip(&mut controller).expect_err("no other side");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains(
                        "mateflip.unsupported_reference: the last angle mate has no flipped solution"
                    )
            ),
            "{degrees}: {error}"
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(undo_depth(&controller), depth_before, "zero writes");
        let (anchor_after, after) = body_edge(&controller, 200);
        assert!(length(sub(after, before)) < 1e-9);
        assert!(length(sub(anchor_after, anchor_before)) < 1e-9);
    }
}
