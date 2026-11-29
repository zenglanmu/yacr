#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn each_inserted_type_key_gets_its_own_capability_row() {
    let mut import = MeshImport::new(&request(), "TestMesh").unwrap();

    let mesh_object = import.reserve_object().unwrap();
    import
        .push_mesh(mesh_object, triangle(), EntityColor::ByLayer)
        .unwrap();

    let body_object = import.reserve_object().unwrap();
    import
        .push_body(
            body_object,
            body(BodyKind::Wire, Mesh::default(), vec![edge_polyline()]),
            "TestWire",
        )
        .unwrap();

    let outcome = import.finish().unwrap();
    assert_eq!(outcome.capabilities.len(), 2);
    let keys: Vec<&str> = outcome
        .capabilities
        .iter()
        .map(|capability| capability.type_key.as_str())
        .collect();
    assert_eq!(keys, vec!["TestMesh", "TestWire"], "sorted by key");
    for capability in &outcome.capabilities {
        assert_eq!(capability.read, SupportStatus::Verified);
        assert_eq!(capability.semantic, SupportStatus::Verified);
        assert_eq!(capability.render, SupportStatus::Verified);
        assert_eq!(capability.pick, SupportStatus::Verified);
        assert_eq!(capability.measure, SupportStatus::Unsupported);
    }
}
#[test]
pub(crate) fn a_single_key_import_still_reports_exactly_one_capability_row() {
    let mut import = MeshImport::new(&request(), "TestMesh").unwrap();
    let object = import.reserve_object().unwrap();
    import
        .push_mesh(object, triangle(), EntityColor::ByLayer)
        .unwrap();
    let outcome = import.finish().unwrap();
    assert_eq!(outcome.capabilities.len(), 1);
    assert_eq!(outcome.capabilities[0].type_key, "TestMesh");
}
#[test]
pub(crate) fn an_import_that_inserted_nothing_reports_no_capability_row() {
    // The primary key is not seeded: a capability row must name a carrier
    // this import actually stored (the SKP edge-only case used to report a
    // `SkpPreviewMesh` row without ever inserting one).
    let import = MeshImport::new(&request(), "TestMesh").unwrap();
    let outcome = import.finish().unwrap();
    assert!(
        outcome.capabilities.is_empty(),
        "no inserted geometry, no capability row: {:?}",
        outcome
            .capabilities
            .iter()
            .map(|capability| &capability.type_key)
            .collect::<Vec<_>>()
    );
    assert_eq!(outcome.database.entity_count(), 0);
}
#[test]
pub(crate) fn only_the_body_key_of_an_edge_only_insert_is_reported() {
    // The edge-only shape: no mesh row, one body row for the carrier used.
    let mut import = MeshImport::new(&request(), "TestMesh").unwrap();
    let object = import.reserve_object().unwrap();
    import
        .push_body(
            object,
            body(BodyKind::Wire, Mesh::default(), vec![edge_polyline()]),
            "TestWire",
        )
        .unwrap();
    let outcome = import.finish().unwrap();
    let keys: Vec<&str> = outcome
        .capabilities
        .iter()
        .map(|capability| capability.type_key.as_str())
        .collect();
    assert_eq!(keys, vec!["TestWire"], "the unused mesh key is absent");
}

// ------------------------------------------------ edge-snap measure claim ---
pub(crate) fn measure_of(outcome: &MeshImportOutcome, type_key: &str) -> SupportStatus {
    outcome
        .capabilities
        .iter()
        .find(|capability| capability.type_key == type_key)
        .unwrap_or_else(|| panic!("no capability row for {type_key}"))
        .measure
}
#[test]
pub(crate) fn stored_display_edges_stay_unsupported_without_an_explicit_declaration() {
    // Default false: a body with real display edges is still not a MEASURE
    // source unless the importer declares the claim.
    let mut import = MeshImport::new(&request(), "TestBody").unwrap();
    let object = import.reserve_object().unwrap();
    import
        .push_body(
            object,
            body(BodyKind::Wire, Mesh::default(), vec![edge_polyline()]),
            "TestBody",
        )
        .unwrap();
    let outcome = import.finish().unwrap();
    assert_eq!(measure_of(&outcome, "TestBody"), SupportStatus::Unsupported);
}
#[test]
pub(crate) fn declared_edge_snap_measure_is_partial_only_for_keys_that_stored_edges() {
    // A triangle-only carrier: drawable and pickable, still not measurable.
    let mut triangles = MeshImport::new(&request(), "SkpPreviewMesh").unwrap();
    triangles.declare_edge_snap_measure(true);
    let mesh_object = triangles.reserve_object().unwrap();
    triangles
        .push_mesh(mesh_object, triangle(), EntityColor::ByLayer)
        .unwrap();
    let triangles = triangles.finish().unwrap();
    assert_eq!(
        measure_of(&triangles, "SkpPreviewMesh"),
        SupportStatus::Unsupported,
        "triangles alone never claim measurement"
    );

    // An edge-bearing face-group body under the same key (the SKP face-group
    // body shape) does claim the narrow endpoint/midpoint source.
    let mut mesh_body = MeshImport::new(&request(), "SkpPreviewMesh").unwrap();
    mesh_body.declare_edge_snap_measure(true);
    let mesh_body_object = mesh_body.reserve_object().unwrap();
    mesh_body
        .push_body(
            mesh_body_object,
            body(BodyKind::Unknown, triangle(), vec![edge_polyline()]),
            "SkpPreviewMesh",
        )
        .unwrap();
    let mesh_body = mesh_body.finish().unwrap();
    assert_eq!(
        measure_of(&mesh_body, "SkpPreviewMesh"),
        SupportStatus::Partial,
        "a body that stored display edges claims endpoint/midpoint snap"
    );

    // A wire-only carrier (the SKP edge-only shape).
    let mut wire = MeshImport::new(&request(), "SkpPreviewEdges").unwrap();
    wire.declare_edge_snap_measure(true);
    let wire_object = wire.reserve_object().unwrap();
    wire.push_body(
        wire_object,
        body(BodyKind::Wire, Mesh::default(), vec![edge_polyline()]),
        "SkpPreviewEdges",
    )
    .unwrap();
    let wire = wire.finish().unwrap();
    assert_eq!(
        measure_of(&wire, "SkpPreviewEdges"),
        SupportStatus::Partial,
        "wire bodies store display edges too"
    );
}
