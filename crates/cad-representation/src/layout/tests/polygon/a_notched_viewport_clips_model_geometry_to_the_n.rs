#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_notched_viewport_clips_model_geometry_to_the_notch() {
    // An 8-point notch: a 10x10 square minus the x in 3..7, y in 0..5 bite.
    let clip = vec![
        p(0.0, 0.0),
        p(3.0, 0.0),
        p(3.0, 5.0),
        p(7.0, 5.0),
        p(7.0, 0.0),
        p(10.0, 0.0),
        p(10.0, 10.0),
        p(0.0, 10.0),
    ];
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // One model line straight across the viewport at paper y = 2, where the
    // notch removes x in 3..7: exactly two visible spans survive.
    b.insert_entity(model_line(1, p(-1.0, 2.0), p(11.0, 2.0)))
        .unwrap();
    b.insert_layout(polygon_layout(clip, [0.0, 0.0])).unwrap();
    let db = b.finish().unwrap();

    let registry = ProviderRegistry::with_default_provider();
    let rep = build_paper_space(&registry, &db, LayoutId(1), &context(), &|_| true).unwrap();
    assert!(
        !rep.diagnostics
            .iter()
            .any(|d| d.code == "representation.viewport_unsupported"),
        "a simple polygon viewport must no longer be refused: {:?}",
        rep.diagnostics
    );
    let mut spans = Vec::new();
    for fragment in &rep.fragments {
        if let DisplayPrimitive::Lines(points) = &fragment.primitive {
            assert_eq!(points.len(), 2, "{:?}", points);
            spans.push((points[0].x, points[1].x));
        }
    }
    spans.sort_by(|left, right| left.0.partial_cmp(&right.0).unwrap());
    assert_eq!(spans.len(), 2, "{spans:?}");
    assert!((spans[0].0 - 0.0).abs() < 1e-9, "{spans:?}");
    assert!((spans[0].1 - 3.0).abs() < 1e-9, "{spans:?}");
    assert!((spans[1].0 - 7.0).abs() < 1e-9, "{spans:?}");
    assert!((spans[1].1 - 10.0).abs() < 1e-9, "{spans:?}");
}
#[test]
pub(crate) fn a_polygon_viewport_builds_a_mesh_only_inside_the_polygon() {
    let clip = vec![
        p(0.0, 0.0),
        p(5.0, 5.0),
        p(10.0, 0.0),
        p(10.0, 3.0),
        p(5.0, 8.0),
        p(0.0, 3.0),
    ];
    let region = chevron_clip();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // A filled region spanning the whole bounding box: the viewport must clip
    // every triangle, not just the envelope.
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Mesh(Mesh {
            uvs: Vec::new(),
            texture: None,
            pbr: None,
            vertices: vec![p(-2.0, -2.0), p(12.0, -2.0), p(12.0, 12.0), p(-2.0, 12.0)],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            normals: Vec::new(),
            face_sources: Vec::new(),
            colors: Vec::new(),
        }),
        draw_order: 0,
    })
    .unwrap();
    b.insert_layout(polygon_layout(clip, [0.0, 0.0])).unwrap();
    let db = b.finish().unwrap();

    let registry = ProviderRegistry::with_default_provider();
    let rep = build_paper_space(&registry, &db, LayoutId(1), &context(), &|_| true).unwrap();
    let mut total = 0.0;
    let mut seen = 0;
    for fragment in &rep.fragments {
        if let DisplayPrimitive::Mesh(mesh) = &fragment.primitive {
            total += mesh_area(mesh);
            seen += 1;
            for vertex in &mesh.vertices {
                assert!(
                    region.contains([vertex.x, vertex.y]),
                    "a mesh vertex leaked out of the polygon: {vertex:?}"
                );
            }
        }
    }
    assert!(seen > 0, "the hatch must still draw inside the polygon");
    assert!(
        (total - 30.0).abs() < 1e-6,
        "the visible filled area must equal the clip area: {total}"
    );
}
