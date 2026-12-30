//! Project workset projection (`cad_status.activeWorkset` and
//! `cad_status.worksets`).
//!
//! Both values are the document's own `tables/worksets.json` record: the
//! `active` name and the ordered `worksets` list, never a session mirror or a
//! guessed default. A drawing without a worksets record (and a session without
//! a document) omits both additive keys entirely.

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
    assert_eq!(
        status.worksets, None,
        "a drawing without a worksets table has no workset list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("activeWorkset").is_none(),
        "the absent active workset is omitted, never null or guessed"
    );
    assert!(
        wire.get("worksets").is_none(),
        "the absent workset list is omitted, never null or guessed"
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
    assert_eq!(
        status.worksets, None,
        "no document means no workset list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("activeWorkset").is_none(),
        "without a document the active workset key is omitted"
    );
    assert!(
        wire.get("worksets").is_none(),
        "without a document the worksets key is omitted"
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
    assert_eq!(
        status.worksets,
        Some(vec!["Main Model".to_string()]),
        "the first record carries its one workset"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["activeWorkset"], serde_json::json!("Main Model"));
    assert_eq!(wire["worksets"], serde_json::json!(["Main Model"]));
    assert!(
        wire.get("active_workset").is_none(),
        "the wire key is camelCase"
    );

    session
        .command("WORKSETS Architecture")
        .expect("WORKSETS switches the active workset");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.active_workset.as_deref(), Some("Architecture"));
    assert_eq!(
        status.worksets,
        Some(vec!["Main Model".to_string(), "Architecture".to_string()]),
        "a new name is appended and the stored order is preserved"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["activeWorkset"], serde_json::json!("Architecture"));
    assert_eq!(
        wire["worksets"],
        serde_json::json!(["Main Model", "Architecture"])
    );
    assert!(
        wire.get("active_workset").is_none(),
        "the wire key is camelCase"
    );
}

#[test]
pub(crate) fn workset_list_keeps_the_documents_order_after_a_switch_back() {
    let session = session(fake_files());
    session
        .command("WORKSETS Architecture")
        .expect("WORKSETS writes the first worksets record");
    session
        .command("WORKSETS Main Model")
        .expect("WORKSETS appends a second workset");
    session
        .command("WORKSETS Architecture")
        .expect("WORKSETS switches back to an existing workset");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.active_workset.as_deref(), Some("Architecture"));
    assert_eq!(
        status.worksets,
        Some(vec!["Architecture".to_string(), "Main Model".to_string()]),
        "switching never reorders or drops the stored workset list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["activeWorkset"], serde_json::json!("Architecture"));
    assert_eq!(
        wire["worksets"],
        serde_json::json!(["Architecture", "Main Model"])
    );
}
