#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn block_define_allows_a_nested_insert_member_untouched() {
    let mut b = builder();
    // The existing block `Inner` keeps its block-space child.
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(10)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(0), "Inner", point(0.0, 0.0))
        .unwrap();
    b.insert_entity(line_entity(
        10,
        (0.0, 0.0),
        (2.0, 0.0),
        LayerId(0),
        SpaceId::Block(BlockId(0)),
        0,
    ))
    .unwrap();
    // A model-space reference to `Inner`, with a non-identity transform.
    let transform = Transform3::translation(point(3.5, -2.25))
        .matrix_mul(&Transform3::translation(point(0.5, 1.0)));
    let insert = DbEntity {
        object: DbObject {
            id: ObjectId(20),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(20),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(0),
            transform,
            attributes: Vec::new(),
        },
        draw_order: 4,
    };
    b.insert_entity(insert.clone()).unwrap();
    let (mut app, mut session) = finish(b, AppMode::Work);

    define(
        &mut app,
        &mut session,
        vec![ref_of(20)],
        point(1.0, 0.0),
        "Nested",
    )
    .expect("a nested INSERT is a legal member");

    let new_block = drawing(&app).block_by_name("Nested").unwrap().id;
    let after = entity(&app, 20);
    assert_eq!(after.space, SpaceId::Block(new_block));
    assert_eq!(
        after.geometry, insert.geometry,
        "the nested reference's own transform is untouched"
    );
    match &after.geometry {
        SemanticGeometry::Insert {
            block, transform, ..
        } => {
            assert_eq!(*block, BlockId(0));
            let original = match &insert.geometry {
                SemanticGeometry::Insert { transform, .. } => transform,
                other => panic!("expected the original INSERT, got {other:?}"),
            };
            assert_eq!(
                transform.apply_point(point(1.0, 2.0)),
                original.apply_point(point(1.0, 2.0)),
                "world positions still go through the same nested transform"
            );
        }
        other => panic!("expected an INSERT, got {other:?}"),
    }
}
#[test]
pub(crate) fn block_define_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = two_line_fixture();
    let base = point(1.0, 0.0);
    // Empty selection.
    assert_refused(
        &mut app,
        &mut session,
        Vec::new(),
        base,
        "Widget",
        "block.selection_empty",
    );
    // Instance path and sub-element are never reachable as whole members.
    let instance = SelectionRef {
        instance: InstancePath(vec![EntityId(1)]),
        ..ref_of(1)
    };
    assert_refused(
        &mut app,
        &mut session,
        vec![instance],
        base,
        "Widget",
        "block.not_addressable",
    );
    let sub_element = SelectionRef {
        sub_element: Some(SubElementId {
            source_key: "edge".into(),
            topology_revision: Revision(0),
        }),
        ..ref_of(1)
    };
    assert_refused(
        &mut app,
        &mut session,
        vec![sub_element],
        base,
        "Widget",
        "block.not_addressable",
    );
    // Missing target and another document's id.
    assert_refused(
        &mut app,
        &mut session,
        vec![ref_of(999)],
        base,
        "Widget",
        "block.target_missing",
    );
    let other_document = SelectionRef {
        document: DocumentId(2),
        ..ref_of(1)
    };
    assert_refused(
        &mut app,
        &mut session,
        vec![other_document],
        base,
        "Widget",
        "block.target_missing",
    );
    // Name grammar: empty/whitespace, newline, over-long and every illegal char.
    for name in ["", "   ", "A\nB", "A\rB"] {
        assert_refused(
            &mut app,
            &mut session,
            vec![ref_of(1)],
            base,
            name,
            "block.invalid_name",
        );
    }
    let too_long = "x".repeat(MAX_TOOL_TEXT_CHARS + 1);
    assert_refused(
        &mut app,
        &mut session,
        vec![ref_of(1)],
        base,
        &too_long,
        "block.invalid_name",
    );
    for illegal in [
        '<', '>', '/', '\\', '"', ':', ';', '?', '*', '|', '=', '`', '\'',
    ] {
        assert_refused(
            &mut app,
            &mut session,
            vec![ref_of(1)],
            base,
            &format!("a{illegal}b"),
            "block.invalid_name",
        );
    }
    // Non-finite base points.
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_refused(
            &mut app,
            &mut session,
            vec![ref_of(1)],
            point(bad, 0.0),
            "Widget",
            "block.invalid_point",
        );
    }
}
#[test]
pub(crate) fn block_define_refuses_paper_space_and_block_members() {
    // Paper space needs a real layout row for the builder.
    let mut b = builder();
    b.insert_layout(Layout {
        id: LayoutId(0),
        name: "Layout1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_entity(line_entity(
        5,
        (0.0, 0.0),
        (1.0, 1.0),
        LayerId(0),
        SpaceId::Paper(LayoutId(0)),
        0,
    ))
    .unwrap();
    let (mut app, mut session) = finish(b, AppMode::Work);
    assert_refused(
        &mut app,
        &mut session,
        vec![ref_of(5)],
        point(1.0, 0.0),
        "Widget",
        "block.not_model_space",
    );

    // An existing block's member is already in block space.
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(10)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(0), "Inner", point(0.0, 0.0))
        .unwrap();
    b.insert_entity(line_entity(
        10,
        (0.0, 0.0),
        (2.0, 0.0),
        LayerId(0),
        SpaceId::Block(BlockId(0)),
        0,
    ))
    .unwrap();
    let (mut app, mut session) = finish(b, AppMode::Work);
    assert_refused(
        &mut app,
        &mut session,
        vec![ref_of(10)],
        point(1.0, 0.0),
        "Widget",
        "block.not_model_space",
    );
}
#[test]
pub(crate) fn block_define_refuses_an_exact_or_case_insensitive_duplicate_name() {
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: Vec::new(),
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(0), "Dup", point(0.0, 0.0))
        .unwrap();
    b.insert_entity(line_entity(
        1,
        (0.0, 0.0),
        (1.0, 0.0),
        LayerId(0),
        SpaceId::Model,
        0,
    ))
    .unwrap();
    let (mut app, mut session) = finish(b, AppMode::Work);
    for name in ["Dup", "dUp", " DUP "] {
        assert_refused(
            &mut app,
            &mut session,
            vec![ref_of(1)],
            point(1.0, 0.0),
            name,
            "block.duplicate_name",
        );
    }
}
#[test]
pub(crate) fn block_define_refuses_locked_member_and_locked_active_layers() {
    // A member on a locked layer is refused by the entity stager.
    let mut b = builder();
    b.set_layer_attributes(
        LayerId(7),
        LayerAttributes {
            locked: true,
            ..LayerAttributes::default()
        },
    )
    .unwrap();
    b.insert_entity(line_entity(
        1,
        (0.0, 0.0),
        (1.0, 0.0),
        LayerId(7),
        SpaceId::Model,
        0,
    ))
    .unwrap();
    let (mut app, mut session) = finish(b, AppMode::Work);
    assert_refused(
        &mut app,
        &mut session,
        vec![ref_of(1)],
        point(1.0, 0.0),
        "Widget",
        "layer.locked",
    );

    // The member is writable, but the reference insert targets the locked active
    // layer.
    let mut b = builder();
    b.set_layer_attributes(
        LayerId(7),
        LayerAttributes {
            locked: true,
            ..LayerAttributes::default()
        },
    )
    .unwrap();
    b.insert_entity(line_entity(
        1,
        (0.0, 0.0),
        (1.0, 0.0),
        LayerId(0),
        SpaceId::Model,
        0,
    ))
    .unwrap();
    let (mut app, mut session) = finish(b, AppMode::Work);
    session.active_layer = LayerId(7);
    assert_refused(
        &mut app,
        &mut session,
        vec![ref_of(1)],
        point(1.0, 0.0),
        "Widget",
        "layer.locked",
    );
}
#[test]
pub(crate) fn block_define_is_work_only() {
    let (mut app, _) = two_line_fixture();
    let mut session = SessionState::new(DocumentId(1), AppMode::Viewer);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let error = define(
        &mut app,
        &mut session,
        vec![ref_of(1)],
        point(1.0, 0.0),
        "Widget",
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::PermissionDenied),
        "Viewer must refuse BLOCK, got {error:?}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
}
