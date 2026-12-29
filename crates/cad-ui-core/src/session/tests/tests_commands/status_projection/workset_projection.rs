//! Active project workset projection (`cad_status.activeWorkset`).
//!
//! The value is the document's own `tables/worksets.json` `active` name, never
//! a session mirror or a guessed default. A drawing without a worksets record
//! (and a session without a document) omits the additive key entirely.

#![allow(unused_imports, unused_macros)]
use super::*;

fn fake_files() -> Rc<FakeFiles> {
    Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    })
}

#[test]
pub(crate) fn active_workset_is_absent_without_a_worksets_record() {
    let session = session(fake_files());
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.active_workset, None,
        "a drawing without a worksets table has no active workset"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("activeWorkset").is_none(),
        "the absent active workset is omitted, never null or guessed"
    );
}

#[test]
pub(crate) fn active_workset_is_absent_without_a_document() {
    let mut host_platform = platform(fake_files());
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.active_workset, None,
        "no document means no active workset"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("activeWorkset").is_none(),
        "without a document the active workset key is omitted"
    );
}

#[test]
pub(crate) fn active_workset_projects_the_documents_active_record() {
    let session = session(fake_files());
    session
        .command("WORKSETS Main Model")
        .expect("WORKSETS writes the first worksets record");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.active_workset.as_deref(), Some("Main Model"));
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["activeWorkset"], serde_json::json!("Main Model"));

    session
        .command("WORKSETS Architecture")
        .expect("WORKSETS switches the active workset");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.active_workset.as_deref(), Some("Architecture"));
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["activeWorkset"], serde_json::json!("Architecture"));
}
