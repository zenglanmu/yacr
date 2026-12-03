#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_edge_only_written_model_imports_as_wire_bodies() {
    let bytes = write_and_reread(&written_edges_only());
    let drawing = SkpImporter::new()
        .import(&request(bytes), &|| false)
        .expect("an edge-only file imports as wire bodies, not a refusal");

    let mut types = Vec::new();
    let mut wire_bodies = 0;
    for entity in drawing.database.entities() {
        types.push(entity.object.type_key.clone());
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            panic!("an edge-only import yields display bodies");
        };
        assert_eq!(body.kind, cad_domain::BodyKind::Wire);
        assert!(body.display.mesh.triangles.is_empty());
        assert!(!body.display.edges.is_empty());
        wire_bodies += 1;
    }
    assert_eq!(wire_bodies, 1, "both loose edges share material slot 0");
    assert_eq!(types, vec![crate::SKP_EDGE_TYPE_KEY.to_string()]);
    // An edge-only import inserts no face group, so it must not report the mesh
    // carrier it never used: exactly one capability row, the wire body's.
    let capability_keys: Vec<&str> = drawing
        .report
        .capabilities
        .iter()
        .map(|capability| capability.type_key.as_str())
        .collect();
    assert_eq!(
        capability_keys,
        vec![crate::SKP_EDGE_TYPE_KEY],
        "an edge-only SKP reports only the edge carrier"
    );
    for capability in &drawing.report.capabilities {
        assert_eq!(
            capability.measure,
            SupportStatus::Partial,
            "stored visible edges are an endpoint/midpoint MEASURE source"
        );
    }

    let codes = codes_of(&drawing);
    assert!(
        codes.contains(&crate::DIAG_EDGES_ONLY),
        "an edge-only file is reported as such; got {codes:?}"
    );
    assert!(!codes.contains(&crate::NO_GEOMETRY));
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}
pub(crate) fn request_with_limits(
    bytes: Vec<u8>,
    limits: ImportLimits,
) -> cad_connector_core::ImportRequest {
    cad_connector_core::ImportRequest {
        limits,
        ..request(bytes)
    }
}
#[test]
pub(crate) fn the_edge_segment_budget_refuses_by_name_and_writes_nothing() {
    let bytes = write_and_reread(&written_edges_only());
    let error = SkpImporter::new()
        .import(
            &request_with_limits(
                bytes,
                ImportLimits {
                    max_mesh_edges: Some(1),
                    ..ImportLimits::default()
                },
            ),
            &|| false,
        )
        .err()
        .expect("two segments over a one-segment budget is a refusal");
    match error {
        cad_domain::CadError::InvalidInput(message) => {
            assert!(
                message.contains(crate::LIMITS_EXCEEDED),
                "the refusal carries the stable code: {message}"
            );
            assert!(
                message.contains('2'),
                "the refusal carries the real count: {message}"
            );
            assert!(
                message.contains("importMaxMeshEdges") && message.contains("Options"),
                "the refusal tells the user which option raises the budget: {message}"
            );
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
/// The reader's own segment budget must admit a real, large model. Calibration
/// (2026-12-03): a 90 MB site model emits 2,525,302 stored segments, so the
/// original 2,000,000 default refused it by three segments. A caller budget
/// below the count must still refuse by name — raising the default is not a
/// licence to truncate, and `Some(n)` keeps winning.
#[test]
pub(crate) fn the_default_edge_budget_admits_a_large_real_model_and_a_caller_budget_still_refuses()
{
    let mut stats = crate::SkpStats::default();
    stats.edges.emitted = 2_525_302;
    crate::convert::check_edge_budget(&stats, &ImportLimits::default()).expect(
        "the reader default must admit the real 90 MB model (ADR-0049 D5, 2026-12-03 calibration)",
    );
    assert!(
        stats.edges.emitted * 2 < crate::DEFAULT_MAX_MESH_EDGES,
        "the default keeps real headroom above the observed model"
    );

    let error = crate::convert::check_edge_budget(
        &stats,
        &ImportLimits {
            max_mesh_edges: Some(2_000_000),
            ..ImportLimits::default()
        },
    )
    .expect_err("a caller budget below the real count is still a refusal");
    assert!(
        format!("{error}").contains(crate::LIMITS_EXCEEDED),
        "the refusal carries the stable code: {error}"
    );

    stats.edges.emitted = crate::DEFAULT_MAX_MESH_EDGES + 1;
    assert!(
        crate::convert::check_edge_budget(&stats, &ImportLimits::default()).is_err(),
        "the reader default is still a finite guard"
    );
}
/// Complete records whose every boundary edge was pruned must not become an
/// edge-less body: the group keeps the mesh carrier, and the fallback is named.
#[test]
pub(crate) fn a_group_whose_boundary_records_are_all_hidden_falls_back_to_a_mesh_and_is_reported() {
    let hidden = |v0: u32, v1: u32| {
        let mut edge = mesh_edge(v0, v1);
        edge.hidden = true;
        edge
    };
    let model = scene_model(
        square(),
        vec![painted_face(vec![0, 1, 2, 3], None)],
        vec![hidden(0, 1), hidden(1, 2), hidden(2, 3), hidden(3, 0)],
    );
    let (scene, mut import) = read(&model);

    assert_eq!(scene.placed.len(), 1);
    assert!(
        scene.placed[0].edges.is_empty(),
        "an all-hidden boundary must not produce a body edge set"
    );
    assert_eq!(scene.stats.edges.groups_empty_boundary, 1);
    assert_eq!(scene.stats.edges.hidden_skipped, 4);
    assert_eq!(
        scene.stats.edges.covered_by_body, 0,
        "nothing was stored on a body"
    );
    assert_eq!(
        scene.stats.edges.covered_by_mesh, 0,
        "the rings are not counted as mesh-derived coverage either"
    );

    crate::record_edges(&mut import, &scene.stats);
    let object = import.reserve_object().expect("reserve an object");
    let placed = scene.placed.into_iter().next().expect("the group");
    import
        .push_mesh(object, placed.mesh, cad_db::EntityColor::ByLayer)
        .expect("a mesh carrier is inserted");
    let outcome = import.finish().expect("finish");

    let entity = outcome.database.entities().next().expect("the group row");
    assert!(
        matches!(entity.geometry, SemanticGeometry::Mesh(_)),
        "the fallback carrier is the plain mesh, never an edge-less body"
    );
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == crate::DIAG_EDGES_HIDDEN_FALLBACK)
        .expect("the fallback is named, not silent");
    assert!(diagnostic.message.contains('1'), "{}", diagnostic.message);
    assert!(matches!(
        outcome.completeness,
        Completeness::Partial(ref reasons)
            if reasons.iter().any(|reason| reason.contains("fell back"))
    ));
}
/// The flags note is about flags that actually occurred, not about records
/// existing: a plain quad must not claim unmodelled soft/smooth/shadow semantics.
#[test]
pub(crate) fn the_edge_flag_note_is_absent_for_plain_records_and_present_when_a_flag_occurred() {
    let plain = scene_model(square(), Vec::new(), vec![mesh_edge(0, 1)]);
    let (scene, mut import) = read(&plain);
    assert_eq!(scene.stats.edges.flag_records, 0);
    crate::record_edges(&mut import, &scene.stats);
    let outcome = import.finish().expect("finish");
    assert!(
        outcome
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != crate::DIAG_EDGE_FLAGS_NOT_MODELED),
        "no flag occurred, so no flag note"
    );

    let mut soft = mesh_edge(0, 1);
    soft.soft = true;
    let flagged = scene_model(square(), Vec::new(), vec![soft]);
    let (scene, mut import) = read(&flagged);
    assert_eq!(scene.stats.edges.flag_records, 1);
    crate::record_edges(&mut import, &scene.stats);
    let outcome = import.finish().expect("finish");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == crate::DIAG_EDGE_FLAGS_NOT_MODELED),
        "a real soft flag is reported"
    );
}
/// A group with one good face and one face whose triangulation fails still has a
/// real body: the failed face's own ring records stay on that body, so they are
/// neither duplicated as a `SkpPreviewEdges` wire group nor dropped.
#[test]
pub(crate) fn a_body_keeps_a_failed_faces_real_ring_records_without_a_wire_group() {
    // The quad is the successful face; the collinear triple is a face that
    // cannot triangulate. Their vertices are disjoint so no ring segment is
    // shared between the two faces.
    let vertices = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [3.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [5.0, 0.0, 0.0],
    ];
    let model = scene_model(
        vertices,
        vec![
            painted_face(vec![0, 1, 2, 3], None),
            painted_face(vec![4, 5, 6], None),
        ],
        vec![
            mesh_edge(0, 1),
            mesh_edge(1, 2),
            mesh_edge(2, 3),
            mesh_edge(3, 0),
            mesh_edge(4, 5),
            mesh_edge(5, 6),
            mesh_edge(6, 4),
        ],
    );
    let (scene, _) = read(&model);

    assert_eq!(
        scene.stats.faces_untriangulable, 1,
        "the collinear face really failed to triangulate"
    );
    assert_eq!(scene.placed.len(), 1, "both faces share material slot 0");
    let placed = &scene.placed[0];
    assert_eq!(
        placed.mesh.triangles.len(),
        2,
        "only the quad has triangles"
    );
    assert_eq!(
        placed.edges.len(),
        7,
        "the body stores both faces' complete ring records"
    );
    assert!(!placed.edges.is_empty(), "the body carrier is non-empty");

    let world_pair = |a: [f64; 3], b: [f64; 3]| {
        let key = |p: [f64; 3]| (p[0].to_bits(), p[1].to_bits());
        let (a, b) = (key(a), key(b));
        if a <= b {
            (a, b)
        } else {
            (b, a)
        }
    };
    let stored = segment_pairs(&placed.edges);
    let expected = [
        // The good face's four ring segments.
        world_pair([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        world_pair([1.0, 0.0, 0.0], [1.0, 1.0, 0.0]),
        world_pair([1.0, 1.0, 0.0], [0.0, 1.0, 0.0]),
        world_pair([0.0, 1.0, 0.0], [0.0, 0.0, 0.0]),
        // The failed face's three real ring segments.
        world_pair([3.0, 0.0, 0.0], [4.0, 0.0, 0.0]),
        world_pair([4.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
        world_pair([5.0, 0.0, 0.0], [3.0, 0.0, 0.0]),
    ];
    for pair in expected {
        assert!(
            stored.contains(&pair),
            "the stored boundary must keep segment {pair:?}; got {stored:?}"
        );
    }

    assert!(
        scene.edges.is_empty(),
        "the failed face's records stayed on the body, so no SkpPreviewEdges group"
    );
    assert_eq!(scene.stats.edges.records, 7);
    assert_eq!(
        scene.stats.edges.boundary, 7,
        "every distinct ring segment is stored as a body boundary segment"
    );
    assert_eq!(
        scene.stats.edges.wire, 0,
        "nothing became a standalone wire"
    );
    assert_eq!(scene.stats.edges.covered_by_body, 7);
    assert_eq!(scene.entity_count(), 1);
}
/// The note is not only about flags: a record dropped as malformed (zero-length
/// or an unresolvable endpoint index) is named here too, so it is not only
/// summarized in the document totals.
#[test]
pub(crate) fn the_edge_flag_note_also_covers_malformed_records() {
    // Same index twice: the record names a zero-length edge with no flag set.
    let (scene, mut import) = read(&scene_model(square(), Vec::new(), vec![mesh_edge(0, 0)]));
    assert_eq!(scene.stats.edges.records, 1);
    assert_eq!(scene.stats.edges.flag_records, 0, "no flag on this record");
    assert_eq!(scene.stats.edges.zero_length_skipped, 1);
    crate::record_edges(&mut import, &scene.stats);
    let outcome = import.finish().expect("finish");
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == crate::DIAG_EDGE_FLAGS_NOT_MODELED)
        .expect("a zero-length record is reported, not silently summarized");
    assert!(
        diagnostic
            .message
            .contains("1 zero-length or collapsed and 0 unresolved-index"),
        "the note names the malformed counts: {}",
        diagnostic.message
    );

    // An endpoint index that names no vertex: also malformed, also no flag.
    let (scene, mut import) = read(&scene_model(square(), Vec::new(), vec![mesh_edge(0, 99)]));
    assert_eq!(scene.stats.edges.records, 1);
    assert_eq!(scene.stats.edges.flag_records, 0);
    assert_eq!(scene.stats.edges.index_skipped, 1);
    crate::record_edges(&mut import, &scene.stats);
    let outcome = import.finish().expect("finish");
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == crate::DIAG_EDGE_FLAGS_NOT_MODELED)
        .expect("an unresolved-index record is reported");
    assert!(
        diagnostic
            .message
            .contains("0 zero-length or collapsed and 1 unresolved-index"),
        "the note names the malformed counts: {}",
        diagnostic.message
    );

    // A plain visible record still says nothing.
    let (scene, mut import) = read(&scene_model(square(), Vec::new(), vec![mesh_edge(0, 1)]));
    crate::record_edges(&mut import, &scene.stats);
    let outcome = import.finish().expect("finish");
    assert!(
        outcome
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != crate::DIAG_EDGE_FLAGS_NOT_MODELED),
        "a plain record is not malformed and carries no flag"
    );
}
/// A face group plus one loose stored record: the face keeps its own carrier and
/// the uncovered record becomes a `SkpPreviewEdges` wire body, so both type keys
/// are real insertions and both get a capability row.
#[test]
pub(crate) fn a_mixed_face_and_wire_import_reports_both_carriers() {
    let mut run = written_quad(None, None);
    // The quad's ring edges already cover (0,1), (1,2), (2,3), (3,0); this
    // diagonal is not a ring segment, so it stays visible and uncovered.
    run.mesh.edges.push(mesh_edge(0, 2));
    let model = skpwright::Model {
        geometry: vec![run],
        ..Default::default()
    };
    let bytes = write_and_reread(&model);
    let drawing = SkpImporter::new()
        .import(&request(bytes), &|| false)
        .expect("a face plus one loose edge imports");

    let mut types: Vec<String> = drawing
        .database
        .entities()
        .map(|entity| entity.object.type_key.clone())
        .collect();
    types.sort();
    assert_eq!(
        types,
        vec![
            crate::SKP_EDGE_TYPE_KEY.to_string(),
            crate::SKP_MESH_TYPE_KEY.to_string()
        ],
        "one face carrier and one wire carrier"
    );
    let mut capability_keys: Vec<&str> = drawing
        .report
        .capabilities
        .iter()
        .map(|capability| capability.type_key.as_str())
        .collect();
    capability_keys.sort_unstable();
    assert_eq!(
        capability_keys,
        vec![crate::SKP_EDGE_TYPE_KEY, crate::SKP_MESH_TYPE_KEY],
        "both inserted carriers get exactly one row"
    );
    for capability in &drawing.report.capabilities {
        assert_eq!(
            capability.measure,
            SupportStatus::Partial,
            "both carriers stored visible edges: {}",
            capability.type_key
        );
    }
}

// ------------------------------------------ measure claim / release ceiling ---
