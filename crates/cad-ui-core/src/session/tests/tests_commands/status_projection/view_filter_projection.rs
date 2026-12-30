//! View-filter projection (`cad_status.viewFilters`).
//!
//! The value is the document's own `tables/view-filters.json` row names in
//! table order (sorted by name), never a session mirror or a guessed default. A
//! drawing without a view-filter table (and a session without a document)
//! omits the additive key entirely.

#![allow(unused_imports, unused_macros)]
use super::*;

fn fake_files() -> Rc<FakeFiles> {
    Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    })
}

#[test]
pub(crate) fn view_filters_is_absent_without_a_view_filter_table() {
    let session = session(fake_files());
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.view_filters, None,
        "a drawing without a view-filter table has no filter list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("viewFilters").is_none(),
        "the absent view-filter list is omitted, never null or guessed"
    );
}

#[test]
pub(crate) fn view_filters_is_absent_without_a_document() {
    let mut host_platform = platform(fake_files());
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.view_filters, None,
        "no document means no view filters"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("viewFilters").is_none(),
        "without a document the viewFilters key is omitted"
    );
}

#[test]
pub(crate) fn view_filters_projects_the_documents_sorted_names() {
    let session = session(fake_files());
    session
        .command("VIEWFILTER ADD Zeta *")
        .expect("VIEWFILTER ADD writes the first filter");
    session
        .command("VIEWFILTER ADD Alpha IfcWall")
        .expect("VIEWFILTER ADD writes the second filter");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.view_filters,
        Some(vec!["Alpha".to_string(), "Zeta".to_string()]),
        "the names are projected in table order (sorted by name)"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["viewFilters"], serde_json::json!(["Alpha", "Zeta"]));
    assert!(
        wire.get("view_filters").is_none(),
        "the wire key is camelCase"
    );

    session
        .command("VIEWFILTER DELETE Alpha")
        .expect("VIEWFILTER DELETE removes one row");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.view_filters, Some(vec!["Zeta".to_string()]));
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["viewFilters"], serde_json::json!(["Zeta"]));

    session
        .command("VIEWFILTER DELETE Zeta")
        .expect("VIEWFILTER DELETE drops the empty table");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.view_filters, None,
        "an empty table is omitted from the projection"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(wire.get("viewFilters").is_none());
}
