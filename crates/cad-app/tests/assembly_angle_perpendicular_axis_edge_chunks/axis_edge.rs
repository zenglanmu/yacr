#[test]
fn axis_first_edge_second_perpendicular_rotates_the_edge_and_flips() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 202);
    approx(
        dot(axis_dir_before, edge_dir_before),
        1.0,
        "initially collinear",
    );
    // Collinear directions use cross(+Z, +X) = +Y as the deterministic fallback.
    let expected = p(0.0, 1.0, 0.0);
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (202, Some(EDGE))]);
    let outcome = perpendicular(&mut controller).expect("perpendicular axis-edge mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Perpendicular);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE0.into()), Some(EDGE.into())]
    );
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "axis body unchanged",
    );
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(length(sub(axis_anchor, axis_anchor_before)) < 1e-9);
    assert!(length(sub(axis_dir, axis_dir_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 202);
    assert!(dot(edge_dir, axis_dir).abs() < 1e-6, "{edge_dir:?}");
    assert!(length(sub(edge_dir, expected)) < 1e-6, "{edge_dir:?}");
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 1, "one transaction");
    let settled = perpendicular(&mut controller).expect("settled perpendicular");
    assert!(settled.objects.is_empty(), "settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth + 1);
    let (anchor0, dir0) = body_edge(&controller, 202);
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_dir) = body_edge(&controller, 202);
    approx(dot(flipped_dir, dir0), -1.0, "flipped edge reverses");
    assert!(dot(flipped_dir, axis_dir).abs() < 1e-6);
    assert!(length(sub(flipped_anchor, anchor0)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 2);
    mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, back_dir) = body_edge(&controller, 202);
    approx(dot(back_dir, dir0), 1.0, "flip back restores direction");
    assert!(length(sub(back_anchor, anchor0)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 3);
    mateflip(&mut controller).expect("MATEFLIP again");
    approx(
        dot(body_edge(&controller, 202).1, dir0),
        -1.0,
        "reversed again",
    );
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (undo_anchor, undo_dir) = body_edge(&controller, 202);
    approx(dot(undo_dir, dir0), 1.0, "undo restores pre-flip geometry");
    assert!(length(sub(undo_anchor, anchor0)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps flag"
    );
}
#[test]
fn edge_first_axis_second_perpendicular_rotates_the_axis_and_flips() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 202);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 202);
    let axis_before = body_placement(&controller, 100);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    approx(
        dot(edge_dir_before, axis_dir_before),
        1.0,
        "initially collinear",
    );
    let expected = p(0.0, 1.0, 0.0);
    let depth = undo_depth(&controller);
    select(&mut controller, &[(202, Some(EDGE)), (100, Some(FACE0))]);
    perpendicular(&mut controller).expect("perpendicular edge-axis mate");
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Perpendicular);
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.into()), Some(FACE0.into())]
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 202),
        "edge body unchanged",
    );
    let (edge_anchor, edge_dir) = body_edge(&controller, 202);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert!(length(sub(edge_dir, edge_dir_before)) < 1e-9);
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(length(sub(axis_dir, expected)) < 1e-6, "{axis_dir:?}");
    assert!(dot(axis_dir, edge_dir).abs() < 1e-6);
    assert!(length(sub(axis_anchor, axis_anchor_before)) < 1e-9);
    assert!(length(sub(body_placement(&controller, 100).1, axis_before.1)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 1);
    let settled = perpendicular(&mut controller).expect("settled");
    assert!(settled.objects.is_empty());
    let (anchor0, dir0) = body_axis(&controller, 100);
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_dir) = body_axis(&controller, 100);
    approx(dot(flipped_dir, dir0), -1.0, "flipped axis reverses");
    assert!(dot(flipped_dir, edge_dir).abs() < 1e-6);
    assert!(length(sub(flipped_anchor, anchor0)) < 1e-9);
    mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        dot(body_axis(&controller, 100).1, dir0),
        1.0,
        "flip back restores direction",
    );
    mateflip(&mut controller).expect("MATEFLIP again");
    assert!(controller.session.assembly_mates[0].flipped);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (undo_anchor, undo_dir) = body_axis(&controller, 100);
    approx(dot(undo_dir, dir0), 1.0, "undo restores pre-flip geometry");
    assert!(length(sub(undo_anchor, anchor0)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps flag"
    );
}
#[test]
fn cone_axis_and_edge_are_perpendicular() {
    let z = p(0.0, 0.0, 1.0);
    let expected = p(0.0, 1.0, 0.0);
    let mut controller = controller_with(database());
    let cone_before = body_placement(&controller, 103);
    let (cone_anchor_before, cone_dir_before) = body_axis(&controller, 103);
    let (edge_anchor_before, _) = body_edge(&controller, 202);
    select(&mut controller, &[(103, Some(FACE0)), (202, Some(EDGE))]);
    perpendicular(&mut controller).expect("cone-edge perpendicular");
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Perpendicular
    );
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 103),
        "cone body unchanged",
    );
    let (cone_anchor, cone_dir) = body_axis(&controller, 103);
    assert!(length(sub(cone_anchor, cone_anchor_before)) < 1e-9);
    assert!(length(sub(cone_dir, cone_dir_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 202);
    assert!(dot(edge_dir, z).abs() < 1e-6);
    assert!(length(sub(edge_dir, expected)) < 1e-6);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
}
#[test]
fn axis_first_edge_second_angle_rotates_the_edge_and_mirrors_when_flipped() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 200);
    approx(
        dot(axis_dir_before, edge_dir_before),
        0.0,
        "initially perpendicular",
    );
    let requested = 30.0_f64.to_radians();
    // The target lies in the plane spanned by axis +Z and edge +X.
    let expected = add(
        scale(axis_dir_before, requested.cos()),
        scale(edge_dir_before, requested.sin()),
    );
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let outcome = angle_mate(&mut controller, 30.0).expect("angle axis-edge mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Angle);
    assert_eq!(row.value, Some(30.0));
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE0.into()), Some(EDGE.into())]
    );
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "axis body unchanged",
    );
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(length(sub(axis_anchor, axis_anchor_before)) < 1e-9);
    assert!(length(sub(axis_dir, axis_dir_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert!((unsigned_angle(edge_dir, axis_dir) - requested).abs() < 1e-6);
    approx(
        dot(edge_dir, axis_dir),
        requested.cos(),
        "current side kept",
    );
    assert!(length(sub(edge_dir, expected)) < 1e-6, "{edge_dir:?}");
    assert_eq!(undo_depth(&controller), depth + 1);
    let settled = angle_mate(&mut controller, 30.0).expect("settled");
    assert!(settled.objects.is_empty(), "settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth + 1);
    let (anchor0, dir0) = body_edge(&controller, 200);
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (anchor1, dir1) = body_edge(&controller, 200);
    assert!((unsigned_angle(dir1, axis_dir) - requested).abs() < 1e-6);
    approx(dot(dir1, axis_dir), requested.cos(), "flipped keeps angle");
    assert!(length(sub(add(dir1, dir0), scale(axis_dir, 2.0 * requested.cos()))) < 1e-6);
    assert!(dir0.x * dir1.x < 0.0, "other side: {dir1:?}");
    assert!(cross(axis_dir, dir0).y * cross(axis_dir, dir1).y < 0.0);
    assert!(length(sub(anchor1, anchor0)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 2);
    mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    assert!(!controller.session.assembly_mates[0].flipped);
    assert!(length(sub(body_edge(&controller, 200).1, dir0)) < 1e-9);
    mateflip(&mut controller).expect("MATEFLIP again");
    assert!(controller.session.assembly_mates[0].flipped);
    assert!(length(sub(body_edge(&controller, 200).1, dir1)) < 1e-9);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (undo_anchor, undo_dir) = body_edge(&controller, 200);
    assert!(length(sub(undo_dir, dir0)) < 1e-9, "undo restores pre-flip");
    assert!(length(sub(undo_anchor, anchor0)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps flag"
    );
}
#[test]
fn edge_first_axis_second_angle_forty_five_degrees_moves_the_axis() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 202);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 202);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    approx(axis_dir_before.z, 1.0, "initial axis direction");
    let requested = 45.0_f64.to_radians();
    // Collinear directions use cross(+Z, +X) = +Y as the in-plane direction.
    let expected = add(
        scale(edge_dir_before, requested.cos()),
        scale(p(0.0, 1.0, 0.0), requested.sin()),
    );
    let depth = undo_depth(&controller);
    select(&mut controller, &[(202, Some(EDGE)), (100, Some(FACE0))]);
    let outcome = angle_mate(&mut controller, 45.0).expect("angle edge-axis mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Angle);
    assert_eq!(row.value, Some(45.0));
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.into()), Some(FACE0.into())]
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 202),
        "edge body unchanged",
    );
    let (edge_anchor, edge_dir) = body_edge(&controller, 202);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert!(length(sub(edge_dir, edge_dir_before)) < 1e-9);
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(length(sub(axis_anchor, axis_anchor_before)) < 1e-9);
    assert!((unsigned_angle(axis_dir, edge_dir) - requested).abs() < 1e-6);
    assert!(length(sub(axis_dir, expected)) < 1e-6, "{axis_dir:?}");
    assert_eq!(undo_depth(&controller), depth + 1);
    let settled = angle_mate(&mut controller, 45.0).expect("settled");
    assert!(settled.objects.is_empty());
}
#[test]
fn already_perpendicular_and_angle_axis_edge_pairs_write_nothing() {
    let mut controller = controller_with(database());
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let outcome = perpendicular(&mut controller).expect("perpendicular axis/edge");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "an already perpendicular pair writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth);
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Perpendicular
    );
    let mut controller = controller_with(database());
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (203, Some(EDGE))]);
    let outcome = angle_mate(&mut controller, 30.0).expect("angle axis/edge at 30");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "an angle pair already at its target writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth);
    assert_eq!(controller.session.assembly_mates[0].kind, MateKind::Angle);
    assert_eq!(controller.session.assembly_mates[0].value, Some(30.0));
    let (_, edge_dir) = body_edge(&controller, 203);
    assert!(
        (unsigned_angle(edge_dir, p(0.0, 0.0, 1.0)) - 30.0_f64.to_radians()).abs() < 1e-6,
        "the edge stays at 30 degrees: {edge_dir:?}"
    );
}
#[test]
fn perpendicular_and_angle_axis_edge_rows_survive_reopen() {
    let z = p(0.0, 0.0, 1.0);
    // Perpendicular row.
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE0)), (202, Some(EDGE))]);
    perpendicular(&mut controller).expect("perpendicular axis/edge");
    let (_, dir0) = body_edge(&controller, 202);
    assert!(dot(dir0, z).abs() < 1e-6);
    mateflip(&mut controller).expect("MATEFLIP");
    let (anchor_before, dir_before) = body_edge(&controller, 202);
    approx(dot(dir_before, dir0), -1.0, "stored side is flipped");
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "perpendicular");
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "mesh:edge-vertices:0:1"])
    );
    assert!(rows[0].get("value").is_none());
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("perpendicular-axis-edge".into()),
        )
        .expect("install");
    assert_eq!(
        reopened.session.assembly_mates[0].kind,
        MateKind::Perpendicular
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    let (anchor_reopened, dir_reopened) = body_edge(&reopened, 202);
    assert!(length(sub(dir_reopened, dir_before)) < 1e-9);
    assert!(dot(dir_reopened, z).abs() < 1e-6);
    assert!(length(sub(anchor_reopened, anchor_before)) < 1e-9);
    assert!((dot(body_axis(&reopened, 100).1, z) - 1.0).abs() < 1e-9);
    select(&mut reopened, &[(100, Some(FACE0)), (202, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let settled = perpendicular(&mut reopened).expect("re-solve flipped perpendicular");
    assert!(
        settled.objects.is_empty(),
        "reopen steady state writes nothing"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    // Angle row.
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    angle_mate(&mut controller, 30.0).expect("angle axis/edge");
    let requested = 30.0_f64.to_radians();
    let (_, unflipped) = body_edge(&controller, 200);
    mateflip(&mut controller).expect("MATEFLIP");
    let (anchor_before, dir_before) = body_edge(&controller, 200);
    assert!(
        length(sub(
            add(dir_before, unflipped),
            scale(z, 2.0 * requested.cos())
        )) < 1e-6,
        "the stored side is mirrored: {dir_before:?}"
    );
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "angle");
    assert_eq!(rows[0]["value"], serde_json::json!(30.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "mesh:edge-vertices:0:1"])
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("angle-axis-edge".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Angle);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(30.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (anchor_reopened, dir_reopened) = body_edge(&reopened, 200);
    assert!(length(sub(dir_reopened, dir_before)) < 1e-9);
    assert!((unsigned_angle(dir_reopened, z) - requested).abs() < 1e-6);
    assert!(length(sub(anchor_reopened, anchor_before)) < 1e-9);
    select(&mut reopened, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let settled = angle_mate(&mut reopened, 30.0).expect("settled angle axis/edge");
    assert!(
        settled.objects.is_empty(),
        "reopen steady state writes nothing"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
}
