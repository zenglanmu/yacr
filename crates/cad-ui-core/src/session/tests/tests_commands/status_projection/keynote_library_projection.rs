//! Keynote-library projection (`cad_status.keynoteLibrary`).
//!
//! The value is the document's own `tables/keynote-library.json` rows in table
//! order (sorted by key), each formatted as `key = text` exactly like
//! `KEYNOTEKEY LIST`, never a session mirror or a guessed default. A drawing
//! without a keynote library (and a session without a document) omits the
//! additive key entirely.

#![allow(unused_imports, unused_macros)]
use super::*;

fn fake_files() -> Rc<FakeFiles> {
    Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    })
}

#[test]
pub(crate) fn keynote_library_is_absent_without_a_keynote_library_table() {
    let session = session(fake_files());
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.keynote_library, None,
        "a drawing without a keynote-library table has no library list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("keynoteLibrary").is_none(),
        "the absent keynote-library list is omitted, never null or guessed"
    );
}

#[test]
pub(crate) fn keynote_library_is_absent_without_a_document() {
    let mut host_platform = platform(fake_files());
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.keynote_library, None,
        "no document means no keynote library"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("keynoteLibrary").is_none(),
        "without a document the keynoteLibrary key is omitted"
    );
}

#[test]
pub(crate) fn keynote_library_projects_the_documents_sorted_rows() {
    let session = session(fake_files());
    session
        .command("KEYNOTEKEY ADD Zeta Load bearing wall")
        .expect("KEYNOTEKEY ADD writes the first entry");
    session
        .command("KEYNOTEKEY ADD Alpha Wall")
        .expect("KEYNOTEKEY ADD writes the second entry");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.keynote_library,
        Some(vec![
            "Alpha = Wall".to_string(),
            "Zeta = Load bearing wall".to_string()
        ]),
        "the rows are projected in table order (sorted by key), formatted key = text"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(
        wire["keynoteLibrary"],
        serde_json::json!(["Alpha = Wall", "Zeta = Load bearing wall"])
    );
    assert!(
        wire.get("keynote_library").is_none(),
        "the wire key is camelCase"
    );

    session
        .command("KEYNOTEKEY DELETE Alpha")
        .expect("KEYNOTEKEY DELETE removes one row");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.keynote_library,
        Some(vec!["Zeta = Load bearing wall".to_string()])
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(
        wire["keynoteLibrary"],
        serde_json::json!(["Zeta = Load bearing wall"])
    );

    session
        .command("KEYNOTEKEY DELETE Zeta")
        .expect("KEYNOTEKEY DELETE drops the empty table");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.keynote_library, None,
        "an empty table is omitted from the projection"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(wire.get("keynoteLibrary").is_none());
}
