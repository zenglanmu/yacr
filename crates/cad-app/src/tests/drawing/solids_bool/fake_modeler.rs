#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) struct FakeModeler {
    ops: Arc<Mutex<Vec<BooleanOp>>>,
}
impl SolidModeler for FakeModeler {
    fn registration(&self) -> cad_domain::Registration {
        cad_domain::Registration {
            type_key: "test.fake-solid".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::all(),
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
        let outcome = match request.operation {
            SolidOperation::Primitive { .. } => SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
            SolidOperation::Boolean { op, .. } => {
                self.ops.lock().expect("op log").push(op);
                SolidOutcome::Success(SolidProduct::Body {
                    brep: unit_box(),
                    diagnostics: Vec::new(),
                })
            }
            other => panic!("a boolean command must not send {other:?}"),
        };
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}
pub(crate) fn app_with_modeler() -> (Application, SessionState, Arc<Mutex<Vec<BooleanOp>>>) {
    let (mut app, session) = application_with_document();
    let ops = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeModeler { ops: ops.clone() })));
    (app, session, ops)
}
pub(crate) fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map_or(0, |h| h.undo_depth())
}
/// Create one fake body through `BOX` and return its entity id.
pub(crate) fn create_box(app: &mut Application, session: &mut SessionState) -> EntityId {
    let outcome = execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::Box),
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0)]),
    )
    .expect("BOX creates a fake body");
    EntityId(outcome.objects[0].0)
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

// ---- fixture -------------------------------------------------------------
pub(crate) fn vsub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}
pub(crate) fn vcross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
pub(crate) fn vlen(v: Point3) -> f64 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}
pub(crate) fn unit(v: Point3) -> Point3 {
    let length = vlen(v);
    if length > 1e-12 {
        p(v.x / length, v.y / length, v.z / length)
    } else {
        p(0.0, 0.0, 0.0)
    }
}
pub(crate) fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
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
/// A closed planar unit box `[0,1]³`.
pub(crate) fn unit_box() -> BrepData {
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

// ---- contracts ------------------------------------------------------------
#[test]
pub(crate) fn a_boolean_starts_a_job_and_writes_nothing_until_it_settles() {
    for ext in [
        ExtendedCommandId::Union,
        ExtendedCommandId::Subtract,
        ExtendedCommandId::Intersect,
    ] {
        let (mut app, mut session, ops) = app_with_modeler();
        let first = create_box(&mut app, &mut session);
        let second = create_box(&mut app, &mut session);
        select(&mut session, &[first, second]);
        let before = revision(&app);
        let before_count = entity_count(&app);
        let before_undo = undo_depth(&app);

        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ext),
            CommandPayload::None,
        )
        .unwrap_or_else(|error| panic!("{ext:?} starts: {error:?}"));
        assert!(outcome.objects.is_empty(), "{ext:?}: no object exists yet");
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|d| d.code == "solid.boolean_started"),
            "{ext:?}"
        );
        // The command never touches the database.
        assert_eq!(revision(&app), before, "{ext:?}");
        assert_eq!(entity_count(&app), before_count, "{ext:?}");
        assert_eq!(undo_depth(&app), before_undo, "{ext:?}");

        // Drain the worker so the test does not leave a detached thread.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            match app.poll_solid_boolean_take() {
                SolidBooleanTake::Running => {
                    assert!(
                        std::time::Instant::now() < deadline,
                        "{ext:?} worker did not settle"
                    );
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                SolidBooleanTake::Done { .. } => break,
                _ => panic!("{ext:?} fake body should succeed"),
            }
        }
        // A poll alone never commits: publishing is the host's half.
        assert_eq!(revision(&app), before, "{ext:?}");
        assert_eq!(entity_count(&app), before_count, "{ext:?}");
        assert_eq!(ops.lock().unwrap().len(), 1, "{ext:?}");
    }
}
#[test]
pub(crate) fn fewer_than_two_distinct_bodies_is_refused_by_name_and_starts_nothing() {
    let (mut app, mut session, ops) = app_with_modeler();
    let first = create_box(&mut app, &mut session);
    let before = revision(&app);

    // No selection at all.
    session.selection = SelectionSet::new();
    let text = invalid_text(
        execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::Union),
            CommandPayload::None,
        )
        .expect_err("UNION needs two bodies"),
    );
    assert!(text.starts_with("boolean.needs_two:"), "{text}");

    // One body, and the same body repeated: both collapse to one operand.
    select(&mut session, &[first, first]);
    let text = invalid_text(
        execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::Intersect),
            CommandPayload::None,
        )
        .expect_err("one distinct body is not a boolean"),
    );
    assert!(text.starts_with("boolean.needs_two:"), "{text}");

    assert!(ops.lock().unwrap().is_empty(), "the modeler never ran");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 1);
}
#[test]
pub(crate) fn a_non_body_operand_is_refused_by_name() {
    let (mut app, mut session, ops) = app_with_modeler();
    let body = create_box(&mut app, &mut session);
    let line = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![point(0.0, 0.0), point(10.0, 0.0)]),
    )
    .expect("LINE");
    let line_id = EntityId(line.objects[0].0);
    select(&mut session, &[body, line_id]);
    let before = revision(&app);

    let text = invalid_text(
        execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::Subtract),
            CommandPayload::None,
        )
        .expect_err("a LINE is not a body"),
    );
    assert!(text.starts_with("boolean.non_solid_operand:"), "{text}");
    assert!(
        text.contains("AcDbLine") || text.contains("not a body"),
        "{text}"
    );
    assert!(ops.lock().unwrap().is_empty(), "the modeler never ran");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 2);
}
#[test]
pub(crate) fn a_sub_element_reference_is_refused_by_name() {
    let (mut app, mut session, ops) = app_with_modeler();
    let first = create_box(&mut app, &mut session);
    let second = create_box(&mut app, &mut session);
    session.selection = SelectionSet::from_refs([
        SelectionRef {
            document: DocumentId(1),
            entity: first,
            instance: InstancePath::default(),
            sub_element: None,
        },
        SelectionRef {
            document: DocumentId(1),
            entity: second,
            instance: InstancePath::default(),
            sub_element: Some(SubElementId {
                source_key: "face:0".into(),
                topology_revision: Revision(0),
            }),
        },
    ]);
    let before = revision(&app);
    let text = invalid_text(
        execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::Union),
            CommandPayload::None,
        )
        .expect_err("a face is not a body operand"),
    );
    assert!(
        text.starts_with("boolean.sub_element_not_supported:"),
        "{text}"
    );
    assert!(ops.lock().unwrap().is_empty(), "the modeler never ran");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 2);
}
#[test]
pub(crate) fn a_non_operand_is_described_by_its_stored_type_not_a_broken_article() {
    let (mut app, mut session, _) = app_with_modeler();
    let body = create_box(&mut app, &mut session);
    let line = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![point(0.0, 0.0), point(10.0, 0.0)]),
    )
    .expect("LINE");
    let line_id = EntityId(line.objects[0].0);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let line_row = drawing.entity(line_id).expect("line").clone();
    let text = crate::app_drawing::solids::describe_operand(&line_row);
    assert!(text.contains("AcDbLine"), "{text}");
    assert!(text.contains("not a body"), "{text}");
    assert!(!text.contains("unknown"), "{text}");

    // An exact solid stored under a non-operand key is named accurately: only
    // `AcDb3dSolid` rows are operands, so the sentence must not imply the body is
    // malformed.
    let mut misplaced = drawing.entity(body).expect("body").clone();
    misplaced.object.type_key = "AcDbBody".into();
    let text = crate::app_drawing::solids::describe_operand(&misplaced);
    assert!(text.contains("AcDbBody"), "{text}");
    assert!(text.contains("exact solid body"), "{text}");
    assert!(
        text.contains("only AcDb3dSolid rows are operands"),
        "{text}"
    );

    // The refusal itself uses the same description (no broken "a unknown").
    select(&mut session, &[body, line_id]);
    let message = invalid_text(
        execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::Union),
            CommandPayload::None,
        )
        .expect_err("a LINE is not an operand"),
    );
    assert!(
        message.starts_with("boolean.non_solid_operand:"),
        "{message}"
    );
    assert!(message.contains("AcDbLine"), "{message}");
    assert!(!message.contains("a unknown"), "{message}");
}
