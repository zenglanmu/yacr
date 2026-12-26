//! The typed `REVISION` and `REVISIONTABLE` lines: admission and grammar.
//!
//! These tests pin only the session-side parse and admission: whether a
//! revision label exists, whether the document is at its row cap and whether a
//! paper sheet is active stay host decisions (`drawing.revision.*` /
//! `drawing.revisions_empty` / `drawing.no_sheet`).

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn assert_parsed(result: Result<(), String>, invalid: &str) {
    if let Err(error) = result {
        assert!(
            !error.contains(invalid),
            "the typed form parsed but the host refused it: {error}"
        );
    }
}

#[test]
fn revision_typed_form_admits_add_delete_and_clear() {
    assert_eq!(normalize_command("REVISION"), Some(CommandId::Revision));
    assert_eq!(normalize_command("revision"), Some(CommandId::Revision));
    assert!(CommandId::Revision.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"REVISION"));
    assert_eq!(
        typed_command_argument("REVISION ADD tighten tolerance"),
        Some(("REVISION", "ADD tighten tolerance"))
    );
    assert_eq!(
        typed_command_argument("revision clear"),
        Some(("REVISION", "clear"))
    );

    let session = blank_session();
    assert_parsed(
        session.revision_argument("ADD tighten tolerance", "REVISION ADD tighten tolerance"),
        "drawing.revision_argument",
    );
    assert_parsed(
        session.revision_argument("DELETE a", "REVISION DELETE a"),
        "drawing.revision_argument",
    );
    assert_parsed(
        session.revision_argument("CLEAR", "REVISION CLEAR"),
        "drawing.revision_argument",
    );
}

#[test]
fn revision_typed_form_refuses_malformed_actions_and_control_text() {
    let session = blank_session();
    for text in ["", "BOGUS A", "DELETE", "DELETE A B", "CLEAR extra"] {
        let error = session
            .revision_argument(text, &format!("REVISION {text}"))
            .unwrap_err();
        assert!(
            error.contains("drawing.revision_argument"),
            "{text:?}: {error}"
        );
    }
    for text in ["ADD", "ADD   ", "ADD bad\u{7}text"] {
        let error = session
            .revision_argument(text, &format!("REVISION {text}"))
            .unwrap_err();
        assert!(
            error.contains("drawing.revision_description"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn revision_add_keeps_trailing_date_and_approval_pairs() {
    let session = blank_session();
    for text in [
        "ADD tighten tolerance DATE 2026-01-15",
        "ADD tighten tolerance APPROVED A. Reviewer",
        "ADD tighten tolerance DATE 2026-01-15 APPROVED A. Reviewer",
        "ADD tighten tolerance APPROVED A. Reviewer DATE 2026-01-15",
        "ADD tighten tolerance date 2026-01-15 approved A. Reviewer",
    ] {
        assert_parsed(
            session.revision_argument(text, &format!("REVISION {text}")),
            "drawing.revision_argument",
        );
    }
    // A trailing keyword without a value is description text, not an error.
    assert_parsed(
        session.revision_argument("ADD MOVE DATE", "REVISION ADD MOVE DATE"),
        "drawing.revision_argument",
    );
    // Stripping the only pair leaves no description: refused by name.
    let error = session
        .revision_argument("ADD DATE 2026-01-15", "REVISION ADD DATE 2026-01-15")
        .unwrap_err();
    assert!(error.contains("drawing.revision_description"), "{error}");
    for (text, code) in [
        ("ADD desc DATE bad\u{7}date", "drawing.revision_date"),
        (
            "ADD desc APPROVED bad\u{7}name",
            "drawing.revision_approved",
        ),
    ] {
        let error = session
            .revision_argument(text, &format!("REVISION {text}"))
            .unwrap_err();
        assert!(error.contains(code), "{text}: {error}");
    }
}

#[test]
fn revisiontable_typed_form_admits_two_finite_paper_coordinates() {
    assert_eq!(
        normalize_command("REVISIONTABLE"),
        Some(CommandId::RevisionTable)
    );
    assert_eq!(
        normalize_command("revisiontable"),
        Some(CommandId::RevisionTable)
    );
    assert!(CommandId::RevisionTable.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"REVISIONTABLE"));
    assert_eq!(
        typed_command_argument("REVISIONTABLE 10 -2.5"),
        Some(("REVISIONTABLE", "10 -2.5"))
    );

    let session = blank_session();
    assert_parsed(
        session.revisiontable_argument("0 0", "REVISIONTABLE 0 0"),
        "drawing.tables_invalid",
    );
    for text in ["", "1", "1 2 3", "x 2", "1 x", "inf 2", "1 NaN", "1,2 3"] {
        let error = session
            .revisiontable_argument(text, &format!("REVISIONTABLE {text}"))
            .unwrap_err();
        assert!(
            error.contains("drawing.tables_invalid"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn status_revisions_project_the_added_and_deleted_rows() {
    let session = blank_session();
    assert!(session.snapshot(None, None, 0).revisions.is_empty());
    session
        .command("REVISION ADD Initial release")
        .expect("the typed ADD reaches the host");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.revisions.len(), 1);
    assert_eq!(status.revisions[0].label, "A");
    assert_eq!(status.revisions[0].description, "Initial release");
    assert_eq!(status.revisions[0].date, "");
    assert_eq!(status.revisions[0].approved, "");
    session
        .command("REVISION ADD Tightened tolerance DATE 2026-01-15 APPROVED A. Reviewer")
        .expect("the typed ADD with details reaches the host");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.revisions[1].label, "B");
    assert_eq!(status.revisions[1].description, "Tightened tolerance");
    assert_eq!(status.revisions[1].date, "2026-01-15");
    assert_eq!(status.revisions[1].approved, "A. Reviewer");
    session
        .command("REVISION ADD MOVE DATE")
        .expect("a description ending in DATE stays a description");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.revisions[2].description, "MOVE DATE");
    assert_eq!(status.revisions[2].date, "");
    session
        .command("REVISION DELETE a")
        .expect("the typed DELETE reaches the host");
    assert_eq!(session.snapshot(None, None, 0).revisions.len(), 2);
    session
        .command("REVISION CLEAR")
        .expect("the typed CLEAR reaches the host");
    assert!(session.snapshot(None, None, 0).revisions.is_empty());
}
