
#[test]
fn multi_hot_rotate_scale_mirror_refuse_by_name_and_write_nothing() {
    for mode in [GripMode::Rotate, GripMode::Scale, GripMode::Mirror] {
        let (core, line, other) = fixture();
        let (line_start, line_end) = line_endpoints(&core, line);
        let (other_start, other_end) = line_endpoints(&core, other);
        let (base, _) = two_hot_line_starts(&core, line, other);
        cycle_to(&core, mode);
        let revision_before = drawing_revision(&core);
        let undo_before = undo_depth(&core);

        let press = screen_of(&core, base);
        let release = screen_of(
            &core,
            Point3 {
                x: base.x + 2.0,
                y: base.y + 1.0,
                z: base.z,
            },
        );
        primary(&core, cad_app::interaction::PointerPhase::Down, press);
        primary(&core, cad_app::interaction::PointerPhase::Move, release);
        assert!(
            core.grip_ghost_preview().is_none(),
            "{mode:?}: a refused multi-hot transform promises no ghost"
        );
        let text = mouse_up_expecting_error(&core, release);
        assert!(
            text.contains(REASON_GRIP_MULTI_MODE_PENDING),
            "{mode:?} with two hot handles must refuse by name, got {text}"
        );
        assert_eq!(line_endpoints(&core, line), (line_start, line_end));
        assert_eq!(line_endpoints(&core, other), (other_start, other_end));
        assert_eq!(drawing_revision(&core), revision_before, "no transaction");
        assert_eq!(undo_depth(&core), undo_before, "no undo entry");
        let session = core
            .grip_session()
            .expect("the refused commit keeps the session");
        assert_eq!(session.hot_count(), 2, "the hot set survives the refusal");
        assert_eq!(session.mode(), mode);
    }
}

#[test]
fn multi_hot_stretch_with_copy_refuses_by_name_and_writes_nothing() {
    let (core, line, other) = fixture();
    let (line_start, line_end) = line_endpoints(&core, line);
    let (other_start, other_end) = line_endpoints(&core, other);
    let (base, _) = two_hot_line_starts(&core, line, other);
    assert!(core.toggle_grip_copy().expect("Copy toggles"));
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let press = screen_of(&core, base);
    let release = screen_of(
        &core,
        Point3 {
            x: base.x + 1.0,
            y: base.y + 1.0,
            z: base.z,
        },
    );
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    let text = mouse_up_expecting_error(&core, release);
    assert!(
        text.contains(REASON_GRIP_COPY_PENDING),
        "multi-hot Stretch + Copy must refuse by name, got {text}"
    );
    assert_eq!(line_endpoints(&core, line), (line_start, line_end));
    assert_eq!(line_endpoints(&core, other), (other_start, other_end));
    assert_eq!(drawing_revision(&core), revision_before, "no transaction");
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    assert_eq!(
        core.grip_session().expect("hot").hot_count(),
        2,
        "the hot set survives the refusal"
    );
}

#[test]
fn multi_hot_move_with_copy_copies_the_whole_selection_in_one_transaction() {
    let (core, line, other) = fixture();
    let (line_start, line_end) = line_endpoints(&core, line);
    let (other_start, other_end) = line_endpoints(&core, other);
    let (base, _) = two_hot_line_starts(&core, line, other);
    cycle_to(&core, GripMode::Move);
    assert!(core.toggle_grip_copy().expect("Copy toggles"));
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let ids_before: Vec<EntityId> = core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing")
        .model_space()
        .iter()
        .map(|entity| entity.id)
        .collect();

    let press = screen_of(&core, base);
    let release = screen_of(
        &core,
        Point3 {
            x: base.x + 3.0,
            y: base.y - 2.0,
            z: base.z,
        },
    );
    drag(&core, press, release);
    let target = world_of(&core, release);
    let delta = Point3 {
        x: target.x - base.x,
        y: target.y - base.y,
        z: target.z - base.z,
    };

    assert_eq!(
        line_endpoints(&core, line),
        (line_start, line_end),
        "Copy retains the source line"
    );
    assert_eq!(
        line_endpoints(&core, other),
        (other_start, other_end),
        "Copy retains the other source line"
    );
    let ids_after: Vec<EntityId> = core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing")
        .model_space()
        .iter()
        .map(|entity| entity.id)
        .collect();
    assert_eq!(
        ids_after.len(),
        ids_before.len() + 2,
        "exactly one translated copy per selected line"
    );
    let copies: Vec<EntityId> = ids_after
        .into_iter()
        .filter(|id| !ids_before.contains(id))
        .collect();
    let mut copied_lines = 0;
    for id in copies {
        let (start, end) = line_endpoints(&core, id);
        let from_source = [(line_start, line_end), (other_start, other_end)]
            .into_iter()
            .find(|(source_start, source_end)| {
                (start.x - (source_start.x + delta.x)).abs() < 1e-9
                    && (start.y - (source_start.y + delta.y)).abs() < 1e-9
                    && (end.x - (source_end.x + delta.x)).abs() < 1e-9
                    && (end.y - (source_end.y + delta.y)).abs() < 1e-9
            });
        assert!(from_source.is_some(), "copy {id:?} is a translated source");
        copied_lines += 1;
    }
    assert_eq!(copied_lines, 2, "both selected lines were copied");
    assert_eq!(
        drawing_revision(&core),
        Revision(revision_before.0 + 1),
        "one transaction for both copies"
    );
    assert_eq!(undo_depth(&core), undo_before + 1, "one undo entry");
    assert!(!core.grip_session_active(), "the commit ends the session");
}
