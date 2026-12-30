//! Assembly projection (`cad_status.assemblies[]`).
//!
//! The block is the document's own `assembly` category BIM elements in
//! ascending `EntityId` order: the stored `Identity Data/Name` text (with the
//! BIM `name` as fallback) and the `Assembly Data/MemberCount` integer (with
//! the decimal `Members` ids as fallback and `0` as the safe default). It is
//! **always an array** on the wire: `[]` without a document or when the
//! document stores no assembly. A row with no non-empty stored name is
//! skipped, never invented.

use cad_db::{
    BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue, DbEntity, DbObject,
    DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

use super::*;
use crate::session::status::CadAssemblyStatus;

fn fake_files() -> Rc<FakeFiles> {
    Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    })
}

fn row(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbText".to_string(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: id as i64,
    }
}

fn assembly_element(
    bim_name: Option<&str>,
    identity_name: Option<&str>,
    member_count: Option<i64>,
    members: Option<&str>,
) -> BimElement {
    let mut psets = Vec::new();
    if let Some(identity_name) = identity_name {
        psets.push(BimPropertySet {
            name: "Identity Data".into(),
            properties: vec![BimProperty {
                name: "Name".into(),
                value: BimValue::Text(identity_name.into()),
            }],
        });
    }
    let mut properties = Vec::new();
    if let Some(member_count) = member_count {
        properties.push(BimProperty {
            name: "MemberCount".into(),
            value: BimValue::Integer(member_count),
        });
    }
    if let Some(members) = members {
        properties.push(BimProperty {
            name: "Members".into(),
            value: BimValue::Text(members.into()),
        });
    }
    if !properties.is_empty() {
        psets.push(BimPropertySet {
            name: "Assembly Data".into(),
            properties,
        });
    }
    BimElement {
        category: Some("assembly".into()),
        name: bim_name.map(str::to_string),
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets,
        evidence: BimEvidence::Declared,
    }
}

/// Rows installed out of id order in the builder so the ascending projection
/// order is a real ordering decision, not insertion order.
fn assembly_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    let rows: Vec<(u128, BimElement)> = vec![
        // id 30: a non-assembly category with the same name is ignored.
        (
            30,
            BimElement {
                category: Some("wall".into()),
                ..assembly_element(Some("Wall A"), Some("Wall A"), None, None)
            },
        ),
        // id 40: empty Identity Data/Name falls back to the BIM name; the
        // negative MemberCount is not trusted, and only the decimal token in
        // `Members` counts.
        (
            40,
            assembly_element(Some("Fallback BIM"), Some(""), Some(-1), Some("7, nope")),
        ),
        // id 20: Identity Data/Name wins over the BIM name; Integer count.
        (
            20,
            assembly_element(
                Some("BIM Second"),
                Some("Second"),
                Some(2),
                Some("10, 11"),
            ),
        ),
        // id 5: no stored name -> malformed, skipped.
        (5, assembly_element(None, None, Some(1), None)),
        // id 10: BIM name only, no MemberCount -> Members fallback (3 ids).
        (
            10,
            assembly_element(Some("First"), None, None, Some("1, 2, 3")),
        ),
    ];
    for (id, element) in rows {
        builder.insert_entity(row(id)).expect("entity");
        builder
            .set_entity_bim(EntityId(id), element)
            .expect("bim");
    }
    builder.finish().expect("database")
}

fn assembly_session() -> CadSession {
    let live = session(fake_files());
    {
        let mut controller = live.core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the session's document")
            .drawing = Arc::new(assembly_database());
    }
    live
}

#[test]
pub(crate) fn assemblies_project_category_rows_in_ascending_entity_id_order() {
    let status = assembly_session().snapshot(None, None, 0);
    assert_eq!(
        status.assemblies,
        vec![
            CadAssemblyStatus {
                name: "First".into(),
                member_count: 3,
            },
            CadAssemblyStatus {
                name: "Second".into(),
                member_count: 2,
            },
            CadAssemblyStatus {
                name: "Fallback BIM".into(),
                member_count: 1,
            },
        ],
        "entity-id order (10, 20, 40); Identity Data/Name wins; id 5 skipped"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(
        wire["assemblies"],
        serde_json::json!([
            { "name": "First", "memberCount": 3 },
            { "name": "Second", "memberCount": 2 },
            { "name": "Fallback BIM", "memberCount": 1 },
        ]),
        "the wire is camelCase, arrays keep entity-id order and malformed rows are filtered"
    );
    assert!(
        wire.get("member_count").is_none(),
        "the wire key is memberCount, never snake_case"
    );
}

#[test]
pub(crate) fn assemblies_is_always_an_array_without_a_document_or_assemblies() {
    let mut host_platform = platform(fake_files());
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let empty = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = empty.snapshot(None, None, 0);
    assert_eq!(status.document_label, None, "the session has no document");
    assert!(status.assemblies.is_empty());
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("assemblies").is_some(),
        "the block is present even without a document"
    );
    assert_eq!(
        wire["assemblies"],
        serde_json::json!([]),
        "without a document the block is an empty array, not null or omitted"
    );

    let blank = session(fake_files());
    assert!(blank.snapshot(None, None, 0).document_label.is_some());
    let status = blank.snapshot(None, None, 0);
    assert!(
        status.assemblies.is_empty(),
        "a document with no assembly element projects no rows"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(
        wire["assemblies"],
        serde_json::json!([]),
        "a non-assembly document keeps the always-array shape"
    );
}
