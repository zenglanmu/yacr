//! `BATTMAN APPLY` / `BATTMAN SETTINGS APPLY` through the session funnel.
//!
//! The manager's Apply action (`BATTMAN APPLY <block>`) propagates the block's
//! current attribute definitions to every existing reference in one
//! transaction, preserving matching stored values. The session-only switch
//! `BATTMAN SETTINGS APPLY ON|OFF` (default ON) gates that action and is
//! projected on `cad_status.blockAttributes.applyChangesToExistingReferences`.
//! `ATTSYNC` deliberately ignores the switch and always propagates.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;

use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Style};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId,
    EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId, StyleId, TextAlignH,
    TextAlignV, TextLineSpacing, Transform3,
};

fn attribute_text() -> AttributeText {
    AttributeText {
        position: cad_domain::Point3 {
            x: 1.0,
            y: 2.0,
            z: 0.0,
        },
        height: 2.5,
        rotation: 0.0,
        style: StyleId(0),
        width_factor: 1.0,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        line_spacing: TextLineSpacing::default(),
        font: None,
        oblique: 0.0,
        backwards: false,
        upside_down: false,
    }
}

fn attribute_value(tag: &str, value: &str) -> AttributeValue {
    AttributeValue {
        tag: tag.into(),
        value: value.into(),
        flags: AttributeFlags::default(),
        text: attribute_text(),
        layer: LayerId(0),
        appearance: Default::default(),
        single_line_value: None,
        source_handle: None,
    }
}

fn definition_geometry(tag: &str, order: u32) -> SemanticGeometry {
    SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
        tag: tag.into(),
        prompt: format!("{tag}?"),
        default_value: String::new(),
        flags: AttributeFlags::default(),
        order,
        text: attribute_text(),
        single_line_value: None,
        source_handle: None,
    }))
}

fn entity(id: u128, space: SpaceId, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: match &geometry {
                SemanticGeometry::AttributeDefinition(_) => "AcDbAttributeDefinition",
                SemanticGeometry::Insert { .. } => "AcDbBlockReference",
                _ => "AcDbLine",
            }
            .into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order: 0,
    }
}

/// A session whose drawing holds block `TITLE` (one LINE + `ROOM`/`FLOOR`
/// definitions) and one model-space INSERT per value list.
fn session_with_attribute_inserts(inserts: &[Vec<(&str, &str)>]) -> (CadSession, Vec<EntityId>) {
    let block = BlockId(1);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    let mut members = Vec::new();
    let mut next = 10u128;
    let line = entity(
        next,
        SpaceId::Block(block),
        SemanticGeometry::Line {
            start: cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: cad_domain::Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
    );
    builder.insert_entity(line).unwrap();
    members.push(EntityId(next));
    next += 1;
    for (order, tag) in ["ROOM", "FLOOR"].into_iter().enumerate() {
        let member = entity(
            next,
            SpaceId::Block(block),
            definition_geometry(tag, order as u32),
        );
        builder.insert_entity(member).unwrap();
        members.push(EntityId(next));
        next += 1;
    }
    builder
        .insert_block(BlockDefinition {
            id: block,
            entities: members,
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(
            block,
            "TITLE",
            cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        )
        .unwrap();
    let mut ids = Vec::new();
    for values in inserts {
        let attributes = values
            .iter()
            .map(|(tag, value)| attribute_value(tag, value))
            .collect();
        let insert = entity(
            next,
            SpaceId::Model,
            SemanticGeometry::Insert {
                block,
                transform: Transform3::identity(),
                attributes,
            },
        );
        builder.insert_entity(insert).unwrap();
        ids.push(EntityId(next));
        next += 1;
    }
    let drawing = builder.finish().unwrap();
    let cad = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    {
        let mut controller = cad.core.controller.borrow_mut();
        let document_id = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the session's document")
            .drawing = Arc::new(drawing);
    }
    (cad, ids)
}

fn values_of(session: &CadSession, id: EntityId) -> Vec<AttributeValue> {
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a drawing");
    let SemanticGeometry::Insert { attributes, .. } =
        &drawing.entity(id).expect("the insert").geometry
    else {
        panic!("entity {id:?} is not an INSERT");
    };
    attributes.clone()
}

fn revision(session: &CadSession) -> Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing")
        .revision()
}

fn apply_setting(session: &CadSession) -> bool {
    session
        .snapshot(None, None, 0)
        .block_attributes
        .expect("a document reports the block-attribute rows")
        .apply_changes_to_existing_references
}

#[test]
fn battman_apply_propagates_definitions_and_preserves_stored_values() {
    let (session, ids) =
        session_with_attribute_inserts(&[vec![("ROOM", "B"), ("FLOOR", "2")], vec![("ROOM", "C")]]);
    assert!(
        apply_setting(&session),
        "the session switch defaults ON (the reference dialog's checked state)"
    );
    let wire = serde_json::to_value(session.snapshot(None, None, 0)).unwrap();
    assert_eq!(
        wire["blockAttributes"]["applyChangesToExistingReferences"],
        serde_json::Value::Bool(true)
    );

    // A definition edit reaches the definition only.
    session
        .command("BATTMAN EDIT TITLE ROOM PROMPT \"Which room?\" DEFAULT \"Z\" MODES VERIFY")
        .expect("definition edit");
    let before_apply = revision(&session);
    assert!(
        !values_of(&session, ids[0])[0].flags.verify,
        "existing references keep their stored values until APPLY"
    );

    session
        .command("BATTMAN APPLY TITLE")
        .expect("BATTMAN APPLY propagates to existing references");
    assert_eq!(
        revision(&session),
        Revision(before_apply.0 + 1),
        "one transaction/one revision"
    );

    // Stored values are preserved; the mode change reaches the references and
    // a missing tag is materialized from the definition.
    let first = values_of(&session, ids[0]);
    let summary: Vec<(String, String)> = first
        .iter()
        .map(|value| (value.tag.clone(), value.value.clone()))
        .collect();
    assert_eq!(
        summary,
        vec![
            ("ROOM".to_string(), "B".to_string()),
            ("FLOOR".to_string(), "2".to_string()),
        ]
    );
    assert!(first[0].flags.verify);
    let second = values_of(&session, ids[1]);
    assert_eq!(second.len(), 2, "the missing FLOOR tag was materialized");
    assert_eq!(second[0].value, "C", "the stored ROOM value is preserved");
    assert_eq!(second[1].tag, "FLOOR");
    assert_eq!(second[1].value, "", "the materialized value is the default");
    assert!(second[0].flags.verify);

    // A tag rename migrates every stored tag in the EDIT transaction; APPLY
    // then keeps the migrated value while propagating the mode change.
    session
        .command("BATTMAN EDIT TITLE ROOM TAG ROOM_NAME MODES VERIFY,INVISIBLE")
        .expect("rename migrates the stored tag");
    let renamed = values_of(&session, ids[0]);
    assert_eq!(renamed[0].tag, "ROOM_NAME");
    assert_eq!(renamed[0].value, "B");
    assert!(
        !renamed[0].flags.invisible,
        "the edit migrates only the tag"
    );
    session
        .command("BATTMAN APPLY TITLE")
        .expect("APPLY after the rename");
    let applied = values_of(&session, ids[0]);
    assert_eq!(applied[0].tag, "ROOM_NAME");
    assert_eq!(applied[0].value, "B", "the migrated value is kept");
    assert!(applied[0].flags.invisible);
}

#[test]
fn the_apply_switch_gates_apply_while_atsync_ignores_it() {
    let (session, ids) = session_with_attribute_inserts(&[vec![("ROOM", "B"), ("FLOOR", "2")]]);
    let before_off = revision(&session);
    session
        .command("BATTMAN SETTINGS APPLY OFF")
        .expect("the switch is a session setting");
    assert!(!apply_setting(&session));
    assert_eq!(
        revision(&session),
        before_off,
        "the session switch writes no drawing data"
    );
    let wire = serde_json::to_value(session.snapshot(None, None, 0)).unwrap();
    assert_eq!(
        wire["blockAttributes"]["applyChangesToExistingReferences"],
        serde_json::Value::Bool(false)
    );

    session
        .command("BATTMAN EDIT TITLE FLOOR PROMPT \"Which floor?\" MODES INVISIBLE")
        .expect("definition edit");
    let after_edit = revision(&session);
    let error = session
        .command("BATTMAN APPLY TITLE")
        .expect_err("Apply respects the OFF switch");
    assert!(error.contains("attribute.apply_disabled"), "{error}");
    assert_eq!(
        revision(&session),
        after_edit,
        "a refused APPLY writes nothing"
    );
    assert!(
        !values_of(&session, ids[0])[1].flags.invisible,
        "existing references were not changed"
    );

    // Sync temporarily overrides the switch.
    session
        .command("ATTSYNC TITLE")
        .expect("ATTSYNC propagates regardless of the switch");
    assert_eq!(revision(&session), Revision(after_edit.0 + 1));
    let synced = values_of(&session, ids[0]);
    assert!(synced[1].flags.invisible);
    assert_eq!(synced[1].value, "2", "ATTSYNC keeps the stored value");

    // Turning the switch back on re-enables Apply; a constant definition takes
    // its definition default.
    session
        .command("BATTMAN SETTINGS APPLY ON")
        .expect("turn the switch on");
    assert!(apply_setting(&session));
    session
        .command("BATTMAN EDIT TITLE ROOM DEFAULT \"Z\" MODES CONSTANT")
        .expect("constant definition edit");
    let before_apply = revision(&session);
    session
        .command("BATTMAN APPLY TITLE")
        .expect("Apply with the switch on");
    assert_eq!(revision(&session), Revision(before_apply.0 + 1));
    let applied = values_of(&session, ids[0]);
    assert_eq!(
        applied[0].value, "Z",
        "a constant takes the definition default"
    );
    assert!(applied[0].flags.constant);
    assert_eq!(applied[1].value, "2", "the sibling value is preserved");
}

#[test]
fn malformed_battman_apply_and_settings_lines_refuse_without_changing_the_switch() {
    let (session, ids) = session_with_attribute_inserts(&[vec![("ROOM", "B"), ("FLOOR", "2")]]);
    session
        .command("BATTMAN SETTINGS APPLY OFF")
        .expect("turn the switch off");
    let before = revision(&session);
    for text in [
        "BATTMAN SETTINGS",
        "BATTMAN SETTINGS APPLY",
        "BATTMAN SETTINGS APPLY MAYBE",
        "BATTMAN SETTINGS APPLY ON OFF",
        "BATTMAN SETTINGS NOPE ON",
        "BATTMAN APPLY",
        "BATTMAN APPLY TITLE EXTRA",
        "BATTMAN APPLY \"\"",
    ] {
        let error = session
            .command(text)
            .expect_err(&format!("{text} is outside the grammar"));
        assert!(
            error.contains("unsupported or malformed BATTMAN argument"),
            "{text}: {error}"
        );
    }
    assert!(
        !apply_setting(&session),
        "a malformed settings line never changes the switch"
    );
    assert_eq!(revision(&session), before);
    assert_eq!(
        values_of(&session, ids[0])[0].value,
        "B",
        "a malformed apply writes nothing"
    );
    // A valid OFF -> ON round trip is visible on the next status read.
    session
        .command("battman settings apply on")
        .expect("case-insensitive switch command");
    assert!(apply_setting(&session));
}
