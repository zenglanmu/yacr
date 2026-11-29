#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) struct FakeMeshModeler {
    pub(crate) ops: Arc<Mutex<Vec<String>>>,
    /// Result to answer with; `None` means a successful closed cube.
    pub(crate) refusal: Option<&'static str>,
}
impl MeshModeler for FakeMeshModeler {
    fn registration(&self) -> cad_domain::Registration {
        cad_domain::Registration {
            type_key: "test.fake-mesh".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["AcDbSubDMesh".into()],
            capabilities: vec!["booleans".into(), "repair".into()],
        }
    }

    fn capabilities(&self) -> MeshModelerCapabilities {
        MeshModelerCapabilities::all()
    }

    fn execute(
        &self,
        request: &MeshRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<MeshResult> {
        let label = match request.operation {
            MeshOperation::Boolean { op, .. } => format!("boolean:{}", op.as_str()),
            MeshOperation::Repair { mode, .. } => format!("repair:{}", mode.as_str()),
        };
        self.ops.lock().expect("op log").push(label);
        if let Some(code) = self.refusal {
            return Ok(MeshResult {
                stamp: request.stamp.clone(),
                outcome: MeshOutcome::Unsupported {
                    reason: cad_kernel_adapter::MeshUnsupportedReason {
                        code,
                        operation: request.operation.family(),
                        detail: "the fake modeler refuses this input".into(),
                    },
                },
            });
        }
        let data = cube_mesh();
        let output = inspect_topology_welded(&data);
        let outcome = match request.operation {
            MeshOperation::Boolean { .. } => MeshOutcome::Success {
                mesh: data,
                topology: output,
                diagnostics: Vec::new(),
            },
            MeshOperation::Repair { mode, rule, .. } => MeshOutcome::Partial {
                mesh: data,
                repair: MeshRepair {
                    mode,
                    rule,
                    input: output,
                    output,
                    welded_vertices: 0,
                },
                diagnostics: Vec::new(),
            },
        };
        Ok(MeshResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}
pub(crate) fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
/// A closed outward-wound unit cube as neutral triangle data.
pub(crate) fn cube_data() -> MeshData {
    let v = vec![
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 1.0, 0.0),
        p(0.0, 1.0, 0.0),
        p(0.0, 0.0, 1.0),
        p(1.0, 0.0, 1.0),
        p(1.0, 1.0, 1.0),
        p(0.0, 1.0, 1.0),
    ];
    let t = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
    ];
    MeshData::from_parts(v, t)
}
pub(crate) fn cube_mesh() -> MeshData {
    cube_data()
}
pub(crate) fn domain_mesh() -> cad_domain::Mesh {
    let data = cube_data();
    cad_domain::Mesh {
        vertices: data.vertices,
        triangles: data.triangles,
        ..Default::default()
    }
}
pub(crate) fn mesh_entity(id: u128, order: i64) -> DbEntity {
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
        geometry: SemanticGeometry::Mesh(domain_mesh()),
        draw_order: order,
    }
}
pub(crate) fn exact_entity(id: u128, order: i64) -> DbEntity {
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
        geometry: SemanticGeometry::Body3d(Box::new(cad_domain::Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(super::super::solids::unit_box())),
            display: cad_domain::BodyDisplay {
                mesh: domain_mesh(),
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        draw_order: order,
    }
}
pub(crate) fn app_with_entities(
    entities: Vec<DbEntity>,
) -> (Application, SessionState, Vec<EntityId>) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let ids = entities.iter().map(|entity| entity.id).collect();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let drawing = b.finish().unwrap();
    let (mut app, session) = application_with_document();
    app.workspace.documents.insert(
        DocumentId(1),
        document_with(drawing, DocumentIdentity::Sha256([0u8; 32])),
    );
    (app, session, ids)
}
pub(crate) fn app_with_meshes(count: usize) -> (Application, SessionState, Vec<EntityId>) {
    let entities = (0..count)
        .map(|index| mesh_entity(index as u128 + 10, index as i64))
        .collect();
    app_with_entities(entities)
}
pub(crate) fn attach_modeler(
    app: &mut Application,
    refusal: Option<&'static str>,
) -> Arc<Mutex<Vec<String>>> {
    let ops = Arc::new(Mutex::new(Vec::new()));
    app.set_mesh_modeler(Some(Arc::new(FakeMeshModeler {
        ops: ops.clone(),
        refusal,
    })));
    ops
}
pub(crate) fn select(session: &mut SessionState, ids: &[EntityId]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: *id,
        instance: InstancePath::default(),
        sub_element: None,
    }));
}
pub(crate) fn invalid_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) => text,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
pub(crate) fn unsupported_text(error: CadError) -> String {
    match error {
        CadError::Unsupported(text) => text,
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count()
}
#[test]
pub(crate) fn union_of_two_meshes_starts_a_mesh_boolean_job() {
    let (mut app, mut session, ids) = app_with_meshes(2);
    let ops = attach_modeler(&mut app, None);
    select(&mut session, &ids);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Union),
        CommandPayload::None,
    )
    .expect("a mesh UNION must start a job");

    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "mesh.boolean_started"),
        "the outcome must name the mesh job: {:?}",
        outcome.diagnostics
    );
    assert_eq!(entity_count(&app), 2, "the command writes nothing itself");
    assert_eq!(revision(&app), Revision(0));
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map_or(0, |history| history.undo_depth()),
        0
    );

    // Poll the real worker: the fake modeler answers a closed cube.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        match app.poll_mesh_job_take() {
            MeshJobTake::Running => {
                assert!(
                    std::time::Instant::now() < deadline,
                    "the mesh job did not settle"
                );
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            MeshJobTake::Done { topology, .. } => {
                assert_eq!(topology.topology, MeshTopology::ClosedManifold);
                break;
            }
            other => panic!("the fake mesh job must succeed, got {other:?}",),
        }
    }
    assert_eq!(
        ops.lock().expect("op log").as_slice(),
        &["boolean:union".to_string()]
    );
}
#[test]
pub(crate) fn mixed_exact_and_mesh_operands_refuse_by_class() {
    let (mut app, mut session, _) =
        app_with_entities(vec![exact_entity(20, 0), mesh_entity(21, 1)]);
    attach_modeler(&mut app, None);
    select(&mut session, &[EntityId(20), EntityId(21)]);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Subtract),
        CommandPayload::None,
    )
    .expect_err("mixed operand classes must refuse");
    let text = invalid_text(error);
    assert!(
        text.contains("boolean.operand_class_mismatch"),
        "unexpected refusal: {text}"
    );
    assert_eq!(entity_count(&app), 2);
    assert_eq!(revision(&app), Revision(0));
}
#[test]
pub(crate) fn a_carrier_without_a_mesh_modeler_refuses_by_name() {
    let (mut app, mut session, ids) = app_with_meshes(2);
    select(&mut session, &ids);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Union),
        CommandPayload::None,
    )
    .expect_err("no mesh modeler means a named refusal");
    assert_eq!(unsupported_text(error), "unsupported-runtime: mesh-modeler");
    assert_eq!(revision(&app), Revision(0));
}
#[test]
pub(crate) fn an_open_mesh_refusal_is_reported_by_the_worker() {
    let (mut app, mut session, ids) = app_with_meshes(2);
    attach_modeler(&mut app, Some(codes::MESH_NOT_CLOSED));
    select(&mut session, &ids);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Union),
        CommandPayload::None,
    )
    .expect("the command starts the job; the kernel decides closure");

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        match app.poll_mesh_job_take() {
            MeshJobTake::Running => {
                assert!(std::time::Instant::now() < deadline);
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            MeshJobTake::Failed(CadError::Unsupported(text)) => {
                assert!(
                    text.contains(codes::MESH_NOT_CLOSED),
                    "the stable code must survive: {text}"
                );
                break;
            }
            other => panic!("expected a named failure, got {other:?}"),
        }
    }
    assert_eq!(entity_count(&app), 2, "a refusal writes nothing");
    assert_eq!(revision(&app), Revision(0));
}
#[test]
pub(crate) fn meshrepair_needs_exactly_one_mesh() {
    let (mut app, mut session, ids) = app_with_meshes(2);
    attach_modeler(&mut app, None);
    select(&mut session, &ids);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MeshRepair),
        CommandPayload::None,
    )
    .expect_err("two meshes are not one repair operand");
    assert!(invalid_text(error).contains("meshrepair.needs_one"));

    select(&mut session, &ids[..1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MeshRepair),
        CommandPayload::None,
    )
    .expect("one mesh starts the repair job");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.repair_started"));
}
#[test]
pub(crate) fn meshrepair_refuses_a_non_mesh_row() {
    let (mut app, mut session, _) = app_with_entities(vec![exact_entity(30, 0)]);
    attach_modeler(&mut app, None);
    select(&mut session, &[EntityId(30)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MeshRebuild),
        CommandPayload::None,
    )
    .expect_err("an exact body is not a mesh");
    assert!(invalid_text(error).contains("meshrepair.not_mesh"));
    assert_eq!(revision(&app), Revision(0));
}
