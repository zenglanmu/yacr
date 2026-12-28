//! Active drawing sheet format projection (`cad_status.sheetFormat`).

#![allow(unused_imports, unused_macros)]
use super::*;

fn fake_files() -> Rc<FakeFiles> {
    Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    })
}

fn drawing_with_sheet() -> CadSession {
    let session = session(fake_files());
    session
        .command("MAKEDRAWING")
        .expect("MAKEDRAWING creates the first standard A4 sheet");
    session
}

#[test]
pub(crate) fn sheet_format_is_absent_without_a_document() {
    let mut host_platform = platform(fake_files());
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.sheet_format, None,
        "no document means no active sheet format"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("sheetFormat").is_none(),
        "the absent format is omitted, never null or guessed"
    );
}

#[test]
pub(crate) fn sheet_format_is_the_drawn_standard_frame_of_the_active_sheet() {
    let session = drawing_with_sheet();
    let status = session.snapshot(None, None, 0);
    assert!(
        matches!(status.active_space, CadActiveSpace::Paper { .. }),
        "MAKEDRAWING switches to the new paper sheet"
    );
    assert_eq!(
        status.sheet_format.as_deref(),
        Some("A4"),
        "MAKEDRAWING's default sheet draws the A4 frame"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["sheetFormat"], serde_json::json!("A4"));
}

#[test]
pub(crate) fn sheet_format_follows_sheetformat_between_a4_and_a3() {
    let session = drawing_with_sheet();
    session
        .command("SHEETFORMAT A3")
        .expect("SHEETFORMAT migrates the active frame to A3");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.sheet_format.as_deref(), Some("A3"));
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["sheetFormat"], serde_json::json!("A3"));

    session
        .command("SHEETFORMAT A4")
        .expect("SHEETFORMAT migrates the active frame back to A4");
    assert_eq!(
        session.snapshot(None, None, 0).sheet_format.as_deref(),
        Some("A4")
    );
}

#[test]
pub(crate) fn sheet_format_projects_ansi_formats() {
    let session = drawing_with_sheet();
    for token in ["ANSI_A", "ANSI_B", "ANSI_C", "ANSI_D", "ANSI_E"] {
        session
            .command(&format!("SHEETFORMAT {token}"))
            .expect("SHEETFORMAT migrates the active frame to an ANSI format");
        let status = session.snapshot(None, None, 0);
        assert_eq!(status.sheet_format.as_deref(), Some(token));
        let wire = serde_json::to_value(&status).expect("the status serializes");
        assert_eq!(wire["sheetFormat"], serde_json::json!(token));
    }
}

#[test]
pub(crate) fn sheet_format_is_absent_in_model_space_and_without_a_standard_frame() {
    let session = drawing_with_sheet();
    session
        .command("SPACE model")
        .expect("SPACE model switches back to model space");
    let status = session.snapshot(None, None, 0);
    assert!(matches!(status.active_space, CadActiveSpace::Model));
    assert_eq!(
        status.sheet_format, None,
        "model space has no active sheet format"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("sheetFormat").is_none(),
        "model space omits the sheet format key"
    );

    // A paper layout whose layer-0 paper space carries no standard border has
    // no recognizable format: absent, never a default guess.
    let bare = session_with_layouts(&[(2, "Sheet One", None)]);
    bare.command("SPACE #2")
        .expect("SPACE #2 switches to the bare paper layout");
    let status = bare.snapshot(None, None, 0);
    assert!(matches!(
        status.active_space,
        CadActiveSpace::Paper { id: 2 }
    ));
    assert_eq!(status.sheet_format, None);
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("sheetFormat").is_none(),
        "a layout without a standard frame omits the sheet format key"
    );
}
