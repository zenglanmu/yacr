//! `SECTIONPROPS` through the public host controller: a rectangle profile,
//! a holed hatch and circle profiles report area/centroid/second moments and
//! write nothing.

mod common;

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, HatchFill, HatchGeometry, HatchPatternType, HatchPlane, HatchStyle,
    InstancePath, LayerId, ObjectId, Revision, SelectionRef, SemanticGeometry, SpaceId,
};
use common::section_props_helpers::*;

#[test]
fn section_props_reports_a_rectangle_and_undo_depth_is_unchanged() {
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
    builder.insert_entity(rectangle(10)).unwrap();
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
    assert!(outcome.changes.is_none());
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("sectionprops.summary");
    assert!(
        summary.message.contains("area=40.000000"),
        "{}",
        summary.message
    );
    assert!(
        summary.message.contains("centroid=(5.000000, 2.000000)"),
        "{}",
        summary.message
    );
    assert!(
        summary.message.contains("Ix=53.333333"),
        "{}",
        summary.message
    );
}

#[test]
fn section_props_plastic_modulus_subtracts_a_holed_hatch() {
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![square_loop(0.0, 10.0, true), square_loop(3.0, 7.0, false)],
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
    for expected in ["area=84.000000", "Zx=234.000000", "Zy=234.000000"] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("Z is NOT IMPLEMENTED"),
        "{}",
        summary.message
    );
}

#[test]
fn section_props_reports_exact_circle_section_properties() {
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
    builder.insert_entity(circle(10, 5.0)).unwrap();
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
        "Ix=490.873852",
        "Sx=98.174770",
        "S1=98.174770",
        "Zx=166.666667",
        "Z1=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the circle S and Z are exact: {}",
        summary.message
    );
}

#[test]
fn section_props_reports_an_exact_disjoint_circle_union() {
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
    builder.insert_entity(circle_at(20, 20.0, 5.0)).unwrap();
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
        "centroid=(10.000000, 0.000000)",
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
        "the union S/Z is exact: {}",
        summary.message
    );
}
