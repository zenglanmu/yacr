
#[test]
fn an_invalid_file_filter_is_refused_before_admission() {
    let shared = shared();
    let picker = crate::file_pick::FilePicker::new(Arc::new(|_| {
        crate::file_pick::FilePickOutcome::Cancelled
    }));
    crate::state::configure_file_picker(&shared, picker);

    let error = cad_pick_file_impl(
        &shared,
        None,
        Some(vec!["dwg".to_string(), "dw-g".to_string()]),
    )
    .expect_err("the extension is invalid");
    assert!(
        error.starts_with("pick_file.invalid_filter: "),
        "the filter refusal carries its own prefix: {error}"
    );

    // The invalid request never took the admission, so the next valid one is
    // admitted and delivered by the tick.
    let answer = cad_pick_file_impl(
        &shared,
        Some("  Attach\nReference  ".to_string()),
        Some(vec![" DWG ".to_string(), "dxf".to_string()]),
    )
    .expect("admitted");
    assert_eq!(
        wait_for_file_pick(&shared, answer),
        Ok(None),
        "a cancelled dialog is a real null"
    );
}

#[test]
fn a_configured_file_picker_reports_failure_and_cancel_distinctly() {
    let shared = shared();
    let picker = crate::file_pick::FilePicker::new(Arc::new(|_| {
        crate::file_pick::FilePickOutcome::Failed("portal unavailable".to_string())
    }));
    crate::state::configure_file_picker(&shared, picker);
    let answer = cad_pick_file_impl(&shared, None, None).expect("admitted");
    let error = wait_for_file_pick(&shared, answer).expect_err("a failure is not a cancel");
    assert_eq!(error, "pick_file.failed: portal unavailable");
    assert_ne!(error, "unsupported-runtime: pick_file");
}
