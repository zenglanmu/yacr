//! The two modelled FIND dialog switches on `cad_status`
//! (`findOptions.matchCase` / `findOptions.includeBlocks`, 2026-12-18).
//!
//! These are **projections**, not a second source: the Find and Replace dialog
//! reads them for the checked state and sends the real `FINDMATCH`/`FINDINCLUDE`
//! toggle commands, so the session's own `drafting_extras` flags must show up on
//! the snapshot (and on the camelCase wire) after each command. Without a
//! document the block is omitted rather than guessed.

use super::super::*;
use super::test_support::*;

fn demo_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn empty_session() -> CadSession {
    let mut options = options();
    options.document_at_start = StartDocument::Empty;
    CadSession::new(
        options,
        platform(Rc::new(FakeFiles {
            events: RefCell::new(Vec::new()),
        })),
        RenderSessionHandle::default(),
    )
    .expect("empty session builds")
}

#[test]
fn find_options_project_the_session_flags_with_a_document() {
    let session = demo_session();
    let initial = session.snapshot(None, None, 0);
    assert_eq!(
        initial.find_options,
        Some(CadFindOptions {
            match_case: false,
            include_blocks: true,
        }),
        "FINDMATCH starts OFF and FINDINCLUDE starts ON (documented defaults)"
    );
    let wire = serde_json::to_value(&initial).expect("serializes");
    assert_eq!(
        wire["findOptions"],
        serde_json::json!({ "matchCase": false, "includeBlocks": true }),
        "the wire carries the camelCase block"
    );

    session.command("FINDMATCH").expect("FINDMATCH is admitted");
    let matched = session.snapshot(None, None, 0);
    assert_eq!(
        matched.find_options,
        Some(CadFindOptions {
            match_case: true,
            include_blocks: true,
        }),
        "FINDMATCH flips the projected case switch"
    );
    let wire = serde_json::to_value(&matched).expect("serializes");
    assert_eq!(wire["findOptions"]["matchCase"], serde_json::json!(true));

    session
        .command("FINDINCLUDE")
        .expect("FINDINCLUDE is admitted");
    let excluded = session.snapshot(None, None, 0);
    assert_eq!(
        excluded.find_options,
        Some(CadFindOptions {
            match_case: true,
            include_blocks: false,
        }),
        "FINDINCLUDE flips the projected block switch"
    );
    let wire = serde_json::to_value(&excluded).expect("serializes");
    assert_eq!(
        wire["findOptions"]["includeBlocks"],
        serde_json::json!(false)
    );

    // Both commands are toggles: a second run returns to the initial flags.
    session
        .command("FINDMATCH")
        .expect("FINDMATCH toggles back");
    session
        .command("FINDINCLUDE")
        .expect("FINDINCLUDE toggles back");
    assert_eq!(
        session.snapshot(None, None, 0).find_options,
        initial.find_options
    );
}

#[test]
fn find_options_are_omitted_without_a_document() {
    let session = empty_session();
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.document_label, None, "the session has no document");
    assert_eq!(
        status.find_options, None,
        "no document projects no FIND option block"
    );
    let wire = serde_json::to_value(&status).expect("serializes");
    assert!(
        wire.get("findOptions").is_none(),
        "the additive block is omitted from the wire without a document"
    );
}
