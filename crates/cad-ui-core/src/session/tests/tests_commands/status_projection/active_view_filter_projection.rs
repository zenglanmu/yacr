//! Session active view-filter projection (`cad_status.activeViewFilters`).
//!
//! The value is the session's own active view-filter list (strictly sorted,
//! unique), never the document's stored filter names and never a guessed
//! default. A session with no active filter (and a session without a document)
//! omits the additive key entirely.

#![allow(unused_imports, unused_macros)]
use super::*;

fn fake_files() -> Rc<FakeFiles> {
    Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    })
}

#[test]
pub(crate) fn active_view_filters_is_absent_without_applied_filters() {
    let session = session(fake_files());
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.active_view_filters, None,
        "a session with no applied view filter has no active list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("activeViewFilters").is_none(),
        "the absent active-filter list is omitted, never null or guessed"
    );
}

#[test]
pub(crate) fn active_view_filters_is_absent_without_a_document() {
    let mut host_platform = platform(fake_files());
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.active_view_filters, None,
        "no document means no active view filters"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("activeViewFilters").is_none(),
        "without a document the activeViewFilters key is omitted"
    );
}

#[test]
pub(crate) fn active_view_filters_tracks_apply_delete_and_clear() {
    let session = session(fake_files());
    session
        .command("VIEWFILTER ADD Zeta *")
        .expect("VIEWFILTER ADD writes the first filter");
    session
        .command("VIEWFILTER ADD Alpha IfcWall")
        .expect("VIEWFILTER ADD writes the second filter");
    // ADD/LIST never activate a filter.
    assert_eq!(
        session.snapshot(None, None, 0).active_view_filters,
        None,
        "stored filter rows are not active until APPLY"
    );
    session
        .command("VIEWFILTER LIST")
        .expect("VIEWFILTER LIST is read-only");
    assert_eq!(session.snapshot(None, None, 0).active_view_filters, None);

    // APPLY activates the name in sorted order, even with zero BIM matches.
    session
        .command("VIEWFILTER APPLY Zeta")
        .expect("VIEWFILTER APPLY activates Zeta");
    session
        .command("VIEWFILTER APPLY Alpha")
        .expect("VIEWFILTER APPLY activates Alpha");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.active_view_filters,
        Some(vec!["Alpha".to_string(), "Zeta".to_string()]),
        "active filters are projected sorted by name"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(
        wire["activeViewFilters"],
        serde_json::json!(["Alpha", "Zeta"])
    );
    assert!(
        wire.get("active_view_filters").is_none(),
        "the wire key is camelCase"
    );

    // Re-applying an already active name keeps one entry.
    session
        .command("VIEWFILTER APPLY Zeta")
        .expect("VIEWFILTER APPLY is idempotent");
    assert_eq!(
        session.snapshot(None, None, 0).active_view_filters,
        Some(vec!["Alpha".to_string(), "Zeta".to_string()])
    );

    // DELETE removes the deleted name from the active list.
    session
        .command("VIEWFILTER DELETE Alpha")
        .expect("VIEWFILTER DELETE removes one row");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.active_view_filters,
        Some(vec!["Zeta".to_string()]),
        "deleting a filter drops its active name"
    );

    // CLEAR empties the active list and omits the key.
    session
        .command("VIEWFILTER CLEAR")
        .expect("VIEWFILTER CLEAR clears the active list");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.active_view_filters, None);
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(wire.get("activeViewFilters").is_none());
}

#[test]
pub(crate) fn view_template_apply_projects_the_templates_active_filters() {
    let session = session(fake_files());
    session
        .command("VIEWFILTER ADD Zeta *")
        .expect("VIEWFILTER ADD writes a filter");
    session
        .command("VIEWFILTER APPLY Zeta")
        .expect("VIEWFILTER APPLY activates it");
    session
        .command("VIEWTEMPLATE SAVE Plan")
        .expect("VIEWTEMPLATE SAVE captures the active filter list");
    session
        .command("VIEWFILTER CLEAR")
        .expect("VIEWFILTER CLEAR empties the active list");
    assert_eq!(session.snapshot(None, None, 0).active_view_filters, None);

    session
        .command("VIEWTEMPLATE APPLY Plan")
        .expect("VIEWTEMPLATE APPLY restores the captured filters");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.active_view_filters,
        Some(vec!["Zeta".to_string()]),
        "applying a template replaces the active view-filter list"
    );
}
