//! Fixtures for the round-8 steel modifiers (`CORNERCUT` / `COPE`): the real
//! `BEAM`/`BRACE` member fixture, the recording Boolean fake modeler, cutter
//! geometry assertions and shared refusal helpers.

#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const WIDTH: f64 = 0.2;
pub(crate) const HEIGHT: f64 = 0.4;
/// Same margin `steel_modifiers` uses for a 0.2 x 0.4 section:
/// `max(0.05, 5% of the larger half-section)`.
pub(crate) const MARGIN: f64 = 0.05;
pub(crate) const LENGTH: f64 = 6.0;

// ---- vector helpers ---------------------------------------------------------

pub(crate) fn add_point(a: Point3, b: Point3) -> Point3 {
    p(a.x + b.x, a.y + b.y, a.z + b.z)
}

pub(crate) fn sub_point(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

pub(crate) fn scale_point(v: Point3, factor: f64) -> Point3 {
    p(v.x * factor, v.y * factor, v.z * factor)
}

pub(crate) fn dot_point(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

pub(crate) fn cross_point(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

pub(crate) fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{what}: expected {expected}, got {actual}"
    );
}

// ---- fake Boolean modeler ---------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BooleanCall {
    pub(crate) op: BooleanOp,
    pub(crate) left: BrepData,
    pub(crate) right: BrepData,
}

/// Records each Boolean request and answers with `result`; any non-Boolean
/// request is a test failure (the commands build their cutter directly).
pub(crate) struct FakeSteelModeler {
    pub(crate) calls: Arc<Mutex<Vec<BooleanCall>>>,
    pub(crate) result: BrepData,
}

impl SolidModeler for FakeSteelModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-steel-boolean".into(),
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
        let SolidOperation::Boolean { op, left, right } = request.operation else {
            panic!("CORNERCUT/COPE must send exactly one Boolean operation");
        };
        self.calls.lock().unwrap().push(BooleanCall {
            op,
            left: left.clone(),
            right: right.clone(),
        });
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: self.result.clone(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

pub(crate) fn with_boolean_modeler(
    app: &mut Application,
    result: BrepData,
) -> Arc<Mutex<Vec<BooleanCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeSteelModeler {
        calls: calls.clone(),
        result,
    })));
    calls
}

/// A distinct closed box `[10, 11] x [20, 21] x [30, 31]` returned by the
/// Boolean modeler, so the replaced body is visibly not the member's original
/// `unit_box` fixture.
pub(crate) fn result_box() -> BrepData {
    let corners = [
        p(10.0, 20.0, 30.0),
        p(11.0, 20.0, 30.0),
        p(11.0, 21.0, 30.0),
        p(10.0, 21.0, 30.0),
        p(10.0, 20.0, 31.0),
        p(11.0, 20.0, 31.0),
        p(11.0, 21.0, 31.0),
        p(10.0, 21.0, 31.0),
    ];
    let cycles: [[usize; 4]; 6] = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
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

/// A modeler that answers the one Boolean subtract with mass properties instead
/// of a body (`<marker>.unexpected_mass` refusal fixture).
pub(crate) struct FakeMassModeler;

impl SolidModeler for FakeMassModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-steel-mass".into(),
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
            matches!(
                request.operation,
                SolidOperation::Boolean {
                    op: BooleanOp::Subtract,
                    ..
                }
            ),
            "the steel modifiers send exactly one Boolean subtract"
        );
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Mass(SolidMassProperties {
                volume: 1.0,
                surface_area: 6.0,
                centroid: p(0.0, 0.0, 0.0),
                inertia: None,
                density: 1.0,
                accuracy: MassAccuracy::Requested { relative: 1e-6 },
            })),
        })
    }
}

/// A modeler that holds the background boolean slot until `release`.
pub(crate) struct BlockingBooleanModeler {
    pub(crate) release: Arc<AtomicBool>,
}

impl SolidModeler for BlockingBooleanModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.blocking-steel-boolean".into(),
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
        assert!(matches!(request.operation, SolidOperation::Boolean { .. }));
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

pub(crate) fn start_blocking_boolean(
    app: &mut Application,
    release: Arc<AtomicBool>,
    id: EntityId,
) {
    let operands: Vec<crate::tasks::SolidBooleanOperand> = {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let entity = drawing.entity(id).expect("member row").clone();
        vec![crate::tasks::SolidBooleanOperand {
            id: entity.id,
            revision: entity.object.revision,
            brep: unit_box(),
            snapshot: entity,
        }]
    };
    let plan = crate::tasks::SolidBooleanPlan {
        document: DocumentId(1),
        op: BooleanOp::Union,
        layer: LayerId(0),
        space: SpaceId::Model,
        draw_order: 0,
        operands,
    };
    app.start_solid_boolean(plan, Arc::new(BlockingBooleanModeler { release }))
        .expect("start a blocking boolean");
}

// ---- member fixtures --------------------------------------------------------

pub(crate) fn ref_of(entity: EntityId) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }
}

pub(crate) fn select(session: &mut SessionState, refs: Vec<SelectionRef>) {
    session.selection = SelectionSet::from_refs(refs);
}

pub(crate) fn cornercut_payload(end: &str, leg: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::CornerCut(CornerCutInput {
        end: end.to_string(),
        leg,
    }))
}

pub(crate) fn cope_payload(end: &str, depth: f64, length: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Cope(CopeInput {
        end: end.to_string(),
        depth,
        length,
    }))
}

pub(crate) fn member_brep(app: &Application, id: EntityId) -> BrepData {
    let entity = drawing(app).entity(id).expect("member row");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("member {id:?} is not a body");
    };
    body.exact_brep().expect("exact brep").clone()
}

pub(crate) fn member_element(app: &Application, id: EntityId) -> BimElement {
    drawing(app)
        .bim_element(id)
        .expect("member identity")
        .clone()
}

pub(crate) fn create_member(
    app: &mut Application,
    session: &mut SessionState,
    kind: CommandId,
    start: Point3,
    end: Point3,
    name: &str,
) -> EntityId {
    let _extrude_calls = with_modeler(app);
    let input = MemberInput {
        start,
        end,
        width: WIDTH,
        height: HEIGHT,
        name: Some(name.to_string()),
    };
    let payload = match kind {
        CommandId::Beam => CommandPayload::Architecture(ArchCommand::Beam(input)),
        CommandId::Brace => CommandPayload::Architecture(ArchCommand::Brace(input)),
        other => panic!("unexpected member kind {other:?}"),
    };
    let outcome = execute(app, session, kind, payload).expect("member");
    EntityId(outcome.objects[0].0)
}

/// Create a member with the extrude fake, select it, and install the Boolean
/// fake modeler returning `result_box()`.
pub(crate) fn member_fixture(
    kind: CommandId,
    start: Point3,
    end: Point3,
    name: &str,
) -> (
    Application,
    SessionState,
    EntityId,
    Arc<Mutex<Vec<BooleanCall>>>,
) {
    let (mut app, mut session) = app_with(Vec::new());
    let id = create_member(&mut app, &mut session, kind, start, end, name);
    let calls = with_boolean_modeler(&mut app, result_box());
    select(&mut session, vec![ref_of(id)]);
    (app, session, id, calls)
}

/// Assert a refusal changes nothing: revision, entity rows, BIM rows, undo
/// depth, and the modeler call log.
pub(crate) fn assert_steel_refusal(
    app: &mut Application,
    session: &mut SessionState,
    calls: &Arc<Mutex<Vec<BooleanCall>>>,
    command: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let before_entities: Vec<DbEntity> = drawing(app).entities().cloned().collect();
    let before_bim = drawing(app).bim_elements().clone();
    assert_refusal(app, session, command, payload, marker);
    let after_entities: Vec<DbEntity> = drawing(app).entities().cloned().collect();
    assert_eq!(
        after_entities, before_entities,
        "refusal leaves entity rows"
    );
    assert_eq!(
        drawing(app).bim_elements(),
        &before_bim,
        "refusal leaves BIM rows"
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "a refused command never calls the modeler"
    );
}

// ---- cutter geometry assertions --------------------------------------------

pub(crate) fn cutter_points(brep: &BrepData) -> Vec<Point3> {
    let mut points = Vec::new();
    for shell in &brep.shells {
        for face in &shell.faces {
            for loop_ in &face.loops {
                for curve in &loop_.edges {
                    if let BrepCurve::Line { start, end } = curve {
                        points.push(*start);
                        points.push(*end);
                    }
                }
            }
        }
    }
    points
}

pub(crate) fn unique_points(brep: &BrepData) -> Vec<Point3> {
    let mut unique: Vec<Point3> = Vec::new();
    for point in cutter_points(brep) {
        if !unique.iter().any(|existing| {
            let delta = sub_point(*existing, point);
            dot_point(delta, delta) < 1e-18
        }) {
            unique.push(point);
        }
    }
    unique
}

pub(crate) fn assert_has_points(brep: &BrepData, expected: &[Point3]) {
    let points = unique_points(brep);
    for target in expected {
        let found = points.iter().any(|point| {
            let delta = sub_point(*point, *target);
            dot_point(delta, delta) < 1e-18
        });
        assert!(
            found,
            "missing cutter corner ({}, {}, {})",
            target.x, target.y, target.z
        );
    }
}

pub(crate) fn assert_bounds(brep: &BrepData, expected_min: Point3, expected_max: Point3) {
    let (min, max) = brep_bounds(brep).expect("cutter bounds");
    assert_near(min.x, expected_min.x, "cutter min x");
    assert_near(min.y, expected_min.y, "cutter min y");
    assert_near(min.z, expected_min.z, "cutter min z");
    assert_near(max.x, expected_max.x, "cutter max x");
    assert_near(max.y, expected_max.y, "cutter max y");
    assert_near(max.z, expected_max.z, "cutter max z");
}

/// Every face is planar, and its normal points away from the prism centroid
/// (the cutter is a convex closed prism).
pub(crate) fn assert_outward_planar_prism(brep: &BrepData, expected_faces: usize) {
    assert_eq!(brep.face_count(), expected_faces, "cutter face count");
    let points = unique_points(brep);
    assert!(!points.is_empty(), "the cutter has corners");
    let mut centroid = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for point in &points {
        centroid = add_point(centroid, *point);
    }
    centroid = scale_point(centroid, 1.0 / points.len() as f64);
    for shell in &brep.shells {
        for face in &shell.faces {
            let BrepSurface::Plane { normal, .. } = &face.surface else {
                panic!("the cutter must have planar faces only");
            };
            let mut face_points = Vec::new();
            for loop_ in &face.loops {
                for curve in &loop_.edges {
                    let BrepCurve::Line { start, .. } = curve else {
                        panic!("the cutter must have straight edges only");
                    };
                    face_points.push(*start);
                }
            }
            let mut face_center = Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            };
            for point in &face_points {
                face_center = add_point(face_center, *point);
            }
            face_center = scale_point(face_center, 1.0 / face_points.len() as f64);
            assert!(
                dot_point(*normal, sub_point(face_center, centroid)) > 1e-9,
                "every cutter face normal must point away from the prism centre"
            );
        }
    }
}

// ---- BIM refusal fixtures ---------------------------------------------------

/// Overwrite the selected member's BIM category (refusal fixtures only).
pub(crate) fn set_category(app: &mut Application, id: EntityId, category: &str) {
    let drawing = Arc::make_mut(
        &mut app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document")
            .drawing,
    );
    let before = drawing.bim_element(id).expect("element").clone();
    let mut after = before.clone();
    after.category = Some(category.to_string());
    drawing
        .apply_bim_patches(
            "fixture",
            crate::app_drawing::next_transaction_id(),
            &[BimPatch {
                id,
                before: Some(before),
                after: Some(after),
            }],
        )
        .expect("fixture bim patch");
}

/// Drop the `Identity Data` Start/End coordinates (refusal fixture only).
pub(crate) fn strip_start_end(app: &mut Application, id: EntityId) {
    let drawing = Arc::make_mut(
        &mut app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document")
            .drawing,
    );
    let before = drawing.bim_element(id).expect("element").clone();
    let mut after = before.clone();
    for set in &mut after.psets {
        if set.name == "Identity Data" {
            set.properties.retain(|property| {
                !matches!(
                    property.name.as_str(),
                    "StartX" | "StartY" | "StartZ" | "EndX" | "EndY" | "EndZ"
                )
            });
        }
    }
    drawing
        .apply_bim_patches(
            "fixture",
            crate::app_drawing::next_transaction_id(),
            &[BimPatch {
                id,
                before: Some(before),
                after: Some(after),
            }],
        )
        .expect("fixture bim patch");
}
