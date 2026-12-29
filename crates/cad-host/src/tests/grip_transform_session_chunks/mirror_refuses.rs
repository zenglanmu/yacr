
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
