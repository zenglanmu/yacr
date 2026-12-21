#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    ext: ExtendedCommandId,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Extended(ext), CommandPayload::None),
    )
}
#[test]
pub(crate) fn pagesetup_reports_stored_records_without_writing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    for ext in [
        ExtendedCommandId::PageSetup,
        ExtendedCommandId::DashPageSetup,
    ] {
        let outcome = execute(&mut app, &mut session, ext).expect("PAGESETUP is a report");
        assert!(outcome.changes.is_none());
        assert!(outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "pagesetup.report_only"));
        assert_eq!(revision(&app), before);
        assert!(!app.can_undo(&DocumentId(1)));
    }
}
#[test]
pub(crate) fn convertpoly_reports_the_single_representation() {
    let (mut app, mut session) = application_with_document();
    let outcome = execute(&mut app, &mut session, ExtendedCommandId::ConvertPoly).expect("report");
    assert!(outcome.changes.is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "convertpoly.single_representation"));
}
pub(crate) const REFUSALS: [(ExtendedCommandId, &str); 15] = [
    (
        ExtendedCommandId::PlotStyleList,
        "plotstyle.unsupported: named plot styles are not implemented (no CTB/STB table)",
    ),
    (
        ExtendedCommandId::DashPlotStyleList,
        "-plotstyle.unsupported: named plot styles are not implemented (no CTB/STB table)",
    ),
    (
        ExtendedCommandId::ConvertPlotStyles,
        "convertpstyles.unsupported: plot-style conversion is not implemented (no CTB/STB model)",
    ),
    (
        ExtendedCommandId::ConvertCtb,
        "convertctb.unsupported: CTB conversion is not implemented (no CTB/STB model)",
    ),
    (
        ExtendedCommandId::ConvertGeneric,
        "convert.unsupported: generic object conversion is not implemented",
    ),
    (
        ExtendedCommandId::TableExport,
        "tableexport.needs_path: TABLEEXPORT is a typed command-line export \
(`TABLEEXPORT <path.csv>`); an IPC invocation carries no destination path, so nothing was written",
    ),
    (
        ExtendedCommandId::BimExport,
        "bimexport.needs_path: BIMEXPORT is a typed command-line export \
(`BIMEXPORT <path.csv>`); an IPC invocation carries no destination path, so nothing was written",
    ),
    (
        ExtendedCommandId::DataExtraction,
        "dataextraction.needs_path: DATAEXTRACTION is a typed command-line export \
(`DATAEXTRACTION <path.csv>`); an IPC invocation carries no destination path, so nothing was written",
    ),
    (
        ExtendedCommandId::TableInsert,
        "tinsert.unsupported: no block-in-cell creation is implemented",
    ),
    (
        ExtendedCommandId::Field,
        "field.unsupported: fields are imported as static text only; no field model, evaluation or update is implemented",
    ),
    (
        ExtendedCommandId::RText,
        "rtext.unsupported: remote text is not implemented (no RTEXT model)",
    ),
    (
        ExtendedCommandId::RTextEdit,
        "rtedit.unsupported: remote text is not implemented (no RTEXT model)",
    ),
    (
        ExtendedCommandId::Spell,
        "spell.unsupported: no spell-check dictionary or model is implemented",
    ),
    (
        ExtendedCommandId::SuperHatch,
        "superhatch.unsupported: image/block-based super-hatching is not implemented",
    ),
    (
        ExtendedCommandId::LayTrans,
        "laytrans.unsupported: layer translation standards are not implemented",
    ),
];
#[test]
pub(crate) fn every_wave13_refusal_answers_with_its_exact_stable_reason() {
    for (ext, expected) in REFUSALS {
        let (mut app, mut session) = application_with_document();
        let before = revision(&app);
        let error = execute(&mut app, &mut session, ext).expect_err("a refusal never succeeds");
        match error {
            CadError::Unsupported(reason) => assert_eq!(reason, expected),
            other => panic!("{ext:?} must be Unsupported, got {other:?}"),
        }
        assert_eq!(revision(&app), before);
        assert!(!app.can_undo(&DocumentId(1)));
        assert!(!ext.requires_work_mode(), "{ext:?} stays Viewer-legal");
    }
}

/// The field family refuses by name while stating the real boundary: fields
/// survive an import only as cached static text; no model, evaluation or
/// update path exists.
#[test]
pub(crate) fn field_commands_state_the_static_import_boundary() {
    for (ext, expected) in [
        (
            ExtendedCommandId::UpdateField,
            "updatefield.unsupported: fields are imported as static text only; field evaluation and update are not modeled",
        ),
        (
            ExtendedCommandId::Refusal(RefusalId::Countfield),
            "countfield.unsupported: fields are imported as static text only; this build has no object-count field evaluation or update model",
        ),
    ] {
        let (mut app, mut session) = application_with_document();
        let before = revision(&app);
        let error = execute(&mut app, &mut session, ext).expect_err("a refusal never succeeds");
        match error {
            CadError::Unsupported(reason) => {
                assert_eq!(reason, expected);
                assert!(reason.contains("static text"), "{reason}");
                assert!(
                    reason.contains("evaluation") || reason.contains("update"),
                    "{reason}"
                );
                assert!(!reason.contains("AutoCAD"), "{reason}");
                assert!(!reason.contains("2024"), "{reason}");
            }
            other => panic!("{ext:?} must be Unsupported, got {other:?}"),
        }
        assert_eq!(revision(&app), before);
        assert!(!app.can_undo(&DocumentId(1)));
    }
}
#[test]
pub(crate) fn wave13_conversion_report_is_viewer_legal() {
    let ext = ExtendedCommandId::ConvertPoly;
    let (mut app, mut session) = application_with_document();
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    execute(&mut app, &mut session, ext).unwrap_or_else(|error| panic!("{ext:?}: {error:?}"));
}

// ---------------------------------------------------------------------------
// `ALIGNSPACE` / `VPSYNC`: real viewport-alignment writes.
// ---------------------------------------------------------------------------
pub(crate) fn paper_rect(min: (f64, f64), max: (f64, f64)) -> Vec<Point3> {
    vec![
        Point3 {
            x: min.0,
            y: min.1,
            z: 0.0,
        },
        Point3 {
            x: max.0,
            y: min.1,
            z: 0.0,
        },
        Point3 {
            x: max.0,
            y: max.1,
            z: 0.0,
        },
        Point3 {
            x: min.0,
            y: max.1,
            z: 0.0,
        },
    ]
}
pub(crate) fn viewport(mpp: f64, tx: f64, ty: f64) -> PaperViewport {
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = mpp;
    matrix[1][1] = mpp;
    matrix[0][3] = tx;
    matrix[1][3] = ty;
    PaperViewport {
        clip: paper_rect((0.0, 0.0), (100.0, 50.0)),
        model_to_paper: Transform3 { matrix },
        completeness: Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

/// A document with layer `0` and layout `Sheet1` holding `viewports`.
pub(crate) fn layout_fixture(viewports: Vec<PaperViewport>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports,
        })
        .unwrap();
    let drawing = builder.finish().unwrap();
    let (mut app, session) = application_with_document();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}
pub(crate) fn switch_to_sheet(app: &mut Application, session: &mut SessionState) {
    app.execute(
        session,
        command(
            CommandId::SwitchSpace,
            CommandPayload::Space(SpaceId::Paper(LayoutId(1))),
        ),
    )
    .expect("the fixture layout is drawable");
}
pub(crate) fn stored_viewports(app: &Application) -> Vec<PaperViewport> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layout(LayoutId(1))
        .expect("layout exists")
        .viewports
        .clone()
}
pub(crate) fn extended(
    app: &mut Application,
    session: &mut SessionState,
    ext: ExtendedCommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(CommandId::Extended(ext), payload))
}
pub(crate) fn refusal_text(result: CadResult<CommandOutcome>) -> String {
    match result {
        Err(CadError::Unsupported(message)) | Err(CadError::InvalidInput(message)) => message,
        Err(other) => panic!("expected a named refusal, got {other:?}"),
        Ok(outcome) => panic!("expected a refusal, got {outcome:?}"),
    }
}
#[test]
pub(crate) fn alignspace_pans_and_zooms_the_first_viewport_in_one_undo_step() {
    let (mut app, mut session) = layout_fixture(vec![viewport(100.0, 0.0, 0.0)]);
    switch_to_sheet(&mut app, &mut session);
    let before = revision(&app);
    // model (1000, 500) -> paper (10, 20); the second pair only fixes the scale:
    // |paper| = 20 over |model| = 100, so paper_per_model = 0.2 (mpp = 5).
    let outcome = extended(
        &mut app,
        &mut session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![
            point(1000.0, 500.0),
            point(10.0, 20.0),
            point(1100.0, 500.0),
            point(30.0, 20.0),
        ]),
    )
    .expect("ALIGNSPACE aligns the first viewport");
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec!["alignspace.aligned"],
        "parallel pairs: no rotation"
    );
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");

    let aligned = stored_viewports(&app)[0].clone();
    assert_eq!(aligned.model_to_paper.matrix[0][0], 5.0);
    assert_eq!(aligned.model_to_paper.matrix[1][1], 5.0);
    assert_eq!(aligned.model_to_paper.matrix[0][3], 950.0);
    assert_eq!(aligned.model_to_paper.matrix[1][3], 400.0);
    assert_eq!(
        aligned.clip,
        paper_rect((0.0, 0.0), (100.0, 50.0)),
        "the clip is untouched"
    );
    // paper = (model - t) / mpp: the aligned model point lands on its paper point.
    let to_paper = |x: f64, y: f64| {
        (
            (x - aligned.model_to_paper.matrix[0][3]) / aligned.model_to_paper.matrix[0][0],
            (y - aligned.model_to_paper.matrix[1][3]) / aligned.model_to_paper.matrix[1][1],
        )
    };
    assert_eq!(to_paper(1000.0, 500.0), (10.0, 20.0));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo restores the previous alignment");
    assert_eq!(stored_viewports(&app)[0], viewport(100.0, 0.0, 0.0));
}
#[test]
pub(crate) fn alignspace_reports_a_rotation_it_cannot_apply() {
    let (mut app, mut session) = layout_fixture(vec![viewport(100.0, 0.0, 0.0)]);
    switch_to_sheet(&mut app, &mut session);
    // The paper pair runs along +y while the model pair runs along +x: a plan
    // viewport can only pan and zoom, so the rotation is reported, not faked.
    let outcome = extended(
        &mut app,
        &mut session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![
            point(1000.0, 500.0),
            point(10.0, 20.0),
            point(1100.0, 500.0),
            point(10.0, 40.0),
        ]),
    )
    .expect("the pan+zoom part is still applied");
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec!["alignspace.aligned", "alignspace.rotation_ignored"]
    );
    assert!(outcome.diagnostics[1].message.contains("90"));
}
#[test]
pub(crate) fn alignspace_refuses_bad_input_before_it_writes() {
    let (mut app, mut session) = layout_fixture(vec![viewport(100.0, 0.0, 0.0)]);
    let before = revision(&app);

    // No paper layout is active yet.
    let model = refusal_text(extended(
        &mut app,
        &mut session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![point(0.0, 0.0), point(1.0, 1.0)]),
    ));
    assert!(model.contains("alignspace.paper_space_required"), "{model}");

    switch_to_sheet(&mut app, &mut session);
    for payload in [
        CommandPayload::None,
        CommandPayload::Points(vec![point(0.0, 0.0)]),
        CommandPayload::Points(vec![point(0.0, 0.0), point(10.0, 10.0)]),
    ] {
        let error = refusal_text(extended(
            &mut app,
            &mut session,
            ExtendedCommandId::AlignSpace,
            payload,
        ));
        assert!(error.contains("alignspace.points_required"), "{error}");
    }
    let degenerate = refusal_text(extended(
        &mut app,
        &mut session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![
            point(1000.0, 500.0),
            point(10.0, 20.0),
            point(1000.0, 500.0),
            point(30.0, 20.0),
        ]),
    ));
    assert!(
        degenerate.contains("alignspace.degenerate_alignment"),
        "{degenerate}"
    );
    assert_eq!(revision(&app), before, "refusals write nothing");
    assert!(
        !app.can_undo(&DocumentId(1)),
        "refusals record no undo step"
    );

    // A layout with no viewport has nothing to align.
    let (mut empty, mut empty_session) = layout_fixture(Vec::new());
    switch_to_sheet(&mut empty, &mut empty_session);
    let no_viewport = refusal_text(extended(
        &mut empty,
        &mut empty_session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![
            point(1000.0, 500.0),
            point(10.0, 20.0),
            point(1100.0, 500.0),
            point(30.0, 20.0),
        ]),
    ));
    assert!(
        no_viewport.contains("alignspace.no_viewport"),
        "{no_viewport}"
    );
}
