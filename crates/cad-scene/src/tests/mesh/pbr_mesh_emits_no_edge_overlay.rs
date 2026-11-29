#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pbr_mesh_emits_no_edge_overlay() {
    // The same quad twice: textured but not PBR keeps yesterday's overlay, PBR
    // gets the `MeshWithoutEdgeOverlay` shape with identical mesh streams.
    let plain_delta = SceneCache::default()
        .build(&mesh_representation(30, textured_quad()), stamp())
        .unwrap();
    let pbr_delta = SceneCache::default()
        .build(&mesh_representation(31, pbr_quad()), stamp())
        .unwrap();
    let plain = &plain_delta.added[0];
    let shaded = &pbr_delta.added[0];

    assert!(plain.pbr.is_none(), "the control mesh has no PBR material");
    assert!(shaded.pbr.is_some(), "the PBR material survives conversion");

    // A textured non-PBR mesh keeps the surface-boundary overlay: the quad's
    // tessellation diagonal cancels, leaving 4 boundary segments.
    assert_eq!(
        plain.edges.len(),
        8,
        "a textured but non-PBR mesh keeps today's overlay"
    );
    assert!(
        shaded.edges.is_empty(),
        "an imported PBR mesh emits zero edge-overlay positions"
    );

    // Every other stream is the same as today.
    assert_eq!(shaded.topology, plain.topology);
    assert_eq!(shaded.local_origin, plain.local_origin);
    assert_eq!(shaded.vertices, plain.vertices);
    assert_eq!(shaded.normals, plain.normals);
    assert_eq!(shaded.colors, plain.colors);
    assert_eq!(shaded.uvs, plain.uvs);
    assert_eq!(shaded.indices, plain.indices);
    assert_eq!(
        shaded.texture.as_ref().map(|key| key.as_str()),
        plain.texture.as_ref().map(|key| key.as_str())
    );

    // No edges must not turn the shaded asset into the navigation-time text
    // glyph class: a PBR mesh stays visible while the camera moves.
    assert!(
        !shaded.is_text_glyph(),
        "a PBR mesh is a shaded surface, not text"
    );
}
#[test]
pub(crate) fn a_body3d_still_emits_its_stored_edges() {
    // ADR-0044 only removes the *triangle-derived* overlay of imported PBR
    // meshes. A `Body3d` reaches the scene as `MeshWithStoredEdges`, and its
    // stored wireframe must render unchanged — even if the display mesh ever
    // carried a PBR material.
    let mesh = pbr_quad();
    let stored = vec![
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    ];
    let mut representation = mesh_representation(32, mesh.clone());
    representation.fragments[0].primitive = DisplayPrimitive::MeshWithStoredEdges {
        mesh: Arc::new(mesh),
        edges: Arc::from(stored.into_boxed_slice()),
        derive_when_empty: true,
    };
    let delta = SceneCache::default()
        .build(&representation, stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert_eq!(
        batch.edges,
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
        "the body's stored segment is still drawn"
    );
    assert!(batch.pbr.is_some(), "the material survives conversion");
    assert!(!batch.is_text_glyph());
}
