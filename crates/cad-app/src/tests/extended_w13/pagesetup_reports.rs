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
pub(crate) const REFUSALS: [(ExtendedCommandId, &str); 14] = [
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

/// One TEXT host (id 1) with an optional field row and document title, for
/// the `UPDATEFIELD` contracts below.
fn drawing_with_text(
    text: &str,
    row: Option<cad_domain::FieldRow>,
    title: Option<&str>,
) -> cad_db::DrawingDatabase {
    drawing_with_field_text(text, row, title, None)
}

/// The same host, plus an optional drawing-wide active annotation scale
/// (`CANNOSCALE`) stored on the builder before the database is finished.
fn drawing_with_field_text(
    text: &str,
    row: Option<cad_domain::FieldRow>,
    title: Option<&str>,
    annotation_scale: Option<(&str, f64)>,
) -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(cad_db::DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(1),
                type_key: "AcDbText".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Text {
                text: text.into(),
                position: Point3::default(),
                style: StyleId(0),
                height: 2.5,
                rotation: 0.0,
                font: None,
                h_align: TextAlignH::default(),
                v_align: TextAlignV::default(),
                wrap_width: None,
                width_factor: cad_domain::DEFAULT_TEXT_WIDTH_FACTOR,
                line_spacing: cad_domain::TextLineSpacing::default(),
                mirrored: false,
            },
            draw_order: 0,
        })
        .unwrap();
    if let Some(row) = row {
        builder.set_field_rows(vec![row]);
    }
    if let Some((name, value)) = annotation_scale {
        builder
            .set_active_annotation_scale(name, value)
            .expect("the test annotation scale is accepted");
    }
    let mut drawing = builder.finish().unwrap();
    if let Some(title) = title {
        let mut metadata = cad_db::DocumentMetadata::default();
        metadata.title = Some(title.into());
        let _ = drawing.set_document_metadata(metadata, cad_domain::TransactionId(1), "test title");
    }
    drawing
}

fn install_drawing(app: &mut Application, drawing: cad_db::DrawingDatabase) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
}

fn select_entity(session: &mut SessionState, id: u128) {
    session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
}

fn text_of(app: &Application, id: u128) -> String {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("the text entity exists");
    match &entity.geometry {
        SemanticGeometry::Text { text, .. } => text.clone(),
        other => panic!("entity {id} is not text: {other:?}"),
    }
}

fn field_row(text: &str, evaluator: &str, code: &str) -> cad_domain::FieldRow {
    cad_domain::FieldRow::from_parts(
        EntityId(1),
        "%<\\_FldIdx 0>%".into(),
        false,
        vec![cad_domain::FieldSpan {
            start: 0,
            end: 0,
            evaluator: evaluator.into(),
            code: code.into(),
            format: String::new(),
            evaluation_option: 63,
            display: text.into(),
            children: Vec::new(),
            object_refs: Vec::new(),
        }],
    )
    .expect("the field row is valid")
}

/// `COUNTFIELD` stays a named refusal: this build has no object-count field
/// evaluation or update model. (`FIELD` creation moved to the real `app_field`
/// write; its contract lives in `tests/field_create.rs`.)
#[test]
pub(crate) fn countfield_stays_a_named_refusal() {
    let (ext, expected) = (
        ExtendedCommandId::Refusal(RefusalId::Countfield),
        "countfield.unsupported: fields are imported as static text only; this build has no \
         object-count field evaluation or update model",
    );
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let error = execute(&mut app, &mut session, ext).expect_err("a refusal never succeeds");
    match error {
        CadError::Unsupported(reason) => {
            assert_eq!(reason, expected);
            assert!(
                reason.contains("update") || reason.contains("static text"),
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

/// `UPDATEFIELD` is a real command now: an empty selection or a selection
/// without field-bearing TEXT/MTEXT hosts is refused by name and writes nothing.
#[test]
pub(crate) fn updatefield_requires_a_field_bearing_selection_without_writing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let error = execute(&mut app, &mut session, ExtendedCommandId::UpdateField)
        .expect_err("an empty selection is refused");
    match error {
        CadError::InvalidInput(reason) => {
            assert!(reason.starts_with("updatefield.selection:"), "{reason}");
        }
        other => panic!("empty selection must be InvalidInput, got {other:?}"),
    }
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    install_drawing(&mut app, drawing_with_text("plain text", None, None));
    select_entity(&mut session, 1);
    let before = revision(&app);
    let error = execute(&mut app, &mut session, ExtendedCommandId::UpdateField)
        .expect_err("a text without a modeled field is refused");
    match error {
        CadError::InvalidInput(reason) => {
            assert!(reason.starts_with("updatefield.no_fields:"), "{reason}");
        }
        other => panic!("no-fields selection must be InvalidInput, got {other:?}"),
    }
    assert_eq!(revision(&app), before);
    assert_eq!(text_of(&app, 1), "plain text");
    assert!(!app.can_undo(&DocumentId(1)));
}

/// A supported AcVar Title field evaluates against the document summary in one
/// transaction, and one UNDO restores the previous cached text.
#[test]
pub(crate) fn updatefield_evaluates_the_document_title_in_one_undo_step() {
    let row = field_row("old title", "AcVar", "\\AcVar Title");
    let (mut app, mut session) = application_with_document();
    install_drawing(
        &mut app,
        drawing_with_text("old title", Some(row), Some("Pump Station")),
    );
    select_entity(&mut session, 1);

    let outcome = execute(&mut app, &mut session, ExtendedCommandId::UpdateField)
        .expect("UPDATEFIELD evaluates the document title");
    assert!(
        outcome.changes.is_some(),
        "the update is a real transaction"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "drawing.updatefield"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(text_of(&app, 1), "Pump Station");
    assert!(app.can_undo(&DocumentId(1)));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the host text");
    assert_eq!(text_of(&app, 1), "old title");
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .field_row(EntityId(1))
            .is_some(),
        "the field definitions stay on the host; only the cache is re-derived"
    );
}

/// An unsupported evaluator keeps the cached display text and reports the
/// stable diagnostic instead of writing a fabricated value.
#[test]
pub(crate) fn updatefield_keeps_cached_text_for_an_unsupported_evaluator() {
    let row = field_row("cached", "AcBogus", "\\AcBogus Value");
    let (mut app, mut session) = application_with_document();
    install_drawing(&mut app, drawing_with_text("cached", Some(row), None));
    let before = revision(&app);
    select_entity(&mut session, 1);

    let outcome = execute(&mut app, &mut session, ExtendedCommandId::UpdateField)
        .expect("an unsupported evaluator is a report, not a hard refusal");
    assert!(outcome.changes.is_none());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "updatefield.unsupported"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "updatefield.unchanged"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(text_of(&app, 1), "cached");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

/// `\AcVar AnnotationScale` reads the drawing's active annotation scale, and a
/// multi-child template with inline `%<\_FldIdx N>%` markers substitutes the
/// evaluated children in FIELD list order in one update.
#[test]
pub(crate) fn updatefield_evaluates_annotation_scale_and_inline_child_markers() {
    let row = cad_domain::FieldRow::from_parts(
        EntityId(1),
        "%<\\_FldIdx 0>% / %<\\_FldIdx 1>%".into(),
        false,
        vec![
            cad_domain::FieldSpan {
                start: 0,
                end: 0,
                evaluator: "AcVar".into(),
                code: "\\AcVar AnnotationScale".into(),
                format: String::new(),
                evaluation_option: 63,
                display: "old scale".into(),
                children: Vec::new(),
                object_refs: Vec::new(),
            },
            cad_domain::FieldSpan {
                start: 0,
                end: 0,
                evaluator: "AcVar".into(),
                code: "\\AcVar Title".into(),
                format: String::new(),
                evaluation_option: 63,
                display: "old title".into(),
                children: Vec::new(),
                object_refs: Vec::new(),
            },
        ],
    )
    .expect("the two-field row is valid");
    let (mut app, mut session) = application_with_document();
    install_drawing(
        &mut app,
        drawing_with_field_text(
            "old scale / old title",
            Some(row),
            Some("Pump Station"),
            Some(("1:100", 0.01)),
        ),
    );
    select_entity(&mut session, 1);

    let outcome = execute(&mut app, &mut session, ExtendedCommandId::UpdateField)
        .expect("UPDATEFIELD evaluates AnnotationScale and Title");
    assert!(
        outcome.changes.is_some(),
        "the update is a real transaction"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "drawing.updatefield"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(text_of(&app, 1), "1:100 / Pump Station");
    assert!(app.can_undo(&DocumentId(1)));
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the host text");
    assert_eq!(text_of(&app, 1), "old scale / old title");
}

/// Without a source the AnnotationScale field is reported `not_evaluated` and
/// keeps its cached text; the document CANNOSCALE is never borrowed for a
/// viewport object property, and unknown fields keep their old refusal.
#[test]
pub(crate) fn updatefield_annotation_scale_boundaries_keep_the_cached_text() {
    let (mut app, mut session) = application_with_document();
    let row = field_row("1:100", "AcVar", "\\AcVar AnnotationScale");
    install_drawing(&mut app, drawing_with_text("1:100", Some(row), None));
    let before = revision(&app);
    select_entity(&mut session, 1);
    let outcome = execute(&mut app, &mut session, ExtendedCommandId::UpdateField)
        .expect("a missing annotation scale source is a report, not a hard refusal");
    assert!(outcome.changes.is_none());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "updatefield.not_evaluated"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "updatefield.unchanged"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(text_of(&app, 1), "1:100");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    // The viewport property has no viewport source in a field row; the
    // drawing's active annotation scale is not a viewport value.
    let (mut app, mut session) = application_with_document();
    let property = field_row(
        "1:50",
        "AcObjProp",
        "\\AcObjProp Object(%<\\_ObjIdx 0>%).AnnotationScale",
    );
    install_drawing(
        &mut app,
        drawing_with_field_text("1:50", Some(property), None, Some(("1:100", 0.01))),
    );
    let before = revision(&app);
    select_entity(&mut session, 1);
    let outcome = execute(&mut app, &mut session, ExtendedCommandId::UpdateField)
        .expect("a viewport-only value source is a report, not a hard refusal");
    assert!(outcome.changes.is_none());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "updatefield.not_evaluated"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(text_of(&app, 1), "1:50");
    assert_eq!(revision(&app), before);

    // Another AcVar name is still outside the subset.
    let (mut app, mut session) = application_with_document();
    let login = field_row("lin", "AcVar", "\\AcVar Login");
    install_drawing(&mut app, drawing_with_text("lin", Some(login), None));
    select_entity(&mut session, 1);
    let outcome = execute(&mut app, &mut session, ExtendedCommandId::UpdateField)
        .expect("an unsupported AcVar is a report, not a hard refusal");
    assert!(outcome.changes.is_none());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "updatefield.unsupported"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(text_of(&app, 1), "lin");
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
