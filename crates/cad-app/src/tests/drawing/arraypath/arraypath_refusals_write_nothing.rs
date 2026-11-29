#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn arraypath_refusals_write_nothing() {
    // No refs at all (a path needs at least one item).
    let (mut app, mut session) = one_line_app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPath,
        arraypath_payload(Vec::new(), 2, false),
    )
    .expect_err("an empty refs payload is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 0);

    // Only the path (no item).
    let (mut app, mut session) = one_line_app();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPath,
        arraypath_payload(vec![ref_of(1)], 2, false),
    )
    .expect_err("a path without an item is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(entity_count(&app), 1);

    // A block-instance member ref is refused before the drawing is read.
    let (mut app, mut session) = one_line_app();
    let mut member = ref_of(2);
    member.instance = InstancePath(vec![EntityId(1)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPath,
        arraypath_payload(vec![ref_of(1), member], 2, false),
    )
    .expect_err("a block-instance member is refused");
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.contains("arraypath.block_member")),
        "{error:?}"
    );

    // A sub-element ref is refused the same way.
    let mut sub_element = ref_of(2);
    sub_element.sub_element = Some(cad_domain::SubElementId {
        source_key: "edge".into(),
        topology_revision: Revision(0),
    });
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPath,
        arraypath_payload(vec![ref_of(1), sub_element], 2, false),
    )
    .expect_err("a sub-element is refused");
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.contains("arraypath.block_member")),
        "{error:?}"
    );

    // An unsupported path kind (OPAQUE) is refused as Unsupported.
    let (mut app, mut session) = array_app(vec![
        (
            1,
            SemanticGeometry::Opaque {
                type_key: "ACAD_PROXY_ENTITY".into(),
                version: 1,
                payload: vec![1, 2, 3],
            },
        ),
        (
            2,
            SemanticGeometry::Line {
                start: point(0.0, 1.0),
                end: point(1.0, 1.0),
            },
        ),
    ]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPath,
        arraypath_payload(vec![ref_of(1), ref_of(2)], 2, false),
    )
    .expect_err("an unsupported path is refused");
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 2);
    assert_eq!(undo_depth(&app), 0);

    // A zero-length path is refused without a fabricated position.
    let (mut app, mut session) = array_app(vec![
        (
            1,
            SemanticGeometry::Line {
                start: point(5.0, 5.0),
                end: point(5.0, 5.0),
            },
        ),
        (
            2,
            SemanticGeometry::Line {
                start: point(0.0, 1.0),
                end: point(1.0, 1.0),
            },
        ),
    ]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPath,
        arraypath_payload(vec![ref_of(1), ref_of(2)], 2, false),
    )
    .expect_err("a zero-length path is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(entity_count(&app), 2);

    // A path and item in different spaces are refused.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(0),
        name: "Layout1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(9.0, 0.0),
        },
        0,
    ))
    .unwrap();
    let mut paper_item = ent(
        2,
        SemanticGeometry::Line {
            start: point(0.0, 1.0),
            end: point(1.0, 1.0),
        },
        1,
    );
    paper_item.space = SpaceId::Paper(LayoutId(0));
    b.insert_entity(paper_item).unwrap();
    let (mut app, mut session) = finish_test_app(b);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPath,
        arraypath_payload(vec![ref_of(1), ref_of(2)], 2, false),
    )
    .expect_err("a space mismatch is refused");
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.contains("arraypath.space_mismatch")),
        "{error:?}"
    );
    assert_eq!(entity_count(&app), 2);

    // Count 0.
    let (mut app, mut session) = array_app(vec![
        (
            1,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(9.0, 0.0),
            },
        ),
        (
            2,
            SemanticGeometry::Line {
                start: point(0.0, 1.0),
                end: point(1.0, 1.0),
            },
        ),
    ]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPath,
        arraypath_payload(vec![ref_of(1), ref_of(2)], 0, false),
    )
    .expect_err("count 0 is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(entity_count(&app), 2);

    // Cap overflow (1 item x (cap + 1) copies).
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPath,
        arraypath_payload(
            vec![ref_of(1), ref_of(2)],
            crate::app_drawing::MAX_ARRAY_ENTITIES + 1,
            false,
        ),
    )
    .expect_err("above the array cap is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 2);
    assert_eq!(undo_depth(&app), 0);
}
