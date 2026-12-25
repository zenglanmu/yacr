//! Mechanical document-context projection (`cad_status.documentKind`).

#![allow(unused_imports, unused_macros)]
use super::*;

fn drawing_fixture(with_insert: bool, with_layout: bool) -> cad_db::DrawingDatabase {
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("the layer inserts");
    if with_layout {
        builder
            .insert_layout(cad_db::Layout {
                id: cad_domain::LayoutId(2),
                name: "Sheet One".into(),
                viewports: Vec::new(),
            })
            .expect("the paper layout inserts");
    }
    if with_insert {
        builder
            .insert_block(cad_db::BlockDefinition {
                id: cad_domain::BlockId(1),
                entities: Vec::new(),
                dynamic_visibility: None,
            })
            .expect("the component block inserts");
        builder
            .insert_entity(cad_db::DbEntity {
                object: cad_db::DbObject {
                    id: cad_domain::ObjectId(1),
                    type_key: "AcDbBlockReference".into(),
                    revision: cad_domain::Revision(0),
                    source_handle: None,
                },
                id: EntityId(1),
                layer: cad_domain::LayerId(0),
                space: cad_domain::SpaceId::Model,
                geometry: SemanticGeometry::Insert {
                    block: cad_domain::BlockId(1),
                    transform: cad_domain::Transform3::identity(),
                    attributes: Vec::new(),
                },
                draw_order: 0,
            })
            .expect("the INSERT entity inserts");
    }
    builder.finish().expect("the drawing fixture builds")
}

fn install_drawing(session: &CadSession, drawing: cad_db::DrawingDatabase) {
    let mut controller = session.core.controller.borrow_mut();
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("the session's document")
        .drawing = Arc::new(drawing);
}

#[test]
pub(crate) fn document_kind_is_absent_without_a_document() {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.document_kind, None, "no document means no context");
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("documentKind").is_none(),
        "the absent context is omitted, never null or guessed"
    );
}

#[test]
pub(crate) fn document_kind_is_part_for_an_empty_or_plain_model_space() {
    let empty = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    install_drawing(&empty, drawing_fixture(false, false));
    let status = empty.snapshot(None, None, 0);
    assert_eq!(status.document_kind.as_deref(), Some("part"));
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["documentKind"], serde_json::json!("part"));

    let plain = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // The demo drawing carries a model-space LINE and no INSERT component.
    assert_eq!(
        plain.snapshot(None, None, 0).document_kind.as_deref(),
        Some("part"),
        "a model-space LINE is not an assembly component"
    );
}

#[test]
pub(crate) fn document_kind_is_assembly_when_the_model_space_holds_an_insert() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    install_drawing(&session, drawing_fixture(true, false));
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.document_kind.as_deref(), Some("assembly"));
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["documentKind"], serde_json::json!("assembly"));
}

#[test]
pub(crate) fn document_kind_is_drawing_while_a_paper_layout_is_active() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // The same drawing holds a model-space INSERT; the active paper layout wins.
    install_drawing(&session, drawing_fixture(true, true));
    assert_eq!(
        session.snapshot(None, None, 0).document_kind.as_deref(),
        Some("assembly"),
        "in model space the INSERT makes it an assembly context"
    );
    session
        .command("LAYOUT SET Sheet One")
        .expect("LAYOUT SET switches to the paper layout");
    let status = session.snapshot(None, None, 0);
    assert!(matches!(
        status.active_space,
        CadActiveSpace::Paper { id: 2 }
    ));
    assert_eq!(
        status.document_kind.as_deref(),
        Some("drawing"),
        "an active paper layout overrides the model-space INSERT context"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["documentKind"], serde_json::json!("drawing"));
}
