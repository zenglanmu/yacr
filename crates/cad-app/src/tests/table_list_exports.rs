//! `MATLISTEXPORT`/`SHEETLISTEXPORT`: a text-less IPC invocation carries no
//! destination path, so the application refuses by name instead of fabricating
//! one. The typed command-line forms are session-owned (`cad-ui-core`).

use super::*;

fn needs_path(ext: ExtendedCommandId) -> CadError {
    let (mut app, mut session) = application_with_document();
    app.execute(
        &mut session,
        command(CommandId::Extended(ext), CommandPayload::None),
    )
    .expect_err("a text-less IPC invocation is refused")
}

#[test]
fn matlistexport_ipc_invocation_refuses_by_name() {
    match needs_path(ExtendedCommandId::MatListExport) {
        CadError::Unsupported(reason) => assert_eq!(
            reason,
            "matlistexport.needs_path: MATLISTEXPORT is a typed command-line export \
(`MATLISTEXPORT <path.csv>`); an IPC invocation carries no destination path, so nothing was \
written"
        ),
        other => panic!("expected Unsupported, got {other:?}"),
    }
}

#[test]
fn sheetlistexport_ipc_invocation_refuses_by_name() {
    match needs_path(ExtendedCommandId::SheetListExport) {
        CadError::Unsupported(reason) => assert_eq!(
            reason,
            "sheetlistexport.needs_path: SHEETLISTEXPORT is a typed command-line export \
(`SHEETLISTEXPORT <path.csv>`); an IPC invocation carries no destination path, so nothing was \
written"
        ),
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
