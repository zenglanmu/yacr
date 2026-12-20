//! Grip **Rotate / Scale / Mirror** host contracts.
//!
//! These drive the real `HostCore` pointer sequence (`Down`/`Move`/`Up` on a hot
//! grip) and read back the authoritative `cad-db` rows, the undo history, the
//! selection and the marker list. They are synthetic contracts (no window, no
//! GPU, no fresh-kernel run), not render or pixel evidence.
#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::grips::{GripMode, REASON_GRIP_COPY_PENDING};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId};

fn revision_now(core: &HostCore) -> u64 {
    core.request_context()
        .metrics_revision
        .expect("the host always reports a metrics revision")
}

fn primary(core: &HostCore, phase: cad_app::interaction::PointerPhase, position: [f64; 2]) {
    dispatch_pointer(core, mouse(1, phase, position, revision_now(core)));
}

fn pointer_up(core: &HostCore, position: [f64; 2]) -> InteractionRequest {
    mouse(
        1,
        cad_app::interaction::PointerPhase::Up,
        position,
        revision_now(core),
    )
}

fn click_select_at(core: &HostCore, pixel: [f64; 2]) {
    dispatch_pointer(
        core,
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: pixel,
                metrics_revision: revision_now(core),
            },
            mode: SelectionMode::Replace,
        },
    );
}

fn click_on_grip(core: &HostCore, pixel: [f64; 2]) {
    primary(core, cad_app::interaction::PointerPhase::Down, pixel);
    primary(core, cad_app::interaction::PointerPhase::Up, pixel);
    click_select_at(core, pixel);
}

fn click_on_grip_and_cycle(core: &HostCore, start: Point3, mode: GripMode) -> [f64; 2] {
    let press = screen_of(core, start);
    click_on_grip(core, press);
    while core.grip_session().expect("hot").mode() != mode {
        dispatch_pointer(core, InteractionRequest::Confirm);
    }
    press
}

fn drag(core: &HostCore, press: [f64; 2], release: [f64; 2]) {
    primary(core, cad_app::interaction::PointerPhase::Down, press);
    primary(core, cad_app::interaction::PointerPhase::Move, release);
    primary(core, cad_app::interaction::PointerPhase::Up, release);
}

fn mouse_up_expecting_error(core: &HostCore, release: [f64; 2]) -> String {
    let result =
        EngineClient::dispatch(core, EngineRequest::Interaction(pointer_up(core, release)));
    let error = result.expect_err("the refused grip commit must not silently succeed");
    format!("{error:?}")
}

fn disable_drafting(core: &HostCore) {
    let mut controller = core.controller.borrow_mut();
    controller.set_snap_enabled(false);
    controller.set_snap_grid_enabled(false);
    controller.set_ortho_enabled(false);
}

fn select_entities(core: &HostCore, ids: &[EntityId]) {
    let document = core.controller.borrow().document_id;
    let refs = ids
        .iter()
        .map(|id| cad_app::selection::model_ref(document, *id))
        .collect();
    core.controller
        .borrow_mut()
        .set_selection(refs)
        .expect("the selection is valid");
}

fn selected_entity_ids(core: &HostCore) -> Vec<EntityId> {
    core.controller
        .borrow()
        .session
        .selection
        .refs()
        .iter()
        .map(|reference| reference.entity)
        .collect()
}

fn model_entity_ids(core: &HostCore) -> Vec<EntityId> {
    core.controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .model_space()
        .iter()
        .map(|entity| entity.id)
        .collect()
}

fn drawing_revision(core: &HostCore) -> Revision {
    core.controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .revision()
}

fn undo_depth(core: &HostCore) -> usize {
    let controller = core.controller.borrow();
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn endpoints(core: &HostCore, line: EntityId) -> (Point3, Point3) {
    line_endpoints(core, line)
}

/// A fresh core with a fitted view and the three drafting switches off so the
/// drag target is the raw work-plane point (the test adds its own entities).
fn fixture() -> (HostCore, EntityId, EntityId) {
    let core = core();
    let (line, other) = add_two_lines(&core);
    core.controller.borrow_mut().fit().expect("the lines fit");
    disable_drafting(&core);
    (core, line, other)
}

fn close(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() <= 1e-9
}

fn assert_point(actual: Point3, expected: Point3, what: &str) {
    assert!(
        close(actual.x, expected.x) && close(actual.y, expected.y),
        "{what}: expected ({}, {}), got ({}, {})",
        expected.x,
        expected.y,
        actual.x,
        actual.y
    );
}

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn pick_base(core: &HostCore, world: Point3) {
    let pixel = screen_of(core, world);
    primary(core, cad_app::interaction::PointerPhase::Down, pixel);
    assert!(
        !core.grip_drag_active(),
        "a base-point pick must not arm a grip drag"
    );
    primary(core, cad_app::interaction::PointerPhase::Up, pixel);
    click_select_at(core, pixel);
}

#[test]
fn rotate_commits_the_whole_selection_about_the_base_in_one_transaction() {
    let (core, line, other) = fixture();
    select_entities(&core, &[line, other]);
    let (start, end) = endpoints(&core, line);
    let (other_start, other_end) = endpoints(&core, other);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Rotate);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);

    // Base = the selected grip (0, 0); the target is (0, 2) → angle +π/2.
    let release = screen_of(&core, p(0.0, 2.0));
    drag(&core, press, release);

    // (x, y) rotated +90° about the origin is (−y, x).
    let (new_start, new_end) = endpoints(&core, line);
    assert_point(new_start, p(start.y * -1.0, start.x), "line start");
    assert_point(new_end, p(-end.y, end.x), "line end");
    let (new_other_start, new_other_end) = endpoints(&core, other);
    assert_point(
        new_other_start,
        p(-other_start.y, other_start.x),
        "other start",
    );
    assert_point(new_other_end, p(-other_end.y, other_end.x), "other end");
    assert_eq!(
        drawing_revision(&core),
        Revision(revision_before.0 + 1),
        "one transaction for the whole selection"
    );
    assert_eq!(undo_depth(&core), undo_before + 1, "one undo entry");
    assert!(
        !core.grip_session_active(),
        "a successful commit ends the session"
    );

    core.command(CommandId::Undo, CommandPayload::None)
        .expect("the rotation is undoable");
    assert_eq!(endpoints(&core, line), (start, end));
    assert_eq!(endpoints(&core, other), (other_start, other_end));
}

#[test]
fn rotate_uses_a_picked_base_as_the_pivot_and_reference_arm() {
    let (core, line, _other) = fixture();
    select_entities(&core, &[line]);
    let (start, _end) = endpoints(&core, line);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Rotate);
    assert_eq!(
        core.grip_session().expect("hot").mode(),
        GripMode::Rotate,
        "the cycle reached Rotate"
    );
    // Arm the Base point option and pick (0, 2); the hot grip stays (0, 0).
    core.grip_base_point_option().expect("the option arms");
    pick_base(&core, p(0.0, 2.0));
    let picked = core
        .grip_session()
        .expect("hot")
        .base_point()
        .expect("a picked base point");
    assert_point(picked, p(0.0, 2.0), "the picked base is stored");

    // base (0,2), from (0,0) → reference ray is −Y (−π/2);
    // target (2,2) → base→target is +X (0); angle = +π/2.
    let release = screen_of(&core, p(2.0, 2.0));
    drag(&core, press, release);

    // Rotate the line (0,0)-(1,0) +90° about (0,2):
    // (0,0) → (2,2), (1,0) → (2,3).
    let (new_start, new_end) = endpoints(&core, line);
    assert_point(new_start, p(2.0, 2.0), "start about the picked base");
    assert_point(new_end, p(2.0, 3.0), "end about the picked base");
    assert!(!core.grip_session_active());
}

#[test]
fn scale_uses_the_base_to_target_distance_as_the_factor_in_one_transaction() {
    let (core, line, _other) = fixture();
    select_entities(&core, &[line]);
    let (start, end) = endpoints(&core, line);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Scale);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);

    // Base = the selected grip (0, 0); target (3, 4) is 5 drawing units away:
    // factor 5, so (0,0)-(1,0) becomes (0,0)-(5,0).
    let release = screen_of(&core, p(3.0, 4.0));
    drag(&core, press, release);

    let (new_start, new_end) = endpoints(&core, line);
    assert_point(new_start, p(0.0, 0.0), "the base stays put");
    assert_point(new_end, p(5.0, 0.0), "the factor is |target − base|");
    assert_eq!(
        drawing_revision(&core),
        Revision(revision_before.0 + 1),
        "one transaction"
    );
    assert_eq!(undo_depth(&core), undo_before + 1, "one undo entry");
    assert!(!core.grip_session_active());

    core.command(CommandId::Undo, CommandPayload::None)
        .expect("the scale is undoable");
    assert_eq!(endpoints(&core, line), (start, end));
}

#[test]
fn zero_rotation_scale_and_identity_are_noops_without_a_transaction() {
    // Rotate: the default base is the grip (0,0), so a target on the +X ray is
    // the zero angle. The release pixel differs from the press pixel, so this is
    // a drag, not a click.
    let (core, line, _other) = fixture();
    select_entities(&core, &[line]);
    let (start, end) = endpoints(&core, line);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Rotate);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    drag(&core, press, screen_of(&core, p(3.0, 0.0)));
    assert_eq!(endpoints(&core, line), (start, end), "zero angle no-op");
    assert_eq!(drawing_revision(&core), revision_before, "no transaction");
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    assert!(
        !core.grip_session_active(),
        "the no-op release ends the session"
    );

    // Scale, zero distance: pick a base at (0, 2) and drag the hot grip to it.
    let (core, line, _other) = fixture();
    select_entities(&core, &[line]);
    let (start, end) = endpoints(&core, line);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Scale);
    core.grip_base_point_option().expect("arm");
    pick_base(&core, p(0.0, 2.0));
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    drag(&core, press, screen_of(&core, p(0.0, 2.0)));
    assert_eq!(endpoints(&core, line), (start, end), "zero factor no-op");
    assert_eq!(drawing_revision(&core), revision_before, "no transaction");
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    assert!(!core.grip_session_active());

    // Scale, identity: a target one drawing unit from the base gives factor 1.
    let (core, line, _other) = fixture();
    select_entities(&core, &[line]);
    let (start, end) = endpoints(&core, line);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Scale);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    drag(&core, press, screen_of(&core, p(1.0, 0.0)));
    assert_eq!(endpoints(&core, line), (start, end), "factor 1 no-op");
    assert_eq!(drawing_revision(&core), revision_before, "no transaction");
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    assert!(!core.grip_session_active());
}

#[test]
fn rotate_and_scale_copy_refuse_by_name_and_write_nothing() {
    for (mode, target) in [
        (GripMode::Rotate, p(0.0, 2.0)),
        (GripMode::Scale, p(3.0, 4.0)),
    ] {
        let (core, line, _other) = fixture();
        select_entities(&core, &[line]);
        let (start, end) = endpoints(&core, line);
        let press = click_on_grip_and_cycle(&core, start, mode);
        assert!(core.toggle_grip_copy().expect("Copy toggles"), "Copy is on");
        let revision_before = drawing_revision(&core);
        let undo_before = undo_depth(&core);
        let release = screen_of(&core, target);
        primary(&core, cad_app::interaction::PointerPhase::Down, press);
        primary(&core, cad_app::interaction::PointerPhase::Move, release);
        let text = mouse_up_expecting_error(&core, release);
        assert!(
            text.contains(REASON_GRIP_COPY_PENDING),
            "{mode:?} + Copy must refuse by name, got {text}"
        );
        assert_eq!(
            endpoints(&core, line),
            (start, end),
            "{mode:?}: nothing was written"
        );
        assert_eq!(drawing_revision(&core), revision_before, "no transaction");
        assert_eq!(undo_depth(&core), undo_before, "no undo entry");
        assert!(
            core.grip_session_active(),
            "{mode:?}: the refused commit keeps the session so Copy can be turned off"
        );
    }
}

#[test]
fn mirror_replaces_the_source_by_default_and_selects_the_new_entity() {
    let (core, line, other) = fixture();
    select_entities(&core, &[line]);
    let (start, end) = endpoints(&core, line);
    let (other_start, other_end) = endpoints(&core, other);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Mirror);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let ids_before = model_entity_ids(&core);

    // Axis: base (0, 0) → target (1, 1) is the y = x line; the reflection of
    // (0,0)-(1,0) is (0,0)-(0,1).
    let release = screen_of(&core, p(1.0, 1.0));
    drag(&core, press, release);

    assert!(
        core.controller
            .borrow()
            .drawing()
            .expect("open")
            .entity(line)
            .is_none(),
        "Copy off replaces the source (erase_source = true)"
    );
    let ids_after = model_entity_ids(&core);
    assert_eq!(ids_after.len(), ids_before.len(), "one entity replaced");
    let mirrored = ids_after
        .iter()
        .copied()
        .find(|id| !ids_before.contains(id))
        .expect("the mirrored entity has a fresh id");
    let (mirrored_start, mirrored_end) = endpoints(&core, mirrored);
    assert_point(mirrored_start, p(0.0, 0.0), "mirrored start");
    assert_point(mirrored_end, p(0.0, 1.0), "mirrored end");
    assert_eq!(
        endpoints(&core, other),
        (other_start, other_end),
        "an unselected entity is untouched"
    );
    assert_eq!(
        selected_entity_ids(&core),
        vec![mirrored],
        "the new entity id is written back into the selection (no dead refs)"
    );
    assert_eq!(
        drawing_revision(&core),
        Revision(revision_before.0 + 1),
        "one transaction"
    );
    assert_eq!(undo_depth(&core), undo_before + 1, "one undo entry");
    assert!(!core.grip_session_active());

    core.command(CommandId::Undo, CommandPayload::None)
        .expect("the mirror is undoable");
    assert_eq!(
        endpoints(&core, line),
        (start, end),
        "Undo restores the source"
    );
    assert_eq!(model_entity_ids(&core), ids_before, "Undo removes the copy");
}

#[test]
fn mirror_copy_keeps_the_source_and_selects_the_copied_entity() {
    let (core, line, _other) = fixture();
    select_entities(&core, &[line]);
    let (start, end) = endpoints(&core, line);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Mirror);
    assert!(core.toggle_grip_copy().expect("Copy toggles"), "Copy is on");
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let ids_before = model_entity_ids(&core);

    drag(&core, press, screen_of(&core, p(1.0, 1.0)));

    assert_eq!(
        endpoints(&core, line),
        (start, end),
        "Copy retains the source geometry bit-for-bit"
    );
    let ids_after = model_entity_ids(&core);
    assert_eq!(
        ids_after.len(),
        ids_before.len() + 1,
        "Copy inserts exactly one mirrored copy"
    );
    let mirrored = ids_after
        .iter()
        .copied()
        .find(|id| !ids_before.contains(id))
        .expect("the new entity is the copy");
    let (mirrored_start, mirrored_end) = endpoints(&core, mirrored);
    assert_point(mirrored_start, p(0.0, 0.0), "copied start");
    assert_point(mirrored_end, p(0.0, 1.0), "copied end");
    assert_eq!(
        selected_entity_ids(&core),
        vec![mirrored],
        "the copied entity id is written back into the selection"
    );
    assert_eq!(
        drawing_revision(&core),
        Revision(revision_before.0 + 1),
        "one transaction"
    );
    assert_eq!(undo_depth(&core), undo_before + 1, "one undo entry");
    assert!(!core.grip_session_active());

    core.command(CommandId::Undo, CommandPayload::None)
        .expect("the mirrored copy is undoable");
    assert_eq!(endpoints(&core, line), (start, end));
    assert_eq!(
        model_entity_ids(&core),
        ids_before,
        "Undo removes only the copy"
    );
}

#[test]
fn mirror_with_a_degenerate_axis_is_a_noop() {
    let (core, line, _other) = fixture();
    select_entities(&core, &[line]);
    let (start, end) = endpoints(&core, line);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Mirror);
    core.grip_base_point_option().expect("arm");
    pick_base(&core, p(0.0, 2.0));
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let ids_before = model_entity_ids(&core);

    // Target == base (0, 2): the mirror line has zero length.
    drag(&core, press, screen_of(&core, p(0.0, 2.0)));

    assert_eq!(endpoints(&core, line), (start, end), "no geometry written");
    assert_eq!(model_entity_ids(&core), ids_before, "no entity added");
    assert_eq!(drawing_revision(&core), revision_before, "no transaction");
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    assert!(!core.grip_session_active());
}

fn shape_entity(id: u128, x: f64, y: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "SHAPE".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Shape {
            shape_name: "BOX".into(),
            code: 1,
            position: p(x, y),
            size: 1.0,
            rotation: 0.0,
            font: None,
        },
        draw_order: id as i64,
    }
}

fn line_entity(id: u128, start: Point3, end: Point3) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "LINE".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line { start, end },
        draw_order: id as i64,
    }
}

fn install_fixture(core: &HostCore, entities: Vec<DbEntity>) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = Arc::new(builder.finish().unwrap());
    let mut controller = core.controller.borrow_mut();
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("the host always has a document")
        .drawing = drawing;
}

#[test]
fn mirror_refuses_an_unmirrorable_selection_before_any_transaction() {
    let core = core();
    let line = EntityId(101);
    let shape = EntityId(102);
    install_fixture(
        &core,
        vec![
            line_entity(101, p(0.0, 0.0), p(1.0, 0.0)),
            shape_entity(102, 5.0, 5.0),
        ],
    );
    core.controller.borrow_mut().fit().expect("fits");
    disable_drafting(&core);
    select_entities(&core, &[line, shape]);
    let (start, end) = endpoints(&core, line);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Mirror);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let selection_before = selected_entity_ids(&core);

    let release = screen_of(&core, p(1.0, 1.0));
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    let text = mouse_up_expecting_error(&core, release);
    assert!(
        text.contains("Shape"),
        "the refusal names the unmirrorable kind, got {text}"
    );
    assert_eq!(
        endpoints(&core, line),
        (start, end),
        "the supported line in the same selection is not mirrored either"
    );
    assert!(
        core.controller
            .borrow()
            .drawing()
            .expect("open")
            .entity(shape)
            .is_some(),
        "the Shape row is untouched"
    );
    assert_eq!(drawing_revision(&core), revision_before, "no transaction");
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    assert_eq!(
        selected_entity_ids(&core),
        selection_before,
        "a refused mirror leaves the selection alone"
    );
    assert!(
        core.grip_session_active(),
        "the refused commit keeps the session so another mode can be picked"
    );
}

#[test]
fn markers_stay_put_for_rotate_scale_mirror_and_follow_stretch_move() {
    let modes = [
        (GripMode::Stretch, true),
        (GripMode::Move, true),
        (GripMode::Rotate, false),
        (GripMode::Scale, false),
        (GripMode::Mirror, false),
    ];
    for (mode, moves) in modes {
        let (core, line, _other) = fixture();
        select_entities(&core, &[line]);
        let (start, _end) = endpoints(&core, line);
        let press = click_on_grip_and_cycle(&core, start, mode);
        let target = p(0.0, 2.0);
        let release = screen_of(&core, target);
        primary(&core, cad_app::interaction::PointerPhase::Down, press);
        primary(&core, cad_app::interaction::PointerPhase::Move, release);

        let markers = core.grip_marker_positions();
        assert_eq!(markers.len(), 3, "{mode:?}: the line exposes three markers");
        if moves {
            assert_point(markers[0], target, &format!("{mode:?} dragged marker"));
        } else {
            assert_point(
                markers[0],
                start,
                &format!("{mode:?} keeps the real marker while dragging"),
            );
        }
        assert_point(markers[1], p(1.0, 0.0), "the other endpoint marker");
        assert_point(markers[2], p(0.5, 0.0), "the midpoint marker");
    }
}

#[test]
fn ghost_preview_requires_a_hot_session_and_an_armed_drag() {
    let (core, line, _other) = fixture();
    select_entities(&core, &[line]);
    let (start, _end) = endpoints(&core, line);
    let press = screen_of(&core, start);

    // No session and no drag: no ghost input is fabricated.
    assert!(core.grip_ghost_preview().is_none());

    // A press arms the drag, but with no hot session the host still publishes
    // no ghost (the drag commits as the plain single-handle stretch).
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    assert!(core.grip_drag_active());
    assert!(core.grip_ghost_preview().is_none());

    // Releasing without moving is a click: it makes the handle hot and writes
    // nothing. There is still no armed drag, so still no ghost.
    primary(&core, cad_app::interaction::PointerPhase::Up, press);
    click_select_at(&core, press);
    assert!(core.grip_session_active());
    assert!(!core.grip_drag_active());
    assert!(core.grip_ghost_preview().is_none());

    // Dragging the hot handle now publishes the live ghost input; the release
    // commit is untouched because nothing has been released yet.
    let target = p(0.0, 2.0);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(
        &core,
        cad_app::interaction::PointerPhase::Move,
        screen_of(&core, target),
    );
    let ghost = core
        .grip_ghost_preview()
        .expect("a hot-session drag publishes the ghost input");
    assert_eq!(ghost.mode, GripMode::Stretch);
    assert_eq!(ghost.grip.entity, line);
    assert_point(ghost.from, start, "the drag started at the hot handle");
    assert_point(ghost.base, start, "Stretch still carries the session base");
    assert!(
        ghost.target != ghost.from,
        "the armed drag has a real target"
    );
    assert_eq!(
        drawing_revision(&core),
        revision_before,
        "no write before release"
    );
    assert_eq!(
        undo_depth(&core),
        undo_before,
        "no undo entry before release"
    );

    core.cancel_grip_drag();
    core.dismiss_grip_session();
}

#[test]
fn ghost_preview_follows_each_mode_while_markers_stay_gated() {
    for mode in [
        GripMode::Stretch,
        GripMode::Move,
        GripMode::Rotate,
        GripMode::Scale,
        GripMode::Mirror,
    ] {
        let (core, line, _other) = fixture();
        select_entities(&core, &[line]);
        let (start, _end) = endpoints(&core, line);
        let press = click_on_grip_and_cycle(&core, start, mode);
        assert_eq!(core.grip_session().expect("hot").mode(), mode);
        // A hot session with no armed drag publishes no ghost.
        assert!(core.grip_ghost_preview().is_none(), "{mode:?}");

        let target = p(0.0, 2.0);
        primary(&core, cad_app::interaction::PointerPhase::Down, press);
        primary(
            &core,
            cad_app::interaction::PointerPhase::Move,
            screen_of(&core, target),
        );
        let ghost = core
            .grip_ghost_preview()
            .unwrap_or_else(|| panic!("{mode:?}: a hot-session drag publishes a ghost"));
        assert_eq!(ghost.mode, mode);
        assert_eq!(ghost.grip.entity, line);
        assert_point(ghost.base, start, &format!("{mode:?} base"));
        assert_point(ghost.from, start, &format!("{mode:?} reference arm"));
        assert!(
            ghost.target != ghost.from,
            "{mode:?}: the armed drag has a real target"
        );
        assert!(!ghost.copy);

        // `grip_marker_positions` keeps its existing gate: only Stretch/Move
        // move the marker; Rotate/Scale/Mirror leave the real handle in place.
        let revision_before = drawing_revision(&core);
        let undo_before = undo_depth(&core);
        let markers = core.grip_marker_positions();
        assert_eq!(markers.len(), 3, "{mode:?}");
        if matches!(mode, GripMode::Stretch | GripMode::Move) {
            assert_point(markers[0], target, &format!("{mode:?} moved marker"));
        } else {
            assert_point(
                markers[0],
                start,
                &format!("{mode:?} marker stays on the real handle"),
            );
        }
        assert_eq!(
            drawing_revision(&core),
            revision_before,
            "{mode:?}: no write"
        );
        assert_eq!(undo_depth(&core), undo_before, "{mode:?}: no undo");
        core.cancel_grip_drag();
        core.dismiss_grip_session();
    }
}

#[test]
fn a_copy_refused_mode_publishes_no_ghost_and_move_copy_does() {
    // Rotate with Copy is refused by name on release; the host must not publish
    // a ghost for a write the release will reject.
    let (core, line, _other) = fixture();
    select_entities(&core, &[line]);
    let (start, _end) = endpoints(&core, line);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Rotate);
    assert!(core
        .toggle_grip_copy()
        .expect("Copy toggles on a hot session"));
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(
        &core,
        cad_app::interaction::PointerPhase::Move,
        screen_of(&core, p(0.0, 2.0)),
    );
    assert!(
        core.grip_ghost_preview().is_none(),
        "a copy-refused Rotate drag promises no ghost"
    );
    core.cancel_grip_drag();
    core.dismiss_grip_session();

    // Move with Copy commits a translated copy; the ghost is published and
    // carries copy = true so the overlay fingerprint tracks the option.
    let (core, line, _other) = fixture();
    select_entities(&core, &[line]);
    let (start, _end) = endpoints(&core, line);
    let press = click_on_grip_and_cycle(&core, start, GripMode::Move);
    assert!(core.toggle_grip_copy().expect("Copy toggles"));
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(
        &core,
        cad_app::interaction::PointerPhase::Move,
        screen_of(&core, p(0.0, 2.0)),
    );
    let ghost = core
        .grip_ghost_preview()
        .expect("Move with Copy is a real commit, so it previews");
    assert_eq!(ghost.mode, GripMode::Move);
    assert!(ghost.copy);
    core.cancel_grip_drag();
    core.dismiss_grip_session();
}
