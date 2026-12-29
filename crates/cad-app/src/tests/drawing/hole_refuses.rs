
#[test]
fn hole_refuses_bad_payload_values_and_an_outside_centre_before_the_kernel() {
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before = revision(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Hole),
        CommandPayload::None,
    )
    .expect_err("no payload");
    assert!(refusal_text(error).starts_with("hole.invalid_payload"));

    for (input, code) in [
        (
            HoleInput {
                x: f64::NAN,
                ..blind()
            },
            "hole.coordinate",
        ),
        (
            HoleInput {
                y: f64::INFINITY,
                ..blind()
            },
            "hole.coordinate",
        ),
        (
            HoleInput {
                diameter: 0.0,
                ..blind()
            },
            "hole.diameter",
        ),
        (
            HoleInput {
                diameter: -1.0,
                ..blind()
            },
            "hole.diameter",
        ),
        (
            HoleInput {
                diameter: f64::NAN,
                ..blind()
            },
            "hole.diameter",
        ),
        (
            HoleInput {
                depth: Some(0.0),
                ..blind()
            },
            "hole.depth",
        ),
        (
            HoleInput {
                depth: Some(-1.0),
                ..blind()
            },
            "hole.depth",
        ),
        (
            HoleInput {
                depth: Some(f64::NAN),
                ..blind()
            },
            "hole.depth",
        ),
        (
            HoleInput {
                depth: Some(cad_kernel_adapter::MAX_EXTRUDE_DISTANCE + 1.0),
                ..blind()
            },
            "hole.depth",
        ),
        (HoleInput { x: 2.0, ..blind() }, "hole.outside_body"),
        (HoleInput { y: -0.5, ..blind() }, "hole.outside_body"),
    ] {
        let error = run_hole(&mut app, &mut session, input).expect_err(code);
        let text = refusal_text(error);
        assert!(text.starts_with(code), "{text}");
    }
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_cbore_refuses_bad_values_before_the_kernel_or_any_write() {
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before = revision(&app);
    let with_cbore = |diameter: f64, depth: f64, main_depth: Option<f64>| HoleInput {
        x: 0.5,
        y: 0.5,
        diameter: 0.4,
        depth: main_depth,
        counterbore: Some(HoleCounterbore { diameter, depth }),
        countersink: None,
        center_from_point: false,
        center_from_face: false,
        thread_nominal: None,
        thread_standard: None,
    };

    for (input, code) in [
        (with_cbore(0.4, 0.2, Some(0.5)), "hole.counterbore_diameter"),
        (with_cbore(0.2, 0.2, Some(0.5)), "hole.counterbore_diameter"),
        (
            with_cbore(f64::NAN, 0.2, Some(0.5)),
            "hole.counterbore_diameter",
        ),
        (
            with_cbore(f64::INFINITY, 0.2, Some(0.5)),
            "hole.counterbore_diameter",
        ),
        (with_cbore(0.8, 0.0, Some(0.5)), "hole.counterbore_depth"),
        (with_cbore(0.8, -0.2, Some(0.5)), "hole.counterbore_depth"),
        (
            with_cbore(0.8, f64::NAN, Some(0.5)),
            "hole.counterbore_depth",
        ),
        (
            with_cbore(0.8, f64::INFINITY, Some(0.5)),
            "hole.counterbore_depth",
        ),
        (
            with_cbore(0.8, cad_kernel_adapter::MAX_EXTRUDE_DISTANCE + 1.0, None),
            "hole.counterbore_depth",
        ),
        (with_cbore(0.8, 0.5, Some(0.5)), "hole.counterbore_depth"),
        (with_cbore(0.8, 0.6, Some(0.5)), "hole.counterbore_depth"),
    ] {
        let error = run_hole(&mut app, &mut session, input).expect_err(code);
        let text = refusal_text(error);
        assert!(text.starts_with(code), "{text}");
    }
    let error = run_hole(&mut app, &mut session, with_cbore(0.8, 0.5, Some(0.5)))
        .expect_err("a counterbore as deep as the blind hole");
    assert_eq!(
        refusal_text(error),
        "hole.counterbore_depth: the counterbore must be shallower than the blind hole"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_without_a_modeler_or_while_a_solid_boolean_runs_is_refused() {
    let (mut app, mut session) = app_with(vec![exact_target(BODY)]);
    select(&mut session, vec![ref_of(BODY)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, blind()).expect_err("no modeler");
    assert!(refusal_text(error).starts_with("unsupported-runtime: solid-modeler"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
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
    assert!(app.solid_boolean_running(), "the kernel slot is held");

    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, blind()).expect_err("kernel busy");
    assert!(
        refusal_text(error).starts_with("hole.kernel_busy:"),
        "the command must not queue behind the kernel"
    );
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(revision(&app), before);

    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();
}

#[test]
fn hole_is_work_only_and_refused_in_viewer_mode() {
    assert!(
        CommandId::Extended(ExtendedCommandId::Hole).requires_work_mode(),
        "HOLE writes the body, so Viewer refuses it"
    );
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, blind()).expect_err("Viewer");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_csink_cuts_the_cone_frustum_first_then_the_main_hole_in_one_undo_step() {
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before_revision = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            x: 0.5,
            y: 0.5,
            diameter: 0.4,
            depth: Some(0.5),
            counterbore: None,
            countersink: Some(HoleCountersink {
                diameter: 0.8,
                angle: 90.0,
            }),
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        },
    )
    .expect("HOLE CSINK");
    assert_eq!(outcome.objects, vec![ObjectId(BODY)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities,
        "the target is replaced in place, not duplicated"
    );
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the final subtract was stored"
    );
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 4, "primitive, subtract, extrude, subtract");
    let HoleCall::Primitive {
        spec:
            PrimitiveSpec::Cone {
                origin,
                radius_bottom,
                radius_top,
                height,
            },
    } = &recorded[0]
    else {
        panic!("the first call must be the countersink cone primitive");
    };
    assert!((origin.x - 0.5).abs() < 1e-9);
    assert!((origin.y - 0.5).abs() < 1e-9);
    // h = (0.4 - 0.2) / tan(45 deg) = 0.2; the cone bottom sits at 1.0 - 0.2.
    assert!((height - 0.2).abs() < 1e-9);
    assert!((origin.z - 0.8).abs() < 1e-9);
    assert!(
        (radius_bottom - 0.2).abs() < 1e-9,
        "bottom is the main radius"
    );
    assert!(
        (radius_top - 0.4).abs() < 1e-9,
        "top is the countersink radius"
    );
    let HoleCall::Subtract { left, right } = &recorded[1] else {
        panic!("the second call must subtract the cone from the target");
    };
    assert_eq!(
        left.shells[0].id, 0,
        "the first subtract starts from the target"
    );
    assert_eq!(
        right.shells[0].id, 0,
        "the cone cutter comes from the primitive"
    );
    let HoleCall::Extrude {
        profile, distance, ..
    } = &recorded[2]
    else {
        panic!("the third call must be the main hole extrusion");
    };
    let BrepCurve::Circle { radius, .. } = &profile[0] else {
        panic!("the main hole profile must be a circle");
    };
    assert!(
        (radius - 0.2).abs() < 1e-9,
        "the main radius is its diameter / 2"
    );
    assert!(
        (distance - 0.5).abs() < 1e-9,
        "the main blind depth follows the cone"
    );
    let HoleCall::Subtract { left, right } = &recorded[3] else {
        panic!("the fourth call must subtract the main hole from the intermediate body");
    };
    assert_eq!(
        left.shells[0].id, SHIFTED_SHELL,
        "the second subtract starts from the intermediate body"
    );
    assert_eq!(right.shells[0].id, 0);
    let applied = outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "hole.applied");
    assert!(applied, "the success is reported");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "one undo restores the exact pre-hole body"
    );
}
#[test]
fn hole_csink_with_a_through_hole_does_not_bound_the_cone_by_body_height() {
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            x: 0.5,
            y: 0.5,
            diameter: 0.4,
            depth: None,
            counterbore: None,
            countersink: Some(HoleCountersink {
                diameter: 0.8,
                angle: 20.0,
            }),
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        },
    )
    .expect("THROUGH CSINK");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 4);
    let expected = 0.2 / (10.0_f64).to_radians().tan();
    assert!(expected > 1.0, "the cone is deeper than the unit body");
    let HoleCall::Primitive {
        spec: PrimitiveSpec::Cone { origin, height, .. },
    } = &recorded[0]
    else {
        panic!("the first call must be the countersink cone primitive");
    };
    assert!((*height - expected).abs() < 1e-9);
    assert!((origin.z - (1.0 - expected)).abs() < 1e-9);
    let HoleCall::Extrude { distance, .. } = &recorded[2] else {
        panic!("the third call must be the main hole extrusion");
    };
    assert!(
        (distance - 2.0).abs() < 1e-9,
        "unit height 1 + max(0.25, 1.0) margin = 2.0"
    );
}

#[test]
fn hole_csink_refuses_bad_values_before_the_kernel_or_any_write() {
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before = revision(&app);
    let with_csink = |diameter: f64, angle: f64, main_depth: Option<f64>| HoleInput {
        x: 0.5,
        y: 0.5,
        diameter: 0.4,
        depth: main_depth,
        counterbore: None,
        countersink: Some(HoleCountersink { diameter, angle }),
        center_from_point: false,
        center_from_face: false,
        thread_nominal: None,
        thread_standard: None,
    };

    for (diameter, angle, main_depth, code) in [
        (0.4, 90.0, Some(0.5), "hole.countersink_diameter"),
        (0.2, 90.0, Some(0.5), "hole.countersink_diameter"),
        (f64::NAN, 90.0, Some(0.5), "hole.countersink_diameter"),
        (f64::INFINITY, 90.0, Some(0.5), "hole.countersink_diameter"),
        (0.8, 0.0, Some(0.5), "hole.countersink_angle"),
        (0.8, -10.0, Some(0.5), "hole.countersink_angle"),
        (0.8, 180.0, Some(0.5), "hole.countersink_angle"),
        (0.8, 200.0, Some(0.5), "hole.countersink_angle"),
        (0.8, f64::NAN, Some(0.5), "hole.countersink_angle"),
        (0.8, f64::INFINITY, Some(0.5), "hole.countersink_angle"),
        (0.8, 1e-320, None, "hole.countersink_depth"),
        (0.8, 1e-6, None, "hole.countersink_depth"),
        (0.8, 90.0, Some(0.2), "hole.countersink_depth"),
        (0.8, 90.0, Some(0.1), "hole.countersink_depth"),
    ] {
        let error = run_hole(
            &mut app,
            &mut session,
            with_csink(diameter, angle, main_depth),
        )
        .expect_err(code);
        let text = refusal_text(error);
        assert!(text.starts_with(code), "{text}");
    }
    let error = run_hole(&mut app, &mut session, with_csink(0.8, 90.0, Some(0.2)))
        .expect_err("a countersink as deep as the blind hole");
    assert_eq!(
        refusal_text(error),
        "hole.countersink_depth: the countersink must be shallower than the blind hole"
    );

    let both = HoleInput {
        x: 0.5,
        y: 0.5,
        diameter: 0.4,
        depth: Some(0.5),
        counterbore: Some(HoleCounterbore {
            diameter: 0.8,
            depth: 0.2,
        }),
        countersink: Some(HoleCountersink {
            diameter: 0.8,
            angle: 90.0,
        }),
        center_from_point: false,
        center_from_face: false,
        thread_nominal: None,
        thread_standard: None,
    };
    let error = run_hole(&mut app, &mut session, both).expect_err("CBORE and CSINK together");
    assert!(
        refusal_text(error).starts_with("hole.counterbore_csink"),
        "CBORE and CSINK are mutually exclusive"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}
