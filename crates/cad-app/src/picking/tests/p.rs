#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn entity(id: u128, geometry: SemanticGeometry, draw_order: i64) -> DbEntity {
    model_entity(id, geometry, draw_order)
}
pub(crate) fn model_entity(id: u128, geometry: SemanticGeometry, draw_order: i64) -> DbEntity {
    space_entity(id, geometry, draw_order, SpaceId::Model)
}
pub(crate) fn space_entity(
    id: u128,
    geometry: SemanticGeometry,
    draw_order: i64,
    space: SpaceId,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order,
    }
}
/// A drawing with two INSERT placements of the same block (one line each)
/// at x = 10 and x = 20, plus a top-level line at x = 30.
pub(crate) fn drawing() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(space_entity(
        100,
        SemanticGeometry::Line {
            start: p(0.0, -1.0, 0.0),
            end: p(0.0, 1.0, 0.0),
        },
        0,
        SpaceId::Block(BlockId(0)),
    ))
    .unwrap();
    b.insert_entity(entity(
        10,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(p(10.0, 0.0, 0.0)),
            attributes: Vec::new(),
        },
        1,
    ))
    .unwrap();
    b.insert_entity(entity(
        20,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(p(20.0, 0.0, 0.0)),
            attributes: Vec::new(),
        },
        2,
    ))
    .unwrap();
    b.insert_entity(entity(
        30,
        SemanticGeometry::Line {
            start: p(30.0, -1.0, 0.0),
            end: p(30.0, 1.0, 0.0),
        },
        3,
    ))
    .unwrap();
    b.finish().unwrap()
}
pub(crate) fn camera_from(eye: Point3, target: Point3, projection: Projection) -> Camera {
    Camera {
        eye,
        target,
        up: p(0.0, 0.0, 1.0),
        projection,
    }
}
#[test]
pub(crate) fn insert_expansion_carries_distinct_instance_paths() {
    let db = drawing();
    let items = drawing_pick_items(&db, DocumentId(1));
    // Two block children (one per insert) plus the top-level line.
    assert_eq!(items.len(), 3);
    let mut paths: Vec<Vec<EntityId>> = items.iter().map(|i| i.source.instance.0.clone()).collect();
    paths.sort();
    assert!(paths.contains(&vec![EntityId(10)]));
    assert!(paths.contains(&vec![EntityId(20)]));
    assert!(paths.contains(&Vec::new()));
}
#[test]
pub(crate) fn two_insert_instances_are_separable_by_the_hit() {
    let db = drawing();
    let options = PickOptions::new(0.05).unwrap();
    // A ray along +x through the first placement hits the block child at
    // x = 10 and reports instance [10].
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(1.0, 0.0, 0.0),
    };
    let report = pick_ray(&db, DocumentId(1), &ray, &options).unwrap();
    let hit = report.hit.expect("a hit");
    assert_eq!(hit.source.entity, EntityId(100), "the block child entity");
    assert_eq!(hit.source.instance, InstancePath(vec![EntityId(10)]));
    // The other placeholder instance is at x = 20 — deeper than the hit at
    // x = 10, so the closest wins and the distance is honest.
    assert!((hit.distance - 10.0).abs() < 1e-9);
}
#[test]
pub(crate) fn screen_pick_uses_camera_ray_and_returns_closest() {
    let db = drawing();
    // Orthographic top view: a pixel whose world column is x = 20 must hit
    // the second instance of the block child, not the first.
    let camera = Camera {
        eye: p(20.0, 0.0, 1000.0),
        target: p(20.0, 0.0, 0.0),
        up: p(0.0, 1.0, 0.0),
        projection: Projection::Orthographic { scale: 1.0 },
    };
    let size = [800.0, 600.0];
    let centre = [size[0] * 0.5, size[1] * 0.5];
    let report = pick_at_screen(
        &db,
        DocumentId(1),
        &camera,
        centre,
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
    )
    .unwrap();
    let hit = report.hit.expect("a hit");
    assert_eq!(hit.source.instance, InstancePath(vec![EntityId(20)]));
    assert_eq!(hit.source.entity, EntityId(100));
}
#[test]
pub(crate) fn screen_pick_misses_empty_space_without_a_wrong_hit() {
    let db = drawing();
    let camera = Camera::top_view_2d();
    let size = [800.0, 600.0];
    // A corner far from every line.
    let report = pick_at_screen(
        &db,
        DocumentId(1),
        &camera,
        [2.0, 2.0],
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
    )
    .unwrap();
    assert!(report.hit.is_none());
    assert!(report.skipped.is_empty());
}
#[test]
pub(crate) fn perspective_pick_hits_3d_geometry_along_the_view_ray() {
    // A vertical line at (5, 0, 0..10) is picked from an isometric-ish eye.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(7));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(model_entity(
        1,
        SemanticGeometry::Line {
            start: p(5.0, 0.0, 0.0),
            end: p(5.0, 0.0, 10.0),
        },
        0,
    ))
    .unwrap();
    let db = b.finish().unwrap();
    let camera = camera_from(
        p(0.0, -20.0, 5.0),
        p(5.0, 0.0, 5.0),
        Projection::perspective(std::f64::consts::FRAC_PI_4).unwrap(),
    );
    let size = [800.0, 600.0];
    // Project a point known to lie on the line, then pick that pixel.
    let on_line = p(5.0, 0.0, 5.0);
    let pixel = camera.world_to_screen(on_line, size).unwrap();
    let report = pick_at_screen(
        &db,
        DocumentId(7),
        &camera,
        pixel,
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
    )
    .unwrap();
    let hit = report
        .hit
        .expect("the line is picked through its own pixel");
    assert_eq!(hit.source.entity, EntityId(1));
    assert!(hit.distance > 0.0);
}
#[test]
pub(crate) fn a_hidden_layer_entity_is_not_pickable_and_returns_when_shown_again() {
    let db = drawing();
    let options = PickOptions::new(0.05).unwrap();
    // A ray along +x hits the block child of the first INSERT placement at
    // x = 10, instance path [10].
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(1.0, 0.0, 0.0),
    };

    // No override: the visible set is unchanged and the pick still hits.
    let shown = LayerOverrideSet::new();
    let hit = pick_ray_with_visibility(
        &db,
        DocumentId(1),
        &ray,
        &options,
        &shown,
        &crate::SelectionSet::new(),
    )
    .unwrap()
    .hit
    .expect("the visible path still hits");
    assert_eq!(hit.source.instance, InstancePath(vec![EntityId(10)]));

    // Layer 0 temporarily hidden: every entity on it leaves the candidate set,
    // so the ray hits nothing and no non-resident ref can become a pick result
    // (which is what would otherwise surface as `flags.unresolved`).
    let mut hidden = LayerOverrideSet::new();
    hidden.set(LayerId(0), false);
    let report = pick_ray_with_visibility(
        &db,
        DocumentId(1),
        &ray,
        &options,
        &hidden,
        &crate::SelectionSet::new(),
    )
    .unwrap();
    assert!(
        report.hit.is_none(),
        "an entity on a hidden layer must not be pickable"
    );
    assert!(
        report.skipped.is_empty(),
        "exclusion is not a skip: the ref is simply not a candidate"
    );

    // Clearing the override makes it pickable again.
    let mut reshown = LayerOverrideSet::new();
    reshown.set(LayerId(0), true);
    assert!(
        pick_ray_with_visibility(
            &db,
            DocumentId(1),
            &ray,
            &options,
            &reshown,
            &crate::SelectionSet::new(),
        )
        .unwrap()
        .hit
        .is_some(),
        "the same entity is pickable once the override is cleared"
    );
}
#[test]
pub(crate) fn the_screen_pick_honours_layer_visibility() {
    let db = drawing();
    // Orthographic top view whose centre column is x = 20: the second INSERT
    // placement is the top-ranked hit, exactly as in
    // `screen_pick_uses_camera_ray_and_returns_closest`.
    let camera = Camera {
        eye: p(20.0, 0.0, 1000.0),
        target: p(20.0, 0.0, 0.0),
        up: p(0.0, 1.0, 0.0),
        projection: Projection::Orthographic { scale: 1.0 },
    };
    let size = [800.0, 600.0];
    let centre = [size[0] * 0.5, size[1] * 0.5];

    let visible = LayerOverrideSet::new();
    let report = pick_at_screen_with_visibility(
        &db,
        DocumentId(1),
        &camera,
        centre,
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
        &visible,
        &crate::SelectionSet::new(),
    )
    .unwrap();
    assert_eq!(
        report
            .hit
            .expect("the visible instance is hit")
            .source
            .instance,
        InstancePath(vec![EntityId(20)])
    );

    let mut hidden = LayerOverrideSet::new();
    hidden.set(LayerId(0), false);
    let report = pick_at_screen_with_visibility(
        &db,
        DocumentId(1),
        &camera,
        centre,
        size,
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
        &hidden,
        &crate::SelectionSet::new(),
    )
    .unwrap();
    assert!(
        report.hit.is_none(),
        "the screen pick must not target a hidden-layer entity"
    );
}
#[test]
pub(crate) fn pick_tolerance_scales_with_orthographic_zoom() {
    let policy = TolerancePolicy::default();
    let mut camera = Camera::top_view_2d();
    camera.projection = Projection::Orthographic { scale: 1.0 };
    let t1 = pick_tolerance(&policy, &camera, [800.0, 600.0]).unwrap();
    camera.projection = Projection::Orthographic { scale: 2.0 };
    let t2 = pick_tolerance(&policy, &camera, [800.0, 600.0]).unwrap();
    // Doubling world-units-per-pixel doubles the world tolerance.
    assert!((t2 - 2.0 * t1).abs() < 1e-9);
    assert!((t1 - policy.pickbox_logical_pixels).abs() < 1e-9);
}
#[test]
pub(crate) fn pick_tolerance_scales_inversely_with_perspective_height() {
    let policy = TolerancePolicy::default();
    let camera = camera_from(
        p(0.0, 0.0, 100.0),
        p(0.0, 0.0, 0.0),
        Projection::perspective(std::f64::consts::FRAC_PI_4).unwrap(),
    );
    let tall = pick_tolerance(&policy, &camera, [800.0, 600.0]).unwrap();
    let taller = pick_tolerance(&policy, &camera, [800.0, 1200.0]).unwrap();
    // More pixels over the same vertical FOV => narrower world-per-pixel.
    assert!(taller < tall);
    assert!((tall - 2.0 * taller).abs() < 1e-9);
}
#[test]
pub(crate) fn pick_tolerance_never_drops_below_the_predicate_tolerance() {
    // A tiny pick radius with a big predicate tolerance.
    let policy = TolerancePolicy {
        pickbox_logical_pixels: 0.0,
        computation_world: 0.5,
        ..TolerancePolicy::default()
    };
    let camera = Camera::top_view_2d();
    let t = pick_tolerance(&policy, &camera, [800.0, 600.0]).unwrap();
    assert!((t - 0.5).abs() < 1e-12);
}
#[test]
pub(crate) fn degenerate_viewport_has_no_pick_tolerance() {
    let policy = TolerancePolicy::default();
    let camera = Camera::top_view_2d();
    assert!(pick_tolerance(&policy, &camera, [0.0, 600.0]).is_err());
    assert!(pick_tolerance(&policy, &camera, [800.0, f64::NAN]).is_err());
}
#[test]
pub(crate) fn invalid_screen_pixel_is_rejected_not_empty() {
    let db = drawing();
    let camera = Camera::top_view_2d();
    let result = pick_at_screen(
        &db,
        DocumentId(1),
        &camera,
        [f64::NAN, 0.0],
        [800.0, 600.0],
        &TolerancePolicy::default(),
        BackFacePolicy::Cull,
    );
    assert!(matches!(result, Err(CadError::InvalidInput(_))));
}
pub(crate) fn face(key: &str) -> SubElementId {
    SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    }
}
