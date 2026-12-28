//! `INTERFERENCECHECK` through the public host controller: disjoint AABBs are a
//! no-interference proof; overlapping meshes are only a candidate; two or more
//! real exact boxes report the known per-pair intersection volumes through the
//! injected `solidcore` modeler; an empty selection checks every top-level
//! model-space body automatically.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, ExtendedCommandId};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, InstancePath, LayerId, Mesh, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

fn cube(id: u128, min: f64, max: f64) -> DbEntity {
    let mut mesh = Mesh::default();
    for z in [min, max] {
        for y in [min, max] {
            for x in [min, max] {
                mesh.vertices.push(Point3 { x, y, z });
            }
        }
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbSubDMesh".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Mesh(mesh),
        draw_order: id as i64,
    }
}

fn check(controller: &mut HostController, ids: &[u128]) -> cad_app::CommandOutcome {
    controller.session.selection.replace(
        ids.iter()
            .map(|id| SelectionRef {
                document: controller.document_id,
                entity: EntityId(*id),
                instance: InstancePath::default(),
                sub_element: None,
            })
            .collect::<Vec<_>>(),
    );
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::InterferenceCheck,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: CommandPayload::InterferenceCheck {
                    ignore_hidden: false,
                },
            },
        )
        .expect("INTERFERENCECHECK")
}

fn check_empty_selection(controller: &mut HostController) -> cad_app::CommandOutcome {
    controller.session.selection.clear();
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::InterferenceCheck,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: CommandPayload::InterferenceCheck {
                    ignore_hidden: false,
                },
            },
        )
        .expect("INTERFERENCECHECK")
}

#[test]
fn disjoint_boxes_prove_no_interference_and_overlap_meshes_are_only_a_candidate() {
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
    builder.insert_entity(cube(10, 0.0, 1.0)).unwrap();
    builder.insert_entity(cube(20, 2.0, 3.0)).unwrap();
    builder.insert_entity(cube(30, 0.5, 1.5)).unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    let disjoint = check(&mut controller, &[10, 20]);
    assert!(disjoint.changes.is_none());
    assert!(disjoint
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.none"));
    let overlap = check(&mut controller, &[10, 30]);
    let candidate = overlap
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.candidate")
        .expect("candidate");
    assert!(
        candidate
            .message
            .contains("interference.mesh_not_supported"),
        "{}",
        candidate.message
    );
    assert!(
        candidate.message.contains("no penetration volume"),
        "{}",
        candidate.message
    );
    assert!(!overlap
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.volume"));
}

fn create_box(controller: &mut HostController, min: Point3, max: Point3) -> u128 {
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::Box),
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: CommandPayload::Points(vec![min, max]),
            },
        )
        .expect("BOX creates an exact body");
    assert_eq!(outcome.objects.len(), 1);
    outcome.objects[0].0
}

#[test]
fn real_overlapping_boxes_report_the_known_exact_intersection_volume_read_only() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    controller.application.set_solid_modeler(Some(modeler));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    let p = |x: f64, y: f64, z: f64| Point3 { x, y, z };
    let first = create_box(&mut controller, p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0));
    let second = create_box(&mut controller, p(0.5, 0.5, 0.5), p(1.5, 1.5, 1.5));
    let document = controller.document_id;
    let revision_before = controller.application.workspace.documents[&document]
        .drawing
        .revision();
    let entities_before = controller.application.workspace.documents[&document]
        .drawing
        .entities()
        .count();
    let outcome = check(&mut controller, &[first, second]);
    assert!(outcome.changes.is_none());
    assert!(outcome.measurement.is_none());
    assert_eq!(
        controller.application.workspace.documents[&document]
            .drawing
            .revision(),
        revision_before,
        "the check must not bump the revision"
    );
    assert_eq!(
        controller.application.workspace.documents[&document]
            .drawing
            .entities()
            .count(),
        entities_before,
        "the check creates no temporary entity"
    );
    let volume = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.volume")
        .unwrap_or_else(|| {
            panic!(
                "expected the exact volume row, got {:?}",
                outcome.diagnostics
            )
        });
    assert!(
        volume.message.contains("volume=0.125"),
        "{}",
        volume.message
    );
    assert!(
        volume.message.contains("surface_area=1.5"),
        "{}",
        volume.message
    );
    assert!(
        volume
            .message
            .contains("centroid=(0.750000, 0.750000, 0.750000)"),
        "{}",
        volume.message
    );
    assert!(
        volume.message.contains("not a proved bound"),
        "{}",
        volume.message
    );
    assert!(
        volume.message.contains("no temporary entity"),
        "{}",
        volume.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.candidate"));
}

#[test]
fn empty_selection_checks_all_three_real_boxes_read_only() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    controller.application.set_solid_modeler(Some(modeler));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    let p = |x: f64, y: f64, z: f64| Point3 { x, y, z };
    let first = create_box(&mut controller, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0));
    let second = create_box(&mut controller, p(5.0, 0.0, 0.0), p(15.0, 10.0, 10.0));
    let third = create_box(&mut controller, p(12.0, 0.0, 0.0), p(22.0, 10.0, 10.0));
    let document = controller.document_id;
    let revision_before = controller.application.workspace.documents[&document]
        .drawing
        .revision();
    let entities_before = controller.application.workspace.documents[&document]
        .drawing
        .entities()
        .count();
    let outcome = check_empty_selection(&mut controller);
    assert!(
        outcome.changes.is_none(),
        "the empty-selection check writes nothing"
    );
    assert!(outcome.measurement.is_none());
    assert_eq!(
        outcome.objects,
        vec![ObjectId(first), ObjectId(second), ObjectId(third)],
        "objects lists the auto-collected model-space bodies in id order"
    );
    assert_eq!(
        controller.application.workspace.documents[&document]
            .drawing
            .revision(),
        revision_before,
        "the check must not bump the revision"
    );
    assert_eq!(
        controller.application.workspace.documents[&document]
            .drawing
            .entities()
            .count(),
        entities_before,
        "the check creates no temporary entity"
    );
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec![
            "interference.bounds",
            "interference.bounds",
            "interference.bounds",
            "interference.volume",
            "interference.none",
            "interference.volume",
        ],
        "bounds for A/B/C, then pairs (A,B), (A,C), (B,C)"
    );
    let volumes: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "interference.volume")
        .collect();
    assert_eq!(volumes.len(), 2);
    assert!(
        volumes[0]
            .message
            .contains(&format!("entities {} and {} intersect", first, second)),
        "{}",
        volumes[0].message
    );
    assert!(
        volumes[0].message.contains("volume=500.000000"),
        "{}",
        volumes[0].message
    );
    assert!(
        volumes[1]
            .message
            .contains(&format!("entities {} and {} intersect", second, third)),
        "{}",
        volumes[1].message
    );
    assert!(
        volumes[1].message.contains("volume=300.000000"),
        "{}",
        volumes[1].message
    );
    for volume in &volumes {
        assert!(
            volume.message.contains("no temporary entity"),
            "{}",
            volume.message
        );
        assert!(
            volume.message.contains("not a proved bound"),
            "{}",
            volume.message
        );
    }
    let none = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.none")
        .expect("the AABB-disjoint pair");
    assert!(
        none.message.contains(&format!(
            "entities {} and {} are AABB-disjoint",
            first, third
        )),
        "{}",
        none.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.candidate"));
}

#[test]
fn three_real_boxes_report_each_pair_exactly_and_read_only() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    controller.application.set_solid_modeler(Some(modeler));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    let p = |x: f64, y: f64, z: f64| Point3 { x, y, z };
    let first = create_box(&mut controller, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0));
    let second = create_box(&mut controller, p(5.0, 0.0, 0.0), p(15.0, 10.0, 10.0));
    let third = create_box(&mut controller, p(12.0, 0.0, 0.0), p(22.0, 10.0, 10.0));
    let document = controller.document_id;
    let revision_before = controller.application.workspace.documents[&document]
        .drawing
        .revision();
    let entities_before = controller.application.workspace.documents[&document]
        .drawing
        .entities()
        .count();
    let outcome = check(&mut controller, &[first, second, third]);
    assert!(outcome.changes.is_none(), "the multi check writes nothing");
    assert!(outcome.measurement.is_none());
    assert_eq!(
        outcome.objects,
        vec![ObjectId(first), ObjectId(second), ObjectId(third)]
    );
    assert_eq!(
        controller.application.workspace.documents[&document]
            .drawing
            .revision(),
        revision_before,
        "the check must not bump the revision"
    );
    assert_eq!(
        controller.application.workspace.documents[&document]
            .drawing
            .entities()
            .count(),
        entities_before,
        "the check creates no temporary entity"
    );
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec![
            "interference.bounds",
            "interference.bounds",
            "interference.bounds",
            "interference.volume",
            "interference.none",
            "interference.volume",
        ],
        "bounds for A/B/C, then pairs (A,B), (A,C), (B,C)"
    );
    let volumes: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "interference.volume")
        .collect();
    assert!(
        volumes[0]
            .message
            .contains(&format!("entities {} and {} intersect", first, second)),
        "{}",
        volumes[0].message
    );
    assert!(
        volumes[0].message.contains("volume=500.000000"),
        "{}",
        volumes[0].message
    );
    assert!(
        volumes[1]
            .message
            .contains(&format!("entities {} and {} intersect", second, third)),
        "{}",
        volumes[1].message
    );
    assert!(
        volumes[1].message.contains("volume=300.000000"),
        "{}",
        volumes[1].message
    );
    for volume in &volumes {
        assert!(
            volume.message.contains("no temporary entity"),
            "{}",
            volume.message
        );
        assert!(
            volume.message.contains("not a proved bound"),
            "{}",
            volume.message
        );
    }
    let none = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.none")
        .expect("the AABB-disjoint pair");
    assert!(
        none.message.contains(&format!(
            "entities {} and {} are AABB-disjoint",
            first, third
        )),
        "{}",
        none.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.candidate"));
}
