#![allow(unused_imports, unused_macros)]
//! 3DALIGN's rigid 3D point-frame transform contracts: the orthonormal
//! determinant-+1 rotation, the in-place multi-kind application, identity
//! no-op, undo/redo and the no-scaling rule.

use super::*;

fn exec_align3d(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::ThreeDAlign),
        payload,
    )
}

fn direction(start: Point3, end: Point3) -> Point3 {
    p3(end.x - start.x, end.y - start.y, end.z - start.z)
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn len(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}

#[test]
pub(crate) fn align3d_three_pairs_transform_line_circle_arc_insert_and_body_in_place() {
    // The pairs are a proper 90°-about-X ∘ 90°-about-Z rotation plus the
    // translation (10,20,30): source triangle in the XY plane, destination
    // triangle in the XZ plane, so this is genuinely 3D (non-coplanar).
    let (mut app, mut session) = align3d_app();
    select_ids(&mut session, &[1, 2, 3, 4, 5, 6]);
    let before: Vec<DbEntity> = (1..=6).map(|id| stored(&app, id)).collect();
    let revision_before = revision(&app);
    let entity_count_before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = exec_align3d(&mut app, &mut session, align3d_payload(sources(), dests()))
        .expect("a congruent 3D triangle pair maps rigidly");
    assert!(outcome.objects.is_empty(), "3DALIGN transforms in place");
    assert!(outcome.changes.is_some(), "one ChangeSet");
    assert!(
        outcome
            .diagnostics
            .iter()
            .all(|diagnostic| !diagnostic.code.starts_with("drawing.align3d")),
        "a top-level model selection emits no instance/sub-element diagnostic: {:?}",
        outcome.diagnostics
    );

    // LINE (0,0,0)-(1,0,0) on layer 0 and LINE (0,0,0)-(0,1,0) on layer 7.
    let (start, end) = line_of(&app, 1);
    assert!(near(start, expected(p3(0.0, 0.0, 0.0))), "{start:?}");
    assert!(near(end, expected(p3(1.0, 0.0, 0.0))), "{end:?}");
    let (start, end) = line_of(&app, 2);
    assert!(near(start, expected(p3(0.0, 0.0, 0.0))), "{start:?}");
    assert!(near(end, expected(p3(0.0, 1.0, 0.0))), "{end:?}");

    // CIRCLE: the centre moves as a point, the normal rotates, the radius and
    // the exact-kind similarity are preserved (no scaling).
    match geometry(&app, 3) {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            assert!(near(center, expected(p3(1.0, 1.0, 0.0))), "{center:?}");
            assert!(near(normal, p3(0.0, -1.0, 0.0)), "{normal:?}");
            assert!((radius - 2.0).abs() < 1e-9, "radius {radius}");
        }
        other => panic!("expected a CIRCLE, got {other:?}"),
    }

    // ARC: the centre/normal/radius/sweep transform honestly and the start
    // point is the rotated source start point (the arc is not flattened).
    match geometry(&app, 4) {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            assert!(near(center, expected(p3(0.0, 0.0, 0.0))), "{center:?}");
            assert!(near(normal, p3(0.0, -1.0, 0.0)), "{normal:?}");
            assert!((radius - 1.0).abs() < 1e-9, "radius {radius}");
            assert!(
                (sweep - std::f64::consts::FRAC_PI_2).abs() < 1e-9,
                "sweep {sweep}"
            );
            let start_point = arc_start_point(center, normal, radius, start);
            assert!(
                near(start_point, expected(p3(1.0, 0.0, 0.0))),
                "arc start {start_point:?}"
            );
        }
        other => panic!("expected an ARC, got {other:?}"),
    }

    // INSERT: the placement composes with the rigid transform, so the block
    // origin maps through the new transform (the block definition is reused).
    match geometry(&app, 5) {
        SemanticGeometry::Insert {
            block, transform, ..
        } => {
            assert_eq!(block, cad_domain::BlockId(0));
            assert!(
                near(
                    transform.apply_point(p3(0.0, 0.0, 0.0)),
                    expected(p3(2.0, 3.0, 4.0))
                ),
                "{:?}",
                transform.apply_point(p3(0.0, 0.0, 0.0))
            );
            assert!(
                near(
                    transform.apply_point(p3(1.0, 0.0, 0.0)),
                    expected(p3(3.0, 3.0, 4.0))
                ),
                "{:?}",
                transform.apply_point(p3(1.0, 0.0, 0.0))
            );
        }
        other => panic!("expected an INSERT, got {other:?}"),
    }

    // Body3d: the display edges are mapped as points; the unavailable exact
    // claim is kept verbatim (never upgraded to a fabricated B-rep).
    match geometry(&app, 6) {
        SemanticGeometry::Body3d(body) => {
            assert_eq!(body.kind, BodyKind::Wire);
            match &body.exact {
                BodyExact::Unavailable { reason } => assert_eq!(reason, "test wire body"),
                other => panic!("the exact claim must stay Unavailable, got {other:?}"),
            }
            assert_eq!(body.display.edges.len(), 1);
            assert!(near(body.display.edges[0][0], expected(p3(0.0, 0.0, 0.0))));
            assert!(near(body.display.edges[0][1], expected(p3(0.0, 0.0, 1.0))));
            assert!(body.display.mesh.vertices.is_empty());
        }
        other => panic!("expected a Body3d, got {other:?}"),
    }

    // Layer/space/draw_order/type key are preserved for every transformed row.
    let expected_rows: [(u128, u128, SpaceId, i64); 6] = [
        (1, 0, SpaceId::Model, 1),
        (2, 7, SpaceId::Model, 2),
        (3, 0, SpaceId::Model, 3),
        (4, 7, SpaceId::Model, 4),
        (5, 0, SpaceId::Model, 5),
        (6, 7, SpaceId::Model, 6),
    ];
    for (id, layer, space, order) in expected_rows {
        let row = stored(&app, id);
        assert_eq!(row.layer, LayerId(layer), "layer of entity {id}");
        assert_eq!(row.space, space, "space of entity {id}");
        assert_eq!(row.draw_order, order, "draw order of entity {id}");
        let before_row = before.iter().find(|row| row.id == EntityId(id)).unwrap();
        assert_eq!(
            row.object.type_key, before_row.object.type_key,
            "type key of entity {id}"
        );
    }

    // One transaction, one undo step, no copies.
    assert_eq!(revision(&app).0, revision_before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        entity_count_before,
        "3DALIGN transforms in place"
    );

    // Undo restores every row exactly; Redo re-applies the same transform.
    let after: Vec<DbEntity> = (1..=6).map(|id| stored(&app, id)).collect();
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    for (index, id) in (1..=6).enumerate() {
        assert_eq!(stored(&app, id), before[index], "undo restores entity {id}");
    }
    assert_eq!(undo_depth(&app), 0);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    for (index, id) in (1..=6).enumerate() {
        assert_eq!(
            stored(&app, id),
            after[index],
            "redo re-applies entity {id}"
        );
    }
    assert_eq!(undo_depth(&app), 1);
}

#[test]
pub(crate) fn align3d_transform_is_orthonormal_with_determinant_one_and_maps_the_pairs() {
    // Three basis LINEs from the origin let the test read the linear part of
    // the transform back out as the transformed world axes.
    let (mut app, mut session) = basis_app();
    select_ids(&mut session, &[1, 2, 3]);
    exec_align3d(&mut app, &mut session, align3d_payload(sources(), dests()))
        .expect("a congruent 3D triangle pair maps rigidly");
    let (origin1, e1) = line_of(&app, 1);
    let (origin2, e2) = line_of(&app, 2);
    let (origin3, e3) = line_of(&app, 3);
    assert!(near(origin1, expected(p3(0.0, 0.0, 0.0))));
    assert!(near(origin2, expected(p3(0.0, 0.0, 0.0))));
    assert!(near(origin3, expected(p3(0.0, 0.0, 0.0))));
    let columns = [
        direction(origin1, e1),
        direction(origin2, e2),
        direction(origin3, e3),
    ];

    // Orthonormal columns: unit length and pairwise orthogonal.
    for (index, column) in columns.iter().enumerate() {
        assert!(
            (len(*column) - 1.0).abs() < 1e-9,
            "column {index} {column:?}"
        );
    }
    assert!(dot(columns[0], columns[1]).abs() < 1e-9);
    assert!(dot(columns[1], columns[2]).abs() < 1e-9);
    assert!(dot(columns[0], columns[2]).abs() < 1e-9);

    // Proper rotation: the determinant (first column · (second × third)) is +1.
    let cross23 = p3(
        columns[1].y * columns[2].z - columns[1].z * columns[2].y,
        columns[1].z * columns[2].x - columns[1].x * columns[2].z,
        columns[1].x * columns[2].y - columns[1].y * columns[2].x,
    );
    let determinant = dot(columns[0], cross23);
    assert!(
        (determinant - 1.0).abs() < 1e-9,
        "expected a proper rotation, got det {determinant}"
    );

    // The three basis endpoints are the three destination points when the
    // source points are (0,0,0), (1,0,0) and (0,1,0): the pair mapping holds,
    // including the origin -> destination translation column.
    let p2 = p3(1.0, 0.0, 0.0);
    let p3_source = p3(0.0, 1.0, 0.0);
    assert!(near(e1, expected(p2)), "{e1:?}");
    assert!(near(e2, expected(p3_source)), "{e2:?}");
}

#[test]
pub(crate) fn align3d_maps_a_mirror_order_triangle_by_a_proper_3d_rotation() {
    // The 2D ALIGN three-pair form refuses this pair as `align.mirrored`: a
    // +Z-plane rotation cannot flip the triangle. In full 3D the pair is
    // reachable by a proper 180° rotation about the shared first edge (the X
    // axis here), so 3DALIGN maps it exactly and never reflects.
    let (mut app, mut session) = basis_app();
    select_ids(&mut session, &[1, 2, 3]);
    exec_align3d(
        &mut app,
        &mut session,
        align3d_payload(sources(), mirror_order_dests()),
    )
    .expect("a mirror-order 3D pair is a proper 180° rotation about the shared edge");
    let (_, e1) = line_of(&app, 1);
    let (_, e2) = line_of(&app, 2);
    let (_, e3) = line_of(&app, 3);
    assert!(near(e1, p3(1.0, 0.0, 0.0)), "e1 -> {e1:?}");
    assert!(near(e2, p3(0.0, -1.0, 0.0)), "e2 -> {e2:?}");
    assert!(near(e3, p3(0.0, 0.0, -1.0)), "e3 -> {e3:?}");
    let columns = [e1, e2, e3];
    let cross23 = p3(
        columns[1].y * columns[2].z - columns[1].z * columns[2].y,
        columns[1].z * columns[2].x - columns[1].x * columns[2].z,
        columns[1].x * columns[2].y - columns[1].y * columns[2].x,
    );
    let determinant = dot(columns[0], cross23);
    assert!(
        (determinant - 1.0).abs() < 1e-9,
        "the mirror-order pair is a proper rotation, det {determinant}"
    );
}

#[test]
pub(crate) fn align3d_identity_point_pairs_are_a_named_no_op() {
    let (mut app, mut session) = align3d_app();
    select_ids(&mut session, &[1]);
    let before = revision(&app);
    let outcome = exec_align3d(
        &mut app,
        &mut session,
        align3d_payload(sources(), sources()),
    )
    .expect("an identity alignment is a success");
    assert!(outcome.changes.is_none(), "no ChangeSet");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "3dalign.unchanged");
    assert_eq!(revision(&app), before, "no revision bump");
    assert_eq!(undo_depth(&app), 0, "no undo entry");
    let (start, end) = line_of(&app, 1);
    assert!(
        near(start, p3(0.0, 0.0, 0.0)) && near(end, p3(1.0, 0.0, 0.0)),
        "the geometry is untouched"
    );
}

#[test]
pub(crate) fn align3d_three_pairs_never_scales_even_when_align_scale_is_true() {
    // Three point pairs never scale (AutoCAD offers the Scale prompt only for
    // two pairs). A 2× destination triangle is refused by name even with the
    // session AlignScale flag on, exactly like the 2D ALIGN three-pair form.
    let (mut app, mut session) = align3d_app();
    select_ids(&mut session, &[1]);
    session
        .set_tool_parameter(ToolParameter::AlignScale, ToolValue::Flag(true))
        .expect("AlignScale is admitted");
    let before = revision(&app);
    let doubled = [
        p3(10.0, 20.0, 30.0),
        p3(10.0, 20.0, 32.0),
        p3(8.0, 20.0, 30.0),
    ];
    let error = exec_align3d(&mut app, &mut session, align3d_payload(sources(), doubled))
        .expect_err("a 2× destination triangle is not congruent");
    assert_invalid_code(error, "3dalign.non_congruent");
    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(undo_depth(&app), 0, "a refusal records no history");
    let (start, end) = line_of(&app, 1);
    assert!(near(start, p3(0.0, 0.0, 0.0)) && near(end, p3(1.0, 0.0, 0.0)));
}
