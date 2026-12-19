//! Grip **display** contracts: the `GRIPOBJLIMIT` object limit and the
//! locked-layer rule.
//!
//! Synthetic `HostCore` contracts (no window, no GPU): they drive the same
//! request sequence the session emits and read the real marker list, the armed
//! drag, the database revision, the undo depth and the selection afterwards.
//!
//! What is pinned here:
//!
//! * a selection **over** the limit draws no marker and cannot arm a drag; at or
//!   below the limit every handle is back;
//! * `0` is the system variable's "no limit" value, not "hide everything";
//! * a locked-layer entity loses its handles while an unlocked entity in the
//!   same selection keeps them, and unlocking restores them;
//! * none of this touches the selection, the drag rules or the undo stack;
//! * the suppression facts carry the limit, the counted selection, the
//!   selection-wide flag and the locked count.
use super::*;

fn revision_now(core: &HostCore) -> u64 {
    core.request_context()
        .metrics_revision
        .expect("the host always reports a metrics revision")
}

fn primary(core: &HostCore, phase: cad_app::interaction::PointerPhase, position: [f64; 2]) {
    dispatch_pointer(core, mouse(1, phase, position, revision_now(core)));
}

fn drawing_revision(core: &HostCore) -> cad_domain::Revision {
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

fn selected_refs(core: &HostCore) -> Vec<cad_domain::SelectionRef> {
    core.controller.borrow().session.selection.refs().to_vec()
}

fn markers(core: &HostCore) -> Vec<Point3> {
    core.grip_marker_positions()
}

fn grip_limit(core: &HostCore, limit: u32) {
    core.apply_setting(CadSettingKey::GripObjLimit, CadSettingValue::Number(limit))
        .expect("a limit inside 0..=32767 is applied");
}

fn create_line_at(core: &HostCore, start: Point3, end: Point3) -> cad_domain::EntityId {
    let mut controller = core.controller.borrow_mut();
    let outcome = controller
        .create_line(start, end)
        .expect("the LINE is created");
    cad_domain::EntityId(outcome.objects[0].0)
}

/// Select both entities of `add_two_lines` (the two-ref mixed case).
fn select_two(core: &HostCore, first: cad_domain::EntityId, second: cad_domain::EntityId) {
    let document = core.controller.borrow().document_id;
    core.controller.borrow_mut().session.selection.replace([
        cad_app::selection::model_ref(document, first),
        cad_app::selection::model_ref(document, second),
    ]);
}

fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

#[test]
fn a_selection_over_the_limit_draws_no_grips_and_arms_nothing() {
    let core = core();
    let (first, second) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_two(&core, first, second);
    assert_eq!(
        markers(&core).len(),
        6,
        "two selected LINEs expose three handles each at the default limit"
    );

    grip_limit(&core, 1);
    assert_eq!(core.grip_obj_limit(), 1);
    let selection_before = selected_refs(&core);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    EngineClient::take_updates(&core).expect("the setup state is publishable");

    assert!(
        markers(&core).is_empty(),
        "a selection of 2 objects over a limit of 1 draws no grip"
    );

    // A press where a handle used to be is not a grip press: nothing arms.
    let (start, _end) = line_endpoints(&core, first);
    let press = screen_of(&core, start);
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    assert!(
        !core.grip_drag_active(),
        "a suppressed handle cannot arm a drag"
    );
    primary(&core, cad_app::interaction::PointerPhase::Up, press);

    assert_eq!(
        selected_refs(&core),
        selection_before,
        "suppression is not a selection change"
    );
    assert_eq!(
        drawing_revision(&core),
        revision_before,
        "no transaction is opened by a suppressed press"
    );
    assert_eq!(
        undo_depth(&core),
        undo_before,
        "no undo entry is fabricated"
    );

    // The additive facts explain why the markers are gone.
    let facts = core
        .grip_suppression()
        .expect("an over-limit selection reports its suppression");
    assert_eq!(facts.limit, 1);
    assert_eq!(facts.selected, 2);
    assert!(facts.over_limit);
    assert_eq!(facts.locked, 0);
}

#[test]
fn raising_the_limit_or_turning_it_off_restores_the_same_handles() {
    let core = core();
    let (first, second) = add_two_lines(&core);
    select_two(&core, first, second);
    grip_limit(&core, 1);
    assert!(markers(&core).is_empty());

    // Live read: the next marker build honours the persisted value, with no
    // reopen and no session seeding.
    grip_limit(&core, 2);
    assert_eq!(
        markers(&core).len(),
        6,
        "2 objects at a limit of 2 draw grips"
    );
    assert_eq!(
        core.grip_suppression(),
        None,
        "nothing is suppressed at the limit"
    );

    // `0` is the documented "grips are always displayed" value.
    grip_limit(&core, 0);
    assert_eq!(core.grip_obj_limit(), 0);
    assert_eq!(
        markers(&core).len(),
        6,
        "0 means no limit, never 'hide every grip'"
    );
    assert_eq!(core.grip_suppression(), None);
}

#[test]
fn a_limit_write_is_persisted_and_survives_a_reload_of_the_snapshot() {
    let config = Rc::new(RecordingConfig::default());
    let core = core_with_config(config.clone());
    grip_limit(&core, 7);
    assert_eq!(core.settings().grip_obj_limit, 7);
    let persisted = config.persisted.borrow();
    assert!(
        persisted
            .iter()
            .any(|text| text.contains(r#""objLimit":7"#)),
        "the durable preference carries the leaf: {persisted:?}"
    );
}

#[test]
fn a_locked_layer_loses_only_its_own_grips_and_unlocking_restores_them() {
    let core = core();
    run_controller_command(
        &core,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("GRIPLOCK".into()),
    );
    let walls = core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .layer_id_by_name("GRIPLOCK")
        .expect("the new layer exists");
    // One line per layer: the unlocked `0` fixture and a `GRIPLOCK` fixture.
    // The two sit far apart in world space so a press on one handle cannot
    // land inside the other line's pick aperture.
    core.controller
        .borrow_mut()
        .set_active_layer(walls)
        .expect("the new layer can be current");
    let locked_line = create_line_at(&core, point(0.0, 5000.0), point(1.0, 5000.0));
    core.controller
        .borrow_mut()
        .set_active_layer(cad_domain::LayerId(0))
        .expect("layer 0 can be current");
    let open_line = create_line_at(&core, point(0.0, 0.0), point(1.0, 0.0));
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_two(&core, locked_line, open_line);
    assert_eq!(markers(&core).len(), 6, "both layers are editable so far");

    run_controller_command(
        &core,
        CommandId::SetLayerProperty,
        CommandPayload::SetLayerProperty {
            layer: "GRIPLOCK".into(),
            key: "locked".into(),
            value: "true".into(),
        },
    );

    let positions = markers(&core);
    assert_eq!(
        positions.len(),
        3,
        "only the unlocked line keeps its three handles"
    );
    let (locked_start, locked_end) = line_endpoints(&core, locked_line);
    let (open_start, open_end) = line_endpoints(&core, open_line);
    for (what, position) in [
        ("locked start", locked_start),
        ("locked end", locked_end),
        (
            "locked midpoint",
            Point3 {
                x: (locked_start.x + locked_end.x) * 0.5,
                y: (locked_start.y + locked_end.y) * 0.5,
                z: locked_start.z,
            },
        ),
    ] {
        assert!(
            !positions.iter().any(|marker| *marker == position),
            "the {what} handle of a locked-layer object must not be drawn"
        );
    }
    for (what, position) in [
        ("open start", open_start),
        ("open end", open_end),
        (
            "open midpoint",
            Point3 {
                x: (open_start.x + open_end.x) * 0.5,
                y: (open_start.y + open_end.y) * 0.5,
                z: open_start.z,
            },
        ),
    ] {
        assert!(
            positions.iter().any(|marker| *marker == position),
            "the {what} handle of the unlocked object must stay: {positions:?}"
        );
    }

    let facts = core
        .grip_suppression()
        .expect("a locked selected object reports its suppression");
    assert_eq!(facts.selected, 2);
    assert_eq!(facts.locked, 1);
    assert!(!facts.over_limit, "the object limit did not suppress this");

    // The locked handle cannot arm; the unlocked one still can.
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let selection_before = selected_refs(&core);
    primary(
        &core,
        cad_app::interaction::PointerPhase::Down,
        screen_of(&core, locked_start),
    );
    assert!(
        !core.grip_drag_active(),
        "a locked-layer handle never arms a drag"
    );
    primary(
        &core,
        cad_app::interaction::PointerPhase::Up,
        screen_of(&core, locked_start),
    );
    primary(
        &core,
        cad_app::interaction::PointerPhase::Down,
        screen_of(&core, open_start),
    );
    assert!(
        core.grip_drag_active(),
        "the unlocked object in the same selection still arms"
    );
    primary(
        &core,
        cad_app::interaction::PointerPhase::Up,
        screen_of(&core, open_start),
    );
    assert_eq!(
        drawing_revision(&core),
        revision_before,
        "neither press wrote anything (the second was released in place)"
    );
    assert_eq!(undo_depth(&core), undo_before);
    assert_eq!(selected_refs(&core), selection_before);

    // Unlocking restores the handles without touching the selection.
    run_controller_command(
        &core,
        CommandId::SetLayerProperty,
        CommandPayload::SetLayerProperty {
            layer: "GRIPLOCK".into(),
            key: "locked".into(),
            value: "false".into(),
        },
    );
    assert_eq!(markers(&core).len(), 6, "unlocking restores every handle");
    assert_eq!(core.grip_suppression(), None);
    assert_eq!(
        selected_refs(&core),
        selection_before,
        "the selection survived lock/unlock unchanged"
    );
}

#[test]
fn a_wholly_locked_selection_reports_lock_suppression_with_no_handles() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    select_entity(&core, line);
    assert_eq!(markers(&core).len(), 3);
    run_controller_command(
        &core,
        CommandId::SetLayerProperty,
        CommandPayload::SetLayerProperty {
            layer: "0".into(),
            key: "locked".into(),
            value: "true".into(),
        },
    );
    assert!(markers(&core).is_empty());
    let facts = core
        .grip_suppression()
        .expect("the lock suppresses handles");
    assert_eq!(facts.selected, 1);
    assert_eq!(facts.locked, 1);
    assert!(!facts.over_limit);
    assert_eq!(
        facts.reason(),
        Some(cad_app::grips::REASON_GRIP_LOCKED_LAYER)
    );
}

#[test]
fn the_default_limit_is_one_hundred_so_a_two_object_selection_keeps_its_grips() {
    let core = core();
    let (first, second) = add_two_lines(&core);
    select_two(&core, first, second);
    assert_eq!(core.grip_obj_limit(), 100);
    assert_eq!(
        core.settings().grip_obj_limit,
        100,
        "the settings snapshot reports the effective default"
    );
    assert_eq!(markers(&core).len(), 6);
    assert!(core.grip_suppression().is_none());
}
