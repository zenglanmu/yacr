
#[test]
fn axis_axis_coincident_aligns_two_axes_flips_and_is_idempotent() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    let first_line = body_axis(&controller, 100);
    let second_line = body_axis(&controller, 101);
    assert!(
        dot(first_line.1, second_line.1).abs() < 1e-9,
        "perpendicular"
    );
    approx(
        line_distance(first_line, second_line),
        5.0,
        "initial skew distance",
    );

    select(&mut controller, &[(100, Some(FACE0)), (101, Some(FACE0))]);
    let outcome = coincident(&mut controller).expect("coincident axis/axis");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Coincident);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE0.to_string()), Some(FACE0.to_string())]
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first axis body is fixed",
    );
    let (a_anchor, a_axis) = body_axis(&controller, 100);
    let (b_anchor, b_axis) = body_axis(&controller, 101);
    assert!(
        (dot(a_axis, b_axis) - 1.0).abs() < 1e-9,
        "aligned: {b_axis:?}"
    );
    assert_collinear(
        body_axis(&controller, 100),
        body_axis(&controller, 101),
        "solved",
    );
    approx_point(b_anchor, p(0.0, 0.0, 7.0), "anchor on the first axis");
    approx(
        dot(sub(b_anchor, a_anchor), a_axis),
        7.0,
        "axial slide kept",
    );
    assert_ne!(
        second_before,
        body_placement(&controller, 101),
        "the second component moved"
    );

    // Repeating the mate on the settled pair writes nothing and dedupes.
    let depth_settled = undo_depth(&controller);
    let again = coincident(&mut controller).expect("repeat coincident");
    assert!(again.objects.is_empty(), "settled pair writes nothing");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_settled);

    // MATEFLIP reverses the second direction while keeping it on the line.
    let flip = mateflip(&mut controller).expect("MATEFLIP");
    assert!(flip.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "mateflip.applied" && diagnostic.message.contains("flipped=true")
    }));
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_settled + 1, "one flip step");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first axis body stays fixed on flip",
    );
    let (flipped_anchor, flipped_axis) = body_axis(&controller, 101);
    assert!((dot(flipped_axis, a_axis) + 1.0).abs() < 1e-9, "reversed");
    assert_collinear(
        body_axis(&controller, 100),
        body_axis(&controller, 101),
        "flipped",
    );
    approx_point(flipped_anchor, p(0.0, 0.0, 7.0), "flip keeps the anchor");

    // A steady solve with the flipped flag stays a no-op.
    let depth_flipped = undo_depth(&controller);
    let steady = coincident(&mut controller).expect("settled flipped pair");
    assert!(
        steady.objects.is_empty(),
        "steady flipped pair writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_flipped);

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, back_axis) = body_axis(&controller, 101);
    assert!((dot(back_axis, a_axis) - 1.0).abs() < 1e-9, "flipped back");
    assert_collinear(
        body_axis(&controller, 100),
        body_axis(&controller, 101),
        "flipped back",
    );
    approx_point(back_anchor, p(0.0, 0.0, 7.0), "flip back keeps the anchor");
}

#[test]
fn axis_axis_coincident_is_one_transaction_and_one_undo_step() {
    let mut controller = controller_with(database());
    let before_a = body_placement(&controller, 100);
    let before_b = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (101, Some(FACE0))]);
    coincident(&mut controller).expect("coincident axis/axis");
    assert_eq!(undo_depth(&controller), depth_before + 1);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before);
    assert_same_placement(&before_a, &body_placement(&controller, 100), "undo first");
    assert_same_placement(&before_b, &body_placement(&controller, 101), "undo second");
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn axis_edge_coincident_moves_the_second_edge_and_flips() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let edge_before = body_placement(&controller, 200);
    let depth_before = undo_depth(&controller);
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 200)),
        4.0,
        "initial skew distance",
    );
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let outcome = coincident(&mut controller).expect("axis/edge coincident");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Coincident);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE0.to_string()), Some(EDGE.to_string())]
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the axis body is fixed",
    );
    let (a_anchor, a_axis) = body_axis(&controller, 100);
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(
        (dot(a_axis, edge_dir) - 1.0).abs() < 1e-9,
        "edge aligned: {edge_dir:?}"
    );
    assert_collinear(
        body_axis(&controller, 100),
        body_edge(&controller, 200),
        "solved",
    );
    approx_point(edge_anchor, p(0.0, 0.0, 8.0), "edge anchor on the axis");
    approx(
        dot(sub(edge_anchor, a_anchor), a_axis),
        8.0,
        "axial slide kept",
    );
    assert_ne!(
        edge_before,
        body_placement(&controller, 200),
        "the edge moved"
    );

    let depth_settled = undo_depth(&controller);
    let again = coincident(&mut controller).expect("repeat axis/edge");
    assert!(again.objects.is_empty(), "settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth_settled);

    let flip = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&flip, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_dir) = body_edge(&controller, 200);
    assert!(
        (dot(flipped_dir, a_axis) + 1.0).abs() < 1e-9,
        "edge reversed"
    );
    assert_collinear(
        body_axis(&controller, 100),
        body_edge(&controller, 200),
        "flipped",
    );
    approx_point(flipped_anchor, p(0.0, 0.0, 8.0), "flip keeps the anchor");

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(has_diagnostic(&back, "mateflip.applied"));
    assert!(!controller.session.assembly_mates[0].flipped);
    let (_, back_dir) = body_edge(&controller, 200);
    assert!(
        (dot(back_dir, a_axis) - 1.0).abs() < 1e-9,
        "edge flipped back"
    );
    assert_collinear(
        body_axis(&controller, 100),
        body_edge(&controller, 200),
        "flipped back",
    );
}

#[test]
fn edge_axis_coincident_moves_the_second_axis_and_flips() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let axis_before = body_placement(&controller, 100);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(200, Some(EDGE)), (100, Some(FACE0))]);
    coincident(&mut controller).expect("edge/axis coincident");
    let row = &controller.session.assembly_mates[0];
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.to_string()), Some(FACE0.to_string())]
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 200),
        "the edge body is fixed",
    );
    assert_ne!(
        axis_before,
        body_placement(&controller, 100),
        "the axis moved"
    );
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(
        (dot(edge_dir, axis_dir) - 1.0).abs() < 1e-9,
        "axis aligned: {axis_dir:?}"
    );
    assert_collinear(
        body_edge(&controller, 200),
        body_axis(&controller, 100),
        "solved",
    );
    approx_point(
        axis_anchor,
        p(0.0, 4.0, 8.0),
        "axis anchor on the edge line",
    );
    approx(
        dot(sub(axis_anchor, edge_anchor), edge_dir),
        -5.0,
        "axial slide kept",
    );

    let depth_settled = undo_depth(&controller);
    let again = coincident(&mut controller).expect("repeat edge/axis");
    assert!(again.objects.is_empty(), "settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth_settled);

    let flip = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&flip, "mateflip.applied"));
    let (flipped_anchor, flipped_dir) = body_axis(&controller, 100);
    assert!(
        (dot(flipped_dir, edge_dir) + 1.0).abs() < 1e-9,
        "axis reversed"
    );
    assert_collinear(
        body_edge(&controller, 200),
        body_axis(&controller, 100),
        "flipped",
    );
    approx_point(flipped_anchor, p(0.0, 4.0, 8.0), "flip keeps the anchor");
}

#[test]
fn axis_edge_coincident_accepts_a_cone_axis_in_either_order() {
    let mut controller = controller_with(database());
    let cone_before = body_placement(&controller, 103);
    approx(
        line_distance(body_axis(&controller, 103), body_edge(&controller, 201)),
        3.0,
        "initial parallel offset",
    );
    select(&mut controller, &[(103, Some(FACE0)), (201, Some(EDGE))]);
    coincident(&mut controller).expect("cone axis/edge coincident");
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 103),
        "the cone body is fixed",
    );
    let (cone_anchor, cone_dir) = body_axis(&controller, 103);
    let (edge_anchor, edge_dir) = body_edge(&controller, 201);
    assert!((dot(cone_dir, edge_dir) - 1.0).abs() < 1e-9, "edge aligned");
    assert_collinear(
        body_axis(&controller, 103),
        body_edge(&controller, 201),
        "solved",
    );
    approx_point(
        edge_anchor,
        p(8.0, 0.0, 5.0),
        "edge anchor on the cone axis",
    );
    approx(
        dot(sub(edge_anchor, cone_anchor), cone_dir),
        5.0,
        "axial slide kept",
    );

    // Reversed order: the cone axis (second) moves onto the edge line.
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 201);
    select(&mut controller, &[(201, Some(EDGE)), (103, Some(FACE0))]);
    coincident(&mut controller).expect("edge/cone axis coincident");
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 201),
        "the edge body is fixed",
    );
    let (cone_anchor, cone_dir) = body_axis(&controller, 103);
    let (edge_anchor, edge_dir) = body_edge(&controller, 201);
    assert!(
        (dot(cone_dir, edge_dir) - 1.0).abs() < 1e-9,
        "cone axis aligned"
    );
    assert_collinear(
        body_edge(&controller, 201),
        body_axis(&controller, 103),
        "solved",
    );
    approx_point(
        cone_anchor,
        p(5.0, 0.0, 0.0),
        "cone anchor on the edge line",
    );
    approx(
        dot(sub(cone_anchor, edge_anchor), edge_dir),
        -5.0,
        "axial slide kept",
    );

    mateflip(&mut controller).expect("MATEFLIP");
    let (_, flipped_dir) = body_axis(&controller, 103);
    assert!(
        (dot(flipped_dir, edge_dir) + 1.0).abs() < 1e-9,
        "cone axis reversed"
    );
    assert_collinear(
        body_edge(&controller, 201),
        body_axis(&controller, 103),
        "flipped",
    );
}

#[test]
fn already_collinear_linear_pairs_write_nothing() {
    // Two axes on the same line (Z through the origin; second anchor z=3).
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 105);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (105, Some(FACE0))]);
    let outcome = coincident(&mut controller).expect("collinear axes");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "a collinear pair writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "first untouched",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 105),
        "second untouched",
    );

    // An axis and an edge already sharing its supporting line.
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let edge_before = body_placement(&controller, 202);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (202, Some(EDGE))]);
    let outcome = coincident(&mut controller).expect("collinear axis/edge");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "a collinear pair writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "axis untouched",
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 202),
        "edge untouched",
    );
}

#[test]
fn coincident_axis_edge_row_and_flip_survive_reopen() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    coincident(&mut controller).expect("axis/edge coincident");
    mateflip(&mut controller).expect("MATEFLIP");
    let (_, a_axis) = body_axis(&controller, 100);
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "coincident");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "mesh:edge-vertices:0:1"])
    );
    assert!(rows[0].get("value").is_none());
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("coincident".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(
        reopened.session.assembly_mates[0].kind,
        MateKind::Coincident
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_dir) = body_edge(&reopened, 200);
    assert!(
        (dot(reopened_dir, a_axis) + 1.0).abs() < 1e-9,
        "reopened edge stays reversed"
    );
    assert_collinear(
        body_axis(&reopened, 100),
        body_edge(&reopened, 200),
        "reopened",
    );
    approx_point(reopened_anchor, p(0.0, 0.0, 8.0), "reopened anchor");
}
