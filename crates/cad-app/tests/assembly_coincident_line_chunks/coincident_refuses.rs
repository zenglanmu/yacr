
#[test]
fn coincident_refuses_spheres_planes_and_mixed_face_edge_pairs() {
    let mut controller = controller_with(database());
    let depth_before = undo_depth(&controller);
    let placements: Vec<_> = [100u128, 101, 104, 107, 200]
        .iter()
        .map(|id| (*id, body_placement(&controller, *id)))
        .collect();
    let cases = [
        ([(104, Some(FACE0)), (100, Some(FACE0))], "sphere and axis"),
        ([(100, Some(FACE0)), (104, Some(FACE0))], "axis and sphere"),
        (
            [(104, Some(FACE0)), (107, Some(FACE0))],
            "sphere and sphere",
        ),
        ([(100, Some(FACE1)), (101, Some(FACE0))], "plane and axis"),
        ([(101, Some(FACE0)), (100, Some(FACE1))], "axis and plane"),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = coincident(&mut controller).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.concentric_reference")
                        && message.contains(
                            "by a coincident mate when both references are linear (axis/edge)"
                        )
            ),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: zero writes"
        );
        for (id, before) in &placements {
            assert_same_placement(
                before,
                &body_placement(&controller, *id),
                &format!("{label}: body {id} untouched"),
            );
        }
    }

    // A planar face with a linear mesh edge keeps the existing mix refusal.
    select(&mut controller, &[(100, Some(FACE1)), (200, Some(EDGE))]);
    let error = coincident(&mut controller).expect_err("face and edge");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.reference_mix")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before, "zero writes");
}

#[test]
fn edge_edge_coincident_keeps_the_existing_face_edge_path() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 200);
    let second_before = body_placement(&controller, 201);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    let outcome = coincident(&mut controller).expect("edge/edge coincident");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Coincident);
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.to_string()), Some(EDGE.to_string())]
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 200),
        "the first edge body is fixed",
    );
    assert_ne!(
        second_before,
        body_placement(&controller, 201),
        "the second edge moved"
    );
    let (first_anchor, first_dir) = body_edge(&controller, 200);
    let (second_anchor, second_dir) = body_edge(&controller, 201);
    assert!(
        (dot(first_dir, second_dir) - 1.0).abs() < 1e-9,
        "directions aligned"
    );
    assert_collinear(
        body_edge(&controller, 200),
        body_edge(&controller, 201),
        "solved",
    );
    approx_point(second_anchor, first_anchor, "edge anchors coincide");

    let flip = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&flip, "mateflip.applied"));
    let (flipped_anchor, flipped_dir) = body_edge(&controller, 201);
    assert!(
        (dot(flipped_dir, first_dir) + 1.0).abs() < 1e-9,
        "flipped edge reverses"
    );
    assert_collinear(
        body_edge(&controller, 200),
        body_edge(&controller, 201),
        "flipped",
    );
    approx_point(flipped_anchor, first_anchor, "flip keeps the edge anchors");
}
