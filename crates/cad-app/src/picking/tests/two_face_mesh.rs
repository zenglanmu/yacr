#![allow(unused_imports, unused_macros)]
use super::*;

/// Two coplanar triangles at z = 2 (centres x = -1 and x = 1) with distinct
/// stable face sources.
pub(crate) fn two_face_mesh() -> Mesh {
    Mesh {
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
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }
}
pub(crate) fn mesh_database() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(9));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(entity(50, SemanticGeometry::Mesh(two_face_mesh()), 0))
        .unwrap();
    b.finish().unwrap()
}
#[test]
pub(crate) fn screen_pick_propagates_the_mesh_face_sub_element() {
    let db = mesh_database();
    let doc = DocumentId(9);
    let options = PickOptions::new(1e-6).unwrap();
    let a = pick_ray(
        &db,
        doc,
        &Ray3 {
            origin: p(-1.0, 0.0, 0.0),
            direction: p(0.0, 0.0, 1.0),
        },
        &options,
    )
    .unwrap()
    .hit
    .expect("face a is hit");
    let b = pick_ray(
        &db,
        doc,
        &Ray3 {
            origin: p(1.0, 0.0, 0.0),
            direction: p(0.0, 0.0, 1.0),
        },
        &options,
    )
    .unwrap()
    .hit
    .expect("face b is hit");
    assert_eq!(a.source.entity, EntityId(50));
    assert_eq!(b.source.entity, EntityId(50));
    assert_eq!(
        a.source.sub_element.as_ref().map(|s| s.source_key.as_str()),
        Some("face-a")
    );
    assert_eq!(
        b.source.sub_element.as_ref().map(|s| s.source_key.as_str()),
        Some("face-b")
    );
    assert_ne!(a.source, b.source, "two faces select differently");
    assert!(a.sub_element_reason.is_none());
}
#[test]
pub(crate) fn screen_pick_propagates_a_mesh_edge_sub_element() {
    let db = mesh_database();
    let options = PickOptions::new(1e-6).unwrap();
    let hit = pick_ray(
        &db,
        DocumentId(9),
        &Ray3 {
            origin: p(-1.0, -1.0, 0.0),
            direction: p(0.0, 0.0, 1.0),
        },
        &options,
    )
    .unwrap()
    .hit
    .expect("the shared bottom edge is hit");
    let key = cad_domain::mesh_edge_key(p(-2.0, -1.0, 2.0), p(0.0, -1.0, 2.0));
    assert_eq!(
        hit.source
            .sub_element
            .as_ref()
            .map(|sub| sub.source_key.as_str()),
        Some(key.as_str())
    );
    assert!(hit.sub_element_reason.is_none());
}
#[test]
pub(crate) fn mesh_without_a_face_source_is_unresolved_with_a_reason() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(10));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let mut mesh = two_face_mesh();
    mesh.face_sources = Vec::new();
    b.insert_entity(entity(51, SemanticGeometry::Mesh(mesh), 0))
        .unwrap();
    let db = b.finish().unwrap();
    let hit = pick_ray(
        &db,
        DocumentId(10),
        &Ray3 {
            origin: p(-1.0, 0.0, 0.0),
            direction: p(0.0, 0.0, 1.0),
        },
        &PickOptions::new(1e-6).unwrap(),
    )
    .unwrap()
    .hit
    .expect("the mesh is still hit");
    // The entity is resolved; only the sub-element is not, and it says why.
    assert_eq!(hit.source.entity, EntityId(51));
    assert!(hit.source.sub_element.is_none());
    assert_eq!(
        hit.sub_element_reason,
        Some(cad_spatial::REASON_FACE_SOURCES_ABSENT)
    );
}
/// A block whose only child is a two-face mesh; two INSERT placements of the
/// same block must still resolve the *same* face id on each instance.
pub(crate) fn mesh_insert_database() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(11));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(200)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(space_entity(
        200,
        SemanticGeometry::Mesh(two_face_mesh()),
        0,
        SpaceId::Block(BlockId(0)),
    ))
    .unwrap();
    for (id, x) in [(10u128, 10.0), (20, 20.0)] {
        b.insert_entity(entity(
            id,
            SemanticGeometry::Insert {
                block: BlockId(0),
                transform: Transform3::translation(p(x, 0.0, 0.0)),
                attributes: Vec::new(),
            },
            id as i64,
        ))
        .unwrap();
    }
    b.finish().unwrap()
}
#[test]
pub(crate) fn sub_element_is_stable_across_two_insert_instances() {
    let db = mesh_insert_database();
    let doc = DocumentId(11);
    let options = PickOptions::new(1e-6).unwrap();
    // The block's face A centre is local x = -1; instance 1 places it at
    // world x = 9, instance 2 at world x = 19.
    let first = pick_ray(
        &db,
        doc,
        &Ray3 {
            origin: p(9.0, 0.0, 0.0),
            direction: p(0.0, 0.0, 1.0),
        },
        &options,
    )
    .unwrap()
    .hit
    .expect("first instance face is hit");
    let second = pick_ray(
        &db,
        doc,
        &Ray3 {
            origin: p(19.0, 0.0, 0.0),
            direction: p(0.0, 0.0, 1.0),
        },
        &options,
    )
    .unwrap()
    .hit
    .expect("second instance face is hit");

    assert_eq!(first.source.entity, EntityId(200));
    assert_eq!(first.source.instance, InstancePath(vec![EntityId(10)]));
    assert_eq!(second.source.entity, EntityId(200));
    assert_eq!(second.source.instance, InstancePath(vec![EntityId(20)]));
    // Same stable face id — the instance path is what separates them.
    assert_eq!(first.source.sub_element, second.source.sub_element);
    assert_eq!(
        first
            .source
            .sub_element
            .as_ref()
            .map(|s| s.source_key.as_str()),
        Some("face-a")
    );
    assert_ne!(first.source, second.source);
}
#[test]
pub(crate) fn a_face_selection_differs_from_its_entity_and_from_an_edge() {
    let doc = DocumentId(9);
    let base = SelectionRef {
        document: doc,
        entity: EntityId(50),
        instance: InstancePath::default(),
        sub_element: None,
    };
    let face_ref = SelectionRef {
        sub_element: Some(face("face-a")),
        ..base.clone()
    };
    // A line/edge pick is whole-entity (sub_element stays None).
    let mut set = SelectionSet::new();
    assert!(set.insert(base.clone()));
    assert!(set.insert(face_ref.clone()));
    assert_eq!(set.len(), 2, "entity and one of its faces are distinct");
    assert_ne!(
        SelectionSet::identity_label(&base),
        SelectionSet::identity_label(&face_ref)
    );
}
#[test]
pub(crate) fn filter_by_index_keeps_identity_exact() {
    let db = drawing();
    let items = drawing_pick_items(&db, DocumentId(1));
    let index = PickIndex::build(&db, DocumentId(1)).unwrap();
    assert_eq!(index.item_count(), items.len());
    assert_eq!(index.bounded_count(), items.len());
    assert_eq!(index.unbounded_count(), 0);
    // A ray along +x passes through every item's box (the three lines all
    // straddle y = 0), and the candidates are the exact item identities in
    // expansion order — including the two distinct insert instance paths.
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(1.0, 0.0, 0.0),
    };
    let filtered = filter_by_index(&index, &ray, 1e-6).unwrap();
    let expected: Vec<SelectionRef> = items.iter().map(|item| item.source.clone()).collect();
    assert_eq!(filtered, expected);
}
#[test]
pub(crate) fn filter_by_index_narrows_a_ray_that_misses_every_item() {
    let db = drawing();
    let index = PickIndex::build(&db, DocumentId(1)).unwrap();
    // A ray along +x far above the drawing (y = 100) reaches nothing: the
    // broad phase must return no candidate rather than the whole drawing.
    let ray = Ray3 {
        origin: p(0.0, 100.0, 0.0),
        direction: p(1.0, 0.0, 0.0),
    };
    assert!(filter_by_index(&index, &ray, 1e-6).unwrap().is_empty());
}
/// A `Wire` body with **only** edge polylines (empty tessellation) still goes
/// through the broad-phase index and precise pick: the display edges bound the
/// item and are hit as geometry, so it is not silently unpickable.
#[test]
pub(crate) fn wire_body_with_only_edges_is_pickable() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(7));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(entity(
        5,
        SemanticGeometry::Body3d(Box::new(cad_domain::Body3d {
            kind: cad_domain::BodyKind::Wire,
            exact: cad_domain::BodyExact::Unavailable {
                reason: "pick-test-display-only".into(),
            },
            display: cad_domain::BodyDisplay {
                mesh: Mesh {
                    vertices: Vec::new(),
                    triangles: Vec::new(),
                    normals: Vec::new(),
                    face_sources: Vec::new(),
                    colors: Vec::new(),
                    uvs: Vec::new(),
                    texture: None,
                    pbr: None,
                },
                edges: vec![vec![p(-1.0, 0.0, 2.0), p(1.0, 0.0, 2.0)]],
                tolerance: Some(0.01),
                precision: Precision::Approximate {
                    error_bound: Some(0.01),
                },
                completeness: Completeness::Partial(vec!["exact-brep".into()]),
            },
        })),
        0,
    ))
    .unwrap();
    let db = b.finish().unwrap();
    let options = PickOptions::new(0.05).unwrap();
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(0.0, 0.0, 1.0),
    };
    let report = pick_ray(&db, DocumentId(1), &ray, &options).unwrap();
    assert!(
        report.skipped.is_empty(),
        "a body is not skipped: {:?}",
        report.skipped
    );
    let hit = report.hit.expect("the display edge is pickable");
    assert_eq!(hit.source.entity, EntityId(5));
    assert!((hit.distance - 2.0).abs() < 1e-9, "hit = {}", hit.distance);
}
