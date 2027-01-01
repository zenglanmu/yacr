//! Round 61: multi-edge `CHAMFEREDGE` / `FILLETEDGE` command contracts.
//!
//! A multi-seed payload applies its seeds **in pick order** to the evolving
//! body (each fake-modeler call sees the previous call's product), commits one
//! in-place replacement / one revision / one undo entry, and writes nothing at
//! all when any seed is refused (the simulation is local until commit). The
//! shared pre-flight gates (payload shape, empty list, 32-edge budget, finite
//! seeds, duplicate seeds, target selection, modeler, busy kernel slot) run
//! before any kernel call. A one-seed legacy payload is pinned by the old
//! single-edge contracts.
//!
//! The fake modeler answers each step with the same planar seven-face product
//! the single-edge chamfer/fillet contracts use, and records the seed, the
//! input body's face count and the parameter values. No real kernel, GPU or
//! carrier runs here.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tasks::{SolidBooleanOperand, SolidBooleanPlan};
use cad_db::{DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::LayoutId;
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult, SolidUnsupportedReason,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::chamfer_edge::{
    app_with_bodies, assert_wrote_nothing, body_entity, body_ref, chamfered_box, exact_box,
    line_entity, refusal_text, set_distances, stored_brep, unit_box_faces, Answer,
    BlockingBooleanModeler, BODY_A, BODY_B, LINE_A,
};
use super::solids::{p, unit_box};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EdgeOp {
    Chamfer,
    Fillet,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct EdgeCall {
    selector: Point3,
    input_faces: usize,
    distance: f64,
    second: Option<f64>,
    radius: f64,
}

/// A fake modeler that records every edge operation in call order and answers
/// per call: `answers[index]`, defaulting to success (the seven-face product).
struct FakeMultiEdgeModeler {
    op: EdgeOp,
    answers: Vec<Answer>,
    calls: Arc<Mutex<Vec<EdgeCall>>>,
}

impl SolidModeler for FakeMultiEdgeModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-multi-edge".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["chamfer".into(), "fillet".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: false,
            mass_properties: false,
            chamfer: self.op == EdgeOp::Chamfer,
            offset_face: false,
            extrude_profile: false,
            revolve_profile: false,
            fillet: self.op == EdgeOp::Fillet,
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
            SolidOperation::Chamfer {
                brep,
                selector,
                distance,
                second,
            } => {
                assert_eq!(self.op, EdgeOp::Chamfer, "the wrong edge operation");
                EdgeCall {
                    selector: selector.point(),
                    input_faces: brep.face_count(),
                    distance,
                    second,
                    radius: 0.0,
                }
            }
            SolidOperation::Fillet {
                brep,
                selector,
                radius,
            } => {
                assert_eq!(self.op, EdgeOp::Fillet, "the wrong edge operation");
                EdgeCall {
                    selector: selector.point(),
                    input_faces: brep.face_count(),
                    distance: 0.0,
                    second: None,
                    radius,
                }
            }
            other => panic!("unexpected solid operation: {other:?}"),
        };
        let index = {
            let mut calls = self.calls.lock().expect("call log");
            let index = calls.len();
            calls.push(call);
            index
        };
        let answer = self
            .answers
            .get(index)
            .copied()
            .unwrap_or(Answer::Chamfered);
        let outcome = match answer {
            Answer::Chamfered => SolidOutcome::Success(SolidProduct::Body {
                brep: chamfered_box(),
                diagnostics: Vec::new(),
            }),
            Answer::Unsupported(code) => SolidOutcome::Unsupported {
                reason: SolidUnsupportedReason {
                    code,
                    operation: request.operation.family(),
                    detail: "the fake kernel declines".into(),
                },
            },
            Answer::Failed => SolidOutcome::Failed {
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "solid.kernel_failed".into(),
                    message: "the fake kernel produced nothing".into(),
                }],
            },
        };
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}

fn with_multi_modeler(
    app: &mut Application,
    op: EdgeOp,
    answers: Vec<Answer>,
) -> Arc<Mutex<Vec<EdgeCall>>> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeMultiEdgeModeler {
        op,
        answers,
        calls: calls.clone(),
    })));
    calls
}

fn multi_command(
    kind: EdgeOp,
    body: SelectionRef,
    seeds: Vec<Point3>,
) -> (CommandId, CommandPayload) {
    let id = match kind {
        EdgeOp::Chamfer => CommandId::Extended(ExtendedCommandId::ChamferEdge),
        EdgeOp::Fillet => CommandId::Extended(ExtendedCommandId::FilletEdge),
    };
    (id, CommandPayload::SolidEdgeSeeds { body, seeds })
}

fn prepare(session: &mut SessionState, kind: EdgeOp) {
    match kind {
        EdgeOp::Chamfer => set_distances(session, 0.5, 0.5),
        EdgeOp::Fillet => session
            .set_tool_parameter(ToolParameter::FilletRadius, ToolValue::Number(0.25))
            .expect("a positive radius is a legal fillet"),
    }
}

#[test]
pub(crate) fn two_edges_apply_in_pick_order_on_the_evolving_body_in_one_transaction() {
    for kind in [EdgeOp::Chamfer, EdgeOp::Fillet] {
        let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
        let calls = with_multi_modeler(&mut app, kind, Vec::new());
        prepare(&mut session, kind);
        let before_revision = revision(&app);
        let before_brep = stored_brep(&app, BODY_A);
        let first = p(0.5, 0.0, 1.0);
        let second = p(0.5, 1.0, 0.0);

        let (id, payload) = multi_command(kind, body_ref(BODY_A), vec![first, second]);
        let outcome = execute(&mut app, &mut session, id, payload).expect("both edges apply");

        assert_eq!(outcome.objects, vec![ObjectId(BODY_A)], "{kind:?}");
        assert_eq!(
            revision(&app),
            Revision(before_revision.0 + 1),
            "one transaction bumps the revision once: {kind:?}"
        );
        assert_eq!(
            app.history[&DocumentId(1)].undo_depth(),
            1,
            "one undo entry for the whole run: {kind:?}"
        );

        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2, "one kernel call per seed: {kind:?}");
        assert_eq!(calls[0].selector, first, "{kind:?}");
        assert_eq!(
            calls[1].selector, second,
            "pick order is kernel order: {kind:?}"
        );
        assert_eq!(
            calls[0].input_faces,
            unit_box_faces(),
            "the first call sees the original body: {kind:?}"
        );
        assert_eq!(
            calls[1].input_faces,
            unit_box_faces() + 1,
            "the second call sees the first call's product: {kind:?}"
        );
        match kind {
            EdgeOp::Chamfer => {
                for call in calls.iter() {
                    assert_eq!(call.distance, 0.5);
                    assert_eq!(call.second, None, "equal distances stay symmetric");
                }
            }
            EdgeOp::Fillet => {
                for call in calls.iter() {
                    assert_eq!(call.radius, 0.25, "every edge uses the session radius");
                }
            }
        }
        drop(calls);

        let code = match kind {
            EdgeOp::Chamfer => "chamferedge.applied",
            EdgeOp::Fillet => "filletedge.applied",
        };
        let applied: Vec<_> = outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == code)
            .collect();
        assert_eq!(
            applied.len(),
            2,
            "one applied diagnostic per seed: {kind:?}"
        );
        assert!(
            applied[0].message.contains("(0.5, 0, 1)"),
            "{}",
            applied[0].message
        );
        assert!(
            applied[1].message.contains("(0.5, 1, 0)"),
            "{}",
            applied[1].message
        );
        assert!(outcome.changes.is_some(), "one change set: {kind:?}");

        let after_brep = stored_brep(&app, BODY_A);
        let entity = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(BODY_A))
            .expect("the row is still there");
        assert_eq!(entity.id, EntityId(BODY_A), "in place: {kind:?}");
        assert_eq!(entity.object.type_key, "AcDb3dSolid", "{kind:?}");

        execute(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert_eq!(
            stored_brep(&app, BODY_A),
            before_brep,
            "one undo restores the original B-rep: {kind:?}"
        );
        execute(
            &mut app,
            &mut session,
            CommandId::Redo,
            CommandPayload::None,
        )
        .expect("redo");
        assert_eq!(
            stored_brep(&app, BODY_A),
            after_brep,
            "redo restores the whole multi-edge product: {kind:?}"
        );
    }
}

#[test]
pub(crate) fn a_later_edge_refusal_writes_nothing_for_the_whole_command() {
    for kind in [EdgeOp::Chamfer, EdgeOp::Fillet] {
        let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
        let calls = with_multi_modeler(
            &mut app,
            kind,
            vec![
                Answer::Chamfered,
                Answer::Unsupported("solid.edge_not_found"),
            ],
        );
        prepare(&mut session, kind);
        let before_revision = revision(&app);
        let before_brep = stored_brep(&app, BODY_A);
        let (id, payload) = multi_command(
            kind,
            body_ref(BODY_A),
            vec![p(0.5, 0.0, 1.0), p(0.5, 1.0, 0.0)],
        );
        let error =
            execute(&mut app, &mut session, id, payload).expect_err("the second edge fails");
        let text = refusal_text(error);
        assert!(
            text.starts_with("solid.edge_not_found:"),
            "the kernel reason passes through: {text}"
        );
        assert_eq!(
            calls.lock().unwrap().len(),
            2,
            "the second edge really was simulated: {kind:?}"
        );
        assert_eq!(
            revision(&app),
            before_revision,
            "no revision bump: {kind:?}"
        );
        assert!(!app.can_undo(&DocumentId(1)), "no undo entry: {kind:?}");
        assert_eq!(
            stored_brep(&app, BODY_A),
            before_brep,
            "the first simulated product is discarded: {kind:?}"
        );
    }
}

#[test]
pub(crate) fn a_kernel_failure_on_a_later_edge_writes_nothing() {
    for kind in [EdgeOp::Chamfer, EdgeOp::Fillet] {
        let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
        let calls = with_multi_modeler(&mut app, kind, vec![Answer::Chamfered, Answer::Failed]);
        prepare(&mut session, kind);
        let before_revision = revision(&app);
        let (id, payload) = multi_command(
            kind,
            body_ref(BODY_A),
            vec![p(0.5, 0.0, 1.0), p(0.5, 1.0, 0.0)],
        );
        let error =
            execute(&mut app, &mut session, id, payload).expect_err("the second edge fails");
        assert!(
            refusal_text(error).starts_with("solid.kernel_failed:"),
            "{kind:?}"
        );
        assert_eq!(calls.lock().unwrap().len(), 2, "{kind:?}");
        assert_eq!(revision(&app), before_revision, "{kind:?}");
        assert!(!app.can_undo(&DocumentId(1)), "{kind:?}");
    }
}

#[test]
pub(crate) fn an_empty_seed_list_budget_duplicate_and_bad_seed_are_named_and_write_nothing() {
    for kind in [EdgeOp::Chamfer, EdgeOp::Fillet] {
        let prefix = match kind {
            EdgeOp::Chamfer => "chamferedge",
            EdgeOp::Fillet => "filletedge",
        };
        let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
        let calls = with_multi_modeler(&mut app, kind, Vec::new());
        prepare(&mut session, kind);
        let before = revision(&app);

        // Empty list.
        let (id, payload) = multi_command(kind, body_ref(BODY_A), Vec::new());
        let text = refusal_text(execute(&mut app, &mut session, id, payload).expect_err("empty"));
        assert!(
            text.starts_with(&format!("{prefix}.requires_payload:")),
            "{text}"
        );

        // Over the shared 32-edge budget.
        let too_many: Vec<Point3> = (0..=crate::app_chamfer_edge::MAX_SOLID_EDGE_PICKS)
            .map(|index| p(index as f64, 0.0, 0.0))
            .collect();
        let (id, payload) = multi_command(kind, body_ref(BODY_A), too_many);
        let text = refusal_text(execute(&mut app, &mut session, id, payload).expect_err("budget"));
        assert!(
            text.starts_with(&format!("{prefix}.edge_budget:")),
            "{text}"
        );

        // The same seed twice.
        let (id, payload) = multi_command(
            kind,
            body_ref(BODY_A),
            vec![p(0.5, 0.0, 1.0), p(0.5, 0.0, 1.0)],
        );
        let text = refusal_text(execute(&mut app, &mut session, id, payload).expect_err("dup"));
        assert!(
            text.starts_with(&format!("{prefix}.duplicate_seed:")),
            "{text}"
        );

        // A non-finite seed.
        let (id, payload) = multi_command(
            kind,
            body_ref(BODY_A),
            vec![p(0.5, 0.0, 1.0), p(f64::NAN, 0.0, 0.0)],
        );
        let text = refusal_text(execute(&mut app, &mut session, id, payload).expect_err("nan"));
        assert!(
            text.starts_with(&format!("{prefix}.pick_missed:")),
            "{text}"
        );

        assert!(
            calls.lock().unwrap().is_empty(),
            "none of the refusals reaches the modeler: {kind:?}"
        );
        assert_wrote_nothing(&app, before);
    }
}

#[test]
pub(crate) fn a_multi_seed_run_keeps_the_shared_carrier_and_target_refusals() {
    for kind in [EdgeOp::Chamfer, EdgeOp::Fillet] {
        let prefix = match kind {
            EdgeOp::Chamfer => "chamferedge",
            EdgeOp::Fillet => "filletedge",
        };
        let seeds = vec![p(0.5, 0.0, 1.0), p(0.5, 1.0, 0.0)];

        // No modeler: the shared capability refusal, before any kernel work.
        let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
        prepare(&mut session, kind);
        let before = revision(&app);
        let (id, payload) = multi_command(kind, body_ref(BODY_A), seeds.clone());
        let error = execute(&mut app, &mut session, id, payload).expect_err("no modeler");
        assert_eq!(
            error,
            CadError::Unsupported("unsupported-runtime: solid-modeler".into())
        );
        assert_wrote_nothing(&app, before);

        // A LINE: not an exact solid body.
        let (mut app, mut session) = app_with_bodies(vec![line_entity(LINE_A)]);
        let calls = with_multi_modeler(&mut app, kind, Vec::new());
        prepare(&mut session, kind);
        let before = revision(&app);
        let (id, payload) = multi_command(kind, body_ref(LINE_A), seeds.clone());
        let text = refusal_text(execute(&mut app, &mut session, id, payload).expect_err("a LINE"));
        assert!(
            text.starts_with(&format!("{prefix}.not_a_solid:")),
            "{text}"
        );
        assert!(calls.lock().unwrap().is_empty());
        assert_wrote_nothing(&app, before);

        // A non-closed (sheet) body.
        let sheet = body_entity(
            BODY_A,
            BodyKind::Sheet,
            BodyExact::Exact(Box::new(unit_box())),
        );
        let (mut app, mut session) = app_with_bodies(vec![sheet]);
        let calls = with_multi_modeler(&mut app, kind, Vec::new());
        prepare(&mut session, kind);
        let before = revision(&app);
        let (id, payload) = multi_command(kind, body_ref(BODY_A), seeds.clone());
        let text = refusal_text(execute(&mut app, &mut session, id, payload).expect_err("sheet"));
        assert!(
            text.starts_with(&format!("{prefix}.not_a_solid:")),
            "{text}"
        );
        assert!(calls.lock().unwrap().is_empty());
        assert_wrote_nothing(&app, before);
    }
}

#[test]
pub(crate) fn a_multi_seed_run_refuses_while_a_solid_boolean_runs() {
    for kind in [EdgeOp::Chamfer, EdgeOp::Fillet] {
        let prefix = match kind {
            EdgeOp::Chamfer => "chamferedge",
            EdgeOp::Fillet => "filletedge",
        };
        let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A), exact_box(BODY_B)]);
        let calls = with_multi_modeler(&mut app, kind, Vec::new());
        prepare(&mut session, kind);
        let release = Arc::new(AtomicBool::new(false));
        let operands: Vec<SolidBooleanOperand> = {
            let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
            [BODY_A, BODY_B]
                .iter()
                .map(|id| {
                    let entity = drawing.entity(EntityId(*id)).expect("body").clone();
                    SolidBooleanOperand {
                        id: entity.id,
                        revision: entity.object.revision,
                        brep: unit_box(),
                        snapshot: entity,
                    }
                })
                .collect()
        };
        let plan = SolidBooleanPlan {
            document: DocumentId(1),
            op: BooleanOp::Union,
            layer: LayerId(0),
            space: SpaceId::Model,
            draw_order: 0,
            operands,
        };
        app.start_solid_boolean(
            plan,
            Arc::new(BlockingBooleanModeler {
                release: release.clone(),
            }),
        )
        .expect("start a blocking boolean");
        assert!(app.solid_boolean_running(), "the kernel slot is held");
        let before = revision(&app);

        let (id, payload) = multi_command(
            kind,
            body_ref(BODY_A),
            vec![p(0.5, 0.0, 1.0), p(0.5, 1.0, 0.0)],
        );
        let error = execute(&mut app, &mut session, id, payload).expect_err("kernel busy");
        let text = refusal_text(error);
        assert!(
            text.starts_with(&format!("{prefix}.kernel_busy:")),
            "the command refuses before simulating any edge: {text}"
        );
        assert!(
            calls.lock().unwrap().is_empty(),
            "the modeler is never called: {kind:?}"
        );
        assert_wrote_nothing(&app, before);

        release.store(true, Ordering::SeqCst);
        app.abort_solid_boolean();
    }
}
