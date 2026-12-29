
fn edge_key(controller: &HostController, id: u128) -> String {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    let vertices = &body.display.mesh.vertices;
    cad_domain::mesh_edge_key(vertices[0], vertices[1])
}

fn edge_direction(controller: &HostController, id: u128) -> Point3 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    let vertices = &body.display.mesh.vertices;
    unit(sub(vertices[1], vertices[0]))
}

fn body_placement(controller: &HostController, id: u128) -> ([[f64; 3]; 3], Point3, f64) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    let BodyExact::Exact(brep) = &body.exact else {
        panic!("not an exact body");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (placement.matrix, placement.translation, placement.scale)
}

fn assert_same_placement(
    before: &([[f64; 3]; 3], Point3, f64),
    after: &([[f64; 3]; 3], Point3, f64),
    label: &str,
) {
    for row in 0..3 {
        for column in 0..3 {
            assert!(
                (before.0[row][column] - after.0[row][column]).abs() < 1e-9,
                "{label}: the rotation changed at [{row}][{column}]: {:?} -> {:?}",
                before.0,
                after.0
            );
        }
    }
    assert!(
        (before.1.x - after.1.x).abs() < 1e-9
            && (before.1.y - after.1.y).abs() < 1e-9
            && (before.1.z - after.1.z).abs() < 1e-9,
        "{label}: the translation changed {:?} -> {:?}",
        before.1,
        after.1
    );
    assert!(
        (before.2 - after.2).abs() < 1e-9,
        "{label}: the scale changed {} -> {}",
        before.2,
        after.2
    );
}

fn transform_body(controller: &mut HostController, id: u128, transform: &Transform3) {
    let document = controller.document_id;
    let state = controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document");
    let mut candidate = state.drawing.as_ref().clone();
    let entity = candidate.entity(EntityId(id)).expect("body").clone();
    let mut after = entity.clone();
    after.geometry = cad_db::transform_geometry(&entity.geometry, transform).expect("transform");
    let mut staged = candidate
        .begin_drawing_transaction("test move", cad_domain::TransactionId(u128::MAX))
        .expect("transaction");
    staged.update_entity(after).expect("update");
    staged.commit().expect("commit");
    state.drawing = Arc::new(candidate);
}

fn component_local_x(controller: &HostController, id: u128) -> Point3 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("component");
    let SemanticGeometry::Insert { transform, .. } = &entity.geometry else {
        panic!("not an insert");
    };
    unit(p(
        transform.matrix[0][0],
        transform.matrix[1][0],
        transform.matrix[2][0],
    ))
}

fn component_insertion(controller: &HostController, id: u128) -> Point3 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("component");
    let SemanticGeometry::Insert { transform, .. } = &entity.geometry else {
        panic!("not an insert");
    };
    p(
        transform.matrix[0][3],
        transform.matrix[1][3],
        transform.matrix[2][3],
    )
}

#[test]
fn a_cylinder_axis_parallel_mate_rotates_only_and_undo_restores() {
    let mut controller = controller_with(database());
    let a_before = body_placement(&controller, 100);
    let (a_anchor, a_axis) = body_axis(&controller, 100);
    let b_before = body_placement(&controller, 101);
    let (b_anchor_before, b_axis_before) = body_axis(&controller, 101);
    assert!(
        dot(b_axis_before, a_axis).abs() < 1.0 - 1e-6,
        "initial axes are not parallel: {b_axis_before:?}"
    );
    let depth = undo_depth(&controller);
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let outcome = parallel(&mut controller).expect("parallel axis mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate_row = &controller.session.assembly_mates[0];
    assert_eq!(mate_row.kind, MateKind::Parallel);
    assert_eq!(mate_row.value, None);
    assert!(!mate_row.flipped);
    assert_eq!(
        mate_row.sub_elements,
        vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())]
    );
    let (a_anchor_after, a_axis_after) = body_axis(&controller, 100);
    assert!(length(sub(a_anchor_after, a_anchor)) < 1e-9);
    assert!(length(sub(a_axis_after, a_axis)) < 1e-9);
    assert_same_placement(
        &a_before,
        &body_placement(&controller, 100),
        "the first body is unchanged",
    );
    let (b_anchor_after, b_axis_after) = body_axis(&controller, 101);
    assert!(
        length(sub(b_anchor_after, b_anchor_before)) < 1e-9,
        "parallel axis only rotates: the second anchor translates nowhere"
    );
    assert!(
        (dot(b_axis_after, a_axis) - 1.0).abs() < 1e-9,
        "the axes are parallel and same-directed: {b_axis_after:?}"
    );
    assert!(length(cross(b_axis_after, a_axis)) < 1e-9);
    assert_eq!(
        undo_depth(&controller),
        depth + 1,
        "one transaction / one undo"
    );

    // Re-solving the same pair is a no-op and does not duplicate the row.
    let settled = parallel(&mut controller).expect("settled parallel axis mate");
    assert!(settled.objects.is_empty(), "a settled pair writes nothing");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth + 1);

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    assert_same_placement(
        &b_before,
        &body_placement(&controller, 101),
        "undo restores the pre-mate placement",
    );
    let (b_anchor_undo, b_axis_undo) = body_axis(&controller, 101);
    assert!(length(sub(b_anchor_undo, b_anchor_before)) < 1e-9);
    assert!((dot(b_axis_undo, b_axis_before) - 1.0).abs() < 1e-9);
    assert_eq!(undo_depth(&controller), depth);
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row survives undo"
    );
}

#[test]
fn cylinder_and_cone_axes_are_parallel_in_either_order_and_two_cones_too() {
    for (first, second, label) in [
        (100u128, 102u128, "cylinder then cone"),
        (102, 100, "cone then cylinder"),
        (102, 104, "cone then cone"),
    ] {
        let mut controller = controller_with(database());
        let first_placement = body_placement(&controller, first);
        let (first_anchor, first_axis) = body_axis(&controller, first);
        let (second_anchor_before, second_axis_before) = body_axis(&controller, second);
        assert!(
            dot(second_axis_before, first_axis).abs() < 1.0 - 1e-6,
            "{label}: initial axes are not parallel"
        );
        select(
            &mut controller,
            &[
                (first, Some("brep:face:0/0")),
                (second, Some("brep:face:0/0")),
            ],
        );
        parallel(&mut controller).expect(label);
        let (second_anchor_after, second_axis_after) = body_axis(&controller, second);
        assert!(
            (dot(second_axis_after, first_axis) - 1.0).abs() < 1e-9,
            "{label}: the axes are parallel and same-directed: {second_axis_after:?}"
        );
        assert!(
            length(sub(second_anchor_after, second_anchor_before)) < 1e-9,
            "{label}: only rotation, the second anchor stays put"
        );
        assert!(
            length(sub(body_axis(&controller, first).0, first_anchor)) < 1e-9,
            "{label}: the first anchor is unchanged"
        );
        assert_same_placement(&first_placement, &body_placement(&controller, first), label);
        assert_eq!(
            controller.session.assembly_mates[0].kind,
            MateKind::Parallel
        );
    }
}

#[test]
fn mateflip_reverses_a_parallel_axis_pair_and_undo_keeps_the_flag() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    parallel(&mut controller).expect("parallel axis mate");
    let z = p(0.0, 0.0, 1.0);
    let (anchor0, dir0) = body_axis(&controller, 101);
    assert!((dot(dir0, z) - 1.0).abs() < 1e-9, "{dir0:?}");
    let depth = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let (anchor1, dir1) = body_axis(&controller, 101);
    assert!(
        (dot(dir1, z) + 1.0).abs() < 1e-9,
        "the flipped parallel axis is anti-parallel: {dir1:?}"
    );
    assert!(
        length(sub(anchor1, anchor0)) < 1e-9,
        "the flip rotates about the second anchor"
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth + 1);
    let message = applied_message(&outcome);
    assert!(message.contains("parallel"), "{message}");
    assert!(message.contains("flipped=true"), "{message}");

    let outcome = mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    let (_, dir2) = body_axis(&controller, 101);
    assert!((dot(dir2, z) - 1.0).abs() < 1e-9, "{dir2:?}");
    assert!(!controller.session.assembly_mates[0].flipped);
    let message = applied_message(&outcome);
    assert!(message.contains("mate 1 of 1"), "{message}");
    assert!(message.contains("flipped=false"), "{message}");

    mateflip(&mut controller).expect("MATEFLIP again");
    assert!(controller.session.assembly_mates[0].flipped);
    assert!((dot(body_axis(&controller, 101).1, z) + 1.0).abs() < 1e-9);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (anchor_undo, dir_undo) = body_axis(&controller, 101);
    assert!(
        (dot(dir_undo, z) - 1.0).abs() < 1e-9,
        "undo restores the pre-flip geometry: {dir_undo:?}"
    );
    assert!(length(sub(anchor_undo, anchor0)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps the flipped flag"
    );
}

#[test]
fn a_flipped_parallel_axis_mate_survives_reopen_and_keeps_the_antiparallel_target() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    parallel(&mut controller).expect("parallel axis mate");
    mateflip(&mut controller).expect("MATEFLIP");
    let z = p(0.0, 0.0, 1.0);
    let (anchor_before, dir_before) = body_axis(&controller, 101);
    assert!((dot(dir_before, z) + 1.0).abs() < 1e-9);
    assert!(controller.session.assembly_mates[0].flipped);

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "parallel");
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
            Some("parallel-axis".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Parallel);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (anchor_reopened, dir_reopened) = body_axis(&reopened, 101);
    assert!(
        (dot(dir_reopened, z) + 1.0).abs() < 1e-9,
        "reopen keeps the anti-parallel axis: {dir_reopened:?}"
    );
    assert!(
        length(sub(anchor_reopened, anchor_before)) < 1e-9,
        "reopen keeps the moved anchor"
    );

    // The reopened steady state is already satisfied and writes nothing.
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let depth = undo_depth(&reopened);
    let settled = parallel(&mut reopened).expect("settled parallel axis mate");
    assert!(
        settled.objects.is_empty(),
        "reopen steady state writes nothing"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);

    // Moving the second body away and re-solving keeps the flipped target.
    transform_body(&mut reopened, 101, &placement_x(0.5, p(0.0, 0.0, 0.0)));
    let (moved_anchor, moved_dir) = body_axis(&reopened, 101);
    assert!(
        1.0 - dot(moved_dir, z).abs() > 1e-6,
        "the moved body is no longer parallel: {moved_dir:?}"
    );
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    parallel(&mut reopened).expect("re-solve flipped parallel axis mate");
    let (resolved_anchor, resolved_dir) = body_axis(&reopened, 101);
    assert!(
        (dot(resolved_dir, z) + 1.0).abs() < 1e-9,
        "re-solve targets the anti-parallel direction: {resolved_dir:?}"
    );
    assert!(
        length(sub(resolved_anchor, moved_anchor)) < 1e-9,
        "re-solve only rotates about the anchor"
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    assert_eq!(
        reopened.session.assembly_mates.len(),
        1,
        "re-solve reuses the saved row"
    );
}

#[test]
fn parallel_refuses_sphere_centre_and_planar_face_mixed_references_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102, 103, 104, 105];
    let placements_before: Vec<_> = bodies
        .iter()
        .map(|id| body_placement(&controller, *id))
        .collect();
    let depth = undo_depth(&controller);
    let edge_b = edge_key(&controller, 101);
    let cases: [[(u128, Option<&str>); 2]; 7] = [
        [(103, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
        [(100, Some("brep:face:0/0")), (103, Some("brep:face:0/0"))],
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/1"))],
        [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/0"))],
        [(103, Some("brep:face:0/0")), (105, Some("brep:face:0/0"))],
        [(103, Some("brep:face:0/0")), (101, Some("brep:face:0/1"))],
        [(100, Some("brep:face:0/1")), (101, Some(edge_b.as_str()))],
    ];
    for refs in cases {
        select(&mut controller, &refs);
        let error = parallel(&mut controller).expect_err("invalid parallel reference");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.parallel_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{refs:?}");
        assert_eq!(undo_depth(&controller), depth, "{refs:?}");
    }
    for (index, id) in bodies.iter().enumerate() {
        assert_same_placement(
            &placements_before[index],
            &body_placement(&controller, *id),
            &format!("body {id} is untouched"),
        );
    }
}

#[test]
fn parallel_face_and_edge_sub_elements_still_align() {
    let mut controller = controller_with(database());
    let first_normal = plane_normal(&controller, 100, 1);
    let second_normal_before = plane_normal(&controller, 101, 1);
    assert!(
        dot(second_normal_before, first_normal).abs() < 1.0 - 1e-6,
        "initial face normals are not parallel"
    );
    select(
        &mut controller,
        &[(100, Some("brep:face:0/1")), (101, Some("brep:face:0/1"))],
    );
    parallel(&mut controller).expect("parallel face mate");
    let second_normal = plane_normal(&controller, 101, 1);
    assert!(
        (dot(second_normal, first_normal) - 1.0).abs() < 1e-9,
        "the face normals are parallel and same-directed: {second_normal:?}"
    );
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );

    let mut controller = controller_with(database());
    let first_edge = edge_direction(&controller, 100);
    let second_edge_before = edge_direction(&controller, 101);
    assert!(
        dot(second_edge_before, first_edge).abs() < 1.0 - 1e-6,
        "initial edge directions are not parallel"
    );
    let first_key = edge_key(&controller, 100);
    let second_key = edge_key(&controller, 101);
    select(
        &mut controller,
        &[
            (100, Some(first_key.as_str())),
            (101, Some(second_key.as_str())),
        ],
    );
    parallel(&mut controller).expect("parallel edge mate");
    let second_edge = edge_direction(&controller, 101);
    assert!(
        (dot(second_edge, first_edge) - 1.0).abs() < 1e-9,
        "the edge directions are parallel and same-directed: {second_edge:?}"
    );
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );
}

#[test]
fn whole_component_parallel_mate_keeps_its_local_x_behaviour() {
    let mut controller = controller_with(component_database());
    let first_x = component_local_x(&controller, 30);
    let second_x_before = component_local_x(&controller, 31);
    assert!(
        dot(second_x_before, first_x) < 1.0 - 1e-6,
        "initial local X axes differ"
    );
    let anchor_before = component_insertion(&controller, 31);
    let depth = undo_depth(&controller);
    select(&mut controller, &[(30, None), (31, None)]);
    parallel(&mut controller).expect("origin parallel mate");
    let second_x = component_local_x(&controller, 31);
    assert!(
        (dot(second_x, first_x) - 1.0).abs() < 1e-9,
        "the origin parallel mate copies the first local X: {second_x:?}"
    );
    let anchor_after = component_insertion(&controller, 31);
    assert!(
        length(sub(anchor_after, anchor_before)) < 1e-9,
        "the origin parallel mate keeps the insertion point"
    );
    assert_eq!(undo_depth(&controller), depth + 1);
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );
    assert!(controller.session.assembly_mates[0].sub_elements.is_empty());
}
