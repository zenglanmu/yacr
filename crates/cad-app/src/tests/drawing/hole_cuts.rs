
pub(crate) const BODY: u128 = 1301;
const BODY_OTHER: u128 = 1302;
const LINE_OTHER: u128 = 1303;
pub(crate) use super::hole_fake_modeler::{FakeHoleModeler, HoleCall, SHIFTED_SHELL};

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let (app, session) = super::extrude_profile::app_with(entities);
    (app, session)
}

pub(crate) fn hole_fixture() -> (Application, SessionState, Arc<Mutex<Vec<HoleCall>>>) {
    let (mut app, session) = app_with(vec![exact_target(BODY)]);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeHoleModeler {
        calls: calls.clone(),
    })));
    (app, session, calls)
}

pub(crate) fn select(session: &mut SessionState, refs: Vec<SelectionRef>) {
    session.selection = SelectionSet::from_refs(refs);
}

pub(crate) fn run_hole(
    app: &mut Application,
    session: &mut SessionState,
    input: HoleInput,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::Hole),
        CommandPayload::Hole(input),
    )
}

fn blind() -> HoleInput {
    HoleInput {
        x: 0.5,
        y: 0.5,
        diameter: 0.4,
        depth: Some(0.5),
        counterbore: None,
        countersink: None,
        center_from_point: false,
        center_from_face: false,
        thread_nominal: None,
        thread_standard: None,
    }
}

pub(crate) fn stored_shell_id(app: &Application) -> u32 {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(BODY))
        .expect("the body row exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("the body row must stay a Body3d");
    };
    let BodyExact::Exact(brep) = &body.exact else {
        panic!("the body must stay exact");
    };
    brep.shells[0].id
}
#[test]
fn hole_cuts_a_blind_vertical_cylinder_and_replaces_the_body_in_place() {
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before_revision = revision(&app);
    let before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(BODY))
        .cloned()
        .expect("the body row exists");
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = run_hole(&mut app, &mut session, blind()).expect("HOLE");

    assert_eq!(outcome.objects, vec![ObjectId(BODY)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities,
        "the target is replaced in place"
    );
    let after = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(BODY))
        .cloned()
        .expect("the body row still exists");
    assert_eq!(after.id, before.id);
    assert_eq!(after.layer, before.layer);
    assert_eq!(after.space, before.space);
    assert_eq!(after.draw_order, before.draw_order);
    assert_eq!(after.object.type_key, before.object.type_key);
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the subtract result was stored"
    );

    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 2, "one extrude then one subtract");
    let HoleCall::Extrude {
        profile,
        direction,
        distance,
    } = &recorded[0]
    else {
        panic!("the first call must be the extrusion");
    };
    assert_eq!(profile.len(), 1, "one circle profile");
    let BrepCurve::Circle {
        center,
        normal,
        u_dir,
        radius,
    } = &profile[0]
    else {
        panic!("the extrusion profile must be a circle");
    };
    assert!((center.x - 0.5).abs() < 1e-9);
    assert!((center.y - 0.5).abs() < 1e-9);
    assert!(
        (center.z - 1.0).abs() < 1e-9,
        "the profile sits on the top bound"
    );
    assert!((normal.z - 1.0).abs() < 1e-9);
    assert!((u_dir.x - 1.0).abs() < 1e-9);
    assert!((radius - 0.2).abs() < 1e-9, "radius is diameter / 2");
    assert!((direction.z + 1.0).abs() < 1e-9, "the cut goes along -Z");
    assert!(direction.x.abs() < 1e-9 && direction.y.abs() < 1e-9);
    assert!(
        (distance - 0.5).abs() < 1e-9,
        "the blind depth is the distance"
    );
    let HoleCall::Subtract { left, right } = &recorded[1] else {
        panic!("the second call must be the subtract");
    };
    assert_eq!(left.shells.len(), 1);
    assert_eq!(right.shells.len(), 1);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the success is reported"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "one undo restores the exact pre-hole body"
    );
}
#[test]
fn hole_through_cuts_the_full_height_plus_the_through_all_margin() {
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            x: 0.5,
            y: 0.5,
            diameter: 1.0,
            depth: None,
            counterbore: None,
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        },
    )
    .expect("THROUGH");
    let recorded = calls.lock().unwrap().clone();
    let HoleCall::Extrude {
        direction,
        distance,
        ..
    } = &recorded[0]
    else {
        panic!("the first call must be the extrusion");
    };
    assert!((direction.z + 1.0).abs() < 1e-9);
    assert!(
        (distance - 2.0).abs() < 1e-9,
        "unit height 1 + max(0.25, 1.0) margin = 2.0"
    );
    assert!(matches!(recorded[1], HoleCall::Subtract { .. }));
}
#[test]
fn hole_cbore_cuts_the_counterbore_first_then_the_main_hole_in_one_undo_step() {
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let before_revision = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            x: 0.5,
            y: 0.5,
            diameter: 0.4,
            depth: Some(0.5),
            counterbore: Some(HoleCounterbore {
                diameter: 0.8,
                depth: 0.2,
            }),
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        },
    )
    .expect("HOLE CBORE");

    assert_eq!(outcome.objects, vec![ObjectId(BODY)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities,
        "the target is replaced in place, not duplicated"
    );
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the final subtract was stored"
    );

    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 4, "extrude, subtract, extrude, subtract");
    let HoleCall::Extrude {
        profile,
        direction,
        distance,
    } = &recorded[0]
    else {
        panic!("the first call must be the counterbore extrusion");
    };
    let BrepCurve::Circle {
        center,
        normal,
        u_dir,
        radius,
    } = &profile[0]
    else {
        panic!("the counterbore profile must be a circle");
    };
    assert!((center.x - 0.5).abs() < 1e-9);
    assert!((center.y - 0.5).abs() < 1e-9);
    assert!((center.z - 1.0).abs() < 1e-9, "the same top bound");
    assert!((normal.z - 1.0).abs() < 1e-9);
    assert!((u_dir.x - 1.0).abs() < 1e-9);
    assert!(
        (radius - 0.4).abs() < 1e-9,
        "the counterbore radius is its diameter / 2"
    );
    assert!((direction.z + 1.0).abs() < 1e-9);
    assert!(
        (distance - 0.2).abs() < 1e-9,
        "the counterbore depth is the first extrusion distance"
    );
    let HoleCall::Subtract { left, right } = &recorded[1] else {
        panic!("the second call must subtract the counterbore from the target");
    };
    assert_eq!(
        left.shells[0].id, 0,
        "the first subtract starts from the target body"
    );
    assert_eq!(
        right.shells[0].id, 0,
        "the counterbore cutter comes from the first extrusion"
    );
    let HoleCall::Extrude {
        profile, distance, ..
    } = &recorded[2]
    else {
        panic!("the third call must be the main hole extrusion");
    };
    let BrepCurve::Circle { radius, .. } = &profile[0] else {
        panic!("the main hole profile must be a circle");
    };
    assert!(
        (radius - 0.2).abs() < 1e-9,
        "the main radius is its diameter / 2"
    );
    assert!(
        (distance - 0.5).abs() < 1e-9,
        "the main blind depth follows the counterbore"
    );
    let HoleCall::Subtract { left, right } = &recorded[3] else {
        panic!("the fourth call must subtract the main hole from the intermediate body");
    };
    assert_eq!(
        left.shells[0].id, SHIFTED_SHELL,
        "the second subtract starts from the intermediate body"
    );
    assert_eq!(right.shells[0].id, 0);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the success is reported"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "one undo restores the exact pre-hole body"
    );
}
#[test]
fn hole_cbore_with_a_through_hole_takes_any_positive_counterbore_depth() {
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        HoleInput {
            x: 0.5,
            y: 0.5,
            diameter: 1.0,
            depth: None,
            counterbore: Some(HoleCounterbore {
                diameter: 1.5,
                depth: 1.5,
            }),
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        },
    )
    .expect("THROUGH CBORE");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 4);
    let HoleCall::Extrude { distance, .. } = &recorded[0] else {
        panic!("the first call must be the counterbore extrusion");
    };
    assert!(
        (distance - 1.5).abs() < 1e-9,
        "a through main hole lets the counterbore depth exceed the body height"
    );
    let HoleCall::Extrude { distance, .. } = &recorded[2] else {
        panic!("the third call must be the main hole extrusion");
    };
    assert!(
        (distance - 2.0).abs() < 1e-9,
        "unit height 1 + max(0.25, 1.0) margin = 2.0"
    );
}

#[test]
fn hole_refuses_wrong_selections_before_the_kernel_or_any_write() {
    let before_input = blind();

    let (mut app, mut session, calls) = hole_fixture(); // No selection.
    let before = revision(&app);
    let error =
        run_hole(&mut app, &mut session, before_input.clone()).expect_err("empty selection");
    assert!(refusal_text(error).starts_with("hole.selection_required"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());

    // A LINE is not a solid body.
    let (mut app, mut session, calls) = hole_fixture_with(vec![
        exact_target(BODY),
        line(LINE_OTHER, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)),
    ]);
    select(&mut session, vec![ref_of(LINE_OTHER)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, before_input.clone()).expect_err("a LINE");
    assert!(refusal_text(error).starts_with("hole.not_a_solid"));
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());

    // Two distinct bodies.
    let (mut app, mut session, calls) =
        hole_fixture_with(vec![exact_target(BODY), exact_target(BODY_OTHER)]);
    select(&mut session, vec![ref_of(BODY), ref_of(BODY_OTHER)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, before_input.clone()).expect_err("two bodies");
    assert!(refusal_text(error).starts_with("hole.selection_multiple"));
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());

    // A face ref names a sub-element, not one whole body.
    let (mut app, mut session, calls) = hole_fixture();
    select(
        &mut session,
        vec![super::chamfer_edge::face_ref(BODY, "face-0")],
    );
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, before_input).expect_err("a face ref");
    assert!(refusal_text(error).starts_with("hole.not_addressable"));
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());

    // A ref from another document is a selection change.
    let (app, _session, _calls) = hole_fixture();
    let foreign = SelectionRef {
        document: DocumentId(2),
        ..ref_of(BODY)
    };
    let error = crate::app_chamfer_edge::hole_target(&app, DocumentId(1), &[foreign])
        .expect_err("a foreign ref");
    assert!(refusal_text(error).starts_with("hole.selection_changed"));
}

pub(crate) fn hole_fixture_with(
    entities: Vec<DbEntity>,
) -> (Application, SessionState, Arc<Mutex<Vec<HoleCall>>>) {
    let (mut app, session) = app_with(entities);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeHoleModeler {
        calls: calls.clone(),
    })));
    (app, session, calls)
}
