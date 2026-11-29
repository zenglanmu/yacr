#![allow(unused_imports, unused_macros)]
use super::*;

/// A nesting order that differs from source order must not orphan a shared
/// type: whichever user is written first creates it.
#[test]
pub(crate) fn a_nesting_order_does_not_orphan_a_shared_type() {
    let mut definitions = definitions();
    definitions
        .insert(BimDefinition::Type {
            id: "type:ifc:doc:1".into(),
            name: "Basic Wall 200mm".into(),
            class: Some("IfcWallType".into()),
            category: Some("IfcWall".into()),
            psets: Vec::new(),
            source: bim_source(Some(TYPE_GID)),
            evidence: BimEvidence::Declared,
        })
        .unwrap();
    let mut first = wall();
    first.element_type = Some("type:ifc:doc:1".into());
    let mut second = wall();
    second.name = Some("Wall B".into());
    second.source = bim_source(Some(WALL2_GID));
    second.element_type = Some("type:ifc:doc:1".into());

    // The source order puts the type-owning mesh first; nesting reverses it.
    let mut relations = BimRelations::new();
    relations
        .insert(relation(
            BimRelationKind::Nests,
            key(WALL2_GID),
            key(WALL_GID),
        ))
        .unwrap();
    let output = export(
        &bim_database(definitions, first, second, Some(relations)),
        &exporter(),
    );
    let text = text(&output);
    assert_eq!(output.report.counts.exact, 2, "{:?}", output.report.entries);
    assert!(!output
        .report
        .entries
        .iter()
        .any(|entry| entry.code == crate::export::ADD_REFUSED));
    assert_eq!(
        text.matches("=IFCWALLTYPE(").count(),
        1,
        "the type is created once:\n{text}"
    );
    assert!(text.contains("IFCRELDEFINESBYTYPE"), "{text}");
    // The host is written (and creates the type) before its nested child.
    assert!(
        text.find(&format!("IFCWALL('{WALL2_GID}'")).unwrap()
            < text.find(&format!("IFCWALL('{WALL_GID}'")).unwrap()
    );
}
/// `aggregates` has no expression in the plan API: it is reported, never
/// faked as a container or a nest, and it changes no byte of the file.
#[test]
pub(crate) fn an_aggregate_relation_is_reported_not_faked() {
    let mut relations = BimRelations::new();
    relations
        .insert(relation(
            BimRelationKind::Aggregates,
            key(SLAB_GID),
            key(WALL_GID),
        ))
        .unwrap();
    let with_edge = export(&database(Some(relations)), &exporter());
    let without = export(&database(None), &exporter());
    assert_eq!(
        with_edge.bytes, without.bytes,
        "an unwritable edge must not change the written file"
    );
    let text = text(&with_edge);
    assert!(!text.contains("IFCRELNESTS"), "{text}");
    // The wall keeps its own level: the aggregate edge is not smuggled in as
    // a container, and no product-to-product aggregate appears (the skeleton's
    // own building → storey aggregates are not this edge).
    let wall = step_id(&text, WALL_GID);
    assert_eq!(aggregates_referencing(&text, wall), 0, "{text}");
    assert_eq!(container_of(&text, wall), Some(step_id(&text, LEVEL0_GID)));

    let entry = with_edge
        .report
        .entries
        .iter()
        .find(|entry| entry.code == RELATION_NOT_WRITTEN)
        .expect("the unwritable edge is reported");
    assert_eq!(entry.status, SupportStatus::Partial);
    assert!(entry.message.contains("aggregates"), "{}", entry.message);
    assert!(entry.message.contains('1'), "{}", entry.message);
    assert!(matches!(
        with_edge.report.completeness,
        Completeness::Partial(_)
    ));
}
/// An endpoint the export did not write is skipped and counted, not invented.
#[test]
pub(crate) fn a_relation_endpoint_missing_is_skipped_and_counted() {
    let mut relations = BimRelations::new();
    // A storey the document names but this export never writes (no definition
    // row, so no IfcBuildingStorey).
    relations
        .insert(relation(
            BimRelationKind::Contains,
            key("2O2Fr$t4X7Zf8NOew3FLSO"),
            key(WALL_GID),
        ))
        .unwrap();
    let output = export(&database(Some(relations)), &exporter());
    let text = text(&output);
    // The element keeps its default container and is written exactly.
    assert_eq!(output.report.counts.exact, 2);
    assert_eq!(output.report.counts.dropped, 0);
    let wall = step_id(&text, WALL_GID);
    assert_eq!(container_of(&text, wall), Some(step_id(&text, LEVEL0_GID)));

    let entry = output
        .report
        .entries
        .iter()
        .find(|entry| entry.code == RELATION_ENDPOINT_MISSING)
        .expect("the missing endpoint is reported");
    assert_eq!(entry.status, SupportStatus::Partial);
    assert!(entry.message.contains("contains"), "{}", entry.message);
    assert!(!output
        .report
        .entries
        .iter()
        .any(|entry| entry.code == RELATION_NOT_WRITTEN));
}
/// No relation rows: the pre-relation bytes and reports are unchanged.
#[test]
pub(crate) fn a_database_without_relations_exports_the_same_bytes_as_before() {
    // The original pin still holds for a BIM-free database.
    let plain = export(&plain_database(), &exporter());
    assert_eq!(plain.bytes.len(), 2196);
    assert_eq!(fnv(&plain.bytes), "ec72ad09a8420e2a991991a7fb3d804b");

    // A BIM database with an empty relation table writes the same bytes twice
    // and no relation record or diagnostic.
    let first = export(&database(None), &exporter());
    let second = export(&database(None), &exporter());
    assert_eq!(first.bytes, second.bytes, "the writer stays deterministic");
    let text = text(&first);
    let wall = step_id(&text, WALL_GID);
    assert!(
        !text.contains("IFCRELNESTS"),
        "no relation table may write IFCRELNESTS"
    );
    assert_eq!(
        aggregates_referencing(&text, wall),
        0,
        "no relation table may aggregate a product"
    );
    assert!(
        first.report.entries.is_empty(),
        "{:?}",
        first.report.entries
    );
    // With nothing nested, meshes are written in source order.
    assert!(text.find(WALL_GID).unwrap() < text.find(SLAB_GID).unwrap());
}
/// A relation table on a database with no BIM elements is read (its endpoints
/// can be entity keys) and an unwritable edge still writes the same mesh bytes.
#[test]
pub(crate) fn a_relation_table_alone_does_not_change_the_mesh_bytes() {
    let baseline = export(&mesh_database(None), &exporter());
    let mut relations = BimRelations::new();
    relations
        .insert(relation(
            BimRelationKind::Group,
            BimKey::Entity(EntityId(2)),
            BimKey::Entity(EntityId(1)),
        ))
        .unwrap();
    let with_edge = export(&mesh_database(Some(relations)), &exporter());
    assert_eq!(with_edge.bytes, baseline.bytes);
    assert_eq!(with_edge.report.counts.exact, 2);
    let entry = with_edge
        .report
        .entries
        .iter()
        .find(|entry| entry.code == RELATION_NOT_WRITTEN)
        .expect("the group edge is reported");
    assert!(entry.message.contains("group"), "{}", entry.message);
}
/// The writable relations survive a self-consistency roundtrip through the
/// pinned reader.
#[test]
pub(crate) fn relations_round_trip_through_the_importer() {
    let mut relations = BimRelations::new();
    relations
        .insert(relation(
            BimRelationKind::Contains,
            key(LEVEL1_GID),
            key(WALL_GID),
        ))
        .unwrap();
    relations
        .insert(relation(
            BimRelationKind::Nests,
            key(SLAB_GID),
            key(WALL_GID),
        ))
        .unwrap();
    let output = export(&database(Some(relations)), &exporter());
    assert!(
        text(&output).contains("IFCRELNESTS"),
        "the nest is written:\n{}",
        text(&output)
    );

    let database = import(&output.bytes);
    let read_back = database.bim_relations();
    let nests = read_back
        .iter()
        .filter(|row| row.kind == BimRelationKind::Nests)
        .count();
    assert_eq!(nests, 1, "the reader recovers the IfcRelNests edge");
    let contains = read_back
        .iter()
        .filter(|row| row.kind == BimRelationKind::Contains)
        .count();
    assert!(contains >= 1, "the reader recovers the containment edge");
    assert!(
        read_back.iter().any(|row| matches!(
            &row.child,
            BimKey::Source { id, .. } if id == WALL_GID
        )),
        "an endpoint is the wall's own GlobalId"
    );
}
