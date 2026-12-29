
#[test]
fn plane_then_cone_tangent_rotates_the_cone_and_puts_its_apex_on_the_plane() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 101);
    let cone_before = body_placement(&controller, 100);
    let (apex_before, axis_before, sin_half, _) = cone_face(&controller, 100);
    assert!((sin_half - 0.5).abs() < 1e-9, "{sin_half}");
    assert!((axis_before.z - 1.0).abs() < 1e-9, "{axis_before:?}");
    let expected_apex_z = 6.0 - 4.0 * 3.0f64.sqrt();
    assert!(
        (apex_before.z - expected_apex_z).abs() < 1e-9,
        "the fixture apex sits at 6 - 4 sqrt(3): {apex_before:?}"
    );
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    let outcome = tangent(&mut controller).expect("tangent mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate = &controller.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Tangent);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.sub_elements,
        vec![
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/0".to_string())
        ]
    );

    let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
    let (apex_after, axis_after, sin_after, _) = cone_face(&controller, 100);
    assert!((sin_after - 0.5).abs() < 1e-9, "{sin_after}");
    let signed = signed_apex_distance(apex_after, plane_anchor, plane_normal);
    assert!(
        signed.abs() < 1e-9,
        "the cone apex lands on the plane: {signed}"
    );
    let along = dot(plane_normal, axis_after);
    assert!(
        (along - 0.5).abs() < 1e-9,
        "dot(n, d) = +sin(half angle) on the current side: {along}"
    );
    assert!(
        length(sub(axis_after, axis_before)) > 1e-3,
        "the cone axis rotates away from the plane normal: {axis_after:?}"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 101),
        "the first (plane) component stays put",
    );
    assert!(
        body_placement(&controller, 100) != cone_before,
        "the cone actually moves"
    );

    // Re-solving the settled pair writes nothing and dedupes.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled plane/cone tangent writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);
    let (settled_apex, settled_axis, _, _) = cone_face(&controller, 100);
    assert!(length(sub(settled_apex, apex_after)) < 1e-9);
    assert!(length(sub(settled_axis, axis_after)) < 1e-9);

    // Undo restores the pre-mate geometry; the session mate row stays.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_apex, undone_axis, _, _) = cone_face(&controller, 100);
    assert!(
        length(sub(undone_apex, apex_before)) < 1e-9,
        "undo restores the pre-mate apex: {undone_apex:?}"
    );
    assert!(
        length(sub(undone_axis, axis_before)) < 1e-9,
        "undo restores the pre-mate axis: {undone_axis:?}"
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn cone_then_plane_tangent_moves_the_plane_to_pass_through_the_apex() {
    let mut controller = controller_with(database());
    let cone_before = body_placement(&controller, 100);
    let plane_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let outcome = tangent(&mut controller).expect("tangent mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let (apex, axis, sin_half, _) = cone_face(&controller, 100);
    assert!((sin_half - 0.5).abs() < 1e-9, "{sin_half}");
    let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
    let along = dot(plane_normal, axis);
    assert!(
        (along - 0.5).abs() < 1e-9,
        "dot(n', d) = +sin(half angle) on the current side: {along}"
    );
    let signed = signed_apex_distance(apex, plane_anchor, plane_normal);
    assert!(
        signed.abs() < 1e-9,
        "the moved plane passes through the apex: {signed}"
    );
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 100),
        "the first (cone) component stays put",
    );
    assert!(
        body_placement(&controller, 101) != plane_before,
        "the plane actually moves"
    );

    // Re-solving the settled pair writes nothing.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled cone/plane tangent writes nothing"
    );

    // Undo restores the plane placement.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_anchor, undone_normal) = plane_face(&controller, 101, 0);
    assert!(
        length(sub(undone_anchor, p(0.0, 0.0, 0.0))) < 1e-9
            && length(sub(undone_normal, p(0.0, 0.0, 1.0))) < 1e-9,
        "undo restores the pre-mate plane: {undone_anchor:?} {undone_normal:?}"
    );
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 101),
        "undo restores the pre-mate plane placement",
    );
}

#[test]
fn mateflip_moves_a_plane_cone_tangent_to_the_other_family_and_back() {
    for first_plane in [true, false] {
        let mut controller = controller_with(database());
        let refs: [(u128, Option<&str>); 2] = if first_plane {
            [(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))]
        } else {
            [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))]
        };
        select(&mut controller, &refs);
        tangent(&mut controller).expect("tangent mate");
        let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
        let (apex, axis, _sin_half, _) = cone_face(&controller, 100);
        let side_before = dot(plane_normal, axis);
        assert!((side_before - 0.5).abs() < 1e-9, "{side_before}");
        assert!(signed_apex_distance(apex, plane_anchor, plane_normal).abs() < 1e-9);
        let depth_after_tangent = undo_depth(&controller);

        let outcome = mateflip(&mut controller).expect("MATEFLIP");
        assert!(
            outcome.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "mateflip.applied"
                    && diagnostic.message.contains("tangent")
                    && diagnostic.message.contains("flipped=true")
            }),
            "{:?}",
            outcome.diagnostics
        );
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert!(controller.session.assembly_mates[0].flipped);
        let (flipped_anchor, flipped_normal) = plane_face(&controller, 101, 0);
        let (flipped_apex, flipped_axis, _, _) = cone_face(&controller, 100);
        let flipped_side = dot(flipped_normal, flipped_axis);
        assert!(
            (flipped_side + 0.5).abs() < 1e-9,
            "the flip mirrors dot(n, d) to -sin(half angle): {flipped_side}"
        );
        assert!(
            signed_apex_distance(flipped_apex, flipped_anchor, flipped_normal).abs() < 1e-9,
            "the apex stays on the plane after the flip"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_after_tangent + 1,
            "one undo step per flip"
        );

        let back = mateflip(&mut controller).expect("MATFLIP back");
        assert!(
            back.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "mateflip.applied"
                    && diagnostic.message.contains("tangent")
                    && diagnostic.message.contains("flipped=false")
            }),
            "{:?}",
            back.diagnostics
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        let (back_anchor, back_normal) = plane_face(&controller, 101, 0);
        let (back_apex, back_axis, _, _) = cone_face(&controller, 100);
        let back_side = dot(back_normal, back_axis);
        assert!(
            (back_side - 0.5).abs() < 1e-9,
            "the second flip returns to the original family: {back_side}"
        );
        assert!(
            signed_apex_distance(back_apex, back_anchor, back_normal).abs() < 1e-9,
            "the apex stays on the plane after flipping back"
        );
        if first_plane {
            assert!(
                length(sub(back_axis, axis)) < 1e-9,
                "the cone returns to the same axis: {back_axis:?} vs {axis:?}"
            );
        } else {
            assert!(
                length(sub(back_normal, plane_normal)) < 1e-9,
                "the plane returns to the same normal: {back_normal:?} vs {plane_normal:?}"
            );
        }
    }
}

#[test]
fn a_flipped_plane_cone_tangent_survives_reopen_on_the_saved_family() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_anchor, saved_normal) = plane_face(&controller, 101, 0);
    let (saved_apex, saved_axis, sin_half, _) = cone_face(&controller, 100);
    let saved_side = dot(saved_normal, saved_axis);
    assert!((saved_side + 0.5).abs() < 1e-9, "{saved_side}");
    assert!(signed_apex_distance(saved_apex, saved_anchor, saved_normal).abs() < 1e-9);

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "tangent");
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent cone".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_normal) = plane_face(&reopened, 101, 0);
    let (reopened_apex, reopened_axis, reopened_sin, _) = cone_face(&reopened, 100);
    assert!((reopened_sin - sin_half).abs() < 1e-9);
    let reopened_side = dot(reopened_normal, reopened_axis);
    assert!(
        (reopened_side + 0.5).abs() < 1e-9,
        "reopen solves on the saved flipped family: {reopened_side}"
    );
    assert!(
        signed_apex_distance(reopened_apex, reopened_anchor, reopened_normal).abs() < 1e-9,
        "reopen keeps the apex on the plane"
    );
    assert!(
        length(sub(reopened_apex, saved_apex)) < 1e-9
            && length(sub(reopened_axis, saved_axis)) < 1e-9,
        "reopen leaves the saved geometry in place"
    );

    // The reopened row resolves to the same plane/cone pair and re-solves as
    // a no-op on that family.
    select(
        &mut reopened,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    let again = tangent(&mut reopened).expect("settled reopened tangent");
    assert!(
        again.objects.is_empty(),
        "the reopened flipped tangent is already settled"
    );
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn tangent_refuses_cone_pairs_without_a_valid_plane_pair_without_writing() {
    let mut controller = controller_with(database());
    let ids = [100u128, 101, 102, 103, 104, 105];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        ids.iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let edge_key = "mesh:edge-vertices:0:1";
    #[allow(clippy::type_complexity)]
    let cases: [([(u128, Option<&str>); 2], &str); 5] = [
        (
            [(100, Some("brep:face:0/0")), (100, Some(edge_key))],
            "cone-edge",
        ),
        (
            [(100, Some(edge_key)), (100, Some("brep:face:0/0"))],
            "edge-cone",
        ),
        (
            [(101, Some("brep:face:0/0")), (104, Some("brep:face:0/0"))],
            "plane-degenerate-cone",
        ),
        (
            [(104, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
            "degenerate-cone-plane",
        ),
        (
            [(101, Some("brep:face:0/0")), (105, Some("brep:face:0/0"))],
            "plane-obtuse-cone",
        ),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = tangent(&mut controller).expect_err(label);
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{label}: {error}"
        );
        assert!(
            controller.session.assembly_mates.is_empty(),
            "{label}: no mate row is recorded"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused tangent writes no undo record"
        );
        let after = placements(&controller);
        for (index, id) in ids.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id} stays put"),
            );
        }
    }
}

/// Check a solved cone/cone tangent pair whose first reference is `first_id`
/// and moved second reference is `second_id`. Both fixture cones have a
/// 30-degree half angle and an axis of +Z, so the unflipped common tangent
/// plane has normal `n = (0, sqrt(3)/2, 0.5)` (the deterministic
/// perpendicular of +Z is +Y) and the first cone's contact ruling is
/// `r1 = (0, -0.5, sqrt(3)/2)`. The moved cone sits on the opposite side of
/// the plane, its apex lies on that ruling ahead of the fixed apex, and its
/// axis points along the ruling (`dot(r1, d2') = cos(half angle)`).
fn assert_cone_cone_tangent(controller: &HostController, first_id: u128, second_id: u128) {
    let (first_apex, first_axis, sin_first, cos_first) = cone_face(controller, first_id);
    let (second_apex, second_axis, sin_second, cos_second) = cone_face(controller, second_id);
    assert!((sin_first - 0.5).abs() < 1e-9 && (cos_first - 3.0f64.sqrt() / 2.0).abs() < 1e-9);
    assert!((sin_second - 0.5).abs() < 1e-9 && (cos_second - 3.0f64.sqrt() / 2.0).abs() < 1e-9);
    assert!(
        length(sub(first_axis, p(0.0, 0.0, 1.0))) < 1e-9,
        "the fixed cone axis stays +Z: {first_axis:?}"
    );

    let normal = p(0.0, 3.0f64.sqrt() / 2.0, 0.5);
    let ruling = p(0.0, -0.5, 3.0f64.sqrt() / 2.0);
    assert!((dot(normal, first_axis) - 0.5).abs() < 1e-9);
    assert!(
        (dot(normal, second_axis) + 0.5).abs() < 1e-9,
        "the moved cone sits on the opposite side of P: {second_axis:?}"
    );
    let offset = sub(second_apex, first_apex);
    assert!(
        dot(normal, offset).abs() < 1e-9,
        "both apexes sit in the common tangent plane: {offset:?}"
    );
    let t = dot(offset, ruling);
    assert!(
        t > 1e-9,
        "the moved apex is ahead on the positive ruling: {t}"
    );
    assert!(
        offset.x.abs() < 1e-9
            && (offset.y + 0.5 * t).abs() < 1e-9
            && (offset.z - 3.0f64.sqrt() / 2.0 * t).abs() < 1e-9,
        "the moved apex lies on the contact ruling: {offset:?} at t = {t}"
    );
    assert!(
        (dot(ruling, second_axis) - 3.0f64.sqrt() / 2.0).abs() < 1e-9,
        "the moved cone shares the positive ruling direction: {second_axis:?}"
    );
}
