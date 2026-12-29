
const PROFILE: u128 = 5301;
const PATH: u128 = 5302;
const GUIDE: u128 = 5303;
const BODY_INPUT: u128 = 5304;
const CUT_PROFILE: u128 = 5310;

#[derive(Debug, Clone, PartialEq)]
enum RebuildCall {
    Extrude { curves: usize, distance: f64 },
    Subtract,
    Primitive,
}

struct FakeSweepRebuildModeler {
    calls: Arc<Mutex<Vec<RebuildCall>>>,
}

impl SolidModeler for FakeSweepRebuildModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-sweep-rebuild".into(),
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
        let call = match request.operation {
            SolidOperation::ExtrudeProfile {
                profile, distance, ..
            } => RebuildCall::Extrude {
                curves: profile.len(),
                distance,
            },
            SolidOperation::Boolean { op, .. } => {
                assert_eq!(op, BooleanOp::Subtract, "the rebuild must subtract");
                RebuildCall::Subtract
            }
            SolidOperation::Primitive { .. } => RebuildCall::Primitive,
            ref other => panic!("unexpected rebuild operation: {other:?}"),
        };
        self.calls.lock().unwrap().push(call);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn profile() -> DbEntity {
    ent(
        PROFILE,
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
        PROFILE as i64,
    )
}

fn open_path(id: u128, points: Vec<Point3>) -> DbEntity {
    let n = points.len();
    ent(
        id,
        SemanticGeometry::Polyline {
            points,
            bulges: vec![0.0; n],
            closed: false,
            width: 0.0,
        },
        id as i64,
    )
}

fn single_path() -> DbEntity {
    open_path(PATH, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)])
}

fn multi_path() -> DbEntity {
    open_path(
        PATH,
        vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0), p3(3.0, 3.0, 5.0)],
    )
}

fn guide_ring() -> DbEntity {
    open_path(
        GUIDE,
        vec![
            p3(-3.0, -1.0, 0.0),
            p3(3.0, -1.0, 0.0),
            p3(3.0, 1.0, 0.0),
            p3(-3.0, 1.0, 0.0),
        ],
    )
}

fn cut_profile() -> DbEntity {
    ent(
        CUT_PROFILE,
        SemanticGeometry::Polyline {
            points: vec![
                p3(-2.0, -2.0, 2.0),
                p3(2.0, -2.0, 2.0),
                p3(2.0, 2.0, 2.0),
                p3(-2.0, 2.0, 2.0),
            ],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
        CUT_PROFILE as i64,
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

fn run_sweep(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    let refs = session.selection.refs().to_vec();
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::Sweep),
        CommandPayload::SweepProfile(refs),
    )
}

fn with_modeler(app: &mut Application) -> Arc<Mutex<Vec<RebuildCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeSweepRebuildModeler {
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

fn transparency(app: &Application, id: EntityId) -> cad_domain::EntityTransparency {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(id)
        .attributes
        .transparency
}

fn cut_row(order: u32, target: EntityId) -> crate::FeatureHistoryRow {
    crate::FeatureHistoryRow {
        order,
        operation: FeatureOperation::BooleanSubtract,
        target,
        inputs: vec![EntityId(CUT_PROFILE)],
        value: Some(2.0),
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    }
}

fn shell_row(order: u32, target: EntityId) -> crate::FeatureHistoryRow {
    crate::FeatureHistoryRow {
        order,
        operation: FeatureOperation::Shell,
        target,
        inputs: Vec::new(),
        value: Some(0.1),
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    }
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

/// Create the base body through the real `SWEEP` command and capture its B-rep.
///
/// `multi` selects the bent path; `guide` adds the second open chain. A
/// single-segment base with no twist/guide needs the fake modeler for the
/// direct command, while every analytic variant runs without one.
fn sweep_base(
    twist: f64,
    law: f64,
    multi: bool,
    guide: bool,
) -> (Application, SessionState, EntityId, cad_domain::BrepData) {
    let mut entities = vec![profile()];
    entities.push(if multi { multi_path() } else { single_path() });
    if guide {
        entities.push(guide_ring());
    }
    entities.push(cut_profile());
    entities.push(exact_target(BODY_INPUT));
    let (mut app, mut session) = app_with(entities);
    if twist != 0.0 {
        set_twist(&mut session, twist);
    }
    if law != 0.0 {
        set_law(&mut session, law);
    }
    let ids = if guide {
        vec![PROFILE, PATH, GUIDE]
    } else {
        vec![PROFILE, PATH]
    };
    select(&mut session, &ids);
    let analytic = multi || twist != 0.0 || guide;
    if !analytic {
        let _calls = with_modeler(&mut app);
    }
    let outcome = run_sweep(&mut app, &mut session).expect("SWEEP");
    let body = EntityId(outcome.objects[0].0);
    let brep = exact_brep(&app, body);
    (app, session, body, brep)
}

#[test]
fn sweep_commands_record_the_twist_settings_and_old_value_semantics() {
    // Default single straight path: twist 0, linear law 0, value is the path
    // length.
    let (_app, session, body, _brep) = sweep_base(0.0, 0.0, false, false);
    let row = &session.feature_history[0];
    assert_eq!(row.operation, FeatureOperation::Sweep);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![EntityId(PROFILE), EntityId(PATH)]);
    assert_eq!(row.value, Some(5.0));
    assert_eq!(row.sweep_twist, Some(0.0));
    assert_eq!(row.sweep_twist_law, Some(0.0));
    assert!(!row.symmetric);
    assert!(row.opening.is_none());
    assert!(row.loft_closed.is_none());
    assert!(row.sweep_twist.is_some());
    assert!(row.sweep_twist_law.is_some());

    // Bent path with a non-zero twist and a non-linear law: the recorded value
    // is the chord between the path endpoints, as before.
    let (_app, session, body, _brep) = sweep_base(90.0, 2.0, true, false);
    let row = &session.feature_history[0];
    assert_eq!(row.operation, FeatureOperation::Sweep);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![EntityId(PROFILE), EntityId(PATH)]);
    let chord = session.feature_history[0].value.expect("recorded chord");
    assert!((chord - 43.0f64.sqrt()).abs() < 1e-9, "{chord}");
    assert_eq!(row.sweep_twist, Some(90.0));
    assert_eq!(row.sweep_twist_law, Some(2.0));

    // Guide selection: the guide entity id is recorded after the path and the
    // guide forces the analytic chain even with a single path segment.
    let (_app, session, body, _brep) = sweep_base(0.0, 0.0, false, true);
    let row = &session.feature_history[0];
    assert_eq!(row.target, body);
    assert_eq!(
        row.inputs,
        vec![EntityId(PROFILE), EntityId(PATH), EntityId(GUIDE)]
    );
    assert_eq!(row.value, Some(5.0));
    assert_eq!(row.sweep_twist, Some(0.0));
    assert_eq!(row.sweep_twist_law, Some(0.0));
}

#[test]
fn a_twisted_guided_multi_sweep_base_replays_through_suppress_and_unsuppress() {
    let (mut app, mut session, body, base_brep) = sweep_base(90.0, 2.0, true, true);
    session.feature_history.push(cut_row(1, body));
    let calls = with_modeler(&mut app);
    let before_revision = revision(&app);

    toggle(&mut app, &mut session, true, 1).expect("the downstream cut suppresses");
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert!(
        calls.lock().unwrap().is_empty(),
        "the analytic sweep base replays without the solid modeler"
    );
    assert!(session.feature_history[1].suppressed);
    assert_eq!(session.feature_history[0].sweep_twist, Some(90.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(2.0));
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "the suppressed cut restores the exact twisted/guided sweep geometry"
    );
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));

    toggle(&mut app, &mut session, false, 1).expect("the downstream cut unsuppresses");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls,
        vec![
            RebuildCall::Extrude {
                curves: 4,
                distance: 2.0,
            },
            RebuildCall::Subtract,
        ],
        "the released cut replays only the cutter extrude and subtract: {calls:?}"
    );
    assert!(!session.feature_history[1].suppressed);
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::ByLayer
    ));
}

#[test]
fn a_single_segment_sweep_base_replays_through_the_modeler_and_refuses_without_one() {
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, false, false);
    session.feature_history.push(cut_row(1, body));
    let calls = with_modeler(&mut app);
    let before_revision = revision(&app);

    toggle(&mut app, &mut session, true, 1).expect("the downstream cut suppresses");
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(
        recorded,
        vec![RebuildCall::Extrude {
            curves: 4,
            distance: 5.0,
        }],
        "the single-segment sweep base extrudes through the kernel again: {recorded:?}"
    );
    assert!(session.feature_history[1].suppressed);
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "the single-segment sweep base replays the same B-rep"
    );

    toggle(&mut app, &mut session, false, 1).expect("the downstream cut unsuppresses");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(
        recorded,
        vec![
            RebuildCall::Extrude {
                curves: 4,
                distance: 5.0,
            },
            RebuildCall::Extrude {
                curves: 4,
                distance: 5.0,
            },
            RebuildCall::Extrude {
                curves: 4,
                distance: 2.0,
            },
            RebuildCall::Subtract,
        ],
        "the call log is cumulative: suppress replayed the base once, release replayed base + cut: {recorded:?}"
    );

    // A single-segment sweep base needs the modeler on replay: without one a
    // downstream suppression refuses before any write.
    app.set_solid_modeler(None);
    let before = revision(&app);
    let undo = undo_depth(&app);
    let error = toggle(&mut app, &mut session, true, 1)
        .expect_err("a single-segment sweep base needs the solid modeler");
    let text = refusal_text(error);
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "{text}"
    );
    assert_eq!(revision(&app), before, "a missing modeler changes nothing");
    assert_eq!(undo_depth(&app), undo);
    assert!(!session.feature_history[1].suppressed);
}
