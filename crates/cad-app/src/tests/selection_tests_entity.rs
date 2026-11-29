#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn entity(id: u128, geometry: SemanticGeometry, layer: LayerId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: Some(format!("{id:X}")),
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry,
        draw_order: id as i64,
    }
}
pub(crate) fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
pub(crate) fn database() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(20)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(entity(
        20,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(entity(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(3.0, 4.0),
        },
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(entity(
        2,
        SemanticGeometry::Circle {
            center: point(1.0, 2.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 2.5,
        },
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(entity(
        3,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(point(10.0, 0.0)),
            attributes: Vec::new(),
        },
        LayerId(0),
    ))
    .unwrap();
    b.finish().unwrap()
}
pub(crate) fn ref_of(document: DocumentId, entity: EntityId) -> SelectionRef {
    model_ref(document, entity)
}
#[test]
pub(crate) fn selection_distinguishes_insert_instances_via_instance_path() {
    let doc = DocumentId(1);
    // Same block entity reached through two different placements.
    let a = SelectionRef {
        document: doc,
        entity: EntityId(20),
        instance: InstancePath(vec![EntityId(3)]),
        sub_element: None,
    };
    let b = SelectionRef {
        document: doc,
        entity: EntityId(20),
        instance: InstancePath(vec![EntityId(4)]),
        sub_element: None,
    };
    let mut set = SelectionSet::new();
    assert!(set.insert(a.clone()));
    assert!(set.insert(b.clone()));
    assert_eq!(set.len(), 2, "different instances are separate objects");

    // The identical instance is a duplicate.
    assert!(!set.insert(a.clone()));
    assert_eq!(set.len(), 2);

    // Identity labels differ.
    assert_ne!(
        SelectionSet::identity_label(&a),
        SelectionSet::identity_label(&b)
    );

    // A sub-element of the same instance is again distinct.
    let sub = SelectionRef {
        document: doc,
        entity: EntityId(20),
        instance: InstancePath(vec![EntityId(3)]),
        sub_element: Some(cad_domain::SubElementId {
            source_key: "face0".into(),
            topology_revision: Revision(0),
        }),
    };
    assert!(set.insert(sub));
    assert_eq!(set.len(), 3);
}
#[test]
pub(crate) fn toggle_and_remove_are_identity_exact() {
    let doc = DocumentId(1);
    let a = ref_of(doc, EntityId(1));
    let mut set = SelectionSet::new();
    set.toggle(a.clone());
    assert!(set.contains(&a));
    set.toggle(a.clone());
    assert!(!set.contains(&a));
    set.insert(a.clone());
    assert!(set.remove(&a));
    assert!(!set.remove(&a));
}
#[test]
pub(crate) fn empty_selection_is_explicitly_empty() {
    let db = database();
    let props = SelectionProperties::extract(&db, &SelectionSet::new());
    assert!(props.empty);
    assert_eq!(props.count, 0);
    assert!(props.rows.is_empty());
}
#[test]
pub(crate) fn single_line_selection_reports_identity_and_geometry() {
    let db = database();
    let set = SelectionSet::from_refs([ref_of(DocumentId(1), EntityId(1))]);
    let props = SelectionProperties::extract(&db, &set);
    assert!(!props.empty);
    assert_eq!(props.count, 1);
    let row = |key: &str| {
        props
            .rows
            .iter()
            .find(|r| r.key == key)
            .and_then(|r| r.value.clone())
    };
    assert_eq!(row("id").as_deref(), Some("1"));
    assert_eq!(row("handle").as_deref(), Some("1"));
    assert_eq!(row("type").as_deref(), Some("AcDbEntity"));
    assert_eq!(row("layer").as_deref(), Some("0 (0)"));
    assert_eq!(row("space").as_deref(), Some("model"));
    // Line length 3-4-5.
    assert_eq!(row("length").as_deref(), Some("5.000000"));
}
#[test]
pub(crate) fn circle_and_insert_report_geometry_specific_rows() {
    let db = database();
    let circle = SelectionProperties::extract(
        &db,
        &SelectionSet::from_refs([ref_of(DocumentId(1), EntityId(2))]),
    );
    let radius = circle
        .rows
        .iter()
        .find(|r| r.key == "radius")
        .unwrap()
        .value
        .clone();
    assert_eq!(radius.as_deref(), Some("2.500000"));

    let insert = SelectionProperties::extract(
        &db,
        &SelectionSet::from_refs([ref_of(DocumentId(1), EntityId(3))]),
    );
    let block = insert
        .rows
        .iter()
        .find(|r| r.key == "block")
        .unwrap()
        .value
        .clone();
    assert_eq!(block.as_deref(), Some("0"));
}
#[test]
pub(crate) fn multi_select_lists_common_keys_with_mixed_markers() {
    let db = database();
    let set = SelectionSet::from_refs([
        ref_of(DocumentId(1), EntityId(1)), // Line
        ref_of(DocumentId(1), EntityId(2)), // Circle
    ]);
    let props = SelectionProperties::extract(&db, &set);
    assert_eq!(props.count, 2);

    // Only the keys common to both entities are listed (the intersection).
    let keys: Vec<&str> = props.rows.iter().map(|row| row.key.as_ref()).collect();
    assert_eq!(
        keys,
        vec![
            "id",
            "handle",
            "type",
            "layer",
            "space",
            "draw_order",
            "color",
            "linetype",
            "lineweight",
            "transparency",
        ]
    );
    assert!(props.rows.iter().all(|row| row.key != "length"));
    assert!(props.rows.iter().all(|row| row.key != "radius"));

    // Identity values differ → mixed, explicit `None`, never a blank string.
    let id = props.rows.iter().find(|row| row.key == "id").unwrap();
    assert!(id.mixed);
    assert_eq!(id.value, None);
    assert!(props.mixed_keys.iter().any(|key| key == "id"));

    // The shared layer agrees → one real value, not mixed.
    let layer = props.rows.iter().find(|row| row.key == "layer").unwrap();
    assert!(!layer.mixed);
    assert_eq!(layer.value.as_deref(), Some("0 (0)"));
    assert!(!props.mixed_keys.iter().any(|key| key == "layer"));

    // `mixed_keys` is exactly the keys of the mixed rows, in row order.
    let mixed: Vec<String> = props
        .rows
        .iter()
        .filter(|row| row.mixed)
        .map(|row| row.key.to_string())
        .collect();
    assert_eq!(props.mixed_keys, mixed);
}
#[test]
pub(crate) fn single_selection_rows_order_and_values_are_pinned() {
    let db = database();
    let set = SelectionSet::from_refs([ref_of(DocumentId(1), EntityId(1))]);
    let props = SelectionProperties::extract(&db, &set);
    let rows: Vec<(&str, Option<&str>)> = props
        .rows
        .iter()
        .map(|row| (row.key.as_ref(), row.value.as_deref()))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("id", Some("1")),
            ("handle", Some("1")),
            ("type", Some("AcDbEntity")),
            ("layer", Some("0 (0)")),
            ("space", Some("model")),
            ("draw_order", Some("1")),
            ("start", Some("0.000000, 0.000000, 0.000000")),
            ("end", Some("3.000000, 4.000000, 0.000000")),
            ("length", Some("5.000000")),
            // The display-attribute rows are appended after the geometry rows,
            // in the write path's own key order (`SUPPORTED_KEYS` minus `layer`).
            ("color", Some("ByLayer")),
            ("linetype", Some("ByLayer")),
            ("lineweight", Some("ByLayer")),
            ("transparency", Some("ByLayer")),
        ]
    );
    assert!(props.rows.iter().all(|row| !row.mixed));
    assert!(props.mixed_keys.is_empty());
}
#[test]
pub(crate) fn property_rows_carry_a_stable_group_and_kind() {
    let db = database();
    let set = SelectionSet::from_refs([ref_of(DocumentId(1), EntityId(1))]);
    let props = SelectionProperties::extract(&db, &set);
    let row = |key: &str| props.rows.iter().find(|row| row.key == key).unwrap();
    assert_eq!(row("id").group.key(), "entity");
    assert_eq!(row("layer").group.key(), "entity");
    assert_eq!(row("length").group.key(), "geometry");
    assert_eq!(row("length").kind, PropertyKind::Number);
    assert_eq!(row("layer").kind, PropertyKind::Enum);
    // Identity/geometry rows have no write path yet.
    assert!(!row("id").editable && !row("length").editable);

    // Per-geometry overrides: the same `style` key is text for a MULTILEADER
    // and display for a hatch.
    let mleader = geometry_property_rows(&leader_geometry(Some("NOTE")));
    assert_eq!(
        mleader
            .iter()
            .find(|row| row.key == "style")
            .unwrap()
            .group
            .key(),
        "text"
    );
    let hatch_style = PropertyRow::in_group("style", "solid", PropertyGroup::Display);
    assert_eq!(hatch_style.group.key(), "display");
    assert_eq!(PropertyGroup::for_key("style").key(), "text");
    assert_eq!(PropertyGroup::for_key("visible").key(), "display");
}
#[test]
pub(crate) fn multi_selection_with_the_same_layer_keeps_one_shared_value() {
    let db = database();
    // Entities 1 and 20 are both lines on layer 0; their lengths differ.
    let set = SelectionSet::from_refs([
        ref_of(DocumentId(1), EntityId(1)),
        ref_of(DocumentId(1), EntityId(20)),
    ]);
    let props = SelectionProperties::extract(&db, &set);
    let row = |key: &str| props.rows.iter().find(|row| row.key == key).unwrap();

    let layer = row("layer");
    assert_eq!(layer.value.as_deref(), Some("0 (0)"));
    assert!(!layer.mixed);
    assert!(!props.mixed_keys.iter().any(|key| key == "layer"));

    // Start points agree; end and length differ.
    assert_eq!(
        row("start").value.as_deref(),
        Some("0.000000, 0.000000, 0.000000")
    );
    assert!(!row("start").mixed);
    assert!(row("end").mixed && row("end").value.is_none());
    assert!(row("length").mixed);
    assert!(props.mixed_keys.iter().any(|key| key == "end"));
    assert!(props.mixed_keys.iter().any(|key| key == "length"));
}
#[test]
pub(crate) fn multi_selection_with_different_layers_reports_a_mixed_layer() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(4));
    for (id, name) in [(0, "0"), (1, "WALLS")] {
        b.insert_layer(Layer {
            id: LayerId(id),
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_entity(entity(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(entity(
        2,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        LayerId(1),
    ))
    .unwrap();
    let db = b.finish().unwrap();
    let props = SelectionProperties::extract(
        &db,
        &SelectionSet::from_refs([
            ref_of(DocumentId(4), EntityId(1)),
            ref_of(DocumentId(4), EntityId(2)),
        ]),
    );

    let layer = props.rows.iter().find(|row| row.key == "layer").unwrap();
    assert!(layer.mixed);
    assert_eq!(layer.value, None);
    assert!(props.mixed_keys.iter().any(|key| key == "layer"));
    // The option list is still the drawing's real layer table.
    assert_eq!(layer.options, vec!["0".to_string(), "WALLS".to_string()]);
}
