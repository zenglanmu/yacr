#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn vtopitions_declares_view_transitions_are_not_tracked() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::ViewTransitionOptions,
    )
    .expect("VTOPTIONS is admitted");
    let row = diagnostic(&outcome, "vtoptions.not_tracked");
    assert!(
        row.message
            .contains("view-transition settings are not modeled"),
        "{}",
        row.message
    );
    assert!(
        row.message.contains("none was invented"),
        "the report refuses to invent values: {}",
        row.message
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn aliasedit_lists_every_canonical_alias_row_without_editing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = execute(&mut app, &mut session, ExtendedCommandId::AliasEdit)
        .expect("ALIASEDIT is admitted");

    // The report is the canonical table, not a hand-written mirror.
    let expected = crate::command_aliases::COMMAND_ALIASES.len();
    assert_eq!(count_code(&outcome, "aliasedit.alias"), expected);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "aliasedit.alias"
            && diagnostic.message.contains("PRINT -> PLOT")));
    let summary = diagnostic(&outcome, "aliasedit.summary");
    assert!(
        summary.message.contains("root commandAliases preference"),
        "the durable runtime rows are named: {}",
        summary.message
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn whohas_reports_a_single_document_build() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome =
        execute(&mut app, &mut session, ExtendedCommandId::WhoHas).expect("WHOHAS is admitted");
    assert!(diagnostic(&outcome, "whohas.single_document")
        .message
        .contains("single-document build"));
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn acadinfo_reports_real_product_and_document_counts_only() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome =
        execute(&mut app, &mut session, ExtendedCommandId::AcadInfo).expect("ACADINFO is admitted");
    let row = diagnostic(&outcome, "acadinfo.report");
    assert!(
        row.message.contains(env!("CARGO_PKG_VERSION")),
        "{}",
        row.message
    );
    assert!(row.message.contains("revision"), "{}", row.message);
    assert!(row.message.contains("entities"), "{}", row.message);
    assert!(
        row.message.contains(std::env::consts::OS),
        "the real target OS is reported: {}",
        row.message
    );
    assert!(
        row.message.contains(std::env::consts::ARCH),
        "the real target architecture is reported: {}",
        row.message
    );
    // The report reads the live document header, not a constant.
    assert!(
        row.message
            .contains("units drawing units (3 decimal place(s))"),
        "{}",
        row.message
    );
    assert!(diagnostic(&outcome, "acadinfo.not_collected")
        .message
        .contains("not collected"));
    // The file form is real and named; only the global-scope omissions remain.
    assert!(
        diagnostic(&outcome, "acadinfo.file_available")
            .message
            .contains("ACADINFO <file.json>")
            && diagnostic(&outcome, "acadinfo.file_available")
                .message
                .contains("yacr.acadinfo")
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn acadinfo_file_snapshot_is_versioned_and_reads_the_live_document() {
    let (app, _session) = application_with_document();
    let snapshot = app
        .acad_info_snapshot(DocumentId(1))
        .expect("the open document has an ACADINFO snapshot");
    let file = snapshot.to_file_value();
    assert_eq!(file["format"], "yacr.acadinfo");
    assert_eq!(file["version"], 1);
    assert_eq!(file["product"]["name"], "yacr");
    assert_eq!(file["product"]["component"], "cad-app");
    assert_eq!(file["product"]["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(file["product"]["targetOs"], std::env::consts::OS);
    assert_eq!(file["product"]["targetArch"], std::env::consts::ARCH);
    assert_eq!(file["document"]["id"], "1");
    assert_eq!(file["document"]["revision"], 0);
    assert_eq!(file["document"]["entities"], 0);
    assert_eq!(file["document"]["units"], "drawing units");
    assert_eq!(file["document"]["decimalPlaces"], 3);
    assert!(file["document"]["applicationDomain"].is_null());
    assert_eq!(file["notCollected"][0], "licence");
    assert_eq!(file["notCollected"][1], "hardware");
    assert_eq!(file["notCollected"][2], "installedModules");
    // No invented timestamp: the build tracks no document clock.
    assert!(file.get("savedAt").is_none());
    assert!(file["document"].get("createdAt").is_none());
    assert!(file["document"].get("updatedAt").is_none());
    assert!(app.acad_info_snapshot(DocumentId(99)).is_none());
}
#[test]
pub(crate) fn ptype_reports_the_point_display_style_read_only() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome =
        execute(&mut app, &mut session, ExtendedCommandId::PointType).expect("PTYPE is admitted");
    let row = diagnostic(&outcome, "ptype.report");
    assert!(row.message.contains("$PDMODE"), "{}", row.message);
    assert!(row.message.contains("$PDSIZE"), "{}", row.message);
    assert!(
        row.message.contains("PDMODE/PDSIZE"),
        "the write path is named: {}",
        row.message
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn scalelistedit_reports_the_page_and_the_real_write_grammar() {
    let (mut app, mut session) = application_with_layouts();
    let before = revision(&app);
    let outcome = execute(&mut app, &mut session, ExtendedCommandId::ScaleListEdit)
        .expect("SCALELISTEDIT is admitted");
    let summary = diagnostic(&outcome, "scalelistedit.summary");
    assert!(summary.message.contains("Sheet1"), "{}", summary.message);
    // The write is real: the report names the grammar instead of claiming the
    // table cannot be edited. This document has no ACAD_SCALELIST row, and the
    // report says so rather than inventing one.
    assert!(
        diagnostic(&outcome, "scalelistedit.grammar")
            .message
            .contains("ADD <name> <paper_units> <drawing_units>"),
        "the real write forms are named"
    );
    assert!(
        diagnostic(&outcome, "scalelistedit.empty")
            .message
            .contains("empty"),
        "an empty table is named, not fabricated"
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "scalelistedit.write_unsupported"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn a_report_payload_is_refused_and_changes_nothing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let refused = app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::SysVarMonitor),
            CommandPayload::Points(vec![point(1.0, 2.0)]),
        ),
    );
    assert!(refused.is_err(), "SYSVARMONITOR takes no payload");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
