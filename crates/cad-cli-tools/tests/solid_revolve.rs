//! `REVOLVE` through the real solidcore modeler: select four lines, revolve the
//! closed rectangle about X, and measure the tube with the kernel.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, PersistenceState};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId,
};

fn line(id: u128, a: [f64; 3], b: [f64; 3]) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a[0],
                y: a[1],
                z: a[2],
            },
            end: Point3 {
                x: b[0],
                y: b[1],
                z: b[2],
            },
        },
        draw_order: id as i64,
    }
}

#[test]
fn revolve_profile_builds_a_hollow_cylinder() {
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
    // x in [0,2], y in [1,3], closed rectangle in z = 0.
    for (index, (a, b)) in [
        ([0.0, 1.0, 0.0], [2.0, 1.0, 0.0]),
        ([2.0, 1.0, 0.0], [2.0, 3.0, 0.0]),
        ([2.0, 3.0, 0.0], [0.0, 3.0, 0.0]),
        ([0.0, 3.0, 0.0], [0.0, 1.0, 0.0]),
    ]
    .iter()
    .enumerate()
    {
        builder
            .insert_entity(line(index as u128 + 1, *a, *b))
            .unwrap();
    }
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.application.set_solid_modeler(Some(Arc::new(
        cad_kernel_solidcore::SolidCoreModeler::new(),
    )));
    controller.application.set_solid_tessellator(Some(Arc::new(
        cad_kernel_solidcore::SolidCoreTessellator::new(),
    )));
    let refs: Vec<SelectionRef> = (1..=4)
        .map(|id| SelectionRef {
            document,
            entity: EntityId(id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    controller.session.selection.replace(refs.clone());
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(cad_app::ExtendedCommandId::Revolve),
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::ProfileRefs(refs),
            },
        )
        .expect("REVOLVE");
    let bodies: Vec<_> = controller
        .drawing()
        .unwrap()
        .entities()
        .filter(|entity| entity.object.type_key == "AcDb3dSolid")
        .cloned()
        .collect();
    assert_eq!(bodies.len(), 1, "one new body");
    let SemanticGeometry::Body3d(body) = &bodies[0].geometry else {
        panic!("not a body")
    };
    let brep = body.exact_brep().expect("exact");
    assert_eq!(brep.shells.len(), 1);
    assert_eq!(brep.face_count(), 4);
    let modeler = cad_kernel_solidcore::SolidCoreModeler::new();
    let outcome = cad_kernel_adapter::execute_solid(
        &modeler,
        &cad_kernel_adapter::SolidRequest {
            stamp: cad_domain::TaskStamp::new(document, 1),
            operation: cad_kernel_adapter::SolidOperation::MassProperties { brep, density: 1.0 },
        },
        &|| false,
    )
    .expect("mass")
    .outcome;
    let mass = outcome.mass().expect("mass body");
    let expected = 16.0 * std::f64::consts::PI;
    assert!(
        (mass.volume - expected).abs() / expected < 1e-6,
        "volume {} vs {expected}",
        mass.volume
    );

    // The record sidecar is persisted in `.ymodel`: a reopened body keeps its
    // exact pcurves and MASSPROP still returns 16π without a process cache.
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_kernel_record(),
        "the archive needs the minor-57 kernel-record tier"
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("revolve".into()),
        )
        .expect("install");
    reopened.application.set_solid_modeler(Some(Arc::new(
        cad_kernel_solidcore::SolidCoreModeler::new(),
    )));
    let reopened_body = reopened
        .drawing()
        .unwrap()
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .cloned()
        .expect("reopened body");
    let SemanticGeometry::Body3d(body) = &reopened_body.geometry else {
        panic!("not a body")
    };
    let brep = body.exact_brep().expect("exact");
    assert!(
        brep.kernel_record.is_some(),
        "the record sidecar survives save/open"
    );
    let outcome = cad_kernel_adapter::execute_solid(
        &cad_kernel_solidcore::SolidCoreModeler::new(),
        &cad_kernel_adapter::SolidRequest {
            stamp: cad_domain::TaskStamp::new(reopened.document_id, 1),
            operation: cad_kernel_adapter::SolidOperation::MassProperties { brep, density: 1.0 },
        },
        &|| false,
    )
    .expect("reopened mass")
    .outcome;
    let reopened_mass = outcome.mass().expect("reopened mass body");
    assert!(
        (reopened_mass.volume - expected).abs() / expected < 1e-6,
        "reopened volume {} vs {expected}",
        reopened_mass.volume
    );
}
