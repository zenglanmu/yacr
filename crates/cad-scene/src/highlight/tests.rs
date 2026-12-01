#![allow(unused_imports, unused_macros)]
use super::*;

use super::*;
use cad_domain::{DocumentId, EntityId, GeometrySource, InstancePath, Point3, Precision, Revision};
use cad_representation::DisplayFragment;
use cad_representation::{DEFAULT_LINEWEIGHT_MM, DEFAULT_RENDER_COLOR};
use std::sync::Arc;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn reference(entity: u128, instance: Vec<u128>, sub_element: Option<SubElementId>) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath(instance.into_iter().map(EntityId).collect()),
        sub_element,
    }
}

fn face(key: &str) -> SubElementId {
    SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    }
}

fn line_rep(entity: u128, instance: Vec<u128>, points: Vec<Point3>) -> DisplayRepresentation {
    rep(
        entity,
        instance,
        DisplayPrimitive::Lines(Arc::from(points.into_boxed_slice())),
        1.0,
    )
}

fn mesh_rep(entity: u128, instance: Vec<u128>, mesh: Mesh) -> DisplayRepresentation {
    rep(
        entity,
        instance,
        DisplayPrimitive::Mesh(Arc::new(mesh)),
        1.0,
    )
}

fn rep(
    entity: u128,
    instance: Vec<u128>,
    primitive: DisplayPrimitive,
    alpha: f32,
) -> DisplayRepresentation {
    DisplayRepresentation {
        fragments: vec![DisplayFragment {
            source: reference(entity, instance, None),
            geometry_source: GeometrySource::Analytic,
            precision: Precision::Analytic,
            alpha,
            color: DEFAULT_RENDER_COLOR,
            color_unresolved: false,
            lineweight: DEFAULT_LINEWEIGHT_MM,
            lineweight_unresolved: false,
            linetype: cad_db::LinetypePattern::continuous(),
            linetype_unresolved: false,
            linetype_scale: 1.0,
            // Highlight fixtures are synthetic: they carry no source entity
            // order, and the highlight builder assigns its own paint order.
            draw_order: 0,
            primitive,
        }],
        completeness: Completeness::Complete,
        diagnostics: Vec::new(),
    }
}

/// Two coplanar triangles at z = 2 (centres x = -1 and x = 1).
fn two_face_mesh() -> Mesh {
    Mesh {
        uvs: Vec::new(),
        texture: None,
        pbr: None,
        vertices: vec![
            p(-2.0, -1.0, 2.0),
            p(-1.0, 1.0, 2.0),
            p(0.0, -1.0, 2.0),
            p(0.0, -1.0, 2.0),
            p(1.0, 1.0, 2.0),
            p(2.0, -1.0, 2.0),
        ],
        triangles: vec![[0, 1, 2], [3, 4, 5]],
        normals: Vec::new(),
        face_sources: vec![Some(face("face-a")), Some(face("face-b"))],
        colors: Vec::new(),
    }
}

fn highlight(selection: &[SelectionRef], reps: &[DisplayRepresentation]) -> HighlightScene {
    highlight_batches(
        selection,
        reps.iter(),
        |_| true,
        &HighlightOptions::default(),
    )
}

#[test]
fn empty_selection_is_an_explicit_empty_overlay() {
    let reps = vec![line_rep(
        1,
        Vec::new(),
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
    )];
    let scene = highlight(&[], &reps);
    assert!(scene.is_empty());
    assert_eq!(scene.drawn(), 0);
    assert_eq!(scene.completeness, Completeness::Complete);
    assert!(scene.diagnostics.is_empty());
}

#[test]
fn entity_level_selection_is_routed_to_the_flags_path_not_an_overlay() {
    // A whole-entity ref is the in-stream flags path (see `FLAG_SELECTED`);
    // building an overlay batch here would double-highlight it.
    let reps = vec![line_rep(
        1,
        Vec::new(),
        vec![p(0.0, 0.0, 0.0), p(5.0, 0.0, 0.0)],
    )];
    let selection = [reference(1, Vec::new(), None)];
    let scene = highlight(&selection, &reps);
    assert!(
        scene.is_empty(),
        "entity-level must not emit an overlay batch"
    );
    assert_eq!(scene.completeness, Completeness::Complete);
    assert!(
        scene.diagnostics.is_empty(),
        "entity-level is not a gap: it is routed to flags"
    );
    // The shape is explicit: the ref was seen and routed, not dropped.
    assert_eq!(scene.entity_level_refs, 1);
}

#[test]
fn mesh_face_selection_emits_only_that_face() {
    let reps = vec![mesh_rep(50, Vec::new(), two_face_mesh())];
    let selection = [reference(50, Vec::new(), Some(face("face-a")))];
    let scene = highlight(&selection, &reps);
    assert_eq!(scene.drawn(), 1);
    let batch = &scene.batches[0];
    assert_eq!(batch.topology, RenderTopology::Mesh);
    // Only triangle A, compacted to its three vertices.
    assert_eq!(batch.indices, vec![[0, 1, 2]]);
    assert_eq!(batch.vertices.len(), 3);
    // The batch reports the exact selected identity (entity + face).
    assert_eq!(
        batch.sources[0]
            .sub_element
            .as_ref()
            .map(|s| s.source_key.as_str()),
        Some("face-a")
    );
    // The sub-element overlay keeps the distinct paint order (above the base
    // drawing at 0, below the tool preview).
    assert_eq!(batch.draw_order, HIGHLIGHT_DRAW_ORDER);
    assert!((batch.alpha - DEFAULT_HIGHLIGHT_ALPHA).abs() < 1e-6);
    assert_eq!(scene.completeness, Completeness::Complete);
}

#[test]
fn two_faces_of_one_mesh_highlight_independently() {
    let reps = vec![mesh_rep(50, Vec::new(), two_face_mesh())];
    let selection = [
        reference(50, Vec::new(), Some(face("face-a"))),
        reference(50, Vec::new(), Some(face("face-b"))),
    ];
    let scene = highlight(&selection, &reps);
    assert_eq!(scene.drawn(), 2);
    // Deterministic paint order: each batch increments by one.
    assert_eq!(scene.batches[0].draw_order, HIGHLIGHT_DRAW_ORDER);
    assert_eq!(scene.batches[1].draw_order, HIGHLIGHT_DRAW_ORDER + 1);
    assert_eq!(scene.batches[0].indices, vec![[0, 1, 2]]);
    assert_eq!(scene.batches[1].indices, vec![[0, 1, 2]]);
    // Different local origins prove the two faces are distinct geometry.
    assert_ne!(scene.batches[0].local_origin, scene.batches[1].local_origin);
}

/// A body's display cache is emitted as `MeshWithStoredEdges`; its
/// `face_sources` (B-rep face ids from the tessellator) must highlight the
/// same way a plain mesh's do.
#[test]
fn two_faces_of_one_body_highlight_independently() {
    let mut mesh = two_face_mesh();
    mesh.face_sources = vec![Some(face("brep:face:0/0")), Some(face("brep:face:0/1"))];
    let primitive = DisplayPrimitive::MeshWithStoredEdges {
        mesh: Arc::new(mesh),
        edges: Arc::from(Vec::new().into_boxed_slice()),
        derive_when_empty: true,
    };
    let reps = vec![rep(50, Vec::new(), primitive, 1.0)];
    let selection = [
        reference(50, Vec::new(), Some(face("brep:face:0/0"))),
        reference(50, Vec::new(), Some(face("brep:face:0/1"))),
    ];
    let scene = highlight(&selection, &reps);
    assert_eq!(scene.drawn(), 2, "both body faces highlight");
    assert_eq!(scene.completeness, Completeness::Complete);
    assert!(scene.diagnostics.is_empty());
    // Deterministic paint order, like any other sub-element overlay.
    assert_eq!(scene.batches[0].draw_order, HIGHLIGHT_DRAW_ORDER);
    assert_eq!(scene.batches[1].draw_order, HIGHLIGHT_DRAW_ORDER + 1);
    // Each batch is the one triangle carrying that face source, so the two
    // body faces are distinct, not a whole-body overlay.
    assert_eq!(scene.batches[0].indices, vec![[0, 1, 2]]);
    assert_eq!(scene.batches[1].indices, vec![[0, 1, 2]]);
    for (batch, key) in scene.batches.iter().zip(["brep:face:0/0", "brep:face:0/1"]) {
        assert_eq!(
            batch.sources[0]
                .sub_element
                .as_ref()
                .map(|s| s.source_key.as_str()),
            Some(key)
        );
    }
}

#[test]
fn wireframe_body_face_reports_primitive_unsupported_not_face_missing() {
    // VSCURRENT WIREFRAME emits a body as `LineSegments`, not a mesh. The
    // face id it names is real in the stored exact mesh, so `face-missing`
    // would be a false reason; the honest one is "needs a shaded body".
    let primitive = DisplayPrimitive::LineSegments(Arc::from(
        vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(0.0, 1.0, 0.0),
        ]
        .into_boxed_slice(),
    ));
    let reps = vec![rep(50, Vec::new(), primitive, 1.0)];
    let scene = highlight(
        &[reference(50, Vec::new(), Some(face("brep:face:0/0")))],
        &reps,
    );
    assert!(
        scene.is_empty(),
        "an edges-only fragment emits no face batch"
    );
    assert!(
        scene
            .diagnostics
            .iter()
            .any(|d| d.code == "highlight.primitive-unsupported"),
        "{:?}",
        scene.diagnostics
    );
    assert!(
        !scene
            .diagnostics
            .iter()
            .any(|d| d.code == "highlight.face-missing"),
        "the source id exists; the primitive is the limitation: {:?}",
        scene.diagnostics
    );
    assert!(matches!(scene.completeness, Completeness::Partial(_)));
}

#[test]
fn whole_mesh_selection_is_routed_to_the_flags_path_not_an_overlay() {
    let reps = vec![mesh_rep(50, Vec::new(), two_face_mesh())];
    let scene = highlight(&[reference(50, Vec::new(), None)], &reps);
    assert!(
        scene.is_empty(),
        "a whole mesh is flags-tinted, not overlaid"
    );
    assert!(scene.diagnostics.is_empty());
}

#[test]
fn face_without_a_stable_source_is_reported_not_drawn() {
    let mut mesh = two_face_mesh();
    mesh.face_sources = Vec::new();
    let reps = vec![mesh_rep(50, Vec::new(), mesh)];
    let scene = highlight(&[reference(50, Vec::new(), Some(face("face-a")))], &reps);
    assert!(scene.is_empty());
    assert!(scene
        .diagnostics
        .iter()
        .any(|d| d.code == "highlight.face-missing"));
    assert!(matches!(scene.completeness, Completeness::Missing(_)));
}

#[test]
fn a_mesh_edge_selection_is_a_partial_gap_not_a_missing_face() {
    let reps = vec![mesh_rep(50, Vec::new(), two_face_mesh())];
    let scene = highlight(
        &[reference(
            50,
            Vec::new(),
            Some(face("mesh:edge:0000000000000000:1111111111111111")),
        )],
        &reps,
    );
    assert!(scene.is_empty(), "there is no face overlay for an edge");
    assert!(
        scene
            .diagnostics
            .iter()
            .any(|d| d.code == "highlight.edge-unsupported"),
        "{:?}",
        scene.diagnostics
    );
    assert!(
        !scene
            .diagnostics
            .iter()
            .any(|d| d.code == "highlight.face-missing"),
        "a resolved edge is not a missing face: {:?}",
        scene.diagnostics
    );
    assert!(
        matches!(scene.completeness, Completeness::Partial(_)),
        "edge highlighting is a display gap, not a host error"
    );
}

#[test]
fn hidden_selection_contributes_nothing_and_is_not_a_gap() {
    let reps = [line_rep(
        1,
        Vec::new(),
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
    )];
    let selection = [reference(1, Vec::new(), None)];
    let scene = highlight_batches(
        &selection,
        reps.iter(),
        |_| false,
        &HighlightOptions::default(),
    );
    assert!(scene.is_empty());
    assert_eq!(scene.completeness, Completeness::Complete);
    assert!(scene.diagnostics.is_empty());
}

#[test]
fn fully_transparent_sub_element_is_reported_but_contributes_no_batch() {
    let reps = vec![rep(
        50,
        Vec::new(),
        DisplayPrimitive::Mesh(Arc::new(two_face_mesh())),
        0.0,
    )];
    let scene = highlight(&[reference(50, Vec::new(), Some(face("face-a")))], &reps);
    assert!(
        scene.is_empty(),
        "an invisible sub-element must not be fabricated"
    );
    assert!(scene
        .diagnostics
        .iter()
        .any(|d| d.code == "highlight.invisible"));
}

#[test]
fn selecting_the_insert_itself_is_the_flags_path_not_unresolved() {
    // The block reference has no fragment of its own; its member is emitted
    // with an instance path rooted at the reference. Selecting the INSERT row
    // must not be reported as a dangling selection.
    let reps = vec![line_rep(
        20,
        vec![10],
        vec![p(10.0, 0.0, 0.0), p(10.0, 5.0, 0.0)],
    )];
    let scene = highlight(&[reference(10, Vec::new(), None)], &reps);
    assert!(scene.is_empty(), "the flags path draws no overlay batch");
    assert!(
        scene.diagnostics.is_empty(),
        "a resolved INSERT is not unresolved: {:?}",
        scene.diagnostics
    );
    assert!(matches!(scene.completeness, Completeness::Complete));
    assert_eq!(scene.entity_level_refs, 1);
}

#[test]
fn selection_absent_from_the_representations_is_reported() {
    let reps = vec![line_rep(
        1,
        Vec::new(),
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
    )];
    let scene = highlight(&[reference(999, Vec::new(), None)], &reps);
    assert!(scene.is_empty());
    assert!(scene
        .diagnostics
        .iter()
        .any(|d| d.code == "highlight.unresolved"));
    assert!(matches!(scene.completeness, Completeness::Missing(_)));
}

#[test]
fn insert_instances_are_entity_level_and_produce_no_overlay() {
    // Two placements of the same block child are distinct entity-level refs;
    // both are the flags path, so neither emits an overlay batch. The
    // per-placement distinction is exercised by the renderer's entity-flag
    // resolution (the PickTable sources carry the instance path).
    let reps = vec![
        line_rep(20, vec![10], vec![p(10.0, 0.0, 0.0), p(10.0, 5.0, 0.0)]),
        line_rep(20, vec![20], vec![p(20.0, 0.0, 0.0), p(20.0, 5.0, 0.0)]),
    ];
    let scene = highlight(&[reference(20, vec![10], None)], &reps);
    assert!(scene.is_empty());
    assert!(scene.diagnostics.is_empty());
}

#[test]
fn sub_element_of_an_unsupported_primitive_is_reported_not_faked() {
    let reps = vec![rep(
        7,
        Vec::new(),
        DisplayPrimitive::Instance {
            block: cad_domain::BlockId(0),
            transform: cad_domain::Transform3::identity(),
        },
        1.0,
    )];
    let scene = highlight(&[reference(7, Vec::new(), Some(face("face-a")))], &reps);
    assert!(scene.is_empty());
    assert!(scene
        .diagnostics
        .iter()
        .any(|d| d.code == "highlight.unsupported"));
}

#[test]
fn overlay_alpha_is_sanitised() {
    let reps = [mesh_rep(50, Vec::new(), two_face_mesh())];
    let options = HighlightOptions {
        draw_order: HIGHLIGHT_DRAW_ORDER,
        alpha: 2.0,
        color: DEFAULT_HIGHLIGHT_COLOR,
    };
    let scene = highlight_batches(
        &[reference(50, Vec::new(), Some(face("face-a")))],
        reps.iter(),
        |_| true,
        &options,
    );
    assert_eq!(scene.batches[0].alpha, 1.0);
}

/// A highlight is a solid tint overlay: it never samples a texture or a PBR
/// channel, even when the surface it marks declares them (ADR-0038 D8,
/// ADR-0039 D6).
#[test]
fn highlight_batches_never_carry_uvs_or_a_texture() {
    let mut mesh = two_face_mesh();
    mesh.uvs = vec![[0.0, 0.0]; mesh.vertices.len()];
    mesh.texture = Some("4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png".to_owned());
    mesh.pbr = Some(cad_domain::MeshPbr {
        metallic: 1.0,
        roughness: 0.25,
        normal_texture: Some("22222222222222222222222222222222.jpg".to_owned()),
        ..cad_domain::MeshPbr::default()
    });
    let reps = vec![mesh_rep(50, Vec::new(), mesh)];
    let selection = [reference(50, Vec::new(), Some(face("face-a")))];
    let scene = highlight(&selection, &reps);
    assert_eq!(scene.drawn(), 1);
    let batch = &scene.batches[0];
    assert!(
        batch.uvs.is_empty(),
        "the overlay is a solid tint, not the textured surface"
    );
    assert!(batch.texture.is_none());
    assert!(
        batch.pbr.is_none(),
        "a highlight overlay is never a PBR draw"
    );
}
