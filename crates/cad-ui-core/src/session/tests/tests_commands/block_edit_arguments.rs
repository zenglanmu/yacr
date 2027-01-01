//! The typed `BEDIT <block-name>` / `-BEDIT <block-name>` /
//! `BCLOSE SAVE|DISCARD` lines of the bounded block-definition editor, at the
//! router boundary.
//!
//! These pin the **textual grammar** and the funnel: `BEDIT` and `-BEDIT` are
//! admitted as an argument form of their canonical selectors (the block name
//! keeps its typed case), `BCLOSE` admits `SAVE`/`DISCARD` case-insensitively,
//! a line outside the grammar is refused with the stable
//! `bedit.invalid_name` / `bclose.invalid_option` code before any dispatch, and
//! the command layer's own `bedit.*` / `bclose.*` refusals reach the same error
//! channel. `cad-app`'s `tests::block_edit` pins the payload-level contracts
//! (copies, save/discard, refusals, Viewer mode).

use super::super::super::*;
use super::super::test_support::*;
use cad_app::BCloseOption;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn typed_bedit_and_bclose_forms_are_admitted_with_the_block_name_case_preserved() {
    assert_eq!(
        typed_command_argument("BEDIT Door-A"),
        Some(("BEDIT", "Door-A"))
    );
    assert_eq!(
        typed_command_argument("-BEDIT Door-A"),
        Some(("-BEDIT", "Door-A"))
    );
    assert_eq!(
        typed_command_argument("bclose discard"),
        Some(("BCLOSE", "discard"))
    );
    assert_eq!(
        typed_command_argument("BCLOSE save"),
        Some(("BCLOSE", "save"))
    );
    // Bare names are canonical name-only selectors, never an argument split.
    assert_eq!(typed_command_argument("BEDIT"), None);
    assert_eq!(typed_command_argument("-BEDIT"), None);
    assert_eq!(typed_command_argument("BCLOSE"), None);
    assert_eq!(normalize_command("BEDIT"), Some(CommandId::BlockEdit));
    assert_eq!(normalize_command("-BEDIT"), Some(CommandId::DashBlockEdit));
    assert_eq!(
        normalize_command("BCLOSE"),
        Some(CommandId::BlockEditorClose)
    );

    assert_eq!(
        parse_bedit_name_argument("  Door A  "),
        Some("Door A".to_string()),
        "the name is trimmed and its case kept"
    );
    assert_eq!(parse_bedit_name_argument("   "), None);
    assert_eq!(parse_bedit_name_argument("Door\nA"), None);
    assert_eq!(parse_bclose_option("SAVE"), Some(BCloseOption::Save));
    assert_eq!(
        parse_bclose_option(" discard "),
        Some(BCloseOption::Discard)
    );
    assert_eq!(parse_bclose_option("CANCEL"), None);
}

#[test]
fn a_bedit_or_bclose_argument_outside_the_grammar_is_refused_by_name_and_changes_nothing() {
    let session = fresh_session();
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };

    let error = session.command("BCLOSE CANCEL").unwrap_err();
    assert!(error.contains("bclose.invalid_option"), "{error}");
    // A multi-line block name can never be a valid selector tail.
    let error = session.command("BEDIT Door\nOther").unwrap_err();
    assert!(error.contains("bedit.invalid_name"), "{error}");

    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
}

#[test]
fn the_typed_forms_reach_the_command_layer_refusals() {
    // A fresh session has no block named in its (empty) block table and no
    // active block edit: the application's named refusals are the real
    // completion errors.
    let session = fresh_session();
    let error = session.command("BEDIT").unwrap_err();
    assert!(error.contains("bedit.needs_block"), "{error}");
    let error = session.command("-BEDIT").unwrap_err();
    assert!(error.contains("bedit.needs_block"), "{error}");
    let error = session.command("BEDIT Nope").unwrap_err();
    assert!(error.contains("bedit.unknown_block"), "{error}");
    let error = session.command("BCLOSE").unwrap_err();
    assert!(error.contains("bclose.needs_option"), "{error}");
    let error = session.command("BCLOSE SAVE").unwrap_err();
    assert!(error.contains("bclose.no_session"), "{error}");
    let error = session.command("BCLOSE DISCARD").unwrap_err();
    assert!(error.contains("bclose.no_session"), "{error}");
}
