//! Applied-history rebuild with a `SWEEP` base feature.
//!
//! `SWEEP` records all whole-entity inputs plus the session `sweepTwist` and
//! `sweepTwistLaw` numbers on the applied row; `FEATURESUPPRESS`/`UNSUPPRESS`/
//! `FEATUREDELETE`/`FEATUREREORDER`/`ROLLBACK`/`ROLLFORWARD` replay the same
//! geometry the command built (single-segment kernel path, multi-segment
//! analytic path, twist and guide included). The numeric `FEATUREEDIT` on a
//! sweep row is refused with zero writes, a legacy sweep row without the twist
//! settings refuses rebuild without guessing (the `FEATUREEDIT <order> SWEEP
//! TWIST <deg> LAW <0|1|2>` mode is covered by `feature_edit_loft_sweep.rs`), and
//! a face sub-element profile (recorded
//! only as its parent body's id) refuses rebuild instead of approximating.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::extrude_profile::{exact_target, refusal_text};
use super::solids::unit_box;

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

#[test]
fn a_multi_sweep_base_replays_without_a_modeler_until_a_downstream_operation_needs_one() {
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, true, false);
    session.feature_history.push(cut_row(1, body));
    // No modeler is injected: the analytic multi-segment sweep base replays,
    // and only the released downstream cut fails.
    toggle(&mut app, &mut session, true, 1).expect("the downstream cut suppresses");
    assert!(session.feature_history[1].suppressed);
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "the multi-segment base replays analytically without a modeler"
    );
    let before = revision(&app);
    let error = toggle(&mut app, &mut session, false, 1)
        .expect_err("releasing the cut needs the solid modeler");
    let text = refusal_text(error);
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "{text}"
    );
    assert_eq!(revision(&app), before, "a missing modeler changes nothing");
    assert!(
        session.feature_history[1].suppressed,
        "the failed release keeps the cut suppressed"
    );
}

#[test]
fn deleting_a_sweep_base_or_a_downstream_cut_rebuilds_from_the_recorded_inputs() {
    let (mut app, mut session, body, base_brep) = sweep_base(45.0, 1.0, true, false);
    session.feature_history.push(cut_row(1, body));

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 1 }),
    )
    .expect("the downstream cut deletes");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_eq!(session.feature_history.len(), 1, "the cut row is gone");
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "deleting the cut leaves the direct sweep geometry"
    );

    let before_revision = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 0 }),
    )
    .expect("the sweep base deletes");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(body)
            .is_none(),
        "the body is deleted"
    );
    assert!(
        session.feature_history.is_empty(),
        "every row for it is gone"
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1);
}

#[test]
fn reordering_downstream_rows_on_a_sweep_chain_replays_the_chain() {
    // A single straight sweep is an axis-aligned box, so the downstream SHELL
    // row can replay on top of it exactly like the Loft chain fixture.
    let (mut app, mut session, body, _base_brep) = sweep_base(0.0, 0.0, false, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));
    session.feature_history.push(shell_row(2, body));

    let error = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 0,
            new_order: 1,
        }),
    )
    .expect_err("the sweep base is the chain anchor");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.reorder_base:"), "{text}");
    assert!(
        text.contains("base extrude, revolve, loft or sweep row"),
        "{text}"
    );
    assert!(calls.lock().unwrap().is_empty());

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 1,
            new_order: 2,
        }),
    )
    .expect("the two downstream rows swap");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.reordered"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(session.feature_history[1].order, 2);
    assert_eq!(session.feature_history[2].order, 1);
    assert_eq!(revision(&app).0, before.0 + 1);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls,
        vec![
            RebuildCall::Extrude {
                curves: 4,
                distance: 5.0,
            },
            RebuildCall::Primitive,
            RebuildCall::Subtract,
            RebuildCall::Extrude {
                curves: 4,
                distance: 2.0,
            },
            RebuildCall::Subtract,
        ],
        "sweep base + shell replay + cut replay, in the swapped order: {calls:?}"
    );
}

#[test]
fn rollback_and_rollforward_replay_the_sweep_base_chain() {
    let (mut app, mut session, body, base_brep) = sweep_base(90.0, 1.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));

    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("roll back to the sweep base");
    assert_eq!(
        session.feature_rollback,
        vec![crate::FeatureRollbackMark {
            target: body,
            order: 0
        }]
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "only the analytic sweep base ran"
    );
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "rollback to the sweep base restores the direct sweep geometry"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::RollForward,
        CommandPayload::None,
    )
    .expect("roll forward");
    assert!(session.feature_rollback.is_empty());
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
        "rollforward replays the sweep base + downstream cut: {calls:?}"
    );
}

#[test]
fn feature_edit_refuses_a_sweep_row_with_zero_writes() {
    let (mut app, mut session, body, base_brep) = sweep_base(90.0, 1.0, true, false);
    session.feature_history.push(cut_row(1, body));
    let calls = with_modeler(&mut app);
    let before = revision(&app);
    let undo = undo_depth(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 0,
            value: 3.0,
            mode: None,
        }),
    )
    .expect_err("a sweep has no editable distance or angle");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.edit_unsupported:"), "{text}");
    assert!(
        text.contains("sweep has no editable distance or angle"),
        "{text}"
    );
    assert_eq!(
        revision(&app),
        before,
        "FEATUREEDIT on sweep writes nothing"
    );
    assert_eq!(undo_depth(&app), undo, "no undo entry is created");
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(session.feature_history.len(), 2);
    assert_eq!(
        session.feature_history[0].operation,
        FeatureOperation::Sweep
    );
    assert_eq!(session.feature_history[0].sweep_twist, Some(90.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(1.0));
    assert_eq!(exact_brep(&app, body), base_brep);
}

fn assert_suppress_cut_refused(
    app: &mut Application,
    session: &mut SessionState,
    calls: &Arc<Mutex<Vec<RebuildCall>>>,
    body: EntityId,
    base_brep: &cad_domain::BrepData,
    expected: &str,
) {
    let before = revision(app);
    let undo = undo_depth(app);
    let error = toggle(app, session, true, 1).expect_err(expected);
    let text = refusal_text(error);
    assert!(text.starts_with(expected), "{text}");
    assert_eq!(revision(app), before, "{expected}: zero writes");
    assert_eq!(undo_depth(app), undo, "{expected}: no undo entry");
    assert!(
        calls.lock().unwrap().is_empty(),
        "{expected}: no modeler call"
    );
    assert!(
        !session.feature_history[1].suppressed,
        "{expected}: no flag write"
    );
    assert_eq!(
        exact_brep(app, body),
        base_brep.clone(),
        "{expected}: geometry unchanged"
    );
}

#[test]
fn a_legacy_sweep_row_missing_twist_settings_refuses_rebuild_with_zero_writes() {
    let (mut app, mut session, body, base_brep) = sweep_base(90.0, 1.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));

    // Missing sweep_twist: suppressing the downstream cut refuses.
    session.feature_history[0].sweep_twist = None;
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "feature.sweep_settings_missing:",
    );

    // Missing sweep_twist_law: deleting the downstream cut refuses the same way.
    session.feature_history[0].sweep_twist = Some(90.0);
    session.feature_history[0].sweep_twist_law = None;
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 1 }),
    )
    .expect_err("deleting the cut replays the legacy sweep base");
    let text = refusal_text(error);
    assert!(
        text.starts_with("feature.sweep_settings_missing:"),
        "{text}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(session.feature_history.len(), 2);
    assert!(calls.lock().unwrap().is_empty());

    // Both missing: rolling back to the base refuses and leaves no marker.
    session.feature_history[0].sweep_twist = None;
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect_err("rolling back to the legacy sweep base refuses");
    let text = refusal_text(error);
    assert!(
        text.starts_with("feature.sweep_settings_missing:"),
        "{text}"
    );
    assert_eq!(revision(&app), before);
    assert!(session.feature_rollback.is_empty());
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn invalid_sweep_twist_values_refuse_rebuild_with_zero_writes() {
    let (mut app, mut session, body, base_brep) = sweep_base(90.0, 1.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));

    // A non-finite twist comes from a hand-built session row (the archive
    // decoder already refuses non-finite numbers) and is refused by name.
    session.feature_history[0].sweep_twist = Some(f64::NAN);
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "sweep.twist_range:",
    );

    // An unknown law number is refused by the shared twist-law parser.
    session.feature_history[0].sweep_twist = Some(90.0);
    session.feature_history[0].sweep_twist_law = Some(3.0);
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "sweep.twist_law:",
    );
}

#[test]
fn a_sweep_base_with_unrestorable_inputs_refuses_rebuild_with_zero_writes() {
    // Only the open path: no closed profile is left to sweep.
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));
    session.feature_history[0].inputs = vec![EntityId(PATH)];
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "sweep.profile_missing:",
    );

    // A face sub-element profile was recorded only as its parent body's id:
    // the history path reads the body entity and refuses it by name instead of
    // rebuilding a different geometry.
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));
    session.feature_history[0].inputs = vec![EntityId(BODY_INPUT), EntityId(PATH)];
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "sweep.unsupported_entity:",
    );

    // A recorded input that no longer exists is refused as a changed selection.
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));
    session.feature_history[0].inputs = vec![EntityId(PROFILE), EntityId(999_999)];
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "sweep.selection_changed:",
    );
}

#[test]
fn a_sweep_base_suppress_keeps_the_display_only_fallback() {
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, true, false);
    let calls = with_modeler(&mut app);
    let before = revision(&app);

    toggle(&mut app, &mut session, true, 0).expect("the sweep base suppresses display-only");
    assert_eq!(revision(&app).0, before.0 + 1);
    assert!(calls.lock().unwrap().is_empty());
    assert!(session.feature_history[0].suppressed);
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "suppressing the base leaves the geometry as-is"
    );
}
