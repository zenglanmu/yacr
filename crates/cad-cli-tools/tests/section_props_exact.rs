//! `SECTIONPROPS` exact-integration cases: arc-bounded hatch loops, bulged
//! polylines, sampled ellipses, splines and rational splines.

mod common;

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, HatchFill, HatchGeometry, HatchPatternType, HatchPlane, HatchStyle,
    InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef, SemanticGeometry, SpaceId,
};
use common::section_props_helpers::*;

#[test]
fn section_props_integrates_an_arc_bounded_hatch_exactly() {
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![bulged_circle(0.0, 0.0, 5.0)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(10),
                type_key: "AcDbHatch".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(10),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Hatch(Box::new(hatch)),
            draw_order: 1,
        })
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection.replace(vec![SelectionRef {
        document,
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::SectionProps,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("SECTIONPROPS");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("sectionprops.summary");
    for expected in [
        "area=78.539816",
        "Sx=98.174770",
        "Sy=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the arc-bounded hatch S/Z is exact: {}",
        summary.message
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sectionprops.exact"));
}

#[test]
fn section_props_unifies_a_circle_and_an_arc_hatch_exactly() {
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![bulged_circle(20.0, 0.0, 5.0)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(circle_at(10, 0.0, 5.0)).unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(20),
                type_key: "AcDbHatch".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(20),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Hatch(Box::new(hatch)),
            draw_order: 2,
        })
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection.replace(vec![
        SelectionRef {
            document,
            entity: EntityId(10),
            instance: InstancePath::default(),
            sub_element: None,
        },
        SelectionRef {
            document,
            entity: EntityId(20),
            instance: InstancePath::default(),
            sub_element: None,
        },
    ]);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::SectionProps,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("SECTIONPROPS");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("sectionprops.summary");
    for expected in [
        "area=157.079633",
        "Sx=196.349541",
        "Sy=1112.647398",
        "Zx=333.333333",
        "Zy=1570.796327",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the mixed circle/arc-hatch section is exact: {}",
        summary.message
    );
}

#[test]
fn section_props_unifies_a_circle_and_a_bulged_polyline_exactly() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(circle_at(10, 0.0, 5.0)).unwrap();
    builder
        .insert_entity(bulged_polyline_circle(20, 20.0, 0.0, 5.0))
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection.replace(vec![
        SelectionRef {
            document,
            entity: EntityId(10),
            instance: InstancePath::default(),
            sub_element: None,
        },
        SelectionRef {
            document,
            entity: EntityId(20),
            instance: InstancePath::default(),
            sub_element: None,
        },
    ]);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::SectionProps,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("SECTIONPROPS");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("sectionprops.summary");
    for expected in [
        "area=157.079633",
        "Sx=196.349541",
        "Sy=1112.647398",
        "Zx=333.333333",
        "Zy=1570.796327",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the circle/bulged-polyline union is exact: {}",
        summary.message
    );
}

#[test]
fn section_props_integrates_a_sampled_ellipse_hatch_exactly() {
    let hatch = full_ellipse_hatch([0.0, 0.0], [5.0, 0.0], 0.4);
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(10),
                type_key: "AcDbHatch".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(10),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Hatch(Box::new(hatch)),
            draw_order: 1,
        })
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection.replace(vec![SelectionRef {
        document,
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::SectionProps,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("SECTIONPROPS");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("sectionprops.summary");
    for expected in [
        "area=31.415927",
        "Sx=15.707963",
        "Sy=39.269908",
        "Zx=26.666667",
        "Zy=66.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the sampled ellipse hatch is exact: {}",
        summary.message
    );
}

#[test]
fn section_props_integrates_a_partial_ellipse_hatch_exactly() {
    let hatch = half_ellipse_hatch();
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(10),
                type_key: "AcDbHatch".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(10),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Hatch(Box::new(hatch)),
            draw_order: 1,
        })
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection.replace(vec![SelectionRef {
        document,
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::SectionProps,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("SECTIONPROPS");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("sectionprops.summary");
    for expected in [
        "area=15.707963",
        "Sx=3.813741",
        "Sy=19.634954",
        "Zx=7.079624",
        "Zy=33.333333",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the partial-ellipse hatch S/Z is exact: {}",
        summary.message
    );
}

#[test]
fn section_props_integrates_a_mixed_circular_elliptical_hatch_exactly() {
    let hatch = mixed_arc_hatch();
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(10),
                type_key: "AcDbHatch".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(10),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Hatch(Box::new(hatch)),
            draw_order: 1,
        })
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection.replace(vec![SelectionRef {
        document,
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::SectionProps,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("SECTIONPROPS");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("sectionprops.summary");
    for expected in [
        "area=54.977871",
        "Sx=46.157547",
        "Sy=68.722339",
        "Zx=82.721720",
        "Zy=116.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the mixed circular/elliptical hatch is exact: {}",
        summary.message
    );
}

#[test]
fn section_props_integrates_a_closed_spline_exactly() {
    let mut control_points = Vec::new();
    for index in 0..8 {
        let angle = std::f64::consts::TAU * index as f64 / 8.0;
        control_points.push(Point3 {
            x: 5.0 * angle.cos(),
            y: 5.0 * angle.sin(),
            z: 0.0,
        });
    }
    control_points.push(control_points[0]);
    let knots = vec![
        0.0,
        0.0,
        0.0,
        0.0,
        1.0 / 6.0,
        2.0 / 6.0,
        3.0 / 6.0,
        4.0 / 6.0,
        5.0 / 6.0,
        1.0,
        1.0,
        1.0,
        1.0,
    ];
    let weights = vec![1.0; control_points.len()];
    let spline = DbEntity {
        object: DbObject {
            id: ObjectId(10),
            type_key: "AcDbSpline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(10),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Spline {
            degree: 3,
            knots,
            control_points,
            weights,
            closed: true,
        },
        draw_order: 1,
    };
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(spline).unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection.replace(vec![SelectionRef {
        document,
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::SectionProps,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("SECTIONPROPS");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("summary");
    assert!(
        !summary.message.contains("approximate"),
        "the closed spline is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("spline boundary regions"),
        "{}",
        exact.message
    );
    for key in ["area=", "Sx=", "Zx=", "Zy="] {
        assert!(summary.message.contains(key), "{key}\n{}", summary.message);
    }
}

#[test]
fn section_props_integrates_a_rational_circle_spline_exactly() {
    let r = 5.0;
    let control_points = vec![
        Point3 {
            x: r,
            y: 0.0,
            z: 0.0,
        },
        Point3 { x: r, y: r, z: 0.0 },
        Point3 {
            x: 0.0,
            y: r,
            z: 0.0,
        },
        Point3 {
            x: -r,
            y: r,
            z: 0.0,
        },
        Point3 {
            x: -r,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: -r,
            y: -r,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: -r,
            z: 0.0,
        },
        Point3 {
            x: r,
            y: -r,
            z: 0.0,
        },
        Point3 {
            x: r,
            y: 0.0,
            z: 0.0,
        },
    ];
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let spline = DbEntity {
        object: DbObject {
            id: ObjectId(10),
            type_key: "AcDbSpline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(10),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Spline {
            degree: 2,
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0, 4.0],
            control_points,
            weights: vec![1.0, w, 1.0, w, 1.0, w, 1.0, w, 1.0],
            closed: true,
        },
        draw_order: 1,
    };
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(spline).unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection.replace(vec![SelectionRef {
        document,
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::SectionProps,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("SECTIONPROPS");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("summary");
    for expected in [
        "area=78.539816",
        "Sx=98.174770",
        "Sy=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the rational circle spline is exact: {}",
        summary.message
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sectionprops.exact"));
}

#[test]
fn section_props_integrates_a_rational_cubic_circle_spline_exactly() {
    let r = 5.0;
    let q = std::f64::consts::FRAC_1_SQRT_2;
    let h0 = [r, 0.0, 1.0];
    let h1 = [q * r, q * r, q];
    let h2 = [0.0, r, 1.0];
    let e0 = h0;
    let e1 = [
        (h0[0] + 2.0 * h1[0]) / 3.0,
        (h0[1] + 2.0 * h1[1]) / 3.0,
        (h0[2] + 2.0 * h1[2]) / 3.0,
    ];
    let e2 = [
        (2.0 * h1[0] + h2[0]) / 3.0,
        (2.0 * h1[1] + h2[1]) / 3.0,
        (2.0 * h1[2] + h2[2]) / 3.0,
    ];
    let e3 = h2;
    let quarter = [e0, e1, e2, e3].map(|h| [h[0] / h[2], h[1] / h[2]]);
    let quarter_weights = [e0[2], e1[2], e2[2], e3[2]];
    let mut control_points = Vec::new();
    let mut weights = Vec::new();
    for segment in 0..4 {
        let angle = std::f64::consts::FRAC_PI_2 * segment as f64;
        let (sin, cos) = angle.sin_cos();
        for index in 0..4 {
            if segment > 0 && index == 0 {
                continue;
            }
            let [x, y] = quarter[index];
            control_points.push(Point3 {
                x: cos * x - sin * y,
                y: sin * x + cos * y,
                z: 0.0,
            });
            weights.push(quarter_weights[index]);
        }
    }
    let spline = DbEntity {
        object: DbObject {
            id: ObjectId(10),
            type_key: "AcDbSpline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(10),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Spline {
            degree: 3,
            knots: vec![
                0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 4.0, 4.0, 4.0, 4.0,
            ],
            control_points,
            weights,
            closed: true,
        },
        draw_order: 1,
    };
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(spline).unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection.replace(vec![SelectionRef {
        document,
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::SectionProps,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("SECTIONPROPS");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("summary");
    for expected in [
        "area=78.539816",
        "Sx=98.174770",
        "Sy=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the rational cubic circle spline is exact: {}",
        summary.message
    );
}
