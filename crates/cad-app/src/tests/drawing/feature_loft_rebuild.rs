//! Applied-history rebuild with a `LOFT` base feature.
//!
//! `LOFT` and `LOFT CLOSED` record the whole-entity profile inputs and the
//! `loft_closed` flag on the applied row; `FEATURESUPPRESS`/`FEATUREUNSUPPRESS`/
//! `FEATUREDELETE`/`FEATUREREORDER`/`ROLLBACK`/`ROLLFORWARD` replay the same
//! geometry the command built (the fake modeler answers downstream cut/shell
//! operations with the unit box and logs every call, while the Loft base itself
//! never touches it). The numeric `FEATUREEDIT` on a loft row is refused with
//! zero writes, and a legacy loft row without `loft_closed` refuses rebuild
//! without guessing; the `FEATUREEDIT <order> LOFT CLOSED|OPEN` mode is covered
//! by `feature_edit_loft_sweep.rs`.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::extrude_profile::{exact_target, refusal_text, TARGET_BODY};
use super::solids::unit_box;

const BASE_A: u128 = 5201;
const BASE_B: u128 = 5202;
const BASE_C: u128 = 5203;
const CUT_PROFILE: u128 = 5210;

#[derive(Debug, Clone, PartialEq)]
enum RebuildCall {
    Extrude { curves: usize, distance: f64 },
    Subtract,
    Primitive,
}

struct FakeLoftRebuildModeler {
    calls: Arc<Mutex<Vec<RebuildCall>>>,
}

impl SolidModeler for FakeLoftRebuildModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-loft-rebuild".into(),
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

fn loft_profiles(closed: bool) -> Vec<DbEntity> {
    if closed {
        vec![
            square(BASE_A, 5.0, 0.0),
            square(BASE_B, 5.0, 5.0),
            square(BASE_C, 5.0, 10.0),
        ]
    } else {
        vec![square(BASE_A, 5.0, 0.0), square(BASE_B, 5.0, 5.0)]
    }
}

/// A drawing with the loft profiles plus a small square used as a cut profile.
fn loft_app(closed: bool) -> (Application, SessionState) {
    let mut entities = loft_profiles(closed);
    entities.push(square(CUT_PROFILE, 2.0, 2.0));
    app_with(entities)
}

fn selected_ids(closed: bool) -> Vec<u128> {
    if closed {
        vec![BASE_A, BASE_B, BASE_C]
    } else {
        vec![BASE_A, BASE_B]
    }
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::Loft),
        payload,
    )
}

fn with_modeler(app: &mut Application) -> Arc<Mutex<Vec<RebuildCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeLoftRebuildModeler {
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

/// Create the body through the real `LOFT` command and capture its B-rep.
fn loft_base(closed: bool) -> (Application, SessionState, EntityId, cad_domain::BrepData) {
    let (mut app, mut session) = loft_app(closed);
    let ids = selected_ids(closed);
    select(&mut session, &ids);
    let payload = if closed {
        CommandPayload::Loft(true)
    } else {
        CommandPayload::ProfileRefs(session.selection.refs().to_vec())
    };
    let outcome = run(&mut app, &mut session, payload).expect("LOFT");
    let body = EntityId(outcome.objects[0].0);
    let brep = exact_brep(&app, body);
    (app, session, body, brep)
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

#[test]
fn open_and_closed_loft_commands_record_loft_closed_on_the_history_row() {
    for closed in [false, true] {
        let (mut app, mut session) = loft_app(closed);
        let ids = selected_ids(closed);
        select(&mut session, &ids);
        let payload = if closed {
            CommandPayload::Loft(true)
        } else {
            CommandPayload::ProfileRefs(session.selection.refs().to_vec())
        };
        let before = revision(&app);
        let outcome = run(&mut app, &mut session, payload).expect("LOFT");
        assert_eq!(revision(&app).0, before.0 + 1, "{closed}: one revision");
        let body = EntityId(outcome.objects[0].0);
        assert_eq!(session.feature_history.len(), 1, "{closed}");
        let row = &session.feature_history[0];
        assert_eq!(row.operation, FeatureOperation::Loft);
        assert_eq!(row.target, body);
        assert_eq!(
            row.inputs,
            ids.iter().map(|id| EntityId(*id)).collect::<Vec<_>>(),
            "{closed}: the selection order is recorded"
        );
        assert!(row.value.is_none(), "{closed}: no operation scalar");
        assert_eq!(row.loft_closed, Some(closed));
        assert!(!row.symmetric);
        assert!(row.opening.is_none());
    }
}

#[test]
fn a_loft_base_and_downstream_cut_replay_through_suppress_and_unsuppress() {
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));
    let before_revision = revision(&app);

    toggle(&mut app, &mut session, true, 1).expect("the downstream cut suppresses");
    assert_eq!(
        revision(&app).0,
        before_revision.0 + 1,
        "suppressing rebuilds in one revision"
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "the loft base replays without the solid modeler"
    );
    assert!(session.feature_history[1].suppressed);
    assert_eq!(session.feature_history[0].loft_closed, Some(false));
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "the suppressed cut restores the exact loft geometry"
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
    assert_eq!(session.feature_history[1].value, Some(2.0));
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::ByLayer
    ));
}

#[test]
fn a_closed_loft_base_replays_the_same_closed_geometry_without_a_modeler() {
    let (mut app, mut session, body, base_brep) = loft_base(true);
    session.feature_history.push(cut_row(1, body));
    // No modeler is injected: a closed loft base still replays analytically.
    toggle(&mut app, &mut session, true, 1).expect("the downstream cut suppresses");
    assert!(session.feature_history[1].suppressed);
    assert_eq!(session.feature_history[0].loft_closed, Some(true));
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "the closed loft base replays the closed B-rep exactly"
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
fn deleting_a_loft_base_or_a_downstream_cut_rebuilds_from_the_recorded_profiles() {
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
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
    assert_eq!(session.feature_history[0].order, 0);
    assert!(calls.lock().unwrap().is_empty(), "only the loft base reran");
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "deleting the cut leaves the direct loft geometry"
    );

    let before_revision = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 0 }),
    )
    .expect("the loft base deletes");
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
    assert_eq!(
        revision(&app).0,
        before_revision.0 + 1,
        "deleting the base is one revision"
    );
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn reordering_downstream_rows_on_a_loft_chain_replays_the_chain() {
    let (mut app, mut session, body, _base_brep) = loft_base(false);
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
    .expect_err("the loft base is the chain anchor");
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
            RebuildCall::Primitive,
            RebuildCall::Subtract,
            RebuildCall::Extrude {
                curves: 4,
                distance: 2.0,
            },
            RebuildCall::Subtract,
        ],
        "loft base + shell replay + cut replay, in the swapped order: {calls:?}"
    );
}

#[test]
fn rollback_and_rollforward_replay_the_loft_base_chain() {
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));

    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("roll back to the loft base");
    assert_eq!(
        session.feature_rollback,
        vec![crate::FeatureRollbackMark {
            target: body,
            order: 0
        }]
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "only the analytical loft base ran"
    );
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "rollback to the loft base restores the direct loft geometry"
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
        "rollforward replays the loft base + downstream cut: {calls:?}"
    );
}

#[test]
fn feature_edit_refuses_a_loft_row_and_keeps_sweep_unsupported_without_writing() {
    let (mut app, mut session, body, base_brep) = loft_base(false);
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
    .expect_err("a loft has no editable distance or angle");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.edit_unsupported:"), "{text}");
    assert!(text.contains("loft"), "{text}");
    assert_eq!(revision(&app), before, "FEATUREEDIT on loft writes nothing");
    assert_eq!(undo_depth(&app), undo, "no undo entry is created");
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(session.feature_history.len(), 2);
    assert_eq!(session.feature_history[0].operation, FeatureOperation::Loft);
    assert_eq!(session.feature_history[0].loft_closed, Some(false));
    assert_eq!(exact_brep(&app, body), base_brep);

    // A SWEEP row has no editable distance or angle either; the explicit
    // refusal names the sweep and leaves the chain untouched.
    let (mut sweep_app, mut sweep_session) = app_with(vec![exact_target(TARGET_BODY)]);
    let sweep_calls = with_modeler(&mut sweep_app);
    sweep_session.feature_history = vec![crate::FeatureHistoryRow {
        order: 0,
        operation: FeatureOperation::Sweep,
        target: EntityId(TARGET_BODY),
        inputs: Vec::new(),
        value: Some(1.0),
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    }];
    let sweep_before = revision(&sweep_app);
    let error = execute(
        &mut sweep_app,
        &mut sweep_session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 0,
            value: 3.0,
            mode: None,
        }),
    )
    .expect_err("a sweep base stays unsupported");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.edit_unsupported:"), "{text}");
    assert!(text.contains("sweep"), "{text}");
    assert_eq!(revision(&sweep_app), sweep_before);
    assert!(sweep_calls.lock().unwrap().is_empty());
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
fn a_legacy_loft_row_without_loft_closed_refuses_rebuild_with_zero_writes() {
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history[0].loft_closed = None;
    session.feature_history.push(cut_row(1, body));

    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "feature.loft_closed_missing:",
    );

    // Deleting the downstream row and rolling back trigger the same base replay
    // and refuse with the same stable code, still with zero writes.
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 1 }),
    )
    .expect_err("deleting the cut replays the legacy loft base");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.loft_closed_missing:"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(session.feature_history.len(), 2);

    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect_err("rolling back to the legacy loft base refuses");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.loft_closed_missing:"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(session.feature_rollback.is_empty());
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn a_loft_base_with_invalid_profile_inputs_refuses_rebuild_with_zero_writes() {
    // Fewer than two surviving profiles.
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history[0].inputs = vec![EntityId(BASE_A)];
    session.feature_history.push(cut_row(1, body));
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "loft.profile_count:",
    );

    // An input that no longer exists in the drawing.
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history[0].inputs = vec![EntityId(999_999), EntityId(BASE_B)];
    session.feature_history.push(cut_row(1, body));
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "loft.missing:",
    );

    // A closed loft flag with only two sections.
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history[0].loft_closed = Some(true);
    session.feature_history.push(cut_row(1, body));
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "loft.closed_sections:",
    );
}
