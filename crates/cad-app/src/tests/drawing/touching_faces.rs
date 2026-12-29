
// ---- empty / contact / zero-volume ---------------------------------------

#[test]
fn touching_faces_report_no_volume_when_the_kernel_returns_an_empty_intersection() {
    let (outcome, calls) = calls_for(Answer::Empty, vec![first_box(10), touch_box(20)]);
    assert!(outcome.changes.is_none());
    let none = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.none")
        .expect("an empty exact intersection is no interference");
    assert!(
        none.message.contains("exact boolean intersection is empty"),
        "{}",
        none.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.candidate"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.volume"));
    assert_eq!(
        calls,
        vec![Call::Boolean(BooleanOp::Intersect)],
        "an empty intersection is not integrated"
    );
}

#[test]
fn a_zero_volume_integration_is_reported_as_no_penetration() {
    let (outcome, calls) = calls_for(Answer::ZeroVolume, vec![first_box(10), overlap_box(20)]);
    let none = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.none")
        .expect("a zero-volume result is no penetration");
    assert!(
        none.message.contains("encloses zero volume"),
        "{}",
        none.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.candidate"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.volume"));
    assert_eq!(
        calls,
        vec![
            Call::Boolean(BooleanOp::Intersect),
            Call::Mass { density: 1.0 }
        ]
    );
}

// ---- fallbacks: mesh / no modeler / kernel refusal / failure -------------

#[test]
fn overlapping_meshes_stay_a_named_candidate_and_never_reach_the_kernel() {
    let (mut app, mut session) = app_with(vec![cube(10, 0.0, 1.0), cube(20, 0.5, 1.5)]);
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
    let candidate = candidate(&outcome, "interference.mesh_not_supported");
    assert!(
        candidate
            .message
            .contains("min=(0.500000, 0.500000, 0.500000)"),
        "{}",
        candidate.message
    );
    assert!(
        candidate.message.contains("no penetration volume"),
        "{}",
        candidate.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.volume"));
    assert!(
        calls.lock().expect("call log").is_empty(),
        "mesh interference is not approximated by the exact kernel"
    );
}

#[test]
fn a_carrier_without_a_modeler_falls_back_to_a_named_candidate() {
    let (mut app, mut session) = app_with(vec![first_box(10), overlap_box(20)]);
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
    let candidate = candidate(&outcome, "interference.no_modeler");
    assert!(
        candidate
            .message
            .contains("display meshes are never substituted"),
        "{}",
        candidate.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.volume"));
}

#[test]
fn inexact_and_non_solid_bodies_fall_back_by_name() {
    let inexact = exact_body_with(
        20,
        p3(0.5, 0.5, 0.5),
        p3(1.5, 1.5, 1.5),
        BodyKind::Solid,
        BodyExact::Unavailable {
            reason: "the source payload carried no exact geometry".into(),
        },
    );
    let (outcome, calls) = calls_for(Answer::Overlap, vec![first_box(10), inexact]);
    candidate(&outcome, "interference.no_exact_brep");
    assert!(calls.is_empty());

    let sheet = exact_body_with(
        20,
        p3(0.5, 0.5, 0.5),
        p3(1.5, 1.5, 1.5),
        BodyKind::Sheet,
        BodyExact::Exact(Box::new(unit_box())),
    );
    let (outcome, calls) = calls_for(Answer::Overlap, vec![first_box(10), sheet]);
    candidate(&outcome, "interference.not_closed_solid");
    assert!(calls.is_empty());
}

#[test]
fn an_unsupported_kernel_operation_is_a_named_candidate() {
    let (outcome, calls) = calls_for(Answer::Unsupported, vec![first_box(10), overlap_box(20)]);
    let candidate = candidate(&outcome, "interference.kernel_refused");
    assert!(
        candidate.message.contains("solid.lift_requires_planar"),
        "the structured kernel code is carried: {}",
        candidate.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.volume"));
    assert_eq!(calls, vec![Call::Boolean(BooleanOp::Intersect)]);
}

#[test]
fn a_kernel_failure_is_a_named_candidate_not_a_volume() {
    let (outcome, calls) = calls_for(Answer::KernelFailed, vec![first_box(10), overlap_box(20)]);
    let candidate = candidate(&outcome, "interference.kernel_failed");
    assert!(
        candidate.message.contains("solid.kernel_failed"),
        "{}",
        candidate.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.volume"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.none"));
    assert_eq!(calls, vec![Call::Boolean(BooleanOp::Intersect)]);
}

#[test]
fn mass_properties_refusals_and_invalid_results_fall_back_by_name() {
    for (answer, reason) in [
        (Answer::MassUnsupported, "interference.mass_refused"),
        (Answer::MassFailed, "interference.mass_failed"),
        (
            Answer::MassUnexpectedBody,
            "interference.mass_unexpected_product",
        ),
        (Answer::MassNegative, "interference.mass_invalid"),
        (Answer::MassNonFinite, "interference.mass_invalid"),
    ] {
        let (outcome, calls) = calls_for(answer, vec![first_box(10), overlap_box(20)]);
        candidate(&outcome, reason);
        assert!(!outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "interference.volume"));
        assert_eq!(
            calls,
            vec![
                Call::Boolean(BooleanOp::Intersect),
                Call::Mass { density: 1.0 }
            ]
        );
    }
}

// ---- kernel busy (bounded synchronous carve-out) -------------------------

#[test]
fn a_running_solid_boolean_makes_the_check_refuse_by_name_without_calling_the_kernel() {
    let (mut app, mut session) = app_with(vec![first_box(10), overlap_box(20)]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    let release = Arc::new(AtomicBool::new(false));
    let operands: Vec<SolidBooleanOperand> = {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        [10u128, 20]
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
        Arc::new(super::massprop_solid::BlockingBooleanModeler {
            release: release.clone(),
        }),
    )
    .expect("start a blocking boolean");
    assert!(app.solid_boolean_running(), "the kernel slot is held");

    select(&mut session, &[10, 20]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("busy check reports");
    assert!(outcome.changes.is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.kernel_busy"));
    let candidate = candidate(&outcome, "interference.kernel_busy");
    assert!(
        candidate.message.contains("wait for it to settle"),
        "{}",
        candidate.message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.volume"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.none"));
    assert!(
        calls.lock().expect("call log").is_empty(),
        "the synchronous read fails fast instead of queueing behind the kernel"
    );

    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();
}

// ---- unchanged selection/payload refusals --------------------------------

#[test]
fn the_check_refuses_bad_selections_and_a_payload() {
    let (mut app, mut session) = app_with(vec![
        cube(10, 0.0, 1.0),
        cube(20, 2.0, 3.0),
        ent(
            30,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(1.0, 0.0, 0.0),
            },
            30,
        ),
    ]);
    // An empty selection now auto-collects the top-level model-space meshes
    // (10 and 20); the LINE 30 is not a body or mesh and stays out. No modeler
    // is injected, but the two meshes are AABB-disjoint so the check succeeds.
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("an empty selection auto-checks the model-space meshes");
    assert_eq!(
        outcome.objects,
        vec![ObjectId(10), ObjectId(20)],
        "only the two meshes are auto-collected, never the LINE"
    );
    select(&mut session, &[10]);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect_err("one entity");
    assert!(
        format!("{error}").contains("interference.selection"),
        "{error}"
    );
    // The selection set dedupes, so naming the same row twice arrives as one
    // reference and is refused by the arity rule.
    select(&mut session, &[10, 10]);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect_err("deduped selection");
    assert!(
        format!("{error}").contains("interference.selection"),
        "{error}"
    );
    select(&mut session, &[10, 30]);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect_err("a LINE is not solid");
    assert!(
        format!("{error}").contains("interference.not_solid"),
        "{error}"
    );
    select(&mut session, &[10, 20]);
    let error = run(&mut app, &mut session, CommandPayload::Points(vec![])).expect_err("payload");
    assert!(
        format!("{error}").contains("interference.invalid_payload"),
        "{error}"
    );
}
