#![allow(unused_imports, unused_macros)]
use super::*;

/// A written mesh that references a base-colour texture keeps its geometry in
/// the file, and the texture loss is one `Partial` conversion naming the entity
/// and the key. The bytes are identical to the untextured mesh.
#[test]
pub(crate) fn a_textured_mesh_reports_the_texture_not_written_and_writes_the_same_bytes() {
    let units = UnitContext::from_meter();
    let mut textured = triangle_mesh();
    textured.uvs = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    textured.texture = Some("abc.png".into());
    let with = export(
        &database(vec![entity(
            1,
            "TestMesh",
            SemanticGeometry::Mesh(textured),
        )]),
        &units,
    );
    let without = export(&triangle_database(), &units);
    assert_eq!(
        with.bytes, without.bytes,
        "the IFC writer must write the same bytes for a textured and an untextured mesh"
    );
    assert_eq!(
        with.report.counts.exact, without.report.counts.exact,
        "the mesh geometry is still exact"
    );

    let entries: Vec<&CompatEntry> = with
        .report
        .entries
        .iter()
        .filter(|entry| entry.code == TEXTURE_NOT_WRITTEN)
        .collect();
    assert_eq!(entries.len(), 1, "{:?}", with.report.entries);
    assert_eq!(entries[0].status, SupportStatus::Partial);
    assert_eq!(entries[0].object, Some(ObjectId(1)));
    assert!(
        entries[0].message.contains("#1") && entries[0].message.contains("abc.png"),
        "the message must name the entity and the texture key: {}",
        entries[0].message
    );
    assert_eq!(with.report.counts.converted, 1);
    assert!(matches!(with.report.completeness, Completeness::Partial(_)));
    assert!(
        !without
            .report
            .entries
            .iter()
            .any(|entry| entry.code == TEXTURE_NOT_WRITTEN),
        "an untextured mesh must not report a texture loss"
    );
    assert_eq!(without.report.completeness, Completeness::Complete);
}
/// A written body that carries stored display edges keeps its triangles in the
/// file and reports one `Partial` conversion naming the entity and the real
/// segment count. The bytes are identical to the edge-less body.
#[test]
pub(crate) fn a_body_with_stored_edges_reports_the_edge_loss_and_writes_the_same_bytes() {
    let units = UnitContext::from_meter();
    let with = export(
        &database(vec![entity(
            1,
            "AcDbSurface",
            display_body(triangle_mesh(), stored_edges()),
        )]),
        &units,
    );
    let without = export(
        &database(vec![entity(
            1,
            "AcDbSurface",
            display_body(triangle_mesh(), Vec::new()),
        )]),
        &units,
    );
    assert_eq!(
        with.bytes, without.bytes,
        "the IFC writer must write the same bytes with and without stored edges"
    );
    assert_eq!(with.report.counts.exact, 1, "the face set is written");
    assert_eq!(with.report.counts.dropped, 0);
    assert_eq!(with.report.counts.converted, 1);

    let entries: Vec<&CompatEntry> = with
        .report
        .entries
        .iter()
        .filter(|entry| entry.code == STORED_EDGES_NOT_WRITTEN)
        .collect();
    assert_eq!(entries.len(), 1, "{:?}", with.report.entries);
    assert_eq!(entries[0].status, SupportStatus::Partial);
    assert_eq!(entries[0].object, Some(ObjectId(1)));
    assert_eq!(entries[0].type_key.as_deref(), Some("AcDbSurface"));
    assert!(
        entries[0].message.contains("#1")
            && entries[0].message.contains("AcDbSurface")
            && entries[0]
                .message
                .contains("4 stored display edge segment(s)")
            && entries[0].message.contains("writes surfaces only"),
        "the message must name the entity and the real segment count: {}",
        entries[0].message
    );
    assert!(matches!(with.report.completeness, Completeness::Partial(_)));
    assert!(
        !without
            .report
            .entries
            .iter()
            .any(|entry| entry.code == STORED_EDGES_NOT_WRITTEN),
        "an edge-less body must not report an edge loss"
    );
}
/// A body with both per-vertex colours and stored edges is two conversions: the
/// colour loss (one per kind) and the edge loss (one per affected body).
#[test]
pub(crate) fn a_body_with_colours_and_stored_edges_counts_two_conversions() {
    let units = UnitContext::from_meter();
    let mut mesh = triangle_mesh();
    mesh.colors = vec![[200, 10, 10]; 3];
    let output = export(
        &database(vec![entity(
            1,
            "AcDbSurface",
            display_body(mesh, stored_edges()),
        )]),
        &units,
    );
    assert_eq!(output.report.counts.exact, 1);
    assert_eq!(output.report.counts.converted, 2);
    assert_eq!(
        output.report.entries.len(),
        2,
        "{:?}",
        output.report.entries
    );
    let codes: Vec<&str> = output
        .report
        .entries
        .iter()
        .map(|entry| entry.code.as_str())
        .collect();
    assert!(codes.contains(&COLORS_DROPPED), "{codes:?}");
    assert!(codes.contains(&STORED_EDGES_NOT_WRITTEN), "{codes:?}");
    assert!(matches!(
        output.report.completeness,
        Completeness::Partial(_)
    ));
}
/// An edge-less body keeps the clean `Complete` verdict.
#[test]
pub(crate) fn an_edge_less_body_stays_complete() {
    let units = UnitContext::from_meter();
    let output = export(
        &database(vec![entity(
            1,
            "AcDbSurface",
            display_body(triangle_mesh(), Vec::new()),
        )]),
        &units,
    );
    assert_eq!(output.report.counts.converted, 0);
    assert_eq!(output.report.completeness, Completeness::Complete);
    assert!(!output
        .report
        .entries
        .iter()
        .any(|entry| entry.code == STORED_EDGES_NOT_WRITTEN));
}
/// A body with stored edges and no triangles is a wire body: dropped by name,
/// never counted as a written edge loss.
#[test]
pub(crate) fn a_wire_body_is_dropped_by_name_and_not_counted_as_written() {
    let units = UnitContext::from_meter();
    let database = database(vec![
        entity(1, "TestMesh", SemanticGeometry::Mesh(triangle_mesh())),
        entity(2, "AcDbWire", wire_body(stored_edges())),
    ]);
    let output = export(&database, &units);
    assert_eq!(output.report.counts.exact, 1);
    assert_eq!(output.report.counts.dropped, 1);
    assert_eq!(output.report.counts.converted, 0);
    assert_eq!(
        output.report.entries.len(),
        1,
        "{:?}",
        output.report.entries
    );
    let entry = &output.report.entries[0];
    assert_eq!(entry.code, WIRE_BODY_NOT_WRITTEN);
    assert_eq!(entry.status, SupportStatus::Unsupported);
    assert_eq!(entry.object, Some(ObjectId(2)));
    assert_eq!(entry.type_key.as_deref(), Some("AcDbWire"));
    assert!(
        entry.message.contains("4 stored display edge segment(s)")
            && entry.message.contains("no edge channel"),
        "the message must name the segment count and the missing channel: {}",
        entry.message
    );
    assert!(matches!(
        output.report.completeness,
        Completeness::Missing(_)
    ));
    let text = std::str::from_utf8(&output.bytes).expect("IFC is ASCII");
    assert!(text.contains("IFCTRIANGULATEDFACESET"));
}
/// An entity that is not in the file at all is reported once: the texture on it
/// is part of that drop, never a second entry.
#[test]
pub(crate) fn a_dropped_entity_reports_its_texture_loss_only_once() {
    let units = UnitContext::from_meter();
    let mut textured = triangle_mesh();
    textured.uvs = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    textured.texture = Some("abc.png".into());
    let mut row = entity(1, "PaperMesh", SemanticGeometry::Mesh(textured));
    row.space = SpaceId::Paper(LayoutId(1));
    let database = database(vec![row]);
    let output = export(&database, &units);
    assert_eq!(output.report.counts.dropped, 1);
    assert_eq!(output.report.counts.converted, 0);
    assert_eq!(output.report.entries.len(), 1);
    assert_eq!(output.report.entries[0].code, SPACE_NOT_EXPORTED);
    assert!(!output
        .report
        .entries
        .iter()
        .any(|entry| entry.code == TEXTURE_NOT_WRITTEN));
    assert!(matches!(
        output.report.completeness,
        Completeness::Missing(_)
    ));
}
/// An entity on a named layer (or carrying a display attribute) is written, but
/// the layer itself is not: the report names `export.ifc.layers_dropped`.
#[test]
pub(crate) fn a_layered_mesh_reports_the_layer_loss() {
    let units = UnitContext::from_meter();
    let mut row = entity(1, "TestMesh", SemanticGeometry::Mesh(triangle_mesh()));
    row.layer = LayerId(1);
    let database = database(vec![row]);
    let output = export(&database, &units);
    let report = &output.report;
    assert_eq!(report.counts.exact, 1);
    assert_eq!(report.counts.dropped, 0);
    assert_eq!(report.entries.len(), 1);
    assert_eq!(report.entries[0].code, LAYERS_DROPPED);
    assert_eq!(report.entries[0].status, SupportStatus::Partial);
    assert!(matches!(report.completeness, Completeness::Partial(_)));
}
/// A database with no entity still writes a valid skeleton-only IFC4 project and
/// reports `Complete`: there was no geometry to lose.
#[test]
pub(crate) fn an_empty_database_writes_a_valid_skeleton_and_reports_complete() {
    let units = UnitContext::from_meter();
    let database = database(Vec::new());
    let output = export(&database, &units);
    let text = std::str::from_utf8(&output.bytes).expect("IFC is ASCII");
    assert!(text.starts_with("ISO-10303-21;"));
    assert!(text.contains("FILE_SCHEMA(('IFC4'))"));
    assert!(text.contains("IFCPROJECT"));
    assert!(text.contains("IFCBUILDING"));
    assert!(
        !text.contains("IFCTRIANGULATEDFACESET"),
        "there is no mesh to write"
    );
    assert_eq!(output.report.counts.exact, 0);
    assert_eq!(output.report.counts.dropped, 0);
    assert!(output.report.entries.is_empty());
    assert_eq!(output.report.completeness, Completeness::Complete);
}
