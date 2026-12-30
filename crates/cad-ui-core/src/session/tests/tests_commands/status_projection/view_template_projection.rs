//! View-template projection (`cad_status.viewTemplates`).
//!
//! The value is the document's own `tables/view-templates.json` row names in
//! table order (sorted by name), never a session mirror or a guessed default. A
//! drawing without a view-template table (and a session without a document)
//! omits the additive key entirely.

#![allow(unused_imports, unused_macros)]
use super::*;

fn fake_files() -> Rc<FakeFiles> {
    Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    })
}

#[test]
pub(crate) fn view_templates_is_absent_without_a_view_template_table() {
    let session = session(fake_files());
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.view_templates, None,
        "a drawing without a view-template table has no template list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("viewTemplates").is_none(),
        "the absent view-template list is omitted, never null or guessed"
    );
}

#[test]
pub(crate) fn view_templates_is_absent_without_a_document() {
    let mut host_platform = platform(fake_files());
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.view_templates, None,
        "no document means no view templates"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("viewTemplates").is_none(),
        "without a document the viewTemplates key is omitted"
    );
}

#[test]
pub(crate) fn view_templates_projects_the_documents_sorted_names() {
    let session = session(fake_files());
    session
        .command("VIEWTEMPLATE SAVE Zeta")
        .expect("VIEWTEMPLATE SAVE writes the first template");
    session
        .command("VIEWTEMPLATE SAVE Alpha")
        .expect("VIEWTEMPLATE SAVE writes the second template");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.view_templates,
        Some(vec!["Alpha".to_string(), "Zeta".to_string()]),
        "the names are projected in table order (sorted by name)"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["viewTemplates"], serde_json::json!(["Alpha", "Zeta"]));
    assert!(
        wire.get("view_templates").is_none(),
        "the wire key is camelCase"
    );

    session
        .command("VIEWTEMPLATE DELETE Alpha")
        .expect("VIEWTEMPLATE DELETE removes one row");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.view_templates, Some(vec!["Zeta".to_string()]));
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["viewTemplates"], serde_json::json!(["Zeta"]));

    session
        .command("VIEWTEMPLATE DELETE Zeta")
        .expect("VIEWTEMPLATE DELETE drops the empty table");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.view_templates, None,
        "an empty table is omitted from the projection"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(wire.get("viewTemplates").is_none());
}
