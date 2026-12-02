#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_body_without_exact_geometry_refuses_and_never_measures_the_display_mesh() {
    // The display cache is a valid closed tetrahedron: a dishonest path could
    // report a mesh volume from it, so the refusal must win and the modeler must
    // not even be called.
    let (mut app, mut session) = app_with_bodies(vec![body_entity(
        BODY_A,
        BodyKind::Solid,
        BodyExact::Unavailable {
            reason: "the ACIS payload carried no exact geometry".into(),
        },
    )]);
    let (calls, _) = with_modeler(&mut app, Answer::Mass);
    let before = revision(&app);
    select_bodies(&mut app, &mut session, &[BODY_A]);
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("no exact B-rep"));
    assert!(text.starts_with("massprop.body_not_exact:"), "{text}");
    assert!(text.contains("no exact B-rep"), "{text}");
    assert!(
        !text.contains("volume="),
        "no mesh volume is invented: {text}"
    );
    assert_eq!(*calls.lock().unwrap(), 0, "nothing is sent to the kernel");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn two_selected_bodies_report_two_object_rows() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A), exact_box(BODY_B)]);
    with_modeler(&mut app, Answer::Mass);
    select_bodies(&mut app, &mut session, &[BODY_A, BODY_B]);
    let outcome = massprop(&mut app, &mut session).expect("two exact bodies");
    let rows: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "massprop.object")
        .collect();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0].object, Some(ObjectId(BODY_A)));
    assert_eq!(rows[1].object, Some(ObjectId(BODY_B)));
    for row in rows {
        assert!(row.message.contains("volume=1.000000"), "{}", row.message);
    }
}
#[test]
pub(crate) fn a_body_face_ref_alone_measures_the_owning_body() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    with_modeler(&mut app, Answer::Mass);
    select_refs(
        &mut app,
        &mut session,
        vec![body_ref(BODY_A, Some(face("brep:face:0/0")))],
    );
    let outcome = massprop(&mut app, &mut session).expect("a face ref is a body ref");
    let rows: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "massprop.object")
        .collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].object, Some(ObjectId(BODY_A)));
}
#[test]
pub(crate) fn a_body_face_ref_resolves_to_its_body_and_counts_once() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    let (calls, _) = with_modeler(&mut app, Answer::Mass);
    // A plain body ref plus two of its face refs: one body has one mass.
    select_refs(
        &mut app,
        &mut session,
        vec![
            body_ref(BODY_A, None),
            body_ref(BODY_A, Some(face("brep:face:0/0"))),
            body_ref(BODY_A, Some(face("brep:face:0/1"))),
        ],
    );
    let outcome = massprop(&mut app, &mut session).expect("a face ref measures its owning body");
    let rows: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "massprop.object")
        .collect();
    assert_eq!(
        rows.len(),
        1,
        "the body and its faces are one object: {rows:?}"
    );
    assert_eq!(rows[0].object, Some(ObjectId(BODY_A)));
    assert_eq!(*calls.lock().unwrap(), 1, "one integration for one body");
}
#[test]
pub(crate) fn a_sub_element_ref_on_non_body_geometry_still_refuses_not_addressable() {
    let (mut app, mut session) = app_with_bodies(vec![circle_entity(CIRCLE_A)]);
    with_modeler(&mut app, Answer::Mass);
    select_refs(
        &mut app,
        &mut session,
        vec![body_ref(CIRCLE_A, Some(face("brep:face:0/0")))],
    );
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("a circle face"));
    assert!(text.starts_with("massprop.not_addressable:"), "{text}");
    assert!(text.contains("sub-elements"), "{text}");
}
#[test]
pub(crate) fn a_mixed_body_and_region_selection_names_the_kinds_and_counts() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A), circle_entity(CIRCLE_A)]);
    with_modeler(&mut app, Answer::Mass);
    select_bodies(&mut app, &mut session, &[BODY_A, CIRCLE_A]);
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("mixed"));
    assert!(text.starts_with("massprop.mixed_selection:"), "{text}");
    assert!(
        text.contains("1 distinct 3D body entity/entities and 1 distinct other object(s)"),
        "{text}"
    );
    assert!(
        text.contains("a CIRCLE"),
        "the offending kind is named: {text}"
    );
}
#[test]
pub(crate) fn a_non_solid_body_refuses_by_name() {
    let (mut app, mut session) = app_with_bodies(vec![body_entity(
        BODY_A,
        BodyKind::Sheet,
        BodyExact::Exact(Box::new(unit_box())),
    )]);
    with_modeler(&mut app, Answer::Mass);
    select_bodies(&mut app, &mut session, &[BODY_A]);
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("a sheet"));
    assert!(text.starts_with("massprop.body_not_solid:"), "{text}");
    assert!(text.contains("Sheet"), "{text}");
}
#[test]
pub(crate) fn an_empty_exact_brep_refuses_by_name() {
    let (mut app, mut session) = app_with_bodies(vec![body_entity(
        BODY_A,
        BodyKind::Solid,
        BodyExact::Exact(Box::new(BrepData {
            shells: Vec::new(),
            placement: None,
            tolerance: None,
            kernel_record: None,
        })),
    )]);
    with_modeler(&mut app, Answer::Mass);
    select_bodies(&mut app, &mut session, &[BODY_A]);
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("an empty B-rep"));
    assert!(text.starts_with("massprop.body_not_exact:"), "{text}");
    assert!(text.contains("empty exact B-rep"), "{text}");
}
#[test]
pub(crate) fn a_negative_volume_refuses_as_not_positive() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    with_modeler(&mut app, Answer::NegativeVolume);
    select_bodies(&mut app, &mut session, &[BODY_A]);
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("inside-out body"));
    assert!(
        text.starts_with("massprop.body_not_positive_volume:"),
        "{text}"
    );
    assert!(text.contains("not finite and positive"), "{text}");
}
#[test]
pub(crate) fn one_failing_body_makes_the_whole_run_report_nothing() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A), exact_box(BODY_B)]);
    let (calls, _) = with_modeler_sequence(&mut app, vec![Answer::Mass, Answer::Failed]);
    let before = revision(&app);
    select_bodies(&mut app, &mut session, &[BODY_A, BODY_B]);
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("body #2 failed"));
    assert!(text.starts_with("massprop.body_kernel_failed:"), "{text}");
    assert_eq!(
        *calls.lock().unwrap(),
        2,
        "both bodies were integrated before the refusal"
    );
    assert_eq!(
        revision(&app),
        before,
        "a refusal reports no partial object"
    );
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn massprop_refuses_while_a_solid_boolean_runs() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A), exact_box(BODY_B)]);
    let (calls, _) = with_modeler(&mut app, Answer::Mass);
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

    select_bodies(&mut app, &mut session, &[BODY_A]);
    let text = unsupported_text(massprop(&mut app, &mut session).expect_err("kernel busy"));
    assert!(text.starts_with("massprop.kernel_busy:"), "{text}");
    assert!(
        text.contains("a solid boolean is running; wait for it to settle"),
        "{text}"
    );
    assert_eq!(
        *calls.lock().unwrap(),
        0,
        "MASSPROP must not queue behind the kernel"
    );

    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();
}

// ---------------------------------------------------------------------------
// MEASUREGEOM VOLUME (single exact body path)
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn measuregeom_volume_reports_the_single_exact_body() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    with_modeler(&mut app, Answer::Mass);
    select_refs(&mut app, &mut session, vec![body_ref(BODY_A, None)]);
    let revision_before = revision(&app);
    let undo_before = app.can_undo(&DocumentId(1));
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::MeasureGeom,
                CommandPayload::MeasureGeom(MeasureGeomOption::Volume),
            ),
        )
        .expect("VOLUME reports the exact body");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "measuregeom.volume")
        .expect("the VOLUME report");
    assert!(report.message.contains("volume=1.000000"), "{report:?}");
    assert!(
        report.message.contains("surface_area=6.000000"),
        "{report:?}"
    );
    assert_eq!(revision(&app), revision_before, "read-only");
    assert_eq!(app.can_undo(&DocumentId(1)), undo_before, "no undo entry");
}
#[test]
pub(crate) fn measuregeom_volume_refuses_multi_body_non_body_and_unavailable_kernel_by_name() {
    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A), exact_box(BODY_B)]);
    with_modeler(&mut app, Answer::Mass);
    select_refs(
        &mut app,
        &mut session,
        vec![body_ref(BODY_A, None), body_ref(BODY_B, None)],
    );
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::MeasureGeom,
                CommandPayload::MeasureGeom(MeasureGeomOption::Volume),
            ),
        )
        .expect_err("two bodies are refused");
    assert!(
        format!("{error:?}").contains("measuregeom.volume.multiple"),
        "{error:?}"
    );

    let (mut app, mut session) = app_with_bodies(vec![circle_entity(CIRCLE_A)]);
    with_modeler(&mut app, Answer::Mass);
    select_refs(&mut app, &mut session, vec![body_ref(CIRCLE_A, None)]);
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::MeasureGeom,
                CommandPayload::MeasureGeom(MeasureGeomOption::Volume),
            ),
        )
        .expect_err("a circle is not a body");
    assert!(
        format!("{error:?}").contains("measuregeom.volume.unsupported"),
        "{error:?}"
    );

    let (mut app, mut session) = app_with_bodies(vec![exact_box(BODY_A)]);
    select_refs(&mut app, &mut session, vec![body_ref(BODY_A, None)]);
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::MeasureGeom,
                CommandPayload::MeasureGeom(MeasureGeomOption::Volume),
            ),
        )
        .expect_err("no kernel is installed");
    assert!(
        format!("{error:?}").contains("massprop.body_modeler_unavailable"),
        "{error:?}"
    );
    assert_eq!(revision(&app), Revision(0), "refusals write nothing");
    assert!(!app.can_undo(&DocumentId(1)));
}
