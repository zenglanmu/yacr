#![allow(unused_imports, unused_macros)]
use super::*;

/// `ABOVE`/`BELOW` has one reference and one sequence: a moving object in another
/// scope is the named `draworder.reference_scope` refusal, not a silent cross-space
/// comparison.
#[test]
pub(crate) fn draworder_above_refuses_a_mover_in_another_scope() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(cad_db::BlockDefinition {
            id: BlockId(7),
            entities: vec![EntityId(11)],
            dynamic_visibility: None,
        })
        .unwrap();
    let mut member = ent(11, line_geometry(), 0);
    member.space = SpaceId::Block(BlockId(7));
    builder.insert_entity(member).unwrap();
    builder.insert_entity(ent(1, line_geometry(), 0)).unwrap();
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([0u8; 32]),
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
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    // Reference is the model-space line; the mover is a block member.
    select(&mut session, &[1, 11]);
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::DrawOrder,
        Draw2Payload::DrawOrder(DrawOrderMode::Above),
        "draworder.reference_scope",
    );
}
