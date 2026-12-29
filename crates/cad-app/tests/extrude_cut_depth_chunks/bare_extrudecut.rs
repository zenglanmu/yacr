use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell,
    BrepSurface, CadError, CadResult, Completeness, DatabaseId, EntityId, InstancePath, LayerId,
    Mesh, ObjectId, Point3, Precision, Registration, Revision, SelectionRef, SemanticGeometry,
    SpaceId,
};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};

const LINE_A: u128 = 940;
const LINE_B: u128 = 941;
const LINE_C: u128 = 942;
const LINE_D: u128 = 943;
const TARGET: u128 = 950;
const TARGET_TOP: f64 = 10.0;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn vsub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn vcross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn vlen(v: Point3) -> f64 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}

fn unit(v: Point3) -> Point3 {
    let length = vlen(v);
    if length > 1e-12 {
        p(v.x / length, v.y / length, v.z / length)
    } else {
        p(0.0, 0.0, 0.0)
    }
}

fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let u_dir = cycle
        .iter()
        .map(|corner| unit(vsub(*corner, origin)))
        .find(|direction| vlen(*direction) > 0.0)
        .unwrap_or(p(1.0, 0.0, 0.0));
    let normal = unit(vcross(vsub(cycle[1], origin), vsub(cycle[2], origin)));
    let edges = (0..cycle.len())
        .map(|i| BrepCurve::Line {
            start: cycle[i],
            end: cycle[(i + 1) % cycle.len()],
        })
        .collect();
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        tolerance: None,
        domain: None,
    }
}

/// A closed planar box `[0,2] × [0,3] × [0,z_top]`.
fn box_brep(z_top: f64) -> BrepData {
    let corners = [
        p(0.0, 0.0, 0.0),
        p(2.0, 0.0, 0.0),
        p(2.0, 3.0, 0.0),
        p(0.0, 3.0, 0.0),
        p(0.0, 0.0, z_top),
        p(2.0, 0.0, z_top),
        p(2.0, 3.0, z_top),
        p(0.0, 3.0, z_top),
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
        .map(|(id, cycle)| {
            let points: Vec<Point3> = cycle.iter().map(|&index| corners[index]).collect();
            plane_face(id as u32, &points)
        })
        .collect();
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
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

/// A 2 × 3 rectangle at `z`, as four LINE rows.
fn rectangle(z: f64) -> Vec<DbEntity> {
    vec![
        line(LINE_A, p(0.0, 0.0, z), p(2.0, 0.0, z)),
        line(LINE_B, p(2.0, 0.0, z), p(2.0, 3.0, z)),
        line(LINE_C, p(2.0, 3.0, z), p(0.0, 3.0, z)),
        line(LINE_D, p(0.0, 3.0, z), p(0.0, 0.0, z)),
    ]
}

fn target_entity() -> DbEntity {
    let brep = box_brep(TARGET_TOP);
    let vertices = vec![
        p(0.0, 0.0, 0.0),
        p(2.0, 0.0, 0.0),
        p(2.0, 3.0, 0.0),
        p(0.0, 3.0, 0.0),
        p(0.0, 0.0, TARGET_TOP),
        p(2.0, 0.0, TARGET_TOP),
        p(2.0, 3.0, TARGET_TOP),
        p(0.0, 3.0, TARGET_TOP),
    ];
    DbEntity {
        object: DbObject {
            id: ObjectId(TARGET),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(TARGET),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(brep)),
            display: BodyDisplay {
                mesh: Mesh {
                    vertices,
                    triangles: Vec::new(),
                    normals: Vec::new(),
                    face_sources: Vec::new(),
                    colors: Vec::new(),
                    uvs: Vec::new(),
                    texture: None,
                    pbr: None,
                },
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        draw_order: TARGET as i64,
    }
}

fn database(profile_z: f64) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for entity in rectangle(profile_z) {
        builder.insert_entity(entity).expect("profile line");
    }
    builder.insert_entity(target_entity()).expect("target body");
    builder.finish().expect("database")
}

#[derive(Debug, Clone, PartialEq)]
enum CutCall {
    Extrude {
        curves: usize,
        direction: Point3,
        distance: f64,
        profile: Vec<BrepCurve>,
    },
    Subtract,
}

struct FakeCutModeler {
    calls: Arc<Mutex<Vec<CutCall>>>,
}

impl SolidModeler for FakeCutModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-extrude-cut-depth".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into(), "booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: true,
            revolve_profile: true,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        let call = match request.operation {
            SolidOperation::ExtrudeProfile {
                profile,
                direction,
                distance,
            } => CutCall::Extrude {
                curves: profile.len(),
                direction,
                distance,
                profile: profile.to_vec(),
            },
            SolidOperation::Boolean { op, .. } => {
                assert_eq!(op, BooleanOp::Subtract, "EXTRUDECUT must subtract");
                CutCall::Subtract
            }
            ref other => panic!("EXTRUDECUT sent an unexpected operation: {other:?}"),
        };
        self.calls.lock().unwrap().push(call);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: box_brep(1.0),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn fixture(profile_z: f64) -> (HostController, Arc<Mutex<Vec<CutCall>>>) {
    let mut controller =
        HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database(profile_z));
    let calls = Arc::new(Mutex::new(Vec::new()));
    controller
        .application
        .set_solid_modeler(Some(Arc::new(FakeCutModeler {
            calls: calls.clone(),
        })));
    (controller, calls)
}

fn ref_of(controller: &HostController, entity: u128) -> SelectionRef {
    SelectionRef {
        document: controller.document_id,
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select(controller: &mut HostController, entities: &[u128]) {
    let refs: Vec<SelectionRef> = entities
        .iter()
        .map(|&entity| ref_of(controller, entity))
        .collect();
    controller.session.selection = SelectionSet::from_refs(refs);
}

fn dispatch(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id,
            document,
            viewport,
            payload,
        },
    )
}

fn extrudecut(
    controller: &mut HostController,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    dispatch(
        controller,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        payload,
    )
}

fn revision(controller: &HostController) -> Revision {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .revision()
}

fn undo_depth(controller: &HostController) -> usize {
    let document = controller.document_id;
    controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn stored_entity(controller: &HostController) -> DbEntity {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(EntityId(TARGET))
        .cloned()
        .expect("the target row exists")
}

fn line_heights(profile: &[BrepCurve]) -> Vec<f64> {
    profile
        .iter()
        .map(|curve| match curve {
            BrepCurve::Line { start, end } => {
                assert!(
                    (start.z - end.z).abs() < 1e-9,
                    "profile line is not XY-parallel: {start:?} -> {end:?}"
                );
                start.z
            }
            other => panic!("expected a straight profile curve, got {other:?}"),
        })
        .collect()
}

fn refusal(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

#[test]
fn bare_extrudecut_keeps_the_through_all_cut() {
    let (mut controller, calls) = fixture(0.0);
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    let before = revision(&controller);
    let outcome = extrudecut(&mut controller, CommandPayload::None).expect("through-all cut");
    assert_eq!(revision(&controller).0, before.0 + 1, "one revision");
    assert_eq!(undo_depth(&controller), 1, "one undo entry");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 2, "one extrude then one subtract");
    let CutCall::Extrude {
        curves,
        direction,
        distance,
        profile,
    } = &calls[0]
    else {
        panic!("the first call must be the extrusion");
    };
    assert_eq!(*curves, 4);
    assert!((direction.z - 1.0).abs() < 1e-9, "the target is above z=0");
    // Target z in [0,10]: reach 10 + margin max(10 * 0.25, 1) = 12.5.
    assert!((*distance - 12.5).abs() < 1e-9, "through-all {distance}");
    assert!(
        line_heights(profile).iter().all(|z| z.abs() < 1e-9),
        "through-all must not shift the profile"
    );
    assert_eq!(calls[1], CutCall::Subtract);
    assert_eq!(controller.session.feature_history.len(), 1);
    let row = &controller.session.feature_history[0];
    assert_eq!(row.operation, cad_db::FeatureOperation::BooleanSubtract);
    assert_eq!(
        row.value, None,
        "through-all has no user depth; the rebuild recomputes its reach"
    );
    assert!(!row.symmetric);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "extrudecut.applied"));
}

#[test]
fn blind_depth_extends_only_the_requested_distance_toward_the_target() {
    for (depth, expected) in [(5.0, 5.0), (2.5, 2.5), (10.0, 10.0), (20.0, 20.0)] {
        let (mut controller, calls) = fixture(0.0);
        select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
        let outcome = extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(depth))
            .expect("the blind cut runs");
        assert_eq!(undo_depth(&controller), 1, "one undo entry");
        let calls = calls.lock().unwrap().clone();
        assert_eq!(calls.len(), 2, "one extrude then one subtract");
        let CutCall::Extrude {
            curves,
            direction,
            distance,
            profile,
        } = &calls[0]
        else {
            panic!("the first call must be the extrusion");
        };
        assert_eq!(*curves, 4);
        assert!(
            (direction.z - 1.0).abs() < 1e-9,
            "the target centroid is above the z=0 profile"
        );
        assert!(
            (*distance - expected).abs() < 1e-9,
            "blind depth {depth} must be used verbatim, got {distance}"
        );
        assert!(
            line_heights(profile).iter().all(|z| z.abs() < 1e-9),
            "a blind cut starts on the profile plane; it must not shift the profile"
        );
        assert_eq!(calls[1], CutCall::Subtract);
        assert_eq!(controller.session.feature_history.len(), 1);
        let row = &controller.session.feature_history[0];
        assert_eq!(row.operation, cad_db::FeatureOperation::BooleanSubtract);
        assert_eq!(row.value, Some(depth));
        assert!(!row.symmetric, "a blind cut is one-sided");
        assert!(outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrudecut.applied"
                && diagnostic.message.contains("blind depth")));
    }
    // Relative to the same 10-thick target: the 5-deep blind cut stops halfway,
    // the 10-deep cut reaches the far side, and the through-all cutter uses
    // reach 10 plus its 2.5 margin.
    let (mut through, calls) = fixture(0.0);
    select(&mut through, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    extrudecut(&mut through, CommandPayload::None).expect("through-all");
    let calls = calls.lock().unwrap().clone();
    let CutCall::Extrude { distance, .. } = &calls[0] else {
        panic!("the first call must be the extrusion");
    };
    assert!(
        TARGET_TOP < *distance,
        "the through-all cutter must reach past the 10-thick target: {distance}"
    );
}
