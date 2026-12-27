//! Paper-space observation contracts.
//!
//! A paper layout is a 2D sheet: creating a sheet (`MAKEDRAWING`/`NEWSHEET`),
//! switching to a sheet (`SPACE`, `LAYOUT SET`, `LAYOUTMERGE` inheriting the
//! active sheet) or fitting a sheet (`FIT`/`ZOOM EXTENTS`) from a 3D part must
//! land in the 2D plan and frame the sheet — never keep the 3D perspective of
//! the part that happened to be on screen. Model-space 3D `FIT` is unchanged:
//! it only re-frames and stays a 3D observation.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload,
    }
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn viewport(app: &Application) -> &Viewport {
    &app.workspace.viewports[&ViewportId(1)]
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn active_paper(session: &SessionState) -> LayoutId {
    match &session.active_space {
        SpaceId::Paper(layout) => *layout,
        other => panic!("expected paper space, got {other:?}"),
    }
}

fn codes(outcome: &CommandOutcome) -> Vec<&str> {
    outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}

/// A 3D wire part: an XY rectangle plus a vertical edge, so the document has a
/// real z extent (`document_is_3d` is true) and `MAKEDRAWING` can project it.
fn part_fixture() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, a, c) in [
        (1u128, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0)),
        (2, (100.0, 0.0, 0.0), (100.0, 60.0, 0.0)),
        (3, (100.0, 60.0, 0.0), (0.0, 60.0, 0.0)),
        (4, (0.0, 60.0, 0.0), (0.0, 0.0, 0.0)),
        (5, (0.0, 0.0, 0.0), (0.0, 0.0, 40.0)),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: p3(a.0, a.1, a.2),
                end: p3(c.0, c.1, c.2),
            },
            id as i64,
        ))
        .unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

/// Assert the viewport is the exact 2D plan fit of `layout`: orthographic
/// projection, camera centred on the sheet bounds at the FIT margin, saved 2D
/// camera equal to the active camera, and the given plan eye height.
fn assert_paper_plan(app: &Application, layout: LayoutId, expected_eye_z: f64) {
    let vp = viewport(app);
    assert_eq!(
        vp.view_mode.kind(),
        ProjectionKind::TwoD,
        "paper space must be observed in 2D: {:?}",
        vp.view_mode
    );
    let (min, max) = crate::app_zoom::paper_layout_bounds(drawing(app), layout)
        .expect("the sheet under test must have a frame");
    let (centre, scale) = Application::framing_rect(min, max, vp.logical_size, FIT_MARGIN);
    match vp.camera.projection {
        Projection::Orthographic { scale: actual } => {
            assert!(
                actual.is_finite() && actual > 0.0,
                "paper scale must be finite and positive, got {actual}"
            );
            assert!(
                (actual - scale).abs() < 1e-12,
                "paper scale {actual} != expected {scale}"
            );
        }
        other => panic!("paper fit must be orthographic, got {other:?}"),
    }
    assert!(
        (vp.camera.target.x - centre[0]).abs() < 1e-9,
        "target not centred on the sheet: {:?}",
        vp.camera
    );
    assert!(
        (vp.camera.target.y - centre[1]).abs() < 1e-9,
        "target not centred on the sheet: {:?}",
        vp.camera
    );
    assert_eq!(vp.camera.target.z, 0.0);
    assert!(
        (vp.camera.eye.x - centre[0]).abs() < 1e-9,
        "eye is not over the sheet centre: {:?}",
        vp.camera
    );
    assert!(
        (vp.camera.eye.y - centre[1]).abs() < 1e-9,
        "eye is not over the sheet centre: {:?}",
        vp.camera
    );
    assert!(
        (vp.camera.eye.z - expected_eye_z).abs() < 1e-9,
        "plan eye height {} != {expected_eye_z}",
        vp.camera.eye.z
    );
    assert_eq!(
        vp.camera.up,
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0
        }
    );
    assert_eq!(vp.view_mode, ViewMode2d3d::TwoD { saved: vp.camera });
}

/// Create a sheet while the part is still in its default 2D state, return to
/// model space (the current 2D plan stays 2D), then enter the 3D observation.
/// Returns the created layout, its name and the saved 2D plan eye height that
/// the paper plan must reuse.
fn model_3d_with_created_sheet() -> (Application, SessionState, LayoutId, String, f64) {
    let (mut app, mut session) = part_fixture();
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING");
    let layout = active_paper(&session);
    let name = drawing(&app)
        .layout(layout)
        .expect("the created layout exists")
        .name
        .clone();
    run(
        &mut app,
        &mut session,
        CommandId::SwitchSpace,
        CommandPayload::Space(SpaceId::Model),
    )
    .expect("SPACE MODEL");
    assert_eq!(session.active_space, SpaceId::Model);
    assert_eq!(
        viewport(&app).view_mode.kind(),
        ProjectionKind::TwoD,
        "SPACE MODEL keeps the current 2D mode; it does not force 3D"
    );
    run(
        &mut app,
        &mut session,
        CommandId::Switch2d3d,
        CommandPayload::None,
    )
    .expect("SWITCH2D3D");
    assert_eq!(viewport(&app).view_mode.kind(), ProjectionKind::ThreeD);
    let saved_eye_z = viewport(&app).view_mode.saved_2d_camera().eye.z;
    (app, session, layout, name, saved_eye_z)
}

#[test]
fn makedrawing_from_a_3d_part_lands_on_the_2d_paper_plan() {
    let (mut app, mut session) = part_fixture();
    assert!(
        app.document_is_3d(DocumentId(1)),
        "the fixture must be a 3D part"
    );
    run(
        &mut app,
        &mut session,
        CommandId::Switch2d3d,
        CommandPayload::None,
    )
    .expect("SWITCH2D3D");
    let vp = viewport(&app);
    assert_eq!(vp.view_mode.kind(), ProjectionKind::ThreeD);
    assert!(!vp.camera.projection.is_orthographic());
    assert!(
        vp.camera.target.z > 0.0,
        "the perspective view targets the 3D bounds centre, not the sheet plane"
    );
    let saved_eye_z = vp.view_mode.saved_2d_camera().eye.z;
    let steps_before = vp.zoom_history_len();

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING");
    assert!(codes(&outcome).contains(&"drawing.sheet_created"));
    let layout = active_paper(&session);
    assert_paper_plan(&app, layout, saved_eye_z);
    assert_eq!(
        viewport(&app).zoom_history_len(),
        steps_before,
        "the automatic fit after MAKEDRAWING records no ZOOM PREVIOUS step"
    );

    // The automatic paper fit is exactly what an explicit FIT computes from
    // the resulting 2D paper state.
    let framed = viewport(&app).camera;
    run(
        &mut app,
        &mut session,
        CommandId::FitDrawing,
        CommandPayload::None,
    )
    .expect("FIT");
    assert_eq!(viewport(&app).camera, framed);
    assert_eq!(
        viewport(&app).zoom_history_len(),
        steps_before + 1,
        "a real FIT records one ZOOM PREVIOUS step"
    );
}

#[test]
fn switch_space_from_a_3d_model_to_an_existing_sheet_enters_the_2d_paper_plan() {
    let (mut app, mut session, layout, _name, saved_eye_z) = model_3d_with_created_sheet();
    run(
        &mut app,
        &mut session,
        CommandId::SwitchSpace,
        CommandPayload::Space(SpaceId::Paper(layout)),
    )
    .expect("SPACE #1");
    assert_eq!(session.active_space, SpaceId::Paper(layout));
    assert_paper_plan(&app, layout, saved_eye_z);
}

#[test]
fn layout_set_from_a_3d_model_enters_the_2d_paper_plan() {
    let (mut app, mut session, layout, name, saved_eye_z) = model_3d_with_created_sheet();
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        CommandPayload::Layout(Box::new(LayoutPayload::Set { name })),
    )
    .expect("LAYOUT SET");
    assert_eq!(session.active_space, SpaceId::Paper(layout));
    assert_paper_plan(&app, layout, saved_eye_z);
}

#[test]
fn newsheet_from_a_3d_model_lands_on_the_new_sheet_in_the_2d_plan() {
    let (mut app, mut session, first, _name, saved_eye_z) = model_3d_with_created_sheet();
    assert_eq!(session.active_space, SpaceId::Model);
    assert_eq!(viewport(&app).view_mode.kind(), ProjectionKind::ThreeD);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("NEWSHEET");
    assert!(codes(&outcome).contains(&"drawing.sheet_created"));
    let second = active_paper(&session);
    assert_ne!(second, first, "NEWSHEET appends a new layout");
    assert_paper_plan(&app, second, saved_eye_z);
}

#[test]
fn switch_space_from_a_3d_sheet_to_another_sheet_enters_the_target_2d_plan() {
    let (mut app, mut session, first, _name, _saved_eye_z) = model_3d_with_created_sheet();
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("NEWSHEET");
    let second = active_paper(&session);
    assert_ne!(second, first);
    run(
        &mut app,
        &mut session,
        CommandId::Switch2d3d,
        CommandPayload::None,
    )
    .expect("SWITCH2D3D on the sheet");
    assert_eq!(viewport(&app).view_mode.kind(), ProjectionKind::ThreeD);
    let saved_eye_z = viewport(&app).view_mode.saved_2d_camera().eye.z;
    run(
        &mut app,
        &mut session,
        CommandId::SwitchSpace,
        CommandPayload::Space(SpaceId::Paper(first)),
    )
    .expect("SPACE #1 from the 3D sheet");
    assert_eq!(session.active_space, SpaceId::Paper(first));
    assert_paper_plan(&app, first, saved_eye_z);
}

#[test]
fn fit_on_a_paper_sheet_from_a_3d_view_returns_to_the_2d_plan() {
    let (mut app, mut session) = part_fixture();
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING");
    let layout = active_paper(&session);
    // A 3D observation of the sheet (e.g. a 3D standard view on the sheet):
    // FIT / ZOOM EXTENTS must still return the sheet plan.
    run(
        &mut app,
        &mut session,
        CommandId::Switch2d3d,
        CommandPayload::None,
    )
    .expect("SWITCH2D3D on the sheet");
    assert_eq!(session.active_space, SpaceId::Paper(layout));
    assert_eq!(viewport(&app).view_mode.kind(), ProjectionKind::ThreeD);
    let saved_eye_z = viewport(&app).view_mode.saved_2d_camera().eye.z;
    let steps_before = viewport(&app).zoom_history_len();

    run(
        &mut app,
        &mut session,
        CommandId::FitDrawing,
        CommandPayload::None,
    )
    .expect("FIT / ZOOM EXTENTS");
    assert_paper_plan(&app, layout, saved_eye_z);
    assert_eq!(
        viewport(&app).zoom_history_len(),
        steps_before + 1,
        "FIT records one ZOOM PREVIOUS step"
    );

    // The recorded step is the 3D observation the fit replaced.
    run(
        &mut app,
        &mut session,
        CommandId::Zoom,
        CommandPayload::ZoomPrevious,
    )
    .expect("ZOOM PREVIOUS");
    assert_eq!(
        viewport(&app).view_mode.kind(),
        ProjectionKind::ThreeD,
        "ZOOM PREVIOUS restores the pre-fit 3D observation"
    );
}

#[test]
fn layoutmerge_of_the_active_sheet_from_a_3d_view_lands_on_the_target_2d_plan() {
    let (mut app, mut session, first, _name, _saved_eye_z) = model_3d_with_created_sheet();
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("NEWSHEET");
    let second = active_paper(&session);
    assert_ne!(second, first);
    run(
        &mut app,
        &mut session,
        CommandId::Switch2d3d,
        CommandPayload::None,
    )
    .expect("SWITCH2D3D on the sheet");
    assert_eq!(viewport(&app).view_mode.kind(), ProjectionKind::ThreeD);
    let saved_eye_z = viewport(&app).view_mode.saved_2d_camera().eye.z;

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::LayoutMerge,
        CommandPayload::Layout(Box::new(LayoutPayload::Merge {
            source: "Sheet2".into(),
            target: "Sheet1".into(),
        })),
    )
    .expect("LAYOUTMERGE");
    assert_eq!(
        codes(&outcome),
        vec!["layoutmerge.applied"],
        "no extra diagnostic is invented for the paper frame"
    );
    assert_eq!(session.active_space, SpaceId::Paper(first));
    assert_paper_plan(&app, first, saved_eye_z);
}

#[test]
fn model_space_3d_fit_still_only_reframes_and_stays_a_3d_observation() {
    let (mut app, mut session) = part_fixture();
    run(
        &mut app,
        &mut session,
        CommandId::Switch2d3d,
        CommandPayload::None,
    )
    .expect("SWITCH2D3D");
    run(
        &mut app,
        &mut session,
        CommandId::Orbit,
        CommandPayload::Orbit {
            yaw: 0.4,
            pitch: 0.3,
            pole: crate::OrbitPoleMode::Clamp,
        },
    )
    .expect("ORBIT");
    let before = viewport(&app).camera;
    let saved_2d_before = viewport(&app).view_mode.saved_2d_camera();
    let direction_before =
        camera::normalize3(camera::sub(before.eye, before.target)).expect("non-degenerate camera");

    run(
        &mut app,
        &mut session,
        CommandId::FitDrawing,
        CommandPayload::None,
    )
    .expect("FIT in model space");
    let vp = viewport(&app);
    assert_eq!(
        vp.view_mode.kind(),
        ProjectionKind::ThreeD,
        "model-space 3D FIT must stay a 3D observation"
    );
    assert!(!vp.camera.projection.is_orthographic());
    let direction_after = camera::normalize3(camera::sub(vp.camera.eye, vp.camera.target))
        .expect("non-degenerate camera");
    assert!(
        camera::length3(camera::sub(direction_after, direction_before)) < 1e-9,
        "model-space 3D FIT preserves the eye direction"
    );
    assert_eq!(vp.camera.up, before.up, "model-space 3D FIT preserves up");
    let (min, max) = drawing(&app).bounds().expect("model bounds");
    for (axis, expected) in [
        (vp.camera.target.x, (min.x + max.x) * 0.5),
        (vp.camera.target.y, (min.y + max.y) * 0.5),
        (vp.camera.target.z, (min.z + max.z) * 0.5),
    ] {
        assert!(
            (axis - expected).abs() < 1e-9,
            "3D FIT target {axis} != bounds centre {expected}"
        );
    }
    assert_eq!(
        vp.view_mode.saved_2d_camera(),
        saved_2d_before,
        "the saved 2D camera survives an in-3D fit untouched"
    );
}
