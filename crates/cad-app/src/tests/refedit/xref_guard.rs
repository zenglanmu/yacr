//! `REFEDIT` must not open an external-reference block in place.
//!
//! An xref block's members are the merged copy of another drawing. Editing it
//! in place would rewrite only the local block definition and never write back
//! to the referenced file, so `REFEDIT` refuses with the stable
//! `refedit.xref_block_unsupported` before cloning any member, hiding the
//! source INSERT or creating a session.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{ExternalReference, ExternalReferenceStatus};

fn xref_app() -> (Application, SessionState, BlockDefinition) {
    let (mut app, session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let definition = BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    };
    b.insert_block(definition.clone()).unwrap();
    b.set_block_metadata(BlockId(1), "XREF-A", p3(0.0, 0.0, 0.0))
        .unwrap();
    b.insert_entity(part(
        100,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        LayerId(0),
        SpaceId::Block(BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        1,
        insert(1, placement()),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        0,
    ))
    .unwrap();
    b.insert_external_reference(ExternalReference {
        name: "XREF-A".into(),
        raw_path: r".\refs\a.dwg".into(),
        resolved_path: Some("/refs/a.dwg".into()),
        block: Some(BlockId(1)),
        overlay: false,
        depth: 0,
        status: ExternalReferenceStatus::Loaded,
        reason: None,
        path_type: None,
    })
    .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(b.finish().expect("fixture"));
    (app, session, definition)
}

#[test]
pub(crate) fn refedit_refuses_an_xref_owned_block_without_writing_or_starting_a_session() {
    let (mut app, mut session, definition) = xref_app();
    select(&mut session, &[1]);
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefEdit,
        CommandPayload::None,
    )
    .expect_err("REFEDIT refuses an xref-owned block");
    let text = format!("{error:?}");
    assert!(
        text.contains("refedit.xref_block_unsupported"),
        "unexpected refusal: {text}"
    );
    assert!(
        text.contains("XREF-A"),
        "the refusal names the xref: {text}"
    );
    assert_eq!(revision(&app), before, "no drawing write");
    assert_eq!(undo_depth(&app), depth, "no history entry");
    assert!(
        session.refedit.active().is_none(),
        "no in-place edit session is created"
    );
    assert!(
        session.hidden_entities.is_empty(),
        "the source INSERT is not hidden"
    );
    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap(),
        &definition,
        "the block definition is untouched"
    );
    assert_eq!(
        drawing.entities().count(),
        2,
        "no member clones were extracted"
    );
    assert!(
        drawing.entity(EntityId(1)).is_some(),
        "the source INSERT is still present"
    );
}
