//! `SWEEP` through the real `solidcore` modeler: a rectangle along a straight
//! path becomes an exact solid; a bent path is refused and points at FOLLOWME.
//!
//! Linux x86-64 contract only (no GPU/window/carrier); other platforms are NOT
//! VERIFIED.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, SelectionSet, ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell,
    BrepSurface, Completeness, DatabaseId, EntityId, InstancePath, LayerId, Mesh, ObjectId, Point3,
    Precision, Revision, SelectionRef, SemanticGeometry, SpaceId, SubElementId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn polyline(id: u128, points: Vec<Point3>) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            bulges: vec![0.0; points.len()],
            points,
            closed: false,
            width: 0.0,
        },
        draw_order: id as i64,
    }
}

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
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
        geometry: SemanticGeometry::Line { start, end },
        draw_order: id as i64,
    }
}

fn controller_with(entities: Vec<DbEntity>) -> (HostController, std::sync::Arc<()>) {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    controller.application.set_solid_modeler(Some(modeler));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    (controller, Arc::new(()))
}

fn select(controller: &mut HostController, ids: &[u128]) {
    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document,
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn sweep(controller: &mut HostController) -> cad_app::CommandOutcome {
    let refs = controller.session.selection.refs().to_vec();
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::Sweep),
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: CommandPayload::SweepProfile(refs),
            },
        )
        .expect("SWEEP")
}

#[test]
fn a_rectangle_swept_along_a_straight_path_commits_an_exact_solid() {
    let (mut controller, _guard) = controller_with(vec![
        line(10, p(-5.0, -5.0, 0.0), p(5.0, -5.0, 0.0)),
        line(11, p(5.0, -5.0, 0.0), p(5.0, 5.0, 0.0)),
        line(12, p(5.0, 5.0, 0.0), p(-5.0, 5.0, 0.0)),
        line(13, p(-5.0, 5.0, 0.0), p(-5.0, -5.0, 0.0)),
        polyline(20, vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 5.0)]),
    ]);
    select(&mut controller, &[10, 11, 12, 13, 20]);
    let outcome = sweep(&mut controller);
    assert_eq!(outcome.objects.len(), 1);
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    let brep = body.exact_brep().expect("exact solid");
    assert_eq!(brep.shells.len(), 1);
    assert_eq!(brep.shells[0].faces.len(), 6, "four walls + two caps");
    let texts: Vec<String> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.clone())
        .collect();
    assert!(
        texts.iter().any(|code| code == "sweep.applied"),
        "{texts:?}"
    );
}

#[test]
fn a_path_that_moves_backwards_is_refused_by_name() {
    let (mut controller, _guard) = controller_with(vec![
        line(10, p(-5.0, -5.0, 0.0), p(5.0, -5.0, 0.0)),
        line(11, p(5.0, -5.0, 0.0), p(5.0, 5.0, 0.0)),
        line(12, p(5.0, 5.0, 0.0), p(-5.0, 5.0, 0.0)),
        line(13, p(-5.0, 5.0, 0.0), p(-5.0, -5.0, 0.0)),
        polyline(
            20,
            vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 5.0), p(0.0, 0.0, -1.0)],
        ),
    ]);
    select(&mut controller, &[10, 11, 12, 13, 20]);
    let refs = controller.session.selection.refs().to_vec();
    let error = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::Sweep),
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: CommandPayload::SweepProfile(refs),
            },
        )
        .expect_err("a bent path is not an exact sweep");
    assert!(
        format!("{error}").contains("sweep.path_reversal"),
        "{error}"
    );
}

#[test]
fn a_multi_segment_path_builds_a_ten_face_translated_section() {
    let (mut controller, _guard) = controller_with(vec![
        line(10, p(-2.0, -1.0, 0.0), p(2.0, -1.0, 0.0)),
        line(11, p(2.0, -1.0, 0.0), p(2.0, 1.0, 0.0)),
        line(12, p(2.0, 1.0, 0.0), p(-2.0, 1.0, 0.0)),
        line(13, p(-2.0, 1.0, 0.0), p(-2.0, -1.0, 0.0)),
        polyline(
            20,
            vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 5.0), p(3.0, 3.0, 5.0)],
        ),
    ]);
    select(&mut controller, &[10, 11, 12, 13, 20]);
    let outcome = sweep(&mut controller);
    assert_eq!(outcome.objects.len(), 1);
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(body.exact_brep().expect("exact").shells[0].faces.len(), 10);
}

fn arc(id: u128, sweep: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbArc".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Arc {
            center: p(0.0, 0.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
            radius: 5.0,
            start: 0.0,
            sweep,
        },
        draw_order: id as i64,
    }
}

#[test]
fn an_arc_path_is_sampled_into_a_labelled_approximation() {
    let (mut controller, _guard) = controller_with(vec![
        line(10, p(-2.0, -1.0, 0.0), p(2.0, -1.0, 0.0)),
        line(11, p(2.0, -1.0, 0.0), p(2.0, 1.0, 0.0)),
        line(12, p(2.0, 1.0, 0.0), p(-2.0, 1.0, 0.0)),
        line(13, p(-2.0, 1.0, 0.0), p(-2.0, -1.0, 0.0)),
        arc(20, std::f64::consts::FRAC_PI_4),
    ]);
    select(&mut controller, &[10, 11, 12, 13, 20]);
    let outcome = sweep(&mut controller);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.approx_path"));
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        66,
        "two caps + 16 sampled bands"
    );
}

fn bulged_path(id: u128, points: Vec<Point3>, bulges: Vec<f64>) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            points,
            bulges,
            closed: false,
            width: 0.0,
        },
        draw_order: id as i64,
    }
}

#[test]
fn a_bulged_polyline_path_is_sampled_into_a_labelled_approximation() {
    let (mut controller, _guard) = controller_with(vec![
        line(10, p(-2.0, -1.0, 0.0), p(2.0, -1.0, 0.0)),
        line(11, p(2.0, -1.0, 0.0), p(2.0, 1.0, 0.0)),
        line(12, p(2.0, 1.0, 0.0), p(-2.0, 1.0, 0.0)),
        line(13, p(-2.0, 1.0, 0.0), p(-2.0, -1.0, 0.0)),
        bulged_path(
            20,
            vec![p(0.0, 0.0, 0.0), p(5.0, 0.0, 0.0), p(10.0, 3.0, 0.0)],
            vec![0.0, 0.3],
        ),
    ]);
    select(&mut controller, &[10, 11, 12, 13, 20]);
    let outcome = sweep(&mut controller);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.approx_path"));
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        70,
        "two caps + 16 sampled bulge bands + one straight band"
    );
}

#[test]
fn a_straight_path_with_twist_rotates_the_section_and_labels_the_bands() {
    let (mut controller, _guard) = controller_with(vec![
        line(10, p(-2.0, -1.0, 0.0), p(2.0, -1.0, 0.0)),
        line(11, p(2.0, -1.0, 0.0), p(2.0, 1.0, 0.0)),
        line(12, p(2.0, 1.0, 0.0), p(-2.0, 1.0, 0.0)),
        line(13, p(-2.0, 1.0, 0.0), p(-2.0, -1.0, 0.0)),
        polyline(20, vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 5.0)]),
    ]);
    controller
        .session
        .set_tool_parameter(ToolParameter::SweepTwist, ToolValue::Number(90.0))
        .expect("sweepTwist");
    select(&mut controller, &[10, 11, 12, 13, 20]);
    let outcome = sweep(&mut controller);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.approx_twist"));
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(body.exact_brep().expect("exact").shells[0].faces.len(), 10);
}

#[test]
fn a_guide_maps_each_profile_vertex_and_is_labelled_approximate() {
    let (mut controller, _guard) = controller_with(vec![
        line(10, p(-2.0, -1.0, 0.0), p(2.0, -1.0, 0.0)),
        line(11, p(2.0, -1.0, 0.0), p(2.0, 1.0, 0.0)),
        line(12, p(2.0, 1.0, 0.0), p(-2.0, 1.0, 0.0)),
        line(13, p(-2.0, 1.0, 0.0), p(-2.0, -1.0, 0.0)),
        polyline(20, vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 5.0)]),
        polyline(
            30,
            vec![
                p(-4.0, -2.0, 0.0),
                p(4.0, -2.0, 0.0),
                p(4.0, 2.0, 0.0),
                p(-4.0, 2.0, 0.0),
            ],
        ),
    ]);
    select(&mut controller, &[10, 11, 12, 13, 20, 30]);
    let outcome = sweep(&mut controller);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.guide_mapped"));
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    let brep = body.exact_brep().expect("exact");
    assert_eq!(brep.shells[0].faces.len(), 10);
    let points: Vec<Point3> = brep.shells[0]
        .faces
        .iter()
        .flat_map(|face| &face.loops[0].edges)
        .flat_map(|edge| match edge {
            cad_domain::BrepCurve::Line { start, end } => vec![*start, *end],
            _ => Vec::new(),
        })
        .collect();
    assert!(points.iter().any(|point| {
        (point.x - 4.0).abs() < 1e-9 && (point.y + 2.0).abs() < 1e-9 && (point.z - 5.0).abs() < 1e-9
    }));
}

fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let u_dir = {
        let d = p(
            cycle[1].x - origin.x,
            cycle[1].y - origin.y,
            cycle[1].z - origin.z,
        );
        let len = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
        p(d.x / len, d.y / len, d.z / len)
    };
    let a = p(
        cycle[1].x - origin.x,
        cycle[1].y - origin.y,
        cycle[1].z - origin.z,
    );
    let b = p(
        cycle[2].x - origin.x,
        cycle[2].y - origin.y,
        cycle[2].z - origin.z,
    );
    let n = p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    );
    let len = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
    let normal = p(n.x / len, n.y / len, n.z / len);
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop {
            edges: (0..cycle.len())
                .map(|index| BrepCurve::Line {
                    start: cycle[index],
                    end: cycle[(index + 1) % cycle.len()],
                })
                .collect(),
        }],
        tolerance: None,
        domain: None,
    }
}

fn exact_box(id: u128) -> DbEntity {
    let corners = [
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 1.0, 0.0),
        p(0.0, 1.0, 0.0),
        p(0.0, 0.0, 1.0),
        p(1.0, 0.0, 1.0),
        p(1.0, 1.0, 1.0),
        p(0.0, 1.0, 1.0),
    ];
    let cycles: [&[usize]; 6] = [
        &[0, 3, 2, 1],
        &[4, 5, 6, 7],
        &[0, 1, 5, 4],
        &[1, 2, 6, 5],
        &[2, 3, 7, 6],
        &[3, 0, 4, 7],
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(face_id, cycle)| {
            let points: Vec<Point3> = cycle.iter().map(|&index| corners[index]).collect();
            plane_face(face_id as u32, &points)
        })
        .collect();
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(BrepData {
                shells: vec![BrepShell { id: 0, faces }],
                placement: None,
                tolerance: None,
                kernel_record: None,
            })),
            display: BodyDisplay {
                mesh: Mesh::default(),
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        draw_order: id as i64,
    }
}

fn face_ref(document: cad_domain::DocumentId, id: u128, key: &str) -> SelectionRef {
    SelectionRef {
        document,
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: key.into(),
            topology_revision: Revision(0),
        }),
    }
}

#[test]
fn a_planar_face_sub_element_is_the_kernel_sweep_profile() {
    let (mut controller, _guard) = controller_with(vec![
        exact_box(10),
        polyline(20, vec![p(0.5, 0.5, 1.0), p(0.5, 0.5, 6.0)]),
    ]);
    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs([
        face_ref(document, 10, "brep:face:0/1"),
        SelectionRef {
            document,
            entity: EntityId(20),
            instance: InstancePath::default(),
            sub_element: None,
        },
    ]);
    let outcome = sweep(&mut controller);
    assert_eq!(outcome.objects.len(), 1);
    let drawing = controller.drawing().expect("drawing");
    assert!(drawing.entity(EntityId(10)).is_some(), "source body stays");
    assert!(drawing.entity(EntityId(20)).is_some(), "path stays");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid" && entity.id != EntityId(10))
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(body.exact_brep().expect("exact").shells[0].faces.len(), 6);
}

#[test]
fn a_per_segment_twist_law_is_reported_by_name() {
    let (mut controller, _guard) = controller_with(vec![
        line(10, p(-2.0, -1.0, 0.0), p(2.0, -1.0, 0.0)),
        line(11, p(2.0, -1.0, 0.0), p(2.0, 1.0, 0.0)),
        line(12, p(2.0, 1.0, 0.0), p(-2.0, 1.0, 0.0)),
        line(13, p(-2.0, 1.0, 0.0), p(-2.0, -1.0, 0.0)),
        polyline(
            20,
            vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), p(3.0, 3.0, 1.0)],
        ),
    ]);
    controller
        .session
        .set_tool_parameter(ToolParameter::SweepTwist, ToolValue::Number(90.0))
        .expect("sweepTwist");
    controller
        .session
        .set_tool_parameter(ToolParameter::SweepTwistLaw, ToolValue::Number(1.0))
        .expect("sweepTwistLaw");
    select(&mut controller, &[10, 11, 12, 13, 20]);
    let outcome = sweep(&mut controller);
    let message = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sweep.approx_twist")
        .map(|diagnostic| diagnostic.message.clone())
        .expect("twist diagnostic");
    assert!(message.contains("per-segment"), "{message}");
    let drawing = controller.drawing().expect("drawing");
    assert!(drawing
        .entities()
        .any(|entity| entity.object.type_key == "AcDb3dSolid"));
}
