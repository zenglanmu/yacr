//! Design-options projection (`cad_status.activeDesignOption` and
//! `cad_status.designOptions`).
//!
//! Both values are the document's own `tables/design-options.json` record: the
//! `active` name and the ordered `options` list, never a session mirror or a
//! guessed default. A drawing without a design options record (and a session
//! without a document) omits both additive keys entirely.

#![allow(unused_imports, unused_macros)]
use super::*;

fn fake_files() -> Rc<FakeFiles> {
    Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    })
}

#[test]
pub(crate) fn active_design_option_is_absent_without_a_design_options_record() {
    let session = session(fake_files());
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.active_design_option, None,
        "a drawing without a design options table has no active design option"
    );
    assert_eq!(
        status.design_options, None,
        "a drawing without a design options table has no option list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("activeDesignOption").is_none(),
        "the absent active design option is omitted, never null or guessed"
    );
    assert!(
        wire.get("designOptions").is_none(),
        "the absent design option list is omitted, never null or guessed"
    );
}

#[test]
pub(crate) fn active_design_option_is_absent_without_a_document() {
    let mut host_platform = platform(fake_files());
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.active_design_option, None,
        "no document means no active design option"
    );
    assert_eq!(
        status.design_options, None,
        "no document means no design option list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("activeDesignOption").is_none(),
        "without a document the active design option key is omitted"
    );
    assert!(
        wire.get("designOptions").is_none(),
        "without a document the design options key is omitted"
    );
}

#[test]
pub(crate) fn active_design_option_projects_the_documents_active_record() {
    let session = session(fake_files());
    session
        .command("DESIGNOPTIONS Main Model")
        .expect("DESIGNOPTIONS writes the first design options record");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.active_design_option.as_deref(), Some("Main Model"));
    assert_eq!(
        status.design_options,
        Some(vec!["Main Model".to_string()]),
        "the first record carries its one option"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["activeDesignOption"], serde_json::json!("Main Model"));
    assert_eq!(wire["designOptions"], serde_json::json!(["Main Model"]));
    assert!(
        wire.get("active_design_option").is_none(),
        "the wire key is camelCase"
    );

    session
        .command("DESIGNOPTIONS Option A")
        .expect("DESIGNOPTIONS switches the active design option");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.active_design_option.as_deref(), Some("Option A"));
    assert_eq!(
        status.design_options,
        Some(vec!["Main Model".to_string(), "Option A".to_string()]),
        "a new name is appended and the stored order is preserved"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["activeDesignOption"], serde_json::json!("Option A"));
    assert_eq!(
        wire["designOptions"],
        serde_json::json!(["Main Model", "Option A"])
    );
    assert!(
        wire.get("active_design_option").is_none(),
        "the wire key is camelCase"
    );
}

#[test]
pub(crate) fn design_option_list_keeps_the_documents_order_after_a_switch_back() {
    let session = session(fake_files());
    session
        .command("DESIGNOPTIONS Option A")
        .expect("DESIGNOPTIONS writes the first design options record");
    session
        .command("DESIGNOPTIONS Main Model")
        .expect("DESIGNOPTIONS appends a second option");
    session
        .command("DESIGNOPTIONS Option A")
        .expect("DESIGNOPTIONS switches back to an existing option");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.active_design_option.as_deref(), Some("Option A"));
    assert_eq!(
        status.design_options,
        Some(vec!["Option A".to_string(), "Main Model".to_string()]),
        "switching never reorders or drops the stored option list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["activeDesignOption"], serde_json::json!("Option A"));
    assert_eq!(
        wire["designOptions"],
        serde_json::json!(["Option A", "Main Model"])
    );
}
