#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const BODY_A: u128 = 900;
pub(crate) const BODY_B: u128 = 901;
pub(crate) const CIRCLE_A: u128 = 902;

// ---- the fake modeler -----------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    Mass,
    Unsupported,
    Failed,
    /// The kernel integrated a reflected/inside-out body: negative volume.
    NegativeVolume,
}
pub(crate) struct FakeMassModeler {
    /// Answers by call index; the last one repeats.
    answers: Vec<Answer>,
    calls: Arc<Mutex<usize>>,
    density: Arc<Mutex<Option<f64>>>,
}
impl SolidModeler for FakeMassModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-mass".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["mass_properties".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: false,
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
        let SolidOperation::MassProperties { density, .. } = request.operation else {
            panic!("MASSPROP must send a MassProperties operation");
        };
        let index = {
            let mut calls = self.calls.lock().expect("call log");
            let index = *calls;
            *calls += 1;
            index
        };
        *self.density.lock().expect("density log") = Some(density);
        let answer = *self
            .answers
            .get(index)
            .unwrap_or_else(|| self.answers.last().expect("at least one answer"));
        let outcome = match answer {
            Answer::Mass => SolidOutcome::Success(SolidProduct::Mass(unit_box_mass())),
            Answer::NegativeVolume => {
                SolidOutcome::Success(SolidProduct::Mass(negative_volume_mass()))
            }
            Answer::Unsupported => SolidOutcome::Unsupported {
                reason: SolidUnsupportedReason {
                    code: "solid.lift_requires_planar",
                    operation: request.operation.family(),
                    detail: "the fake kernel cannot lift a curved face".into(),
                },
            },
            Answer::Failed => SolidOutcome::Failed {
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "solid.kernel_failed".into(),
                    message: "the fake kernel produced no estimate".into(),
                }],
            },
        };
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}
/// A reflected/inside-out body: the kernel reports a negative enclosed volume.
pub(crate) fn negative_volume_mass() -> SolidMassProperties {
    SolidMassProperties {
        volume: -1.0,
        ..unit_box_mass()
    }
}
/// Mass of the fixture unit cube at density 1: `I = m/12 (b² + c²) = 1/6`.
pub(crate) fn unit_box_mass() -> SolidMassProperties {
    SolidMassProperties {
        volume: 1.0,
        surface_area: 6.0,
        centroid: p(0.5, 0.5, 0.5),
        inertia: Some([
            [1.0 / 6.0, 0.0, 0.0],
            [0.0, 1.0 / 6.0, 0.0],
            [0.0, 0.0, 1.0 / 6.0],
        ]),
        density: 1.0,
        accuracy: MassAccuracy::Requested { relative: 1e-6 },
    }
}

// ---- fixtures -------------------------------------------------------------
/// A display mesh the command must **never** integrate: a unit tetrahedron.
pub(crate) fn display_mesh() -> Mesh {
    Mesh {
        vertices: vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(0.0, 1.0, 0.0),
            p(0.0, 0.0, 1.0),
        ],
        triangles: vec![[0, 1, 2], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }
}
pub(crate) fn body_entity(id: u128, kind: BodyKind, exact: BodyExact) -> DbEntity {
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
            kind,
            exact,
            display: BodyDisplay {
                mesh: display_mesh(),
                edges: Vec::new(),
                tolerance: Some(0.01),
                precision: Precision::Approximate {
                    error_bound: Some(0.01),
                },
                completeness: Completeness::Partial(vec!["test display cache".into()]),
            },
        })),
        draw_order: id as i64,
    }
}
pub(crate) fn exact_box(id: u128) -> DbEntity {
    body_entity(id, BodyKind::Solid, BodyExact::Exact(Box::new(unit_box())))
}
pub(crate) fn circle_entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: p(0.0, 0.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
            radius: 2.0,
        },
        draw_order: id as i64,
    }
}
pub(crate) fn face(key: &str) -> SubElementId {
    SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    }
}
pub(crate) fn body_ref(id: u128, sub_element: Option<SubElementId>) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element,
    }
}
pub(crate) fn app_with_bodies(bodies: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for body in bodies {
        builder.insert_entity(body).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}
pub(crate) fn with_modeler(
    app: &mut Application,
    answer: Answer,
) -> (Arc<Mutex<usize>>, Arc<Mutex<Option<f64>>>) {
    with_modeler_sequence(app, vec![answer])
}
pub(crate) fn with_modeler_sequence(
    app: &mut Application,
    answers: Vec<Answer>,
) -> (Arc<Mutex<usize>>, Arc<Mutex<Option<f64>>>) {
    let calls = Arc::new(Mutex::new(0));
    let density = Arc::new(Mutex::new(None));
    app.set_solid_modeler(Some(Arc::new(FakeMassModeler {
        answers,
        calls: calls.clone(),
        density: density.clone(),
    })));
    (calls, density)
}
/// A modeler whose `Boolean` operation blocks until `release` is set. It lets a
/// test hold the kernel slot (a real background boolean) without a real kernel.
pub(crate) struct BlockingBooleanModeler {
    pub(crate) release: Arc<AtomicBool>,
}
impl SolidModeler for BlockingBooleanModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.blocking-boolean".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: true,
            mass_properties: false,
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
        assert!(
            matches!(request.operation, SolidOperation::Boolean { .. }),
            "the busy fixture only answers a boolean"
        );
        while !self.release.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}
pub(crate) fn select_refs(
    app: &mut Application,
    session: &mut SessionState,
    refs: Vec<SelectionRef>,
) {
    app.execute(
        session,
        command(CommandId::Select, CommandPayload::Selection(refs)),
    )
    .expect("select");
}
pub(crate) fn select_bodies(app: &mut Application, session: &mut SessionState, ids: &[u128]) {
    select_refs(
        app,
        session,
        ids.iter().map(|id| body_ref(*id, None)).collect(),
    );
}
pub(crate) fn massprop(
    app: &mut Application,
    session: &mut SessionState,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(CommandId::MassProp, CommandPayload::None))
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn unsupported_text(error: CadError) -> String {
    match error {
        CadError::Unsupported(text) => text,
        other => panic!("expected Unsupported, got {other:?}"),
    }
}

// ---- contracts ------------------------------------------------------------
#[test]
pub(crate) fn massprop_measures_an_exact_unit_box_body_through_the_modeler() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let (calls, density) = with_modeler(&mut app, Answer::Mass);
    let before = revision(&app);
    select_bodies(&mut app, &mut session, &[BODY_A]);
    let outcome = massprop(&mut app, &mut session).expect("an exact solid is measurable");

    assert_eq!(*calls.lock().unwrap(), 1, "one integration per body");
    assert_eq!(
        *density.lock().unwrap(),
        Some(1.0),
        "AutoCAD's unitless default density"
    );
    let row = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "massprop.object")
        .expect("one massprop.object row");
    assert_eq!(row.object, Some(ObjectId(BODY_A)));
    let text = &row.message;
    assert!(text.contains("volume=1.000000"), "{text}");
    assert!(text.contains("surface_area=6.000000"), "{text}");
    assert!(
        text.contains("centroid=(0.500000, 0.500000, 0.500000)"),
        "{text}"
    );
    assert!(
        text.contains("Ixx=0.166667 Iyy=0.166667 Izz=0.166667"),
        "{text}"
    );
    assert!(
        text.contains("Iyz=0.000000 Izx=0.000000 Ixy=0.000000"),
        "{text}"
    );
    assert!(
        text.contains("estimated at requested relative accuracy 1e-6, not a proved bound"),
        "{text}"
    );
    assert!(
        !text.contains("analytic"),
        "the estimate is never called analytic: {text}"
    );
    // The row names the stored class and layer, like the 2D object lines.
    assert!(text.contains("3D solid AcDb3dSolid, layer 0"), "{text}");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before, "a read never bumps the revision");
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn a_carrier_without_a_modeler_refuses_a_body_by_name() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let before = revision(&app);
    select_bodies(&mut app, &mut session, &[BODY_A]);
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("no kernel"));
    assert!(
        text.starts_with("massprop.body_modeler_unavailable:"),
        "{text}"
    );
    assert!(
        text.contains("no exact B-rep kernel in this carrier"),
        "{text}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn an_unsupported_lift_reports_the_modeler_reason() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let (calls, _) = with_modeler(&mut app, Answer::Unsupported);
    select_bodies(&mut app, &mut session, &[BODY_A]);
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("curved body"));
    assert!(text.starts_with("massprop.body_not_liftable:"), "{text}");
    assert!(text.contains("solid.lift_requires_planar"), "{text}");
    assert!(
        text.contains("the fake kernel cannot lift a curved face"),
        "{text}"
    );
    assert_eq!(*calls.lock().unwrap(), 1);
}
#[test]
pub(crate) fn a_kernel_failure_reports_the_first_diagnostic() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    with_modeler(&mut app, Answer::Failed);
    select_bodies(&mut app, &mut session, &[BODY_A]);
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("kernel failed"));
    assert!(text.starts_with("massprop.body_kernel_failed:"), "{text}");
    assert!(
        text.contains("the fake kernel produced no estimate"),
        "{text}"
    );
}
