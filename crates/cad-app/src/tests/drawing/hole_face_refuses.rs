
#[test]
fn hole_face_refuses_bad_selections_before_the_kernel_or_any_write() {
    let line_entity = line(1502, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
    let mut cases: Vec<(&str, Vec<DbEntity>, Vec<SelectionRef>, &str)> = vec![
        (
            "no selection",
            vec![exact_target(BODY)],
            vec![],
            "hole.face_selection",
        ),
        (
            "only a whole body",
            vec![exact_target(BODY)],
            vec![ref_of(BODY)],
            "hole.face_selection",
        ),
        (
            "an edge key",
            vec![exact_target(BODY)],
            vec![super::chamfer_edge::face_ref(
                BODY,
                "mesh:edge-vertices:0:1",
            )],
            "hole.face_selection",
        ),
        (
            "two face refs",
            vec![exact_target(BODY)],
            vec![face_of(BODY, 0, 1), face_of(BODY, 0, 3)],
            "hole.face_selection",
        ),
        (
            "a block-instance path",
            vec![exact_target(BODY)],
            vec![SelectionRef {
                instance: InstancePath(vec![EntityId(9)]),
                ..face_of(BODY, 0, 1)
            }],
            "hole.face_selection",
        ),
        (
            "a foreign-document ref",
            vec![exact_target(BODY)],
            vec![SelectionRef {
                document: DocumentId(2),
                ..face_of(BODY, 0, 1)
            }],
            "hole.face_selection",
        ),
        (
            "a missing face id",
            vec![exact_target(BODY)],
            vec![face_of(BODY, 0, 99)],
            "hole.face_selection",
        ),
        (
            "a missing shell id",
            vec![exact_target(BODY)],
            vec![face_of(BODY, 9, 0)],
            "hole.face_selection",
        ),
        (
            "a malformed key",
            vec![exact_target(BODY)],
            vec![super::chamfer_edge::face_ref(BODY, "brep:face:0")],
            "hole.face_selection",
        ),
        (
            "a non-body entity",
            vec![exact_target(BODY), line_entity],
            vec![super::chamfer_edge::face_ref(1502, "brep:face:0/0")],
            "hole.face_selection",
        ),
        (
            "a cylinder face",
            vec![cylinder_face_body()],
            vec![face_of(BODY, 0, 1)],
            "hole.face_plane",
        ),
        (
            "a face with no loops",
            vec![empty_face_body()],
            vec![face_of(BODY, 0, 1)],
            "hole.face_empty",
        ),
    ];
    for (label, entities, refs, code) in cases.drain(..) {
        let (mut app, mut session, calls) = face_fixture(entities);
        select(&mut session, refs);
        let before = revision(&app);
        let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err(label);
        let text = refusal_text(error);
        assert!(text.starts_with(code), "{label}: {text}");
        assert_eq!(revision(&app), before, "{label}: no revision");
        assert!(!app.can_undo(&DocumentId(1)), "{label}: no undo");
        assert!(calls.lock().unwrap().is_empty(), "{label}: no kernel call");
    }

    // A paper-space body cannot supply a model-space face.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(0),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    let mut paper = exact_target(BODY);
    paper.space = SpaceId::Paper(cad_domain::LayoutId(0));
    builder.insert_entity(paper).unwrap();
    let (mut app, mut session, _) = crate::tests::inquiry::app_from_builder(builder);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5)))
        .expect_err("a paper-space body");
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_selection"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

fn cylinder_face_body() -> DbEntity {
    let (entity, _) = with_exact(exact_target(BODY), |brep| {
        top_face_mut(brep).surface = BrepSurface::Cylinder {
            origin: p(0.5, 0.5, 0.0),
            axis: p(0.0, 0.0, 1.0),
            ref_dir: p(1.0, 0.0, 0.0),
            radius: 0.5,
        };
    });
    entity
}

fn empty_face_body() -> DbEntity {
    let (entity, _) = with_exact(exact_target(BODY), |brep| {
        top_face_mut(brep).loops.clear();
    });
    entity
}

fn with_display_mesh(mut entity: DbEntity, edit: impl FnOnce(&mut cad_domain::Mesh)) -> DbEntity {
    let SemanticGeometry::Body3d(body) = &mut entity.geometry else {
        panic!("the fixture body is a Body3d");
    };
    edit(&mut body.display.mesh);
    entity
}

#[test]
fn hole_face_refuses_bad_payload_combinations_before_the_kernel() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let cases = [
        (
            HoleInput {
                center_from_point: true,
                ..face_hole(0.4, Some(0.5))
            },
            "hole.invalid_payload",
        ),
        (face_hole(0.0, Some(0.5)), "hole.diameter"),
        (face_hole(f64::NAN, Some(0.5)), "hole.diameter"),
        (face_hole(0.4, Some(0.0)), "hole.depth"),
        (
            face_hole(0.4, Some(cad_kernel_adapter::MAX_EXTRUDE_DISTANCE + 1.0)),
            "hole.depth",
        ),
        (face_hole(0.4, Some(f64::NAN)), "hole.depth"),
    ];
    for (input, code) in cases {
        let error = run_hole(&mut app, &mut session, input).expect_err(code);
        let text = refusal_text(error);
        assert!(text.starts_with(code), "{text}");
    }
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_face_through_refuses_non_positive_or_too_large_a_projection_before_the_kernel() {
    // The display vertices are world coordinates: a vertex far below the top
    // face makes the through distance exceed MAX_EXTRUDE_DISTANCE.
    let far = with_display_mesh(exact_target(BODY), |mesh| {
        mesh.vertices[0].z = -900_000.0;
    });
    let (mut app_far, mut session_far, calls_far) = face_fixture(vec![far]);
    select(&mut session_far, vec![face_of(BODY, 0, 1)]);
    let before_far = revision(&app_far);
    let error = run_hole(&mut app_far, &mut session_far, face_hole(0.4, None))
        .expect_err("too-large through distance");
    assert!(refusal_text(error).starts_with("hole.distance_invalid"));
    assert_eq!(revision(&app_far), before_far, "no revision");
    assert!(!app_far.can_undo(&DocumentId(1)));
    assert!(calls_far.lock().unwrap().is_empty(), "no kernel call");

    // All vertices above the top face project negatively onto the inward normal.
    let above = with_display_mesh(exact_target(BODY), |mesh| {
        for vertex in &mut mesh.vertices {
            vertex.z = 5.0;
        }
    });
    let (mut app_above, mut session_above, calls_above) = face_fixture(vec![above]);
    select(&mut session_above, vec![face_of(BODY, 0, 1)]);
    let before_above = revision(&app_above);
    let error = run_hole(&mut app_above, &mut session_above, face_hole(0.4, None))
        .expect_err("negative projection");
    assert!(refusal_text(error).starts_with("hole.distance_invalid"));
    assert_eq!(revision(&app_above), before_above, "no revision");
    assert!(!app_above.can_undo(&DocumentId(1)));
    assert!(calls_above.lock().unwrap().is_empty(), "no kernel call");

    // No display vertices at all is also a distance refusal.
    let empty = with_display_mesh(exact_target(BODY), |mesh| *mesh = Default::default());
    let (mut app_empty, mut session_empty, calls_empty) = face_fixture(vec![empty]);
    select(&mut session_empty, vec![face_of(BODY, 0, 1)]);
    let before_empty = revision(&app_empty);
    let error = run_hole(&mut app_empty, &mut session_empty, face_hole(0.4, None))
        .expect_err("no display vertices");
    assert!(refusal_text(error).starts_with("hole.distance_invalid"));
    assert_eq!(revision(&app_empty), before_empty, "no revision");
    assert!(!app_empty.can_undo(&DocumentId(1)));
    assert!(calls_empty.lock().unwrap().is_empty(), "no kernel call");
}

#[test]
fn hole_face_is_refused_without_a_modeler_busy_or_in_viewer_mode() {
    let (mut app, mut session) = app_with(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error =
        run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err("no modeler");
    assert!(refusal_text(error).starts_with("unsupported-runtime: solid-modeler"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let release = Arc::new(AtomicBool::new(false));
    let operands: Vec<crate::tasks::SolidBooleanOperand> = {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let entity = drawing.entity(EntityId(BODY)).expect("body").clone();
        vec![crate::tasks::SolidBooleanOperand {
            id: entity.id,
            revision: entity.object.revision,
            brep: unit_box(),
            snapshot: entity,
        }]
    };
    let plan = crate::tasks::SolidBooleanPlan {
        document: DocumentId(1),
        op: BooleanOp::Union,
        layer: LayerId(0),
        space: SpaceId::Model,
        draw_order: 0,
        operands,
    };
    app.start_solid_boolean(
        plan,
        Arc::new(super::chamfer_edge::BlockingBooleanModeler {
            release: release.clone(),
        }),
    )
    .expect("start a blocking boolean");
    let before = revision(&app);
    let error =
        run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err("kernel busy");
    assert!(refusal_text(error).starts_with("hole.kernel_busy:"));
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(revision(&app), before);
    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();

    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err("Viewer");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_face_kernel_failure_maps_to_the_stable_refusal_and_writes_nothing() {
    let (mut app, mut session, calls) = face_fixture_with(vec![exact_target(BODY)], true);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5)))
        .expect_err("the transform fails");
    let text = refusal_text(error);
    assert!(text.starts_with("solid.kernel_failed"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(stored_shell_id(&app), 0, "no result was committed");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(
        recorded.len(),
        2,
        "extrude then the failed transform; no subtract"
    );
    assert!(matches!(recorded[0], FaceHoleCall::Extrude { .. }));
    assert!(matches!(recorded[1], FaceHoleCall::Transform { .. }));
}
