
#[test]
fn mixed_body_and_plain_sources_keep_order_and_count_only_approximations() {
    let body_one = exact_body_entity(
        10,
        single_face_brep(
            vec![
                xy_circle(10.0, 10.0, 2.0),
                line_curve((5.0, 15.0, 0.0), (25.0, 15.0, 0.0)),
            ],
            None,
        ),
    );
    let plain_line = ent(
        20,
        SemanticGeometry::Line {
            start: point(10.0, 5.0),
            end: point(20.0, 5.0),
        },
        20,
    );
    let plain_circle = ent(
        30,
        SemanticGeometry::Circle {
            center: point(18.0, 15.0),
            normal: point3(0.0, 0.0, 1.0),
            radius: 3.0,
        },
        30,
    );
    let body_two = exact_body_entity(40, single_face_brep(vec![xy_circle(25.0, 10.0, 4.0)], None));
    let (mut app, mut session) = sheet_app(vec![body_one, plain_line, plain_circle, body_two]);
    make_sheet(&mut app, &mut session);
    let outcome = detail_circle(&mut app, &mut session, 15.0, 15.0, 15.0).expect("mixed detail");
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert_eq!(outcome.diagnostics[1].message, ONE_APPROX);

    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let lines = detail_lines(&d, layer);
    assert!(
        lines.len() > 2,
        "expected 2 exact clipped segments plus the sampled body circle chords"
    );
    // Source order: body 10 (circle first, then line), plain LINE, plain
    // CIRCLE, body 40 (crossing circle). The detail layer writes segments
    // before exact curves.
    assert_segment(
        &lines[0].geometry,
        ((5.0, 15.0), (25.0, 15.0)),
        "body LINE edge first",
    );
    assert_segment(
        &lines[1].geometry,
        ((10.0, 5.0), (20.0, 5.0)),
        "plain LINE second",
    );
    assert_eq!(
        detail_circles(&d, layer),
        vec![
            (10.0, 10.0, 1.0, 2.0),
            (15.0, 15.0, 1.0, 15.0),
            (18.0, 15.0, 1.0, 3.0),
        ],
        "exact body circle, exact plain circle and the boundary circle"
    );
    assert_eq!(
        outcome.objects.len(),
        lines.len() + 6,
        "lines + 3 circles + label + marker circle + marker label"
    );
}

#[test]
fn bottom_face_xy_arc_with_negative_normal_is_copied_in_the_positive_z_frame() {
    let arc = BrepCurve::Arc {
        center: point3(20.0, 15.0, 0.0),
        normal: point3(0.0, 0.0, -1.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
        start: point3(15.0, 15.0, 0.0),
        end: point3(20.0, 20.0, 0.0),
    };
    let (mut app, mut session) = sheet_app(vec![exact_body_entity(
        10,
        single_face_brep(vec![arc], None),
    )]);
    make_sheet(&mut app, &mut session);
    let outcome = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0).expect("arc detail");
    assert_eq!(outcome.diagnostics.len(), 1, "inside arc is exact");
    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let arcs: Vec<DbEntity> = layer_rows(&d, layer)
        .into_iter()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Arc { .. }))
        .collect();
    assert_eq!(arcs.len(), 1);
    assert_eq!(arcs[0].object.type_key, "AcDbArc");
    match &arcs[0].geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            assert!(
                close(center.x, 20.0) && close(center.y, 15.0) && close(center.z, 0.0),
                "center {center:?}"
            );
            assert!(
                close(normal.x, 0.0) && close(normal.y, 0.0) && close(normal.z, 1.0),
                "normal {normal:?}"
            );
            assert!(close(*radius, 5.0));
            assert!(close(*start, std::f64::consts::PI), "start {start}");
            assert!(close(*sweep, -std::f64::consts::FRAC_PI_2), "sweep {sweep}");
            let (sx, sy) = (
                center.x + radius * start.cos(),
                center.y + radius * start.sin(),
            );
            let end = start + sweep;
            let (ex, ey) = (center.x + radius * end.cos(), center.y + radius * end.sin());
            assert!(close(sx, 15.0) && close(sy, 15.0), "start ({sx}, {sy})");
            assert!(close(ex, 20.0) && close(ey, 20.0), "end ({ex}, {ey})");
        }
        other => panic!("expected an Arc, got {other:?}"),
    }
}

#[test]
fn exact_body_edge_copies_survive_save_and_reinstall() {
    use crate::host::HostController;
    use crate::PersistenceState;
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(cylinder_body_entity(10)).unwrap();
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = std::sync::Arc::new(b.finish().unwrap());
    let viewport = source.viewport_id;
    source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::MakeDrawing,
                document,
                viewport,
                payload: CommandPayload::None,
            },
        )
        .expect("MAKEDRAWING");
    source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::DetailView,
                document,
                viewport,
                payload: CommandPayload::DetailView(crate::DetailViewInput::Circle {
                    center: [20.0, 15.0],
                    radius: 30.0,
                    scale: None,
                }),
            },
        )
        .expect("DETAILVIEW");
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("detail-body-edges".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let layer = detail_layer(&drawing);
    let rows = layer_rows(&drawing, layer);
    assert_eq!(
        rows.len(),
        3,
        "two exact body circle copies + the boundary circle"
    );
    assert_eq!(
        detail_circles(&drawing, layer),
        vec![
            (20.0, 15.0, -1.0, 5.0),
            (20.0, 15.0, 1.0, 5.0),
            (20.0, 15.0, 1.0, 30.0),
        ]
    );
}
