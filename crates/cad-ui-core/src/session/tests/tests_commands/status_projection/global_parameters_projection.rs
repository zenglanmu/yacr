//! Global-parameter projection (`cad_status.globalParameters`).
//!
//! The value is the document's own `tables/global-parameters.json` rows in
//! table order (sorted by name), each formatted as `name = value` exactly like
//! `GLOBALPARAM LIST`, never a session mirror or a guessed default. A drawing
//! without a global-parameter table (and a session without a document) omits
//! the additive key entirely.

#![allow(unused_imports, unused_macros)]
use super::*;

fn fake_files() -> Rc<FakeFiles> {
    Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    })
}

#[test]
pub(crate) fn global_parameters_is_absent_without_a_global_parameter_table() {
    let session = session(fake_files());
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.global_parameters, None,
        "a drawing without a global-parameter table has no parameter list"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("globalParameters").is_none(),
        "the absent global-parameter list is omitted, never null or guessed"
    );
}

#[test]
pub(crate) fn global_parameters_is_absent_without_a_document() {
    let mut host_platform = platform(fake_files());
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.global_parameters, None,
        "no document means no global parameters"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("globalParameters").is_none(),
        "without a document the globalParameters key is omitted"
    );
}

#[test]
pub(crate) fn global_parameters_projects_the_documents_sorted_rows() {
    let session = session(fake_files());
    session
        .command("GLOBALPARAM ADD Zeta 2 + 3")
        .expect("GLOBALPARAM ADD writes the first parameter");
    session
        .command("GLOBALPARAM ADD Alpha Zeta * 2")
        .expect("GLOBALPARAM ADD writes a dependent parameter");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.global_parameters,
        Some(vec!["Alpha = 10".to_string(), "Zeta = 5".to_string()]),
        "the rows are projected in table order (sorted by name), formatted name = value"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(
        wire["globalParameters"],
        serde_json::json!(["Alpha = 10", "Zeta = 5"])
    );
    assert!(
        wire.get("global_parameters").is_none(),
        "the wire key is camelCase"
    );

    session
        .command("GLOBALPARAM DELETE Alpha")
        .expect("GLOBALPARAM DELETE removes one row");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.global_parameters, Some(vec!["Zeta = 5".to_string()]));
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["globalParameters"], serde_json::json!(["Zeta = 5"]));

    session
        .command("GLOBALPARAM DELETE Zeta")
        .expect("GLOBALPARAM DELETE drops the empty table");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.global_parameters, None,
        "an empty table is omitted from the projection"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(wire.get("globalParameters").is_none());
}
