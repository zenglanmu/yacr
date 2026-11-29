#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn build_rectangle_with_color() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(ent(1, closed_rectangle(), 0))
        .unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(1),
            cad_db::EntityRenderAttributes {
                clip: None,
                color: cad_db::EntityColor::Explicit([12, 34, 56]),
                ..Default::default()
            },
        )
        .unwrap();
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([8u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
#[test]
pub(crate) fn oops_restores_the_last_erased_rectangle_with_a_new_id_and_one_undo_step() {
    let (mut app, mut session) = build_rectangle_with_color();
    let erased_color = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(EntityId(1))
        .attributes
        .color;
    session.selection = SelectionSet::from_refs(vec![ref_of(1)]);
    app.execute(
        &mut session,
        command(CommandId::EraseEntities, CommandPayload::None),
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .is_none());
    assert_eq!(undo_depth(&app), 1);

    let outcome = app
        .execute(&mut session, command(CommandId::Oops, CommandPayload::None))
        .expect("OOPS must restore");
    assert_eq!(outcome.diagnostics[0].code, "oops.applied");
    assert_eq!(undo_depth(&app), 2);

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let restored: Vec<_> = drawing.entities().collect();
    assert_eq!(restored.len(), 1);
    let restored = restored[0];
    assert_ne!(restored.id, EntityId(1), "a restore gets a fresh id");
    assert_eq!(restored.geometry, closed_rectangle());
    assert_eq!(restored.layer, LayerId(0));
    assert_eq!(restored.space, SpaceId::Model);
    assert_eq!(
        drawing.entity_display_state(restored.id).attributes.color,
        erased_color,
        "the render attributes are restored"
    );

    // The snapshot is re-armed: a second OOPS is a named no-op that writes
    // nothing while the restored copies are still present.
    let rev = revision(&app);
    let outcome = app
        .execute(&mut session, command(CommandId::Oops, CommandPayload::None))
        .unwrap();
    assert_eq!(outcome.diagnostics[0].code, "oops.already_restored");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 2);

    // Undo of OOPS removes the restored copy and puts the same ERASE set back on
    // offer: the next OOPS restores it again (fresh id, one more undo step).
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        0
    );
    let again = app
        .execute(&mut session, command(CommandId::Oops, CommandPayload::None))
        .unwrap();
    assert_eq!(again.diagnostics[0].code, "oops.applied");
    assert_eq!(again.objects.len(), 1);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let restored: Vec<_> = drawing.entities().collect();
    assert_eq!(restored.len(), 1);
    assert_ne!(
        restored[0].id,
        EntityId(1),
        "the second restore also allocates a fresh id"
    );
    assert_eq!(restored[0].geometry, closed_rectangle());
    assert_eq!(undo_depth(&app), 2);
}
/// `BLOCK` re-homes the selected rows into the definition. AutoCAD's OOPS also
/// restores the objects a block definition removed, so this build records the
/// pre-BLOCK model-space copies and puts them back as independent entities — the
/// definition keeps its own members.
#[test]
pub(crate) fn oops_restores_the_set_a_block_command_re_homed() {
    let (mut app, mut session) = build(
        vec![
            ent(1, closed_rectangle(), 0),
            ent(
                2,
                SemanticGeometry::Line {
                    start: p3(0.0, 0.0, 0.0),
                    end: p3(3.0, 4.0, 0.0),
                },
                1,
            ),
        ],
        AppMode::Work,
    );
    session.selection = SelectionSet::from_refs(vec![ref_of(1), ref_of(2)]);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::DefineBlock,
                CommandPayload::DefineBlock {
                    refs: vec![ref_of(1), ref_of(2)],
                    base: p3(0.0, 0.0, 0.0),
                    name: "OOPSBLK".into(),
                },
            ),
        )
        .unwrap();
    assert_eq!(outcome.diagnostics[0].code, "drawing.block");
    let members: Vec<EntityId> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .block_by_name("OOPSBLK")
        .expect("the definition exists")
        .entities
        .clone();
    assert_eq!(members.len(), 2);
    assert_eq!(undo_depth(&app), 1);

    let outcome = app
        .execute(&mut session, command(CommandId::Oops, CommandPayload::None))
        .unwrap();
    assert_eq!(outcome.diagnostics[0].code, "oops.applied");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(undo_depth(&app), 2);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    // The block definition is untouched and still owns its members…
    assert_eq!(
        drawing
            .block_by_name("OOPSBLK")
            .expect("the definition exists")
            .entities,
        members
    );
    // …while the restored copies are new model-space rows.
    let restored: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Model)
        .filter(|entity| !matches!(entity.geometry, SemanticGeometry::Insert { .. }))
        .collect();
    assert_eq!(restored.len(), 2);
    assert!(restored.iter().all(|entity| !members.contains(&entity.id)));
    assert!(restored
        .iter()
        .any(|entity| entity.geometry == closed_rectangle()));
}
#[test]
pub(crate) fn oops_without_an_erase_is_a_named_no_op() {
    let (mut app, mut session) = build(vec![ent(1, closed_rectangle(), 0)], AppMode::Work);
    let rev = revision(&app);
    let outcome = app
        .execute(&mut session, command(CommandId::Oops, CommandPayload::None))
        .unwrap();
    assert_eq!(outcome.diagnostics[0].code, "oops.nothing");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn oops_refuses_a_payload_and_never_stores_a_foreign_document_snapshot() {
    let (mut app, mut session) = build(vec![ent(1, closed_rectangle(), 0)], AppMode::Work);
    let err = app
        .execute(
            &mut session,
            command(
                CommandId::Oops,
                CommandPayload::Points(vec![p3(0.0, 0.0, 0.0)]),
            ),
        )
        .unwrap_err();
    assert!(
        matches!(err, CadError::InvalidInput(ref reason) if reason.starts_with("oops.payload"))
    );

    // A snapshot for another document is dropped by the session setter, so the
    // foreign-document restore path is unreachable through the public API.
    session.set_last_erase(Some(crate::session_state::EraseSnapshot {
        document: DocumentId(2),
        entries: Vec::new(),
        restored: Vec::new(),
    }));
    assert!(session.last_erase().is_none());
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn oops_is_refused_in_viewer_mode() {
    let (mut app, mut session) = build(vec![ent(1, closed_rectangle(), 0)], AppMode::Viewer);
    let rev = revision(&app);
    let err = app
        .execute(&mut session, command(CommandId::Oops, CommandPayload::None))
        .unwrap_err();
    assert_eq!(err, CadError::PermissionDenied);
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0);
}

// --- ERASE + history replay of imported degenerate rows ----------------------
/// ERASE + one UNDO on an **imported** zero-length line.
///
/// A delete has no geometry to validate, so it succeeds; the undo puts the row
/// back through the history-replay write mode, which restores rows the database
/// itself held verbatim instead of re-validating their geometry. This is the same
/// generic path the LAYDEL fix uses (not a LAYDEL special case): before the replay
/// mode existed, this undo failed with
/// `Invariant("invalid entity geometry: line is zero length")`.
#[test]
pub(crate) fn erase_undo_restores_an_imported_zero_length_line() {
    // The importer permissively stores what the write validator refuses.
    let degenerate = SemanticGeometry::Line {
        start: point(2.0, 3.0),
        end: point(2.0, 3.0),
    };
    let (mut app, mut session) = build(vec![ent(1, degenerate, 1)], AppMode::Work);
    let stored = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .expect("the imported row exists")
        .clone();
    session.selection = SelectionSet::from_refs(vec![ref_of(1)]);

    app.execute(
        &mut session,
        command(CommandId::EraseEntities, CommandPayload::None),
    )
    .expect("erasing the imported row is a normal write");
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .is_none());
    assert_eq!(undo_depth(&app), 1);

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo restores the database's own row");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1)),
        Some(&stored),
        "the row and its degenerate geometry come back unchanged"
    );

    // A brand-new insert of that geometry is still refused: the replay mode is
    // not reachable from a command (checked on a clone of this same database).
    let mut drawing = (*app.workspace.documents[&DocumentId(1)].drawing).clone();
    assert_eq!(
        drawing
            .apply_drawing_changes(
                "new write",
                TransactionId(9),
                vec![(
                    EntityId(2),
                    Some(DbEntity {
                        object: DbObject {
                            id: ObjectId(2),
                            type_key: "AcDbLine".into(),
                            revision: Revision(0),
                            source_handle: None,
                        },
                        id: EntityId(2),
                        layer: LayerId(0),
                        space: SpaceId::Model,
                        geometry: stored.geometry.clone(),
                        draw_order: 2,
                    }),
                )],
            )
            .unwrap_err(),
        CadError::Invariant("invalid entity geometry: line is zero length".into())
    );
}

// --- BREAKATPOINT ------------------------------------------------------------
pub(crate) fn break_at_point(
    app: &mut Application,
    session: &mut SessionState,
    target: u128,
    point: Point3,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::BreakAtPoint,
            CommandPayload::BreakAtPoint {
                target: ref_of(target),
                point,
            },
        ),
    )
}
#[test]
pub(crate) fn breakatpoint_splits_a_line_at_a_projected_off_object_point() {
    let original = line(0.0, 0.0, 10.0, 0.0);
    let (mut app, mut session) = build(vec![ent(1, original.clone(), 0)], AppMode::Work);
    // The point is 2 units off the line; the command projects it to x = 5.
    let outcome = break_at_point(&mut app, &mut session, 1, p3(5.0, 2.0, 0.0)).unwrap();
    assert_eq!(outcome.diagnostics[0].code, "breakatpoint.applied");
    assert_eq!(undo_depth(&app), 1);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.entity_count(), 2);
    let SemanticGeometry::Line { start, end } = geometry(&app, 1) else {
        panic!("the source stays the first LINE piece");
    };
    assert_point_close(start, p3(0.0, 0.0, 0.0), "first piece start");
    assert_point_close(end, p3(5.0, 0.0, 0.0), "first piece end");
    let new_id = drawing
        .entities()
        .find(|entity| entity.id != EntityId(1))
        .expect("a second piece")
        .id;
    let SemanticGeometry::Line { start, end } = geometry(&app, new_id.0) else {
        panic!("the second piece is a LINE");
    };
    assert_point_close(start, p3(5.0, 0.0, 0.0), "second piece start");
    assert_point_close(end, p3(10.0, 0.0, 0.0), "second piece end");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(entity_count(&app), 1);
    assert_eq!(geometry(&app, 1), original);
}
#[test]
pub(crate) fn breakatpoint_splits_an_arc_into_two_arcs_with_the_original_sweep() {
    let arc = SemanticGeometry::Arc {
        center: p3(0.0, 0.0, 0.0),
        normal: p3(0.0, 0.0, 1.0),
        radius: 5.0,
        start: 0.0,
        sweep: std::f64::consts::PI,
    };
    let (mut app, mut session) = build(vec![ent(1, arc, 0)], AppMode::Work);
    // The mid-arc point (0, 5) projects to u = 0.5.
    break_at_point(&mut app, &mut session, 1, p3(0.0, 5.0, 0.0)).unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let new_id = drawing
        .entities()
        .find(|entity| entity.id != EntityId(1))
        .expect("a second piece")
        .id;
    let SemanticGeometry::Arc { sweep: first, .. } = geometry(&app, 1) else {
        panic!("first piece is an ARC");
    };
    let SemanticGeometry::Arc { sweep: second, .. } = geometry(&app, new_id.0) else {
        panic!("second piece is an ARC");
    };
    assert!(
        (first - std::f64::consts::FRAC_PI_2).abs() <= 1e-9,
        "first sweep {first}"
    );
    assert!(
        (second - std::f64::consts::FRAC_PI_2).abs() <= 1e-9,
        "second sweep {second}"
    );
    assert!(
        ((first + second) - std::f64::consts::PI).abs() <= 1e-9,
        "the two sweeps sum to the source sweep"
    );
    assert_eq!(undo_depth(&app), 1);
}
