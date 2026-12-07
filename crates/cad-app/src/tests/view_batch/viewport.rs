#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn viewport(app: &Application, id: u128) -> &Viewport {
    &app.workspace.viewports[&ViewportId(id)]
}
pub(crate) fn revision(app: &Application) -> (u64, usize) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    (drawing.revision().0, drawing.entity_count())
}
pub(crate) fn assert_view_only(app: &Application, before: (u64, usize)) {
    assert_eq!(revision(app), before, "a view command writes nothing");
    assert!(
        !app.can_undo(&DocumentId(1)),
        "a view command records no undo step"
    );
    assert!(
        !app.can_redo(&DocumentId(1)),
        "a view command records no redo step"
    );
}
pub(crate) fn app_with_extent_and_second_viewport() -> (Application, SessionState) {
    let (mut app, session) = application_with_bounds(
        Point3 {
            x: -100.0,
            y: -50.0,
            z: 0.0,
        },
        Point3 {
            x: 100.0,
            y: 50.0,
            z: 0.0,
        },
    );
    app.workspace.viewports.insert(
        ViewportId(2),
        Viewport::new(ViewportId(2), DocumentId(1), [400.0, 300.0]),
    );
    (app, session)
}
pub(crate) fn run(app: &mut Application, session: &mut SessionState, id: CommandId) {
    app.execute(session, command(id, CommandPayload::None))
        .unwrap_or_else(|error| panic!("{id:?} refused: {error:?}"));
}
pub(crate) fn run_view(
    app: &mut Application,
    session: &mut SessionState,
    option: ViewCommand,
) -> CommandOutcome {
    app.execute(
        session,
        command(CommandId::View, CommandPayload::View(option)),
    )
    .expect("VIEW is admitted")
}
pub(crate) fn view_go(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CommandOutcome {
    app.execute(
        session,
        command(CommandId::ViewGo, CommandPayload::ViewGo(name.into())),
    )
    .expect("VIEWGO is admitted")
}
pub(crate) fn zoom_by(app: &mut Application, session: &mut SessionState, factor: f64) {
    app.execute(
        session,
        command(
            CommandId::Zoom,
            CommandPayload::ZoomAt {
                factor,
                cursor: [400.0, 300.0],
            },
        ),
    )
    .unwrap();
}
pub(crate) fn codes(outcome: &CommandOutcome) -> Vec<&str> {
    outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}
#[test]
pub(crate) fn redraw_and_regen_advance_their_stamps_but_never_the_drawing() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    let before = revision(&app);
    let camera = viewport(&app, 1).camera;
    let history = viewport(&app, 1).zoom_history_len();
    let generation = session.generation;

    let outcome = app
        .execute(
            &mut session,
            command(CommandId::Redraw, CommandPayload::None),
        )
        .unwrap();
    assert_eq!(codes(&outcome), ["redraw"]);
    assert_eq!(viewport(&app, 1).refresh_generation, 1);
    assert_eq!(
        viewport(&app, 2).refresh_generation,
        0,
        "REDRAW is current-viewport only"
    );
    assert_eq!(
        viewport(&app, 1).camera,
        camera,
        "REDRAW never moves the camera"
    );
    assert_eq!(viewport(&app, 1).zoom_history_len(), history);
    assert_eq!(
        session.generation,
        generation + 1,
        "the session refresh stamp advances"
    );
    assert_view_only(&app, before);

    let outcome = app
        .execute(
            &mut session,
            command(CommandId::Regen, CommandPayload::None),
        )
        .unwrap();
    assert_eq!(codes(&outcome), ["regen"]);
    assert_eq!(viewport(&app, 1).regen_generation, 1);
    assert_eq!(
        viewport(&app, 2).regen_generation,
        0,
        "REGEN is current-viewport only"
    );
    assert_eq!(session.regen_generation, 1);
    assert_eq!(viewport(&app, 1).camera, camera);
    assert_view_only(&app, before);
}
#[test]
pub(crate) fn redrawall_and_regenall_cover_every_viewport_of_the_document() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    let before = revision(&app);

    let outcome = app
        .execute(
            &mut session,
            command(CommandId::RedrawAll, CommandPayload::None),
        )
        .unwrap();
    assert_eq!(codes(&outcome), ["redraw.all"]);
    assert_eq!(viewport(&app, 1).refresh_generation, 1);
    assert_eq!(viewport(&app, 2).refresh_generation, 1);

    let outcome = app
        .execute(
            &mut session,
            command(CommandId::RegenAll, CommandPayload::None),
        )
        .unwrap();
    assert_eq!(codes(&outcome), ["regen.all"]);
    assert_eq!(viewport(&app, 1).regen_generation, 1);
    assert_eq!(viewport(&app, 2).regen_generation, 1);
    assert_view_only(&app, before);
}
#[test]
pub(crate) fn named_view_save_restore_round_trips_camera_mode_plane_and_space() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    let before = revision(&app);
    let saved_camera = viewport(&app, 1).camera;

    run_view(&mut app, &mut session, ViewCommand::Save("Plan A".into()));
    assert_eq!(
        revision(&app).0,
        before.0 + 1,
        "VIEW SAVE is one document revision"
    );
    assert!(app.can_undo(&DocumentId(1)), "the table write is undoable");
    zoom_by(&mut app, &mut session, 2.0);
    assert_ne!(viewport(&app, 1).camera, saved_camera);

    // Case-insensitive, exact-name-first resolution.
    let outcome = view_go(&mut app, &mut session, "plan a");
    assert_eq!(codes(&outcome), ["view.restored"]);
    assert_eq!(
        viewport(&app, 1).camera,
        saved_camera,
        "VIEWGO restores the exact camera"
    );
    // A restore moves session view state only: no additional revision/undo.
    let after_save = revision(&app);
    zoom_by(&mut app, &mut session, 3.0);
    let outcome = run_view(
        &mut app,
        &mut session,
        ViewCommand::Restore("Plan A".into()),
    );
    assert_eq!(codes(&outcome), ["view.restored"]);
    assert_eq!(viewport(&app, 1).camera, saved_camera);
    assert_eq!(revision(&app), after_save, "VIEW RESTORE writes nothing");
}
#[test]
pub(crate) fn named_view_unknown_name_and_delete_are_explicit() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    let camera = viewport(&app, 1).camera;

    let error = app
        .execute(
            &mut session,
            command(CommandId::ViewGo, CommandPayload::ViewGo("missing".into())),
        )
        .unwrap_err();
    assert!(format!("{error:?}").contains("view.unknown"));
    assert_eq!(
        viewport(&app, 1).camera,
        camera,
        "a refusal changes nothing"
    );

    let error = app
        .execute(
            &mut session,
            command(
                CommandId::View,
                CommandPayload::View(ViewCommand::Delete("missing".into())),
            ),
        )
        .unwrap_err();
    assert!(format!("{error:?}").contains("view.unknown"));

    run_view(&mut app, &mut session, ViewCommand::Save("Keep".into()));
    let outcome = run_view(&mut app, &mut session, ViewCommand::Delete("keep".into()));
    assert_eq!(codes(&outcome), ["view.deleted"]);
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .is_empty());

    let outcome = run_view(&mut app, &mut session, ViewCommand::List);
    assert_eq!(codes(&outcome), ["view.list"]);
}
#[test]
pub(crate) fn named_view_store_is_bounded_to_32_and_refuses_the_33rd_without_eviction() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    for index in 0..32 {
        run_view(
            &mut app,
            &mut session,
            ViewCommand::Save(format!("VIEW{index}")),
        );
    }
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::View,
                CommandPayload::View(ViewCommand::Save("VIEW32".into())),
            ),
        )
        .unwrap_err();
    assert!(format!("{error:?}").contains("view.cap_exceeded"));
    let views = app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views();
    assert_eq!(views.len(), 32);
    assert!(
        views.resolve("VIEW0").is_some(),
        "no existing view is evicted"
    );
    assert!(views.resolve("VIEW32").is_none());
}
#[test]
pub(crate) fn named_view_save_and_delete_are_one_undo_step_each() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    run_view(&mut app, &mut session, ViewCommand::Save("A".into()));
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve("A")
        .is_some());

    run(&mut app, &mut session, CommandId::Undo);
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve("A")
        .is_none());
    assert!(app.can_redo(&DocumentId(1)));

    run(&mut app, &mut session, CommandId::Redo);
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve("A")
        .is_some());

    run_view(&mut app, &mut session, ViewCommand::Delete("A".into()));
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .is_empty());
    run(&mut app, &mut session, CommandId::Undo);
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .named_views()
            .resolve("A")
            .is_some(),
        "undo restores a deleted view"
    );
}
#[test]
pub(crate) fn viewback_and_viewforward_walk_the_stack_in_exact_order() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    let s0 = viewport(&app, 1).camera;
    zoom_by(&mut app, &mut session, 2.0);
    let s1 = viewport(&app, 1).camera;
    zoom_by(&mut app, &mut session, 4.0);
    let s2 = viewport(&app, 1).camera;

    // A fresh viewport has nothing to go back to: a named no-op, not an error.
    let fresh = Viewport::new(ViewportId(9), DocumentId(1), [800.0, 600.0]);
    assert!(fresh.zoom_history.is_empty());
    let mut temp_session = SessionState::new(DocumentId(1), AppMode::Work);
    app.workspace.viewports.insert(ViewportId(9), fresh);
    let empty_command = Command {
        schema_version: 1,
        id: CommandId::ViewBack,
        document: DocumentId(1),
        viewport: ViewportId(9),
        payload: CommandPayload::None,
    };
    let outcome = app.execute(&mut temp_session, empty_command).unwrap();
    assert_eq!(codes(&outcome), ["view.back.empty"]);

    // s2 -> s1 -> s0, then forward s1 -> s2.
    run(&mut app, &mut session, CommandId::ViewBack);
    assert_eq!(viewport(&app, 1).camera, s1);
    run(&mut app, &mut session, CommandId::ViewBack);
    assert_eq!(viewport(&app, 1).camera, s0);
    run(&mut app, &mut session, CommandId::ViewForward);
    assert_eq!(viewport(&app, 1).camera, s1);
    run(&mut app, &mut session, CommandId::ViewForward);
    assert_eq!(
        viewport(&app, 1).camera,
        s2,
        "forward returns to the newest view"
    );

    let outcome = app
        .execute(
            &mut session,
            command(CommandId::ViewForward, CommandPayload::None),
        )
        .unwrap();
    assert_eq!(codes(&outcome), ["view.forward.empty"]);
    assert_eq!(
        viewport(&app, 1).camera,
        s2,
        "an empty forward stack is a no-op"
    );
}
#[test]
pub(crate) fn zoom_previous_records_a_forward_step_that_viewforward_can_apply() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    let start = viewport(&app, 1).camera;
    zoom_by(&mut app, &mut session, 2.0);
    let zoomed = viewport(&app, 1).camera;

    app.execute(
        &mut session,
        command(CommandId::Zoom, CommandPayload::ZoomPrevious),
    )
    .unwrap();
    assert_eq!(viewport(&app, 1).camera, start);
    assert_eq!(viewport(&app, 1).zoom_history.forward_len(), 1);

    run(&mut app, &mut session, CommandId::ViewForward);
    assert_eq!(viewport(&app, 1).camera, zoomed);
}

#[test]
pub(crate) fn viewsource_applies_a_derived_source_camera_and_refuses_gaps_by_name() {
    use cad_domain::{
        SourceSurface, SourceSurfaceKind, SourceSurfaceTable, SourceSurfaceView, ViewCamera,
        ViewProjection,
    };

    fn row(id: u64, name: &str, class: &str, view: Option<SourceSurfaceView>) -> SourceSurface {
        SourceSurface {
            id,
            kind: SourceSurfaceKind::View,
            name: name.into(),
            number: None,
            parent: None,
            class: Some(class.into()),
            is_3d: Some(false),
            has_camera: false,
            source: "rvt".into(),
            restore: None,
            view,
        }
    }

    let (mut app, mut session) = app_with_extent_and_second_viewport();
    let derived = SourceSurfaceView {
        camera: ViewCamera {
            eye: Point3 {
                x: 12.0,
                y: 34.0,
                z: 56.0,
            },
            target: Point3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            up: Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            projection: ViewProjection::Orthographic { scale: 0.25 },
        },
        work_plane: WorkPlane {
            origin: Point3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            u: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            v: Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
        },
    };
    let table = SourceSurfaceTable::from_rows(vec![
        row(30, "Level 1", "DBViewPlan", Some(derived)),
        row(31, "Schedule", "DBViewSchedule", None),
    ])
    .expect("source table");
    {
        let document = app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document");
        Arc::make_mut(&mut document.drawing)
            .set_source_surfaces(table)
            .expect("install");
    }

    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::ViewSource, CommandPayload::ViewSource(30)),
        )
        .expect("VIEWSOURCE is admitted");
    assert_eq!(codes(&outcome), ["view.source.restored"]);
    let camera = viewport(&app, 1).camera;
    assert_eq!(camera.eye, derived.camera.eye);
    assert_eq!(camera.target, derived.camera.target);
    assert_eq!(camera.up, derived.camera.up);
    assert!(camera.projection.is_orthographic());
    assert_eq!(viewport(&app, 1).work_plane, derived.work_plane);
    // The plan path is a true 2D `Camera2d`, not a 3D camera at any distance:
    // its centre is the target and its world-per-pixel is the derived scale, so
    // there is no perspective or finite-distance deformation.
    assert_eq!(
        viewport(&app, 1).view_mode.kind(),
        crate::camera::ProjectionKind::TwoD
    );
    let plan = viewport(&app, 1)
        .camera
        .camera2d_params()
        .expect("the plan view uses the 2D camera path");
    assert_eq!(plan.center, derived.camera.target);
    assert_eq!(plan.world_per_px, 0.25);
    assert_view_only(&app, before);

    let unknown = app
        .execute(
            &mut session,
            command(CommandId::ViewSource, CommandPayload::ViewSource(999)),
        )
        .expect_err("an unknown id is refused");
    assert!(format!("{unknown:?}").contains("view.source.unknown"));

    let no_camera = app
        .execute(
            &mut session,
            command(CommandId::ViewSource, CommandPayload::ViewSource(31)),
        )
        .expect_err("a row without a derived camera is refused");
    assert!(format!("{no_camera:?}").contains("view.source.no_camera"));
}
