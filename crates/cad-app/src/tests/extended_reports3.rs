//! Wave 3 report/session contracts: `MSPACE`, `PSPACE`, `STYLE`, `-STYLE`,
//! `MLEADERSTYLE`, `BLOCK?`, `DIMREASSOC`, `DIMREASSOCIATE`.
//!
//! The two space switches must reuse the existing `MODEL`/`SPACE` session path
//! (session state only). The reports are pure reads: no transaction, no revision
//! bump, no undo step and no `ChangeSet`, and each test pins the diagnostic codes
//! so a report can never silently invent a row. `DIMREASSOC` and
//! `DIMREASSOCIATE` are the real writes here (their contracts live in
//! `tests::drawing::dimension_reassoc` and `tests::drawing::dimension_assoc`);
//! this file only pins that an empty selection is each command's named refusal
//! and that `DIMREASSOCIATE` is Work-only.

use super::*;
use cad_db::Style;

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    ext: ExtendedCommandId,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Extended(ext), CommandPayload::None),
    )
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

pub(crate) fn diagnostic<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a Diagnostic {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing {code}"))
}

fn count_code(outcome: &CommandOutcome, code: &str) -> usize {
    outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == code)
        .count()
}

/// A drawing whose text-style table has one real row (`Note`).
fn application_with_text_style() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_style(Style {
        id: StyleId(1),
        name: "Note".into(),
        resource_keys: vec!["note.shx".into()],
    })
    .unwrap();
    let drawing = b.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}

#[test]
fn mspace_and_pspace_reuse_the_existing_space_switch_path() {
    let (mut app, mut session) = application_with_layouts();
    let before = revision(&app);
    assert_eq!(session.active_space, SpaceId::Model);

    // Already in model space: a named no-op, not a second switch.
    let noop =
        execute(&mut app, &mut session, ExtendedCommandId::Mspace).expect("MSPACE is admitted");
    assert!(diagnostic(&noop, "mspace.noop")
        .message
        .contains("already in model space"));
    assert_eq!(session.active_space, SpaceId::Model);

    // PSPACE lands on the first paper layout (`Sheet1`, LayoutId(1)).
    let paper =
        execute(&mut app, &mut session, ExtendedCommandId::Pspace).expect("PSPACE is admitted");
    assert!(diagnostic(&paper, "pspace.switched")
        .message
        .contains("Sheet1"));
    assert_eq!(session.active_space, SpaceId::Paper(LayoutId(1)));

    // MSPACE returns to model space through the same path.
    let model =
        execute(&mut app, &mut session, ExtendedCommandId::Mspace).expect("MSPACE is admitted");
    assert!(diagnostic(&model, "mspace.switched")
        .message
        .contains("model space"));
    assert_eq!(session.active_space, SpaceId::Model);

    assert_eq!(revision(&app), before, "space switches write no drawing");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn pspace_in_paper_space_is_a_named_noop_and_keeps_the_current_layout() {
    // `application_with_layouts` stores `Sheet1` (drawable) and `Broken`
    // (a Partial viewport). Standing on a paper layout that is **not** the first
    // one must not be turned into a jump to `Sheet1`.
    let (mut app, mut session) = application_with_layouts();
    session.active_space = SpaceId::Paper(LayoutId(2));
    let before = revision(&app);
    let camera = app.workspace.viewports[&ViewportId(1)].camera;

    let outcome =
        execute(&mut app, &mut session, ExtendedCommandId::Pspace).expect("PSPACE is admitted");
    assert!(diagnostic(&outcome, "pspace.noop")
        .message
        .contains("already in paper space"));
    assert_eq!(
        session.active_space,
        SpaceId::Paper(LayoutId(2)),
        "the active layout is kept"
    );
    assert_eq!(
        app.workspace.viewports[&ViewportId(1)].camera,
        camera,
        "no re-fit, so the camera is bit-for-bit unchanged"
    );
    assert!(outcome.changes.is_none(), "no ChangeSet");
    assert_eq!(revision(&app), before, "space switches write no drawing");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn pspace_without_a_paper_layout_is_a_named_noop() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome =
        execute(&mut app, &mut session, ExtendedCommandId::Pspace).expect("PSPACE is admitted");
    assert!(diagnostic(&outcome, "pspace.no_layout")
        .message
        .contains("no paper layout"));
    assert_eq!(session.active_space, SpaceId::Model, "nothing changed");
    assert_eq!(revision(&app), before);
}

#[test]
fn style_and_dash_style_list_the_same_table_under_their_own_codes() {
    let (mut app, mut session) = application_with_text_style();
    let before = revision(&app);

    let style =
        execute(&mut app, &mut session, ExtendedCommandId::TextStyle).expect("STYLE is admitted");
    assert!(style.changes.is_none());
    assert_eq!(count_code(&style, "style.entry"), 1);
    let entry = diagnostic(&style, "style.entry");
    assert!(entry.message.contains("Note"), "{}", entry.message);
    assert!(diagnostic(&style, "style.summary")
        .message
        .contains("write forms are NEW/RENAME/DELETE/SET"));
    assert_eq!(count_code(&style, "-style.entry"), 0);

    let dash =
        execute(&mut app, &mut session, ExtendedCommandId::DashStyle).expect("-STYLE is admitted");
    assert_eq!(count_code(&dash, "-style.entry"), 1);
    assert_eq!(count_code(&dash, "style.entry"), 0);
    assert!(diagnostic(&dash, "-style.summary")
        .message
        .contains("1 text style(s)"));

    assert_eq!(revision(&app), before, "style reports write no drawing");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn mleaderstyle_lists_the_standard_row_read_only() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = execute(&mut app, &mut session, ExtendedCommandId::MLeaderStyleList)
        .expect("MLEADERSTYLE is admitted");
    assert_eq!(count_code(&outcome, "mleaderstyle.entry"), 1);
    assert!(diagnostic(&outcome, "mleaderstyle.entry")
        .message
        .contains("Standard"));
    assert!(diagnostic(&outcome, "mleaderstyle.summary")
        .message
        .contains("SET makes"));
    assert_eq!(revision(&app), before);
}

#[test]
fn block_list_reports_definitions_and_a_read_only_summary() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome =
        execute(&mut app, &mut session, ExtendedCommandId::BlockList).expect("BLOCK? is admitted");
    assert_eq!(
        count_code(&outcome, "block.entry"),
        0,
        "no block is invented"
    );
    let summary = diagnostic(&outcome, "block.summary");
    assert!(
        summary.message.contains("0 block definition(s)"),
        "{}",
        summary.message
    );
    assert!(
        summary.message.contains("not the block editor"),
        "{}",
        summary.message
    );
    assert_eq!(revision(&app), before);
}

#[test]
fn dimreassociate_needs_one_dimension_and_one_source_and_dimreassoc_needs_a_selection() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    // R58: `DIMREASSOCIATE` is a real write now (attach a bounded association
    // record and re-anchor the dimension to one selected CIRCLE/ARC), so an
    // empty selection is its named refusal — not a no-op report.
    let refused = execute(&mut app, &mut session, ExtendedCommandId::DimReassociate)
        .expect_err("DIMREASSOCIATE needs one dimension and one source");
    assert!(
        format!("{refused}").contains("dimreassociate.selection"),
        "{refused}"
    );
    // `DIMREASSOC` is the real text-restoring write with its own refusal.
    let refused = execute(&mut app, &mut session, ExtendedCommandId::DimReassoc)
        .expect_err("DIMREASSOC needs a selected dimension");
    assert!(
        format!("{refused}").contains("dimreassoc.selection"),
        "{refused}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    // Both are Work-only drawing writes.
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    for ext in [
        ExtendedCommandId::DimReassociate,
        ExtendedCommandId::DimReassoc,
    ] {
        let error = execute(&mut app, &mut session, ext).expect_err("Work-only");
        assert!(
            matches!(error, CadError::PermissionDenied),
            "{ext:?}: {error:?}"
        );
    }
}

#[test]
fn dimreassociate_refuses_a_payload_before_any_write() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let refused = app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::DimReassociate),
            CommandPayload::Points(vec![point(1.0, 2.0)]),
        ),
    );
    let error = refused.expect_err("DIMREASSOCIATE takes no payload");
    assert!(
        format!("{error}").contains("DIMREASSOCIATE needs no payload"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn a_report_payload_is_refused_and_changes_nothing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let refused = app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::TextStyle),
            CommandPayload::Points(vec![point(1.0, 2.0)]),
        ),
    );
    assert!(refused.is_err(), "STYLE takes no payload");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
