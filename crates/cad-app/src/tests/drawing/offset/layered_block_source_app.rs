#![allow(unused_imports, unused_macros)]
use super::*;

/// A drawing whose source line (id 1) lives on layer 1 and in block space 0,
/// so a layer/space carry bug is observable.
pub(crate) fn layered_block_source_app() -> Application {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "1")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(0),
        entities: vec![EntityId(1)],
        dynamic_visibility: None,
    })
    .unwrap();
    let mut source = ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        0,
    );
    source.layer = LayerId(1);
    source.space = SpaceId::Block(cad_domain::BlockId(0));
    b.insert_entity(source).unwrap();
    app_with_drawing(b.finish().unwrap())
}
#[test]
pub(crate) fn offset_copies_the_source_layer_and_space() {
    let mut app = layered_block_source_app();
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    // The session's active layer differs from the source's layer, and the
    // source is in block space, not the default model space: copying
    // `session.active_layer` / `SpaceId::Model` would fail these assertions.
    assert_eq!(session.active_layer, LayerId(0));
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(5.0, 3.0),
        },
    )
    .unwrap();
    let created = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .unwrap();
    assert_eq!(created.layer, LayerId(1));
    assert_eq!(created.space, SpaceId::Block(cad_domain::BlockId(0)));
}
#[test]
pub(crate) fn offset_display_state_survives_undo_redo() {
    let attributes = non_default_attributes();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // The source is a governed member of a dynamic-visibility state, so its
    // captured display state includes visibility membership.
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(0),
        entities: vec![EntityId(1)],
        dynamic_visibility: Some(DynamicBlockVisibility {
            member_entities: vec![EntityId(1)],
            states: vec![DynamicBlockState {
                name: "Visible".into(),
                entities: vec![EntityId(1)],
            }],
            active_state: Some("Visible".into()),
        }),
    })
    .unwrap();
    let mut source = ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        0,
    );
    source.space = SpaceId::Block(cad_domain::BlockId(0));
    b.insert_entity(source).unwrap();
    b.set_entity_render_attributes(EntityId(1), attributes.clone())
        .unwrap();

    let mut app = app_with_drawing(b.finish().unwrap());
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(5.0, 3.0),
        },
    )
    .unwrap();
    let copy_id = EntityId(outcome.objects[0].0);
    let membership = {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(
            drawing.entity_render_attributes(copy_id),
            attributes,
            "the offset copy carries the source attributes"
        );
        let membership = drawing.entity_visibility_membership(copy_id);
        assert!(
            !membership.visibility.is_empty(),
            "the offset copy joins the dynamic-visibility state"
        );
        membership
    };

    // One undo prunes the copy's render attributes and its membership.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert!(drawing.entity(copy_id).is_none());
        assert_eq!(
            drawing.entity_render_attributes(copy_id),
            cad_db::EntityRenderAttributes::default()
        );
        assert_eq!(
            drawing.entity_visibility_membership(copy_id),
            cad_db::VisibilityMembership::default()
        );
    }

    // Redo re-applies both the attributes and the membership.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(
            drawing.entity_render_attributes(copy_id),
            attributes,
            "redo restores the render attributes"
        );
        assert_eq!(
            drawing.entity_visibility_membership(copy_id),
            membership,
            "redo restores the dynamic-visibility membership"
        );
    }
}
#[test]
pub(crate) fn offset_reports_sub_element_and_instance_refs() {
    let (mut app, mut session) = drawing_app();
    let mut sub = ref_of(1);
    sub.sub_element = Some(cad_domain::SubElementId {
        source_key: "edge:0".into(),
        topology_revision: Revision(0),
    });
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![sub],
            side_point: point(5.0, 3.0),
        },
    )
    .unwrap();
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| d.code == "drawing.offset.sub_element"),
        "{:?}",
        outcome.diagnostics
    );

    let mut inst = ref_of(1);
    inst.instance = cad_domain::InstancePath(vec![EntityId(3)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![inst],
            side_point: point(5.0, 3.0),
        },
    )
    .unwrap();
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| d.code == "drawing.offset.instance"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn offset_refuses_a_degenerate_line_source() {
    // The builder does not geometry-validate, so a zero-length line can be
    // the source; OFFSET must refuse it explicitly rather than offset by 0.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(2.0, 2.0),
            end: point(2.0, 2.0),
        },
        0,
    ))
    .unwrap();
    let mut app = app_with_drawing(b.finish().unwrap());
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(5.0, 3.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev);
}

// ---------------------------------------------------------------------------
// The modelled AutoCAD option set (payload data in `payload_extra`): distance,
// `Through`, `Erase`, `Layer`, `Multiple`, gap type, and the ellipse -> spline
// arm. `command_payload.rs` is at its 1000-line ceiling, so these exercise the
// crate entry point the host will wire the enum variant to.
// ---------------------------------------------------------------------------
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn offset_command(side: Point3) -> Command {
    command(
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: side,
        },
    )
}
pub(crate) fn two_layer_line_app() -> Application {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        0,
    ))
    .unwrap();
    app_with_drawing(b.finish().unwrap())
}
pub(crate) fn line_y(app: &Application, id: EntityId) -> f64 {
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .expect("entity exists")
        .geometry
    {
        SemanticGeometry::Line { start, .. } => start.y,
        other => panic!("expected a line, got {other:?}"),
    }
}
#[test]
pub(crate) fn offset_explicit_distance_uses_the_pick_only_for_the_side() {
    let mut app = two_layer_line_app();
    let options = OffsetOptions {
        refs: vec![ref_of(1)],
        side_points: vec![point(5.0, 3.0)],
        mode: OffsetMode::Distance(2.0),
        erase_source: false,
        layer: OffsetLayer::Source,
        gap: OffsetGapType::Sharp,
    };
    let outcome = app
        .offset_entities_with_options(&offset_command(point(5.0, 3.0)), &options)
        .unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert!((line_y(&app, EntityId(outcome.objects[0].0)) - 2.0).abs() < 1e-9);
    // The source is kept.
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        2
    );
}
#[test]
pub(crate) fn offset_multiple_erase_and_current_layer_are_one_undo_step() {
    let mut app = two_layer_line_app();
    let options = OffsetOptions {
        refs: vec![ref_of(1)],
        side_points: vec![point(5.0, 3.0), point(5.0, -3.0)],
        mode: OffsetMode::Distance(2.0),
        erase_source: true,
        layer: OffsetLayer::Current(LayerId(1)),
        gap: OffsetGapType::Sharp,
    };
    let outcome = app
        .offset_entities_with_options(&offset_command(point(5.0, 3.0)), &options)
        .unwrap();
    assert_eq!(outcome.objects.len(), 2, "Multiple creates one per point");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.entity(EntityId(1)).is_none(),
        "Erase removes the source"
    );
    assert_eq!(drawing.entity_count(), 2);
    let mut ys = Vec::new();
    for object in &outcome.objects {
        let id = EntityId(object.0);
        ys.push(line_y(&app, id));
        assert_eq!(
            drawing.entity(id).unwrap().layer,
            LayerId(1),
            "Layer option"
        );
    }
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(
        (ys[0] + 2.0).abs() < 1e-9 && (ys[1] - 2.0).abs() < 1e-9,
        "{ys:?}"
    );
    assert_eq!(undo_depth(&app), 1, "one transaction / one undo");

    // One undo restores the source and removes both offsets.
    execute(
        &mut app,
        &mut SessionState::new(DocumentId(1), AppMode::Work),
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.entity(EntityId(1)).is_some());
    assert_eq!(drawing.entity_count(), 1);
}
