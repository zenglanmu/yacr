#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn primary_press_release_below_the_threshold_still_picks_a_point() {
    let core = core();
    let fixture = box_fixture(&core);
    let revision = drawing_revision(&core);
    // A pixel on the inside line's midpoint, jittered by less than the 4px
    // drag threshold.
    let pixel = screen_of(&core, p(-22.5, -15.0));
    let jitter = [pixel[0] + 2.0, pixel[1]];

    press(
        &core,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Primary,
        pixel,
        false,
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Primary,
        jitter,
        false,
    );
    assert!(
        core.navigation.box_gesture.borrow().is_none(),
        "a sub-threshold move must not start a box"
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Up,
        PointerButton::Primary,
        jitter,
        false,
    );

    assert!(
        core.navigation.box_gesture.borrow().is_none(),
        "no box gesture survives a click"
    );
    assert_eq!(
        drawing_revision(&core),
        revision,
        "the pointer phases alone write nothing"
    );
    assert!(
        selected_refs(&core).is_empty(),
        "the pointer path itself does not select; the UI's click does"
    );

    // The UI's click then resolves a single point pick.
    dispatch_pointer(
        &core,
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: jitter,
                metrics_revision: core.request_context().metrics_revision.unwrap(),
            },
            mode: SelectionMode::Replace,
        },
    );
    let refs = selected_refs(&core);
    assert_eq!(refs.len(), 1, "a click selects exactly one object");
    assert_eq!(
        refs[0],
        cad_app::selection::model_ref(fixture.document, fixture.inside),
        "the click picks the entity under the cursor"
    );
}

// --- Shift merges, plain replaces -------------------------------------------
#[test]
pub(crate) fn shift_merges_the_box_selection_while_a_plain_drag_replaces() {
    // Shift held on the press: the previous selection survives the box.
    let merged = core();
    let fixture = box_fixture(&merged);
    select_entity(&merged, fixture.crossing);
    let anchor = corner(&merged, BOX_MIN);
    let current = corner(&merged, BOX_MAX);
    press(
        &merged,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Primary,
        anchor,
        true,
    );
    press(
        &merged,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Primary,
        current,
        true,
    );
    press(
        &merged,
        cad_app::interaction::PointerPhase::Up,
        PointerButton::Primary,
        current,
        true,
    );
    let refs = selected_refs(&merged);
    assert!(
        refs.contains(&cad_app::selection::model_ref(
            fixture.document,
            fixture.crossing
        )),
        "Shift merges: the previous selection survives"
    );
    assert!(
        refs.contains(&cad_app::selection::model_ref(
            fixture.document,
            fixture.inside
        )),
        "Shift adds the box matches to the previous selection"
    );

    // No Shift: the same drag replaces the previous selection.
    let replacement = core();
    let fixture = box_fixture(&replacement);
    select_entity(&replacement, fixture.crossing);
    let anchor = corner(&replacement, BOX_MIN);
    let current = corner(&replacement, BOX_MAX);
    press(
        &replacement,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Primary,
        anchor,
        false,
    );
    press(
        &replacement,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Primary,
        current,
        false,
    );
    press(
        &replacement,
        cad_app::interaction::PointerPhase::Up,
        PointerButton::Primary,
        current,
        false,
    );
    let refs = selected_refs(&replacement);
    assert!(
        refs.contains(&cad_app::selection::model_ref(
            fixture.document,
            fixture.inside
        )),
        "a plain box drag still selects its matches"
    );
    assert!(
        !refs.contains(&cad_app::selection::model_ref(
            fixture.document,
            fixture.crossing
        )),
        "without Shift the previous selection is replaced"
    );
}

// --- a capture owns the gesture; hover does not compete ---------------------
#[test]
pub(crate) fn a_draw_capture_owns_the_gesture_and_boxes_nothing() {
    let core = core();
    let _ = box_fixture(&core);
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    let anchor = corner(&core, BOX_MIN);
    let current = corner(&core, BOX_MAX);

    press(
        &core,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Primary,
        anchor,
        false,
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Primary,
        current,
        false,
    );
    assert!(
        core.navigation.box_gesture.borrow().is_none(),
        "an active draw capture owns the pointer: no box gesture"
    );
    assert!(core.render.overlays().selection_box.is_none());
    press(
        &core,
        cad_app::interaction::PointerPhase::Up,
        PointerButton::Primary,
        current,
        false,
    );

    assert!(
        matches!(core.controller.borrow().session.tool, ToolState::Drawing(_)),
        "the capture is untouched by the pointer phases"
    );
    assert!(
        selected_refs(&core).is_empty(),
        "no box selection runs under a capture"
    );
}
#[test]
pub(crate) fn a_box_gesture_suppresses_hover_and_tint() {
    let core = hover_core();
    core.controller.borrow_mut().fit().expect("the demo fits");
    let anchor = corner(&core, BOX_MIN);
    let current = corner(&core, BOX_MAX);

    press(
        &core,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Primary,
        anchor,
        false,
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Primary,
        current,
        false,
    );
    assert!(
        core.navigation.box_gesture.borrow().is_some(),
        "the drag is a live box gesture"
    );
    assert!(
        hovered_refs(&core).is_empty(),
        "hover must not compete with a live box gesture"
    );
    // A hover probe delivered anyway must not tint during the box.
    let queries_before = core.hover_query_count();
    dispatch_pointer(&core, hover_cursor(&core, current));
    assert_eq!(
        core.hover_query_count(),
        queries_before,
        "no hover pick runs while a box gesture owns the pointer"
    );
    assert!(hovered_refs(&core).is_empty());
}

// --- cancel clears the gesture and the preview ------------------------------
#[test]
pub(crate) fn pointer_cancel_clears_the_box_and_dispatches_nothing() {
    let core = core();
    let _ = box_fixture(&core);
    let revision = drawing_revision(&core);
    let anchor = corner(&core, BOX_MIN);
    let current = corner(&core, BOX_MAX);

    press(
        &core,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Primary,
        anchor,
        false,
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Primary,
        current,
        false,
    );
    assert!(core.render.overlays().selection_box.is_some());

    dispatch_pointer(
        &core,
        InteractionRequest::Pointer {
            id: PointerId(1),
            kind: cad_app::interaction::PointerKind::Mouse,
            phase: cad_app::interaction::PointerPhase::Cancel,
            button: None,
            position: PointInput::CanvasLocal {
                logical_position: current,
                metrics_revision: core.request_context().metrics_revision.unwrap(),
            },
            modifiers: cad_app::interaction::Modifiers::default(),
        },
    );

    assert!(
        core.navigation.box_gesture.borrow().is_none(),
        "a cancel clears the box gesture"
    );
    assert!(
        core.render.overlays().selection_box.is_none(),
        "a cancel clears the rubber band"
    );
    assert!(
        selected_refs(&core).is_empty(),
        "a cancel dispatches no box selection"
    );
    assert_eq!(drawing_revision(&core), revision, "a cancel writes nothing");
}

// --- a canvas resize reported together with the press ------------------------
/// The pre-layout `.native-input` rect of the real GUI run.
pub(crate) const OLD_CANVAS: [f64; 2] = [626.0, 341.0];
/// The rect reported by the first pointer event after a panel closed.
pub(crate) const NEW_CANVAS: [f64; 2] = [926.0, 341.0];
/// A platform surface whose logical size the test can move, so the real
/// layout-reported metrics path (`HostCore::tick` -> `metrics`) can be driven.
pub(crate) struct MutableSurface(std::rc::Rc<std::cell::Cell<[f64; 2]>>);
impl cad_platform::SurfaceSource for MutableSurface {
    fn surface(&self) -> Option<SurfaceMetrics> {
        let size = self.0.get();
        Some(SurfaceMetrics {
            logical: size,
            origin: [0.0, 0.0],
            scale: 1.0,
            safe_insets: [0.0; 4],
        })
    }
}
pub(crate) fn plan_camera() -> cad_app::Camera {
    cad_app::Camera {
        eye: cad_domain::Point3 {
            x: 1.5,
            y: 0.5,
            z: 1000.0,
        },
        target: p(1.5, 0.5),
        up: p(0.0, 1.0),
        projection: cad_app::Projection::Orthographic { scale: 0.005032 },
    }
}
/// A core over the pre-resize canvas, four vertical lines at x = 0..3 spanning
/// y = 0..1, and the evidence run's plan camera (1.5, 0.5) at 0.005032
/// world units per logical pixel.
///
/// The demo document's own entities sit near x = 2000, far outside this view, so
/// the box result is exactly the four lines.
pub(crate) fn resize_core(size: std::rc::Rc<std::cell::Cell<[f64; 2]>>) -> HostCore {
    let platform = HostPlatform {
        files: std::rc::Rc::new(FakeFiles::default()),
        config_store: std::rc::Rc::new(FakeConfig),
        surface: std::rc::Rc::new(MutableSurface(size)),
        resources: std::rc::Rc::new(UnsupportedResources),
        capabilities: capabilities(true),
    };
    let mut opts = options();
    opts.size = OLD_CANVAS;
    let core = HostCore::new(opts, platform, RenderSessionHandle::default()).unwrap();
    core.tick().unwrap();
    {
        let mut c = core.controller.borrow_mut();
        for x in [0.0, 1.0, 2.0, 3.0] {
            c.create_line(p(x, 0.0), p(x, 1.0)).unwrap();
        }
        let id = c.viewport_id;
        let viewport = c
            .application
            .workspace
            .viewports
            .get_mut(&id)
            .expect("active viewport");
        viewport.camera = plan_camera();
    }
    core
}
