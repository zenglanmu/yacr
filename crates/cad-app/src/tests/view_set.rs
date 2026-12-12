//! `cad_set_view` placement contracts: fitted presets and absolute cameras,
//! mode/projection agreement, history and the empty-space refusal.
use super::*;

fn viewport(app: &Application) -> &Viewport {
    &app.workspace.viewports[&ViewportId(1)]
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    placement: ViewPlacement,
) -> CadResult<()> {
    app.execute(
        session,
        command(CommandId::SetView, CommandPayload::SetView(placement)),
    )
    .map(|_| ())
}

fn perspective(fov: f64) -> Projection {
    Projection::perspective(fov).unwrap()
}

#[test]
fn an_overview_preset_frames_the_bounds_and_enters_3d() {
    let (mut app, mut session) = application_with_bounds(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 10.0,
            y: 20.0,
            z: 30.0,
        },
    );
    let before = viewport(&app).camera;
    run(
        &mut app,
        &mut session,
        ViewPlacement::Preset(ViewPreset::Overview),
    )
    .unwrap();

    let vp = viewport(&app);
    assert_eq!(vp.view_mode.kind(), ProjectionKind::ThreeD);
    assert!(!vp.camera.projection.is_orthographic());
    assert_eq!(
        vp.camera.target,
        Point3 {
            x: 5.0,
            y: 10.0,
            z: 15.0
        },
        "the preset targets the bounds centre, z included"
    );
    let forward = camera::normalize3(camera::sub(vp.camera.eye, vp.camera.target)).unwrap();
    let expected = StandardView::Isometric.eye_offset();
    assert!((forward.x - expected.x).abs() < 1e-9);
    assert!((forward.y - expected.y).abs() < 1e-9);
    assert!((forward.z - expected.z).abs() < 1e-9);
    assert_eq!(vp.camera.up, StandardView::Isometric.up_hint());
    assert!(vp.camera.distance() > 0.0 && vp.camera.distance().is_finite());
    assert_eq!(
        vp.view_mode.saved_2d_camera(),
        before,
        "entering 3D keeps the exact 2D camera for the return trip"
    );
}

#[test]
fn a_plan_preset_returns_to_the_fitted_2d_top_view() {
    let (mut app, mut session) = application_with_bounds(
        Point3 {
            x: -5.0,
            y: -5.0,
            z: 0.0,
        },
        Point3 {
            x: 5.0,
            y: 5.0,
            z: 0.0,
        },
    );
    run(
        &mut app,
        &mut session,
        ViewPlacement::Preset(ViewPreset::Overview),
    )
    .unwrap();
    run(
        &mut app,
        &mut session,
        ViewPlacement::Preset(ViewPreset::Plan),
    )
    .unwrap();

    let vp = viewport(&app);
    assert_eq!(vp.view_mode.kind(), ProjectionKind::TwoD);
    assert!(vp.camera.projection.is_orthographic());
    assert_eq!(
        vp.camera.target,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0
        }
    );
    assert_eq!(
        vp.camera.up,
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0
        }
    );
    match vp.view_mode {
        ViewMode2d3d::TwoD { saved } => assert_eq!(saved, vp.camera),
        _ => panic!("plan must be 2D"),
    }
}

#[test]
fn an_absolute_camera_is_applied_verbatim_and_can_be_walked_back() {
    let (mut app, mut session) = application_with_document();
    let before = viewport(&app).camera;
    let camera = Camera {
        eye: Point3 {
            x: 1.0,
            y: 2.0,
            z: 12.0,
        },
        target: Point3 {
            x: 1.0,
            y: 2.0,
            z: 0.0,
        },
        up: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        projection: perspective(0.7),
    };
    run(
        &mut app,
        &mut session,
        ViewPlacement::Camera {
            camera,
            mode: ViewModeRequest::ThreeD,
        },
    )
    .unwrap();
    assert_eq!(viewport(&app).camera, camera);
    assert_eq!(viewport(&app).view_mode.kind(), ProjectionKind::ThreeD);

    app.execute(
        &mut session,
        command(CommandId::Zoom, CommandPayload::ZoomPrevious),
    )
    .unwrap();
    assert_eq!(
        viewport(&app).camera,
        before,
        "one ZOOM PREVIOUS step restores the old view"
    );
    assert_eq!(viewport(&app).view_mode.kind(), ProjectionKind::TwoD);
}

#[test]
fn an_identical_placement_is_a_no_op_without_a_history_step() {
    let (mut app, mut session) = application_with_document();
    let camera = viewport(&app).camera;
    run(
        &mut app,
        &mut session,
        ViewPlacement::Camera {
            camera,
            mode: ViewModeRequest::Plan,
        },
    )
    .unwrap();
    // ZOOM PREVIOUS with no recorded step is a named no-op.
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::Zoom, CommandPayload::ZoomPrevious),
        )
        .unwrap();
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "zoom.previous.empty"));
}

#[test]
fn mode_and_projection_must_agree() {
    let (mut app, mut session) = application_with_document();
    let orthographic = Camera {
        eye: Point3 {
            x: 0.0,
            y: 0.0,
            z: 10.0,
        },
        target: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        projection: Projection::orthographic(1.0).unwrap(),
    };
    let error = run(
        &mut app,
        &mut session,
        ViewPlacement::Camera {
            camera: orthographic,
            mode: ViewModeRequest::ThreeD,
        },
    )
    .unwrap_err();
    assert!(error
        .to_string()
        .contains("view.set.mode_projection_mismatch"));

    let perspective = Camera {
        projection: perspective(0.7),
        ..orthographic
    };
    let error = run(
        &mut app,
        &mut session,
        ViewPlacement::Camera {
            camera: perspective,
            mode: ViewModeRequest::Plan,
        },
    )
    .unwrap_err();
    assert!(error
        .to_string()
        .contains("view.set.mode_projection_mismatch"));
}

#[test]
fn a_preset_on_an_empty_space_refuses_by_name() {
    let (mut app, mut session) = application_with_document();
    let error = run(
        &mut app,
        &mut session,
        ViewPlacement::Preset(ViewPreset::Overview),
    )
    .unwrap_err();
    assert!(error.to_string().contains("view.set.empty"));
    // The refused preset changed no camera state.
    assert_eq!(viewport(&app).view_mode.kind(), ProjectionKind::TwoD);
}

#[test]
fn non_finite_or_coincident_cameras_are_refused() {
    let (mut app, mut session) = application_with_document();
    let base = viewport(&app).camera;
    for camera in [
        Camera {
            eye: Point3 {
                x: f64::NAN,
                ..base.eye
            },
            ..base
        },
        Camera {
            eye: base.target,
            ..base
        },
    ] {
        let error = run(
            &mut app,
            &mut session,
            ViewPlacement::Camera {
                camera,
                mode: ViewModeRequest::Plan,
            },
        )
        .unwrap_err();
        assert!(error.to_string().contains("view.set.invalid_camera"));
    }
}

fn view_range(
    app: &mut Application,
    session: &mut SessionState,
    edit: ViewRangeCommand,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::ViewRange, CommandPayload::ViewRange(edit)),
    )
}

#[test]
fn a_plan_preset_installs_the_default_view_range_when_none() {
    let (mut app, mut session) = application_with_bounds(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 10.0,
            y: 10.0,
            z: 2.0,
        },
    );
    assert_eq!(viewport(&app).view_range, None);
    run(
        &mut app,
        &mut session,
        ViewPlacement::Preset(ViewPreset::Plan),
    )
    .unwrap();
    let range = viewport(&app).view_range.expect("the default plan range");
    assert_eq!(range.cut, 1.2, "DrawingUnits keep the 1.2-unit offset");
    assert_eq!(range.bottom, 0.0);
    assert_eq!(range.top, 2.4);
    assert_eq!(range.depth, -1.2);
}

#[test]
fn view_range_sets_and_clears_the_plan_cut_without_writing() {
    let (mut app, mut session) = application_with_document();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome =
        view_range(&mut app, &mut session, ViewRangeCommand::Cut(1.2)).expect("VIEWRANGE CUT");
    assert!(outcome.changes.is_none(), "view state writes no ChangeSet");
    let range = viewport(&app).view_range.expect("a plan range");
    assert_eq!(range.cut, 1.2);
    assert!(range.depth <= range.bottom && range.bottom <= range.cut && range.cut <= range.top);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );

    view_range(&mut app, &mut session, ViewRangeCommand::Clear).expect("VIEWRANGE OFF");
    assert_eq!(viewport(&app).view_range, None);

    let report = app
        .execute(
            &mut session,
            command(CommandId::ViewRange, CommandPayload::None),
        )
        .expect("bare VIEWRANGE reports");
    assert!(report
        .diagnostics
        .iter()
        .any(|row| row.code == "viewrange.report"));
}

#[test]
fn a_named_view_round_trips_the_session_hidden_set() {
    let (mut app, mut session) = super::select_filter::filter_app();
    let line = super::select_filter::model_ref(super::select_filter::LINE_PLAIN);
    let circle = super::select_filter::model_ref(super::select_filter::CIRCLE);

    // View "Hidden" records only the line hidden.
    session.selection.replace([line.clone()]);
    app.execute(
        &mut session,
        command(CommandId::HideObjects, CommandPayload::None),
    )
    .expect("HIDEOBJECTS");
    assert!(session.hidden_entities.contains(&line));
    app.execute(
        &mut session,
        command(
            CommandId::View,
            CommandPayload::View(crate::ViewCommand::Save("Hidden".into())),
        ),
    )
    .expect("VIEW SAVE Hidden");

    // View "All" records a real empty capture.
    app.execute(
        &mut session,
        command(CommandId::UnisolateObjects, CommandPayload::None),
    )
    .expect("UNISOLATEOBJECTS");
    assert!(session.hidden_entities.is_empty());
    app.execute(
        &mut session,
        command(
            CommandId::View,
            CommandPayload::View(crate::ViewCommand::Save("All".into())),
        ),
    )
    .expect("VIEW SAVE All");

    // A third state, then restore each saved view.
    session.selection.replace([circle.clone()]);
    app.execute(
        &mut session,
        command(CommandId::HideObjects, CommandPayload::None),
    )
    .expect("HIDEOBJECTS circle");
    assert!(session.hidden_entities.contains(&circle));

    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    app.execute(
        &mut session,
        command(
            CommandId::View,
            CommandPayload::View(crate::ViewCommand::Restore("Hidden".into())),
        ),
    )
    .expect("VIEW RESTORE Hidden");
    assert_eq!(
        session.hidden_entities.len(),
        1,
        "the view restores exactly its captured top-level hidden set"
    );
    assert!(session.hidden_entities.contains(&line));
    assert!(!session.hidden_entities.contains(&circle));
    app.execute(
        &mut session,
        command(
            CommandId::View,
            CommandPayload::View(crate::ViewCommand::Restore("All".into())),
        ),
    )
    .expect("VIEW RESTORE All");
    assert!(
        session.hidden_entities.is_empty(),
        "Some([]) is a real capture and clears the hidden set"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before,
        "restoring visibility is session state, not a document write"
    );

    // Restoring session visibility stays Viewer-legal (only SAVE/DELETE write).
    session.switch_mode(AppMode::Viewer).expect("Viewer");
    app.execute(
        &mut session,
        command(
            CommandId::View,
            CommandPayload::View(crate::ViewCommand::Restore("Hidden".into())),
        ),
    )
    .expect("VIEW RESTORE is Viewer-legal");
    assert!(session.hidden_entities.contains(&line));
}

#[test]
fn a_named_view_round_trips_the_plan_range() {
    let (mut app, mut session) = application_with_document();
    view_range(&mut app, &mut session, ViewRangeCommand::Cut(1.2)).expect("set range");
    app.execute(
        &mut session,
        command(
            CommandId::View,
            CommandPayload::View(crate::ViewCommand::Save("PlanRange".into())),
        ),
    )
    .expect("VIEW SAVE");
    view_range(
        &mut app,
        &mut session,
        ViewRangeCommand::Set {
            top: 6.0,
            cut: 4.5,
            bottom: 0.0,
            depth: -1.2,
        },
    )
    .expect("change range");
    app.execute(
        &mut session,
        command(
            CommandId::View,
            CommandPayload::View(crate::ViewCommand::Restore("PlanRange".into())),
        ),
    )
    .expect("VIEW RESTORE");
    assert_eq!(viewport(&app).view_range.map(|range| range.cut), Some(1.2));
}

#[test]
fn view_range_refuses_a_non_finite_cut_and_a_3d_view() {
    let (mut app, mut session) = application_with_document();
    let error = view_range(&mut app, &mut session, ViewRangeCommand::Cut(f64::INFINITY))
        .expect_err("non-finite");
    assert!(error.to_string().contains("viewrange.cut"));
    assert_eq!(viewport(&app).view_range, None);
    let error = view_range(&mut app, &mut session, ViewRangeCommand::Cut(1.0e12))
        .expect_err("out of range");
    assert!(error.to_string().contains("viewrange.cut"));

    let (mut app, mut session) = application_with_bounds(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        },
    );
    app.execute(
        &mut session,
        command(
            CommandId::SetView,
            CommandPayload::SetView(ViewPlacement::Preset(ViewPreset::Overview)),
        ),
    )
    .expect("overview");
    let error = view_range(&mut app, &mut session, ViewRangeCommand::Cut(1.0)).expect_err("3D");
    assert!(error.to_string().contains("viewrange.requires_2d"));
}
