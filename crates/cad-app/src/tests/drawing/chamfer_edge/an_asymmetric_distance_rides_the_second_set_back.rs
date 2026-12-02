#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_asymmetric_distance_rides_the_second_set_back() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let calls = with_modeler(&mut app, Answer::Chamfered);
    set_distances(&mut session, 1.0, 2.0);
    let (id, payload) = chamfer_command(body_ref(BODY_A), p(0.0, 0.0, 1.0));
    execute(&mut app, &mut session, id, payload).expect("the edge is chamfered");
    let calls = calls.lock().unwrap();
    assert_eq!(calls[0].distance, 1.0);
    assert_eq!(calls[0].second, Some(2.0));
}
#[test]
pub(crate) fn a_face_ref_selection_collapses_to_the_owning_body() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    with_modeler(&mut app, Answer::Chamfered);
    set_distances(&mut session, 0.5, 0.5);
    let before_revision = revision(&app);
    let (id, payload) = chamfer_command(face_ref(BODY_A, "face-3"), p(0.5, 0.0, 1.0));
    let outcome = execute(&mut app, &mut session, id, payload)
        .expect("a face ref names its owning body, which is what is chamfered");
    assert_eq!(outcome.objects, vec![ObjectId(BODY_A)]);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert!(app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn a_body_and_its_own_face_ref_are_one_body_not_two() {
    let (app, _session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let refs = [body_ref(BODY_A), face_ref(BODY_A, "face-0")];
    let target = crate::chamfer_edge_target(&app, DocumentId(1), &refs)
        .expect("several refs to one body collapse to one");
    assert_eq!(target.body.entity, EntityId(BODY_A));
    assert_eq!(target.body.sub_element, None);
    assert_eq!(target.body.instance, InstancePath::default());
}

// ---- refusals (zero revision, zero undo) ----------------------------------
#[test]
pub(crate) fn an_empty_selection_is_refused() {
    let (app, _session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let error = crate::chamfer_edge_target(&app, DocumentId(1), &[]).expect_err("empty selection");
    assert!(
        refusal_text(error).starts_with("chamferedge.selection_required:"),
        "got the wrong refusal"
    );
}
#[test]
pub(crate) fn two_distinct_bodies_are_refused() {
    let (app, _session) = app_with_bodies(vec![exact_box(BODY_A), exact_box(BODY_B)]);
    let refs = [body_ref(BODY_A), body_ref(BODY_B)];
    let error = crate::chamfer_edge_target(&app, DocumentId(1), &refs).expect_err("two bodies");
    assert!(refusal_text(error).starts_with("chamferedge.selection_multiple:"));
}
#[test]
pub(crate) fn a_line_is_not_a_solid() {
    let (app, _session) = app_with_bodies(vec![line_entity(LINE_A)]);
    let error =
        crate::chamfer_edge_target(&app, DocumentId(1), &[body_ref(LINE_A)]).expect_err("a LINE");
    assert!(refusal_text(error).starts_with("chamferedge.not_a_solid:"));
}
#[test]
pub(crate) fn a_block_instance_member_is_not_addressable() {
    let (app, _session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let reference = SelectionRef {
        instance: InstancePath(vec![EntityId(900)]),
        ..body_ref(BODY_A)
    };
    let error = crate::chamfer_edge_target(&app, DocumentId(1), &[reference])
        .expect_err("an instance path");
    assert!(refusal_text(error).starts_with("chamferedge.not_addressable:"));
}
#[test]
pub(crate) fn a_sub_element_of_non_body_geometry_is_not_addressable() {
    let (app, _session) = app_with_bodies(vec![line_entity(LINE_A)]);
    let error = crate::chamfer_edge_target(&app, DocumentId(1), &[face_ref(LINE_A, "v0")])
        .expect_err("a LINE sub-element");
    assert!(refusal_text(error).starts_with("chamferedge.not_addressable:"));
}
#[test]
pub(crate) fn a_body_without_exact_geometry_is_not_exact() {
    let body = body_entity(
        BODY_A,
        BodyKind::Solid,
        BodyExact::Unavailable {
            reason: "imported without ACIS".into(),
        },
    );
    let (app, _session) = app_with_bodies(vec![body]);
    let error = crate::chamfer_edge_target(&app, DocumentId(1), &[body_ref(BODY_A)])
        .expect_err("non-exact body");
    assert!(refusal_text(error).starts_with("chamferedge.not_exact:"));
}
#[test]
pub(crate) fn a_sheet_body_is_not_a_solid() {
    let body = body_entity(
        BODY_A,
        BodyKind::Sheet,
        BodyExact::Exact(Box::new(unit_box())),
    );
    let (app, _session) = app_with_bodies(vec![body]);
    let error = crate::chamfer_edge_target(&app, DocumentId(1), &[body_ref(BODY_A)])
        .expect_err("a sheet body");
    assert!(refusal_text(error).starts_with("chamferedge.not_a_solid:"));
}
#[test]
pub(crate) fn a_paper_space_body_is_not_model_space() {
    let mut body = exact_box(BODY_A);
    body.space = SpaceId::Paper(LayoutId(1));
    let (app, _session) = app_with_bodies(vec![body]);
    let error = crate::chamfer_edge_target(&app, DocumentId(1), &[body_ref(BODY_A)])
        .expect_err("a paper-space body");
    assert!(refusal_text(error).starts_with("chamferedge.not_model_space:"));
}
#[test]
pub(crate) fn an_erased_body_is_a_selection_change() {
    let (app, _session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let error = crate::chamfer_edge_target(&app, DocumentId(1), &[body_ref(BODY_B)])
        .expect_err("an entity that does not exist");
    assert!(refusal_text(error).starts_with("chamferedge.selection_changed:"));
}
#[test]
pub(crate) fn a_curved_body_refusal_passes_through_as_solid_lift_requires_planar() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    with_modeler(&mut app, Answer::Unsupported("solid.lift_requires_planar"));
    set_distances(&mut session, 0.5, 0.5);
    let before = revision(&app);
    let (id, payload) = chamfer_command(body_ref(BODY_A), p(0.5, 0.0, 1.0));
    let error = execute(&mut app, &mut session, id, payload).expect_err("the kernel declines");
    let text = refusal_text(error);
    assert!(
        text.starts_with("solid.lift_requires_planar:"),
        "the kernel reason is never re-prefixed or wrapped: {text}"
    );
    assert_wrote_nothing(&app, before);
}
#[test]
pub(crate) fn a_seed_far_from_every_edge_passes_through_as_solid_edge_not_found() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    with_modeler(&mut app, Answer::Unsupported("solid.edge_not_found"));
    set_distances(&mut session, 0.5, 0.5);
    let before = revision(&app);
    let (id, payload) = chamfer_command(body_ref(BODY_A), p(0.5, 0.5, 0.0));
    let error = execute(&mut app, &mut session, id, payload).expect_err("no edge near the seed");
    assert!(refusal_text(error).starts_with("solid.edge_not_found:"));
    assert_wrote_nothing(&app, before);
}
#[test]
pub(crate) fn a_kernel_failure_is_reported_with_its_named_reason() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    with_modeler(&mut app, Answer::Failed);
    set_distances(&mut session, 0.5, 0.5);
    let before = revision(&app);
    let (id, payload) = chamfer_command(body_ref(BODY_A), p(0.5, 0.0, 1.0));
    let error = execute(&mut app, &mut session, id, payload).expect_err("the kernel fails");
    assert!(refusal_text(error).starts_with("solid.kernel_failed:"));
    assert_wrote_nothing(&app, before);
}
#[test]
pub(crate) fn a_carrier_without_a_modeler_refuses_by_name_and_writes_nothing() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    set_distances(&mut session, 0.5, 0.5);
    let before = revision(&app);
    let (id, payload) = chamfer_command(body_ref(BODY_A), p(0.5, 0.0, 1.0));
    let error = execute(&mut app, &mut session, id, payload).expect_err("no modeler");
    assert_eq!(
        error,
        CadError::Unsupported("unsupported-runtime: solid-modeler".into())
    );
    assert_wrote_nothing(&app, before);
}
#[test]
pub(crate) fn the_distances_are_validated_at_execute_not_at_tool_start() {
    for (a, b) in [(0.0, 0.5), (0.5, 0.0), (0.5, f64::NAN), (0.5, 1.0e6 + 1.0)] {
        let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
        with_modeler(&mut app, Answer::Chamfered);
        // `NAN` cannot be stored through the validated channel; every legal
        // value is stored and the command still refuses the resulting pair.
        let stored_b = if b.is_nan() { 0.0 } else { b };
        set_distances(&mut session, a, stored_b);
        let before = revision(&app);
        let (id, payload) = chamfer_command(body_ref(BODY_A), p(0.5, 0.0, 1.0));
        let error = match execute(&mut app, &mut session, id, payload) {
            Err(error) => error,
            Ok(_) => panic!("A={a} B={b} must be refused"),
        };
        assert!(
            refusal_text(error).starts_with("chamferedge.distance_invalid:"),
            "A={a} B={b}"
        );
        assert_wrote_nothing(&app, before);
    }
}
#[test]
pub(crate) fn the_distance_predicate_refuses_zero_negative_nan_and_over_the_seam_bound() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, 1.0e6 + 1.0] {
        let error = crate::app_chamfer_edge::validate_chamfer_distance(bad)
            .expect_err("an out-of-range set-back");
        assert!(
            refusal_text(error).starts_with("chamferedge.distance_invalid:"),
            "{bad}"
        );
    }
    assert_eq!(
        crate::app_chamfer_edge::validate_chamfer_distance(0.5).unwrap(),
        0.5
    );
}
#[test]
pub(crate) fn a_none_payload_is_refused_before_any_kernel_work() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let calls = with_modeler(&mut app, Answer::Chamfered);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ChamferEdge),
        CommandPayload::None,
    )
    .expect_err("a typed CHAMFEREDGE carries no body or seed");
    assert!(refusal_text(error).starts_with("chamferedge.requires_payload:"));
    assert!(calls.lock().unwrap().is_empty());
    assert_wrote_nothing(&app, before);
}

// ---- the kernel slot ------------------------------------------------------
/// A modeler whose `Boolean` operation blocks until `release` is set, so a real
/// background boolean holds the kernel slot without a real kernel.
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
#[test]
pub(crate) fn chamfer_refuses_while_a_solid_boolean_runs() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A), exact_box(BODY_B)]);
    let calls = with_modeler(&mut app, Answer::Chamfered);
    set_distances(&mut session, 0.5, 0.5);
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
    let (id, payload) = chamfer_command(body_ref(BODY_A), p(0.5, 0.0, 1.0));
    let error = execute(&mut app, &mut session, id, payload).expect_err("kernel busy");
    assert!(
        refusal_text(error).starts_with("chamferedge.kernel_busy:"),
        "the command must not queue behind the kernel"
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "the chamfer never reached the modeler"
    );
    assert_wrote_nothing(&app, before);

    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();
}
