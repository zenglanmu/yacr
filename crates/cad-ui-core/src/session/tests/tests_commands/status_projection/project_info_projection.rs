//! Project-information projection (`cad_status.projectInfo`).
//!
//! The value is the document's own `tables/project-info.json` record — the
//! seven optional fields, never a session mirror or a guessed default. Unset
//! fields are omitted from the nested object; a drawing without a record (and
//! a session without a document) omits the additive key entirely.

#![allow(unused_imports, unused_macros)]
use super::*;
use std::sync::Arc;

fn fake_files() -> Rc<FakeFiles> {
    Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    })
}

fn session_with_project_info(info: cad_db::ProjectInfo) -> CadSession {
    let session = session(fake_files());
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .set_project_info(Some(info))
        .expect("project info fixture validates");
    let drawing = builder.finish().expect("project info fixture builds");
    {
        let mut controller = session.core.controller.borrow_mut();
        let document_id = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the session's document")
            .drawing = Arc::new(drawing);
    }
    session
}

#[test]
pub(crate) fn project_info_is_absent_without_a_project_info_table() {
    let session = session(fake_files());
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.project_info, None,
        "a drawing without a project-info table has no project information"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("projectInfo").is_none(),
        "the absent project-info block is omitted, never null or guessed"
    );
}

#[test]
pub(crate) fn project_info_is_absent_without_a_document() {
    let mut host_platform = platform(fake_files());
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.project_info, None,
        "no document means no project information"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("projectInfo").is_none(),
        "without a document the projectInfo key is omitted"
    );
}

#[test]
pub(crate) fn project_info_projects_the_documents_fields_on_the_wire() {
    let mut info = cad_db::ProjectInfo::new();
    info.set_field(cad_db::ProjectInfoField::Name, "Tower")
        .unwrap();
    info.set_field(cad_db::ProjectInfoField::IssueDate, "2026-12-30")
        .unwrap();
    let session = session_with_project_info(info);
    let status = session.snapshot(None, None, 0);
    let projected = status.project_info.clone().expect("project info projects");
    assert_eq!(projected.name.as_deref(), Some("Tower"));
    assert_eq!(projected.issue_date.as_deref(), Some("2026-12-30"));
    assert_eq!(projected.number, None);
    assert_eq!(projected.client, None);
    assert_eq!(projected.address, None);
    assert_eq!(projected.status, None);
    assert_eq!(projected.author, None);

    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(
        wire["projectInfo"],
        serde_json::json!({ "name": "Tower", "issueDate": "2026-12-30" }),
        "unset fields are omitted and issue_date is camelCase on the wire"
    );
    assert_eq!(
        wire["projectInfo"].get("issue_date"),
        None,
        "the wire key is camelCase"
    );
    assert!(
        wire.get("project_info").is_none(),
        "the top-level wire key is camelCase"
    );
}

#[test]
pub(crate) fn project_info_projects_every_field_verbatim() {
    let mut info = cad_db::ProjectInfo::new();
    info.set_field(cad_db::ProjectInfoField::Name, "Tower")
        .unwrap();
    info.set_field(cad_db::ProjectInfoField::Number, "A-100")
        .unwrap();
    info.set_field(cad_db::ProjectInfoField::Client, "Acme")
        .unwrap();
    info.set_field(cad_db::ProjectInfoField::Address, "1 Main St")
        .unwrap();
    info.set_field(cad_db::ProjectInfoField::Status, "Construction")
        .unwrap();
    info.set_field(cad_db::ProjectInfoField::IssueDate, "2026-12-30")
        .unwrap();
    info.set_field(cad_db::ProjectInfoField::Author, "Jane Doe")
        .unwrap();
    let session = session_with_project_info(info);
    let status = session.snapshot(None, None, 0);
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(
        wire["projectInfo"],
        serde_json::json!({
            "name": "Tower",
            "number": "A-100",
            "client": "Acme",
            "address": "1 Main St",
            "status": "Construction",
            "issueDate": "2026-12-30",
            "author": "Jane Doe"
        })
    );
}
