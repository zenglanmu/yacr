
/// A mesh cube `[min, max]³` (display-only, never an exact solid).
pub(super) fn cube(id: u128, min: f64, max: f64) -> DbEntity {
    let mut mesh = Mesh::default();
    for z in [min, max] {
        for y in [min, max] {
            for x in [min, max] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    ent(id, SemanticGeometry::Mesh(mesh), id as i64)
}

fn box_mesh(min: Point3, max: Point3) -> Mesh {
    let mut mesh = Mesh::default();
    for z in [min.z, max.z] {
        for y in [min.y, max.y] {
            for x in [min.x, max.x] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    mesh
}

/// An exact closed solid whose display cache covers the given world box.
pub(super) fn exact_body(id: u128, min: Point3, max: Point3) -> DbEntity {
    exact_body_with(
        id,
        min,
        max,
        BodyKind::Solid,
        BodyExact::Exact(Box::new(unit_box())),
    )
}

fn exact_body_with(
    id: u128,
    min: Point3,
    max: Point3,
    kind: BodyKind,
    exact: BodyExact,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind,
            exact,
            display: BodyDisplay {
                mesh: box_mesh(min, max),
                edges: Vec::new(),
                tolerance: Some(0.01),
                precision: Precision::Approximate {
                    error_bound: Some(0.01),
                },
                completeness: Completeness::Partial(vec!["test display cache".into()]),
            },
        })),
        id as i64,
    )
}

/// `[0,1]³`.
fn first_box(id: u128) -> DbEntity {
    exact_body(id, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0))
}
/// `[0.5,1.5]³`: overlaps `first_box` in the `[0.5,1]³` cube (volume 0.125).
fn overlap_box(id: u128) -> DbEntity {
    exact_body(id, p3(0.5, 0.5, 0.5), p3(1.5, 1.5, 1.5))
}
/// `[1,2]×[0,1]×[0,1]`: touches `first_box` on the `x = 1` face.
fn touch_box(id: u128) -> DbEntity {
    exact_body(id, p3(1.0, 0.0, 0.0), p3(2.0, 1.0, 1.0))
}
/// `[2,3]×[0,1]×[0,1]`: whose AABB is disjoint from `first_box`.
fn disjoint_box(id: u128) -> DbEntity {
    exact_body(id, p3(2.0, 0.0, 0.0), p3(3.0, 1.0, 1.0))
}

pub(super) fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

pub(super) fn select(session: &mut SessionState, ids: &[u128]) {
    let refs: Vec<SelectionRef> = ids
        .iter()
        .map(|id| SelectionRef {
            document: DocumentId(1),
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    session.selection.replace(refs);
}

pub(super) fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::InterferenceCheck,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

// ---- the fake modeler -----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Answer {
    /// Intersection succeeds and integrates to the known `[0.5,1]³` cube.
    Overlap,
    /// Intersection body integrates to zero enclosed volume (contact).
    ZeroVolume,
    /// The kernel reports the empty intersection (`solid.empty_result`).
    Empty,
    /// The kernel fails without an empty-result diagnostic.
    KernelFailed,
    /// The modeler cannot lift one operand.
    Unsupported,
    MassUnsupported,
    MassFailed,
    MassUnexpectedBody,
    MassNegative,
    MassNonFinite,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Call {
    Boolean(BooleanOp),
    Mass { density: f64 },
}

struct FakeInterferenceModeler {
    answer: Answer,
    calls: Arc<Mutex<Vec<Call>>>,
}

fn overlap_mass(density: f64) -> SolidMassProperties {
    SolidMassProperties {
        volume: 0.125,
        surface_area: 1.5,
        centroid: p3(0.75, 0.75, 0.75),
        inertia: Some([[0.0; 3]; 3]),
        density,
        accuracy: MassAccuracy::Requested { relative: 1e-6 },
    }
}

impl SolidModeler for FakeInterferenceModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-interference".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["booleans".into(), "mass_properties".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: true,
            mass_properties: true,
            chamfer: false,
            offset_face: false,
            extrude_profile: false,
            revolve_profile: false,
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
        let outcome = match request.operation {
            SolidOperation::Boolean { op, left, right } => {
                self.calls.lock().expect("call log").push(Call::Boolean(op));
                assert_eq!(
                    op,
                    BooleanOp::Intersect,
                    "the check asks for an intersection"
                );
                assert!(
                    !left.is_empty() && !right.is_empty(),
                    "both operands carry an exact B-rep"
                );
                match self.answer {
                    Answer::Empty => SolidOutcome::Failed {
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "solid.empty_result".into(),
                            message: "the intersect result is empty".into(),
                        }],
                    },
                    Answer::KernelFailed => SolidOutcome::Failed {
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "solid.kernel_failed".into(),
                            message: "the fake kernel failed".into(),
                        }],
                    },
                    Answer::Unsupported => SolidOutcome::Unsupported {
                        reason: SolidUnsupportedReason {
                            code: "solid.lift_requires_planar",
                            operation: request.operation.family(),
                            detail: "the fake kernel cannot lift a curved face".into(),
                        },
                    },
                    _ => SolidOutcome::Success(SolidProduct::Body {
                        brep: unit_box(),
                        diagnostics: Vec::new(),
                    }),
                }
            }
            SolidOperation::MassProperties { brep, density } => {
                self.calls
                    .lock()
                    .expect("call log")
                    .push(Call::Mass { density });
                assert_eq!(
                    brep,
                    &unit_box(),
                    "the mass properties measure the intersection body"
                );
                match self.answer {
                    Answer::MassUnsupported => SolidOutcome::Unsupported {
                        reason: SolidUnsupportedReason {
                            code: "solid.unsupported",
                            operation: request.operation.family(),
                            detail: "the fake kernel cannot integrate the result".into(),
                        },
                    },
                    Answer::MassFailed => SolidOutcome::Failed {
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "solid.kernel_failed".into(),
                            message: "the fake kernel produced no estimate".into(),
                        }],
                    },
                    Answer::MassUnexpectedBody => SolidOutcome::Success(SolidProduct::Body {
                        brep: unit_box(),
                        diagnostics: Vec::new(),
                    }),
                    Answer::MassNegative => {
                        SolidOutcome::Success(SolidProduct::Mass(SolidMassProperties {
                            volume: -0.125,
                            ..overlap_mass(density)
                        }))
                    }
                    Answer::MassNonFinite => {
                        SolidOutcome::Success(SolidProduct::Mass(SolidMassProperties {
                            volume: f64::NAN,
                            ..overlap_mass(density)
                        }))
                    }
                    Answer::ZeroVolume => {
                        SolidOutcome::Success(SolidProduct::Mass(SolidMassProperties {
                            volume: 0.0,
                            surface_area: 0.0,
                            ..overlap_mass(density)
                        }))
                    }
                    _ => SolidOutcome::Success(SolidProduct::Mass(overlap_mass(density))),
                }
            }
            other => panic!("INTERFERENCECHECK sent an unexpected operation {other:?}"),
        };
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}

pub(super) fn with_modeler(app: &mut Application, answer: Answer) -> Arc<Mutex<Vec<Call>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeInterferenceModeler {
        answer,
        calls: calls.clone(),
    })));
    calls
}

fn calls_for(answer: Answer, entities: Vec<DbEntity>) -> (CommandOutcome, Vec<Call>) {
    let (mut app, mut session) = app_with(entities);
    let calls = with_modeler(&mut app, answer);
    select(&mut session, &[10, 20]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("INTERFERENCECHECK");
    let log = calls.lock().expect("call log").clone();
    (outcome, log)
}

pub(super) fn candidate<'a>(outcome: &'a CommandOutcome, reason: &str) -> &'a Diagnostic {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| {
            diagnostic.code == "interference.candidate" && diagnostic.message.contains(reason)
        })
        .unwrap_or_else(|| {
            panic!(
                "expected a candidate with reason {reason}, got {:?}",
                outcome.diagnostics
            )
        })
}

// ---- AABB separation ------------------------------------------------------

#[test]
fn disjoint_mesh_aabbs_are_reported_as_proof_of_no_interference() {
    let (mut app, mut session) = app_with(vec![cube(10, 0.0, 1.0), cube(20, 2.0, 3.0)]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[10, 20]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("INTERFERENCECHECK");
    assert!(outcome.changes.is_none(), "the check writes nothing");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.none"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.candidate"));
    assert!(
        calls.lock().expect("call log").is_empty(),
        "AABB separation proves no interference without calling the kernel"
    );
}

#[test]
fn disjoint_exact_bodies_never_reach_the_modeler() {
    let (mut app, mut session) = app_with(vec![first_box(10), disjoint_box(20)]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[10, 20]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("INTERFERENCECHECK");
    assert!(outcome.changes.is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.none"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.candidate"));
    assert!(calls.lock().expect("call log").is_empty());
}

// ---- exact overlap / known volume ----------------------------------------

#[test]
fn overlapping_exact_solids_report_the_known_intersection_volume() {
    let (mut app, mut session) = app_with(vec![first_box(10), overlap_box(20)]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[10, 20]);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.can_undo(&DocumentId(1));
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("INTERFERENCECHECK");

    assert!(outcome.changes.is_none(), "the check writes nothing");
    assert!(
        outcome.measurement.is_none(),
        "no measurement record is invented"
    );
    assert!(outcome.point_report.is_none());
    assert_eq!(outcome.objects, vec![ObjectId(10), ObjectId(20)]);
    assert_eq!(undo_before, app.can_undo(&DocumentId(1)), "no undo entry");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before,
        "the revision does not move"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        2,
        "no temporary entity is inserted"
    );

    let bounds: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "interference.bounds")
        .collect();
    assert_eq!(bounds.len(), 2, "{bounds:?}");
    let volume = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.volume")
        .expect("the exact volume row");
    assert!(
        volume.message.contains("volume=0.125000"),
        "{}",
        volume.message
    );
    assert!(
        volume.message.contains("surface_area=1.500000"),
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
        "the accuracy is a requested estimate: {}",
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
    assert_eq!(
        calls.lock().expect("call log").as_slice(),
        &[
            Call::Boolean(BooleanOp::Intersect),
            Call::Mass { density: 1.0 }
        ],
        "one intersect then one mass-properties integration at density 1.0"
    );
}
