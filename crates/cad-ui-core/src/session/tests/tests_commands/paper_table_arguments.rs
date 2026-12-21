//! The typed `WELDCUTLIST <x> <y>` line: admission and the paper-coordinate
//! grammar.
//!
//! These tests pin only the session-side parse: the host owns whether a paper
//! sheet is active, whether the document has weldment members and whether the
//! table fits. A parse refusal is the stable `drawing.tables_invalid` code; an
//! accepted line reaches the host, whose own refusal is a different code.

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
fn weldcutlist_typed_form_admits_two_finite_paper_coordinates() {
    assert_eq!(
        normalize_command("WELDCUTLIST"),
        Some(CommandId::WeldCutList)
    );
    assert_eq!(
        normalize_command("weldcutlist"),
        Some(CommandId::WeldCutList)
    );
    assert!(CommandId::WeldCutList.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"WELDCUTLIST"));
    assert_eq!(
        typed_command_argument("WELDCUTLIST 10 -2.5"),
        Some(("WELDCUTLIST", "10 -2.5"))
    );

    let session = blank_session();
    assert_parsed(
        session.weldcutlist_argument("0 0", "WELDCUTLIST 0 0"),
        "drawing.tables_invalid",
    );
    for text in ["", "1", "1 2 3", "x 2", "1 x", "inf 2", "1 NaN", "1,2 3"] {
        let error = session
            .weldcutlist_argument(text, &format!("WELDCUTLIST {text}"))
            .unwrap_err();
        assert!(
            error.contains("drawing.tables_invalid"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn sheetlist_and_matlist_share_the_two_coordinate_grammar() {
    for (name, id) in [
        ("SHEETLIST", CommandId::SheetList),
        ("MATLIST", CommandId::MatList),
    ] {
        assert_eq!(normalize_command(name), Some(id));
        assert_eq!(normalize_command(&name.to_ascii_lowercase()), Some(id));
        assert!(id.requires_work_mode());
        assert!(ARGUMENT_SELECTORS.contains(&name));
        assert_eq!(
            typed_command_argument(&format!("{name} 3.5 -4")),
            Some((name, "3.5 -4"))
        );
        let session = blank_session();
        let result = match name {
            "SHEETLIST" => session.sheetlist_argument("0 0", "SHEETLIST 0 0"),
            _ => session.matlist_argument("0 0", "MATLIST 0 0"),
        };
        assert_parsed(result, "drawing.tables_invalid");
        for text in ["", "1", "1 2 3", "x 2", "1 x", "inf 2", "1 NaN"] {
            let result = match name {
                "SHEETLIST" => session.sheetlist_argument(text, name),
                _ => session.matlist_argument(text, name),
            };
            let error = result.unwrap_err();
            assert!(
                error.contains("drawing.tables_invalid"),
                "{name} {text:?}: {error}"
            );
        }
    }
}

#[test]
fn bimtable_typed_form_admits_two_finite_paper_coordinates() {
    assert_eq!(normalize_command("BIMTABLE"), Some(CommandId::BimTable));
    assert_eq!(normalize_command("bimtable"), Some(CommandId::BimTable));
    assert!(CommandId::BimTable.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"BIMTABLE"));
    assert_eq!(
        typed_command_argument("BIMTABLE 10 -2.5"),
        Some(("BIMTABLE", "10 -2.5"))
    );

    let session = blank_session();
    assert_parsed(
        session.bimtable_argument("0 0", "BIMTABLE 0 0"),
        "drawing.tables_invalid",
    );
    for text in ["", "1", "1 2 3", "x 2", "1 x", "inf 2", "1 NaN", "1,2 3"] {
        let error = session
            .bimtable_argument(text, &format!("BIMTABLE {text}"))
            .unwrap_err();
        assert!(
            error.contains("drawing.tables_invalid"),
            "{text:?}: {error}"
        );
    }
}
