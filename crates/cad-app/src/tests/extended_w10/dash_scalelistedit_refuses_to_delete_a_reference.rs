#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn dash_scalelistedit_refuses_to_delete_a_referenced_scale() {
    let (mut app, mut session) = application_with_scale_table();
    let before = revision(&app);
    let refused = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::DashScaleListEdit,
        CommandPayload::ScaleList(ScaleListCommand::Delete {
            name: "1:100".into(),
        }),
    );
    match refused {
        Err(CadError::InvalidInput(message)) => {
            assert!(message.contains("scalelistedit.in_use"), "{message}");
            assert!(message.contains("CANNOSCALE"), "{message}");
        }
        other => panic!("expected a named refusal, got {other:?}"),
    }
    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .scale_by_name("1:100")
        .is_some());
}
#[test]
pub(crate) fn dash_scalelistedit_deletes_an_unreferenced_row() {
    let (mut app, mut session) = application_with_scale_table();
    let before = revision(&app);
    execute(
        &mut app,
        &mut session,
        ExtendedCommandId::DashScaleListEdit,
        CommandPayload::ScaleList(ScaleListCommand::Delete { name: "1:1".into() }),
    )
    .expect("DELETE removes an unreferenced row");
    assert_eq!(revision(&app).0, before.0 + 1);
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .scale_by_name("1:1")
        .is_none());
}
#[test]
pub(crate) fn dash_scalelistedit_rename_to_the_stored_name_is_an_authoritative_no_op() {
    let (mut app, mut session) = application_with_scale_table();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::DashScaleListEdit,
        CommandPayload::ScaleList(ScaleListCommand::Rename {
            old: "1:100".into(),
            new: "1:100".into(),
        }),
    )
    .expect("renaming to the stored spelling is not an error");
    assert_eq!(revision(&app), before, "nothing changed, so nothing bumped");
    assert!(
        row(&outcome, "scalelistedit.renamed")
            .message
            .contains("already matched"),
        "the report must say the write was a no-op: {:?}",
        outcome.diagnostics
    );
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn dash_scalelistedit_writes_are_refused_in_viewer_mode() {
    let (mut app, mut session) = application_with_scale_table();
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let refused = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::DashScaleListEdit,
        CommandPayload::ScaleList(ScaleListCommand::Add {
            name: "1:50".into(),
            paper_units: 1.0,
            drawing_units: 50.0,
        }),
    );
    assert!(
        matches!(refused, Err(CadError::PermissionDenied)),
        "a Viewer session may not edit the table, got {refused:?}"
    );
    assert_eq!(revision(&app), before);
    // The report itself stays Viewer-legal.
    execute(
        &mut app,
        &mut session,
        ExtendedCommandId::DashScaleListEdit,
        CommandPayload::None,
    )
    .expect("the read-only report is Viewer-legal");
}
