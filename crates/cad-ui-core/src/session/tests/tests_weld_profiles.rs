//! The document weldment profile catalog on `cad_status`
//! (`weldProfiles[]`, round 106).
//!
//! The status block is a **read** of the session's own `weld_profiles` catalog:
//! the `WELDPROFILE ADD|RENAME|DELETE` commands are the only writers, the
//! snapshot copies the real rows in insertion order, and an empty catalog
//! (no document, or a document with no defined profile) omits the key on the
//! wire. Nothing here changes the schema/minor or adds a new command.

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
fn weld_profiles_project_the_added_rect_and_tube_rows_on_the_camel_case_wire() {
    let session = demo_session();
    let initial = session.snapshot(None, None, 0);
    assert!(
        initial.weld_profiles.is_empty(),
        "a fresh document defines no profile"
    );
    let wire = serde_json::to_value(&initial).expect("serializes");
    assert!(
        wire.get("weldProfiles").is_none(),
        "an empty catalog omits the additive key, so older wires stay byte-identical"
    );

    session
        .command("WELDPROFILE ADD R40x60 RECT 40 60")
        .expect("the typed RECT ADD reaches the host");
    session
        .command("WELDPROFILE ADD T40x4 TUBE 40 4")
        .expect("the typed TUBE ADD reaches the host");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.weld_profiles,
        vec![
            CadWeldProfileStatus {
                name: "R40x60".into(),
                kind: "rect".into(),
                width: 40.0,
                height: 60.0,
                wall: None,
            },
            CadWeldProfileStatus {
                name: "T40x4".into(),
                kind: "tube".into(),
                width: 40.0,
                height: 40.0,
                wall: Some(4.0),
            },
        ],
        "the catalog keeps insertion order; a tube reports width == height == size and its wall"
    );
    let wire = serde_json::to_value(&status).expect("serializes");
    assert_eq!(
        wire["weldProfiles"],
        serde_json::json!([
            { "name": "R40x60", "kind": "rect", "width": 40.0, "height": 60.0 },
            { "name": "T40x4", "kind": "tube", "width": 40.0, "height": 40.0, "wall": 4.0 },
        ]),
        "the wire uses camelCase, the kind token is lowercase and a rect omits wall"
    );
}

#[test]
fn weld_profiles_follow_rename_and_delete() {
    let session = demo_session();
    session
        .command("WELDPROFILE ADD R40x60 RECT 40 60")
        .expect("the typed RECT ADD reaches the host");
    session
        .command("WELDPROFILE ADD T40x4 TUBE 40 4")
        .expect("the typed TUBE ADD reaches the host");

    session
        .command("WELDPROFILE RENAME R40x60 C40x60")
        .expect("the typed RENAME reaches the host");
    let renamed = session.snapshot(None, None, 0);
    assert_eq!(renamed.weld_profiles.len(), 2);
    assert_eq!(renamed.weld_profiles[0].name, "C40x60");
    assert_eq!(renamed.weld_profiles[0].kind, "rect");
    assert_eq!(
        (
            renamed.weld_profiles[0].width,
            renamed.weld_profiles[0].height
        ),
        (40.0, 60.0),
        "a rename keeps the stored section dimensions"
    );
    assert_eq!(renamed.weld_profiles[1].name, "T40x4");

    session
        .command("WELDPROFILE DELETE C40x60")
        .expect("the typed DELETE reaches the host");
    let deleted = session.snapshot(None, None, 0);
    assert_eq!(deleted.weld_profiles.len(), 1);
    assert_eq!(deleted.weld_profiles[0].name, "T40x4");
    assert_eq!(deleted.weld_profiles[0].kind, "tube");
    assert_eq!(deleted.weld_profiles[0].wall, Some(4.0));

    session
        .command("WELDPROFILE DELETE T40x4")
        .expect("the typed DELETE reaches the host");
    let empty = session.snapshot(None, None, 0);
    assert!(empty.weld_profiles.is_empty());
    let wire = serde_json::to_value(&empty).expect("serializes");
    assert!(
        wire.get("weldProfiles").is_none(),
        "deleting the last profile returns to the omitted-key wire"
    );
}

#[test]
fn weld_profiles_are_omitted_without_a_document() {
    let session = empty_session();
    {
        // Even a stale catalog on a session without an authoritative document
        // must not be reported as the document's profiles.
        let mut controller = session.core.controller.borrow_mut();
        controller
            .session
            .weld_profiles
            .push(cad_app::WeldProfile::rect("R1", 10.0, 20.0));
    }
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.document_label, None, "the session has no document");
    assert!(
        status.weld_profiles.is_empty(),
        "no document projects no weldment profile catalog"
    );
    let wire = serde_json::to_value(&status).expect("serializes");
    assert!(
        wire.get("weldProfiles").is_none(),
        "the additive block is omitted from the wire without a document"
    );
}
