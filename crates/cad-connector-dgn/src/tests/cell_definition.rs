#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn cell_definition(name: &str, entities: Vec<Entity>) -> KitBlock {
    let mut block = KitBlock::default();
    block.name = name.into();
    block.entities = entities;
    block
}
#[test]
pub(crate) fn an_unknown_only_document_is_unsupported_not_empty_success() {
    let document = synthetic(vec![Entity::new(EntityKind::Unknown {
        type_name: "dgn.type_99".into(),
    })]);
    let error = map_document(&document, &ImportLimits::default())
        .expect_err("unknown-only is not an import");
    match error {
        CadError::Unsupported(message) => {
            assert!(message.contains(UNKNOWN_ELEMENTS_ONLY), "{message}");
            assert!(
                message.contains("dgn.type_99"),
                "type names are listed: {message}"
            );
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_document_with_no_entity_refuses_with_no_geometry() {
    let document = synthetic(Vec::new());
    let error = map_document(&document, &ImportLimits::default()).expect_err("nothing drawable");
    match error {
        CadError::Unsupported(message) => assert!(message.contains(NO_GEOMETRY), "{message}"),
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_fit_point_only_spline_becomes_a_polyline() {
    let entity = Entity::new(EntityKind::Spline {
        degree: 3,
        knots: Vec::new(),
        control_points: Vec::new(),
        weights: Vec::new(),
        fit_points: vec![
            kit_point(0.0, 0.0, 0.0),
            kit_point(1.0, 1.0, 0.0),
            kit_point(2.0, 0.0, 0.0),
            kit_point(3.0, 1.0, 0.0),
        ],
        closed: false,
    });
    let document = synthetic(vec![entity]);
    let (database, _, report) =
        map_document(&document, &ImportLimits::default()).expect("fit points are drawable");
    assert_eq!(database.entity_count(), 1);
    let stored = database.entities().next().expect("one row");
    match &stored.geometry {
        SemanticGeometry::Polyline { points, closed, .. } => {
            assert_eq!(points.len(), 4);
            assert!(!closed);
        }
        other => panic!("expected a polyline fallback, got {other:?}"),
    }
    assert!(codes(&report).contains(&SPLINE_FIT_POINTS));
    assert!(matches!(
        report.completeness,
        cad_domain::Completeness::Partial(_)
    ));
}
#[test]
pub(crate) fn an_insert_without_a_block_definition_is_skipped_not_invented() {
    let insert = Entity::new(EntityKind::Insert {
        block: "Nope".into(),
        position: KitPoint3::ZERO,
        scale: Vec3::ONE,
        rotation: 0.0,
        normal: Vec3::Z,
        columns: 1,
        rows: 1,
        column_spacing: 0.0,
        row_spacing: 0.0,
    });
    let document = synthetic(vec![
        line(kit_point(0.0, 0.0, 0.0), kit_point(1.0, 0.0, 0.0)),
        insert,
    ]);
    let (database, _, report) =
        map_document(&document, &ImportLimits::default()).expect("the line imports");
    assert_eq!(
        database.entity_count(),
        1,
        "no fake block instance is stored"
    );
    assert!(codes(&report).contains(&BLOCK_MISSING));
    // No empty block row was invented either.
    assert_eq!(database.blocks().count(), 0);
}
#[test]
pub(crate) fn a_cyclic_cell_graph_is_not_emitted_recursively() {
    // A -> B -> A. The back edge (Insert A) must not be stored, or the
    // representation would recurse forever expanding the reference.
    let mut document = synthetic(vec![
        line(kit_point(0.0, 0.0, 0.0), kit_point(1.0, 0.0, 0.0)),
        cell_insert("A"),
    ]);
    document
        .blocks
        .push(cell_definition("A", vec![cell_insert("B")]));
    document
        .blocks
        .push(cell_definition("B", vec![cell_insert("A")]));
    let (database, _, report) =
        map_document(&document, &ImportLimits::default()).expect("the line imports");
    assert!(
        codes(&report).contains(&DEPTH_LIMIT),
        "the cycle is reported: {:?}",
        codes(&report)
    );
    let a = database.block_by_name("A").expect("A is stored").id;
    for entity in database.entities() {
        if let SemanticGeometry::Insert { block, .. } = &entity.geometry {
            assert_ne!(*block, a, "no recursive Insert back to A may be stored");
        }
    }
}
#[test]
pub(crate) fn a_raster_is_image_geometry_with_per_pixel_vectors() {
    let image = Entity::new(EntityKind::Image {
        path: Some("scan.tif".into()),
        position: kit_point(1.0, 2.0, 3.0),
        u_vector: Vec3::new(2.0, 0.0, 0.0),
        v_vector: Vec3::new(0.0, 4.0, 0.0),
        size_px: Some([100, 200]),
    });
    let document = synthetic(vec![image]);
    let (database, _, report) =
        map_document(&document, &ImportLimits::default()).expect("the raster placement imports");
    let stored = database.entities().next().expect("one row");
    match &stored.geometry {
        SemanticGeometry::Image {
            origin,
            u,
            v,
            pixels,
            file,
            ..
        } => {
            assert!(close(
                *origin,
                Point3 {
                    x: 1.0,
                    y: 2.0,
                    z: 3.0
                }
            ));
            assert!(
                close(
                    *u,
                    Point3 {
                        x: 0.02,
                        y: 0.0,
                        z: 0.0
                    }
                ),
                "u is per-pixel: {u:?}"
            );
            assert!(
                close(
                    *v,
                    Point3 {
                        x: 0.0,
                        y: 0.02,
                        z: 0.0
                    }
                ),
                "v is per-pixel: {v:?}"
            );
            assert_eq!(*pixels, [100.0, 200.0]);
            assert_eq!(file.as_deref(), Some("scan.tif"));
        }
        other => panic!("expected image geometry, got {other:?}"),
    }
    assert!(codes(&report).contains(&RASTER_NOT_LOADED));
}
#[test]
pub(crate) fn a_raster_without_a_pixel_size_is_an_opaque_placeholder() {
    let image = Entity::new(EntityKind::Image {
        path: Some("scan.tif".into()),
        position: kit_point(0.0, 0.0, 0.0),
        u_vector: Vec3::new(1.0, 0.0, 0.0),
        v_vector: Vec3::new(0.0, 1.0, 0.0),
        size_px: None,
    });
    let document = synthetic(vec![image]);
    let (database, _, report) =
        map_document(&document, &ImportLimits::default()).expect("the placeholder imports");
    let stored = database.entities().next().expect("one row");
    match &stored.geometry {
        SemanticGeometry::Opaque { type_key, .. } => {
            assert_eq!(type_key, "DgnRasterReference");
        }
        other => panic!("expected an opaque raster placeholder, got {other:?}"),
    }
    assert!(codes(&report).contains(&RASTER_NOT_LOADED));
}
#[test]
pub(crate) fn a_degenerate_ellipse_is_dropped_with_a_diagnostic() {
    let ellipse = Entity::new(EntityKind::Ellipse {
        center: kit_point(0.0, 0.0, 0.0),
        major_axis: Vec3::new(1.0, 0.0, 0.0),
        // Upstream bug #24 has produced ratio 0; it cannot be drawn.
        ratio: 0.0,
        start_param: 0.0,
        end_param: std::f64::consts::TAU,
        normal: Vec3::Z,
    });
    let document = synthetic(vec![
        line(kit_point(0.0, 0.0, 0.0), kit_point(1.0, 0.0, 0.0)),
        ellipse,
    ]);
    let (database, _, report) =
        map_document(&document, &ImportLimits::default()).expect("the line still imports");
    assert_eq!(database.entity_count(), 1);
    assert!(codes(&report).contains(&GEOMETRY_REJECTED));
}
#[test]
pub(crate) fn a_zero_sweep_arc_is_dropped_with_a_diagnostic() {
    let arc = Entity::new(EntityKind::Arc {
        center: kit_point(0.0, 0.0, 0.0),
        radius: 1.0,
        start_angle: 0.5,
        end_angle: 0.5,
        normal: Vec3::Z,
    });
    let document = synthetic(vec![
        line(kit_point(0.0, 0.0, 0.0), kit_point(1.0, 0.0, 0.0)),
        arc,
    ]);
    let (database, _, report) =
        map_document(&document, &ImportLimits::default()).expect("the line still imports");
    assert_eq!(database.entity_count(), 1);
    assert!(codes(&report).contains(&GEOMETRY_REJECTED));
}
#[test]
pub(crate) fn a_spline_with_no_usable_curve_data_is_dropped_with_a_diagnostic() {
    let spline = Entity::new(EntityKind::Spline {
        degree: 3,
        knots: Vec::new(),
        control_points: Vec::new(),
        weights: Vec::new(),
        fit_points: vec![kit_point(0.0, 0.0, 0.0)],
        closed: false,
    });
    let document = synthetic(vec![
        line(kit_point(0.0, 0.0, 0.0), kit_point(1.0, 0.0, 0.0)),
        spline,
    ]);
    let (database, _, report) =
        map_document(&document, &ImportLimits::default()).expect("the line still imports");
    assert_eq!(database.entity_count(), 1);
    assert!(codes(&report).contains(&GEOMETRY_REJECTED));
}
#[test]
pub(crate) fn a_full_ellipse_keeps_its_full_turn() {
    let ellipse = Entity::new(EntityKind::Ellipse {
        center: kit_point(1.0, 2.0, 0.0),
        major_axis: Vec3::new(2.0, 0.0, 0.0),
        ratio: 0.5,
        start_param: 0.0,
        end_param: std::f64::consts::TAU,
        normal: Vec3::Z,
    });
    let document = synthetic(vec![ellipse]);
    let (database, _, _) =
        map_document(&document, &ImportLimits::default()).expect("the ellipse imports");
    let stored = database.entities().next().expect("one row");
    match &stored.geometry {
        SemanticGeometry::Ellipse { sweep, ratio, .. } => {
            assert!((sweep - std::f64::consts::TAU).abs() < 1e-9);
            assert!((ratio - 0.5).abs() < 1e-12);
        }
        other => panic!("expected an ellipse, got {other:?}"),
    }
}
