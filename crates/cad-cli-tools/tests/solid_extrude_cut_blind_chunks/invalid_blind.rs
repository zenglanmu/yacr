
#[test]
fn invalid_blind_depths_are_refused_before_any_kernel_write() {
    let (mut controller, body, profile) = cut_fixture(0.0);
    select_for_cut(&mut controller, body, profile);
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let document = controller.document_id;
    let before_undo = controller.application.history[&document].undo_depth();
    let before_history = controller.session.feature_history.len();

    for depth in [0.0, -1.0, -0.001, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let error = extrude_cut(&mut controller, CommandPayload::ExtrudeCutDepth(depth))
            .expect_err("an invalid blind depth is refused");
        let text = refusal(error);
        assert!(
            text.starts_with("extrudecut.depth_invalid:"),
            "depth {depth}: {text}"
        );
        assert_eq!(
            revision_of(&controller),
            before_revision,
            "no revision for depth {depth}"
        );
        assert_eq!(
            controller.application.history[&document].undo_depth(),
            before_undo,
            "no undo entry for depth {depth}"
        );
        assert_eq!(
            controller.session.feature_history.len(),
            before_history,
            "no applied feature for depth {depth}"
        );
        assert_eq!(
            stored_brep(&controller, body),
            before_brep,
            "the body is untouched for depth {depth}"
        );
    }
}
