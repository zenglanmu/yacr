
const LOFT_A: u128 = 6201;
const LOFT_B: u128 = 6202;
const LOFT_C: u128 = 6203;
const LOFT_CUT: u128 = 6210;
const SWEEP_PROFILE: u128 = 6301;
const SWEEP_PATH: u128 = 6302;
const SWEEP_CUT: u128 = 6310;

#[derive(Debug, Clone, PartialEq)]
enum RebuildCall {
    Extrude { curves: usize, distance: f64 },
    Subtract,
    Primitive,
}

/// The expected modeler log for a rebuilt Loft/Sweep base plus its downstream
/// blind cut: the cutter extrude and the subtract.
fn cut_calls() -> Vec<RebuildCall> {
    vec![
        RebuildCall::Extrude {
            curves: 4,
            distance: 2.0,
        },
        RebuildCall::Subtract,
    ]
}

/// A fake modeler that logs every call and returns the left operand unchanged
/// on a subtract, so the body under test stays the rebuilt Loft/Sweep base and
/// the geometry can be compared across edits while the downstream cut replay
/// is still visible in the call log.
struct FakeEditModeler {
    calls: Arc<Mutex<Vec<RebuildCall>>>,
}

impl SolidModeler for FakeEditModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-feature-edit-loft-sweep".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec![
                "extrude.profile".into(),
                "booleans".into(),
                "primitives.box".into(),
            ],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::all(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: true,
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
        let (call, brep) = match request.operation {
            SolidOperation::ExtrudeProfile {
                profile, distance, ..
            } => (
                RebuildCall::Extrude {
                    curves: profile.len(),
                    distance,
                },
                unit_box(),
            ),
            SolidOperation::Boolean { op, left, .. } => {
                assert_eq!(op, BooleanOp::Subtract, "the rebuild must subtract");
                (RebuildCall::Subtract, (*left).clone())
            }
            SolidOperation::Primitive { .. } => (RebuildCall::Primitive, unit_box()),
            ref other => panic!("unexpected rebuild operation: {other:?}"),
        };
        self.calls.lock().unwrap().push(call);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep,
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn square(id: u128, half: f64, z: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Polyline {
            points: vec![
                p3(-half, -half, z),
                p3(half, -half, z),
                p3(half, half, z),
                p3(-half, half, z),
            ],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
        id as i64,
    )
}

fn sweep_profile() -> DbEntity {
    ent(
        SWEEP_PROFILE,
        SemanticGeometry::Polyline {
            points: vec![
                p3(-2.0, -1.0, 0.0),
                p3(2.0, -1.0, 0.0),
                p3(2.0, 1.0, 0.0),
                p3(-2.0, 1.0, 0.0),
            ],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
        SWEEP_PROFILE as i64,
    )
}

fn sweep_path() -> DbEntity {
    ent(
        SWEEP_PATH,
        SemanticGeometry::Polyline {
            points: vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0), p3(3.0, 3.0, 5.0)],
            bulges: vec![0.0; 3],
            closed: false,
            width: 0.0,
        },
        SWEEP_PATH as i64,
    )
}

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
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
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn select(session: &mut SessionState, ids: &[u128]) {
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

fn with_modeler(app: &mut Application) -> Arc<Mutex<Vec<RebuildCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeEditModeler {
        calls: calls.clone(),
    })));
    calls
}

fn exact_brep(app: &Application, body: EntityId) -> cad_domain::BrepData {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(body)
        .expect("the target body exists");
    let SemanticGeometry::Body3d(body3d) = &entity.geometry else {
        panic!("the target is not a body");
    };
    body3d.exact_brep().expect("exact brep").clone()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(cad_history::History::undo_depth)
        .unwrap_or(0)
}

fn cut_row(order: u32, target: EntityId) -> crate::FeatureHistoryRow {
    crate::FeatureHistoryRow {
        order,
        operation: FeatureOperation::BooleanSubtract,
        target,
        inputs: vec![EntityId(LOFT_CUT)],
        value: Some(2.0),
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    }
}

fn sweep_cut_row(order: u32, target: EntityId) -> crate::FeatureHistoryRow {
    crate::FeatureHistoryRow {
        order,
        operation: FeatureOperation::BooleanSubtract,
        target,
        inputs: vec![EntityId(SWEEP_CUT)],
        value: Some(2.0),
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    }
}

fn feature_edit_mode(
    app: &mut Application,
    session: &mut SessionState,
    order: u32,
    mode: crate::FeatureEditMode,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order,
            value: 0.0,
            mode: Some(mode),
        }),
    )
}

fn feature_edit_value(
    app: &mut Application,
    session: &mut SessionState,
    order: u32,
    value: f64,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order,
            value,
            mode: None,
        }),
    )
}

fn toggle(
    app: &mut Application,
    session: &mut SessionState,
    suppress: bool,
    order: u32,
) -> CadResult<CommandOutcome> {
    let id = if suppress {
        CommandId::FeatureSuppress
    } else {
        CommandId::FeatureUnsuppress
    };
    execute(
        app,
        session,
        id,
        CommandPayload::FeatureToggle {
            order,
            suppressed: suppress,
        },
    )
}

/// Create the three-section Loft base body through the real `LOFT` command.
/// Open and closed share the same three profiles so a later `LOFT CLOSED|OPEN`
/// edit switches modes on the recorded inputs.
fn loft_base(closed: bool) -> (Application, SessionState, EntityId, cad_domain::BrepData) {
    let (mut app, mut session) = app_with(vec![
        square(LOFT_A, 5.0, 0.0),
        square(LOFT_B, 5.0, 5.0),
        square(LOFT_C, 5.0, 10.0),
        square(LOFT_CUT, 2.0, 2.0),
    ]);
    select(&mut session, &[LOFT_A, LOFT_B, LOFT_C]);
    let payload = if closed {
        CommandPayload::Loft(true)
    } else {
        CommandPayload::ProfileRefs(session.selection.refs().to_vec())
    };
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Loft),
        payload,
    )
    .expect("LOFT");
    let body = EntityId(outcome.objects[0].0);
    let brep = exact_brep(&app, body);
    (app, session, body, brep)
}

fn set_twist(session: &mut SessionState, degrees: f64) {
    session
        .set_tool_parameter(ToolParameter::SweepTwist, ToolValue::Number(degrees))
        .expect("sweepTwist");
}

fn set_law(session: &mut SessionState, value: f64) {
    session
        .set_tool_parameter(ToolParameter::SweepTwistLaw, ToolValue::Number(value))
        .expect("sweepTwistLaw");
}

/// Create the bent-path Sweep base body through the real `SWEEP` command. The
/// multi-segment path builds analytically, so no modeler is needed for the base.
fn sweep_base(twist: f64, law: f64) -> (Application, SessionState, EntityId, cad_domain::BrepData) {
    let (mut app, mut session) = app_with(vec![
        sweep_profile(),
        sweep_path(),
        square(SWEEP_CUT, 2.0, 2.0),
    ]);
    if twist != 0.0 {
        set_twist(&mut session, twist);
    }
    if law != 0.0 {
        set_law(&mut session, law);
    }
    select(&mut session, &[SWEEP_PROFILE, SWEEP_PATH]);
    let refs = session.selection.refs().to_vec();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Sweep),
        CommandPayload::SweepProfile(refs),
    )
    .expect("SWEEP");
    let body = EntityId(outcome.objects[0].0);
    let brep = exact_brep(&app, body);
    (app, session, body, brep)
}

#[test]
fn loft_feature_edit_closes_and_reopens_and_replays_a_downstream_cut() {
    let (mut app, mut session, body, open_base) = loft_base(false);
    session.feature_history.push(cut_row(1, body));
    let calls = with_modeler(&mut app);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = feature_edit_mode(
        &mut app,
        &mut session,
        0,
        crate::FeatureEditMode::Loft { closed: true },
    )
    .expect("LOFT CLOSED edits the applied loft");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.edited"
                && diagnostic
                    .message
                    .contains("rebuilt loft order 0 as CLOSED")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert_eq!(session.feature_history[0].loft_closed, Some(true));
    assert_eq!(
        *calls.lock().unwrap(),
        cut_calls(),
        "the downstream cut replays after the loft base"
    );
    let closed_brep = exact_brep(&app, body);
    assert_ne!(
        closed_brep, open_base,
        "closing the loft changes the rebuilt geometry"
    );

    calls.lock().unwrap().clear();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let outcome = feature_edit_mode(
        &mut app,
        &mut session,
        0,
        crate::FeatureEditMode::Loft { closed: false },
    )
    .expect("LOFT OPEN edits the applied loft");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.edited"
                && diagnostic.message.contains("rebuilt loft order 0 as OPEN")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert_eq!(session.feature_history[0].loft_closed, Some(false));
    assert_eq!(
        *calls.lock().unwrap(),
        cut_calls(),
        "the downstream cut replays after reopening"
    );
    assert_eq!(
        exact_brep(&app, body),
        open_base,
        "reopening restores the original open loft geometry"
    );

    // One undo step reverts the drawing geometry of the second edit.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        exact_brep(&app, body),
        closed_brep,
        "undo restores the closed loft geometry"
    );
}
