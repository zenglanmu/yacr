
pub(crate) fn body_is_hidden(controller: &HostController, body: EntityId) -> bool {
    let state = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity_display_state(body);
    matches!(
        state.attributes.transparency,
        EntityTransparency::Explicit(opacity) if opacity <= 0.001
    )
}

pub(crate) fn body_is_by_layer(controller: &HostController, body: EntityId) -> bool {
    let state = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity_display_state(body);
    matches!(state.attributes.transparency, EntityTransparency::ByLayer)
}

/// Build the base `EXTRUDE 20` + blind `EXTRUDECUT 8` chain with the real
/// kernel and return the controller, the body and the first circle profile.
pub(crate) fn base_with_blind_cut() -> (HostController, EntityId, EntityId) {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    let profile = create_circle_profile(
        &mut controller,
        FIRST_CENTER_X,
        FIRST_CENTER_Y,
        FIRST_RADIUS,
    );
    select_for_cut(&mut controller, body, profile);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(FIRST_DEPTH),
    );
    assert_volume(&mut controller, body, blind_cut_volume(), "blind cut chain");
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the base and the blind cut are the two history rows"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_cut_row(&controller, body, profile, FIRST_DEPTH, 1);
    assert!(
        !controller.session.feature_history[1].suppressed,
        "the fresh cut row is not suppressed"
    );
    (controller, body, profile)
}

/// Build the base + two disjoint blind cuts chain and return the controller,
/// the body and both circle profiles. The second cut is the r = 4 circle at
/// (10, 10) with depth 5, recorded as order 2.
pub(crate) fn base_with_two_blind_cuts() -> (HostController, EntityId, EntityId, EntityId) {
    let (mut controller, body, first) = base_with_blind_cut();
    let second = create_circle_profile(
        &mut controller,
        SECOND_CENTER_X,
        SECOND_CENTER_Y,
        SECOND_RADIUS,
    );
    select_for_cut(&mut controller, body, second);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(SECOND_DEPTH),
    );
    assert_volume(
        &mut controller,
        body,
        two_cut_volume(),
        "two disjoint blind cuts",
    );
    assert_eq!(
        controller.session.feature_history.len(),
        3,
        "base + first cut + second cut"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_cut_row(&controller, body, first, FIRST_DEPTH, 1);
    assert_cut_row(&controller, body, second, SECOND_DEPTH, 2);
    (controller, body, first, second)
}

/// Reopen the snapshot in a fresh controller and inject the real modeler and
/// tessellator, matching the r171/r177 reopen helper.
pub(crate) fn reopen_snapshot(snapshot: &cad_db::DocumentSnapshot) -> HostController {
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    reopened
        .install_snapshot(snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install snapshot");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    reopened.application.set_solid_modeler(Some(modeler));
    reopened
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    reopened
}
