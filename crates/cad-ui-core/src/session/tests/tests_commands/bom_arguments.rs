//! Typed `BOMSET <item> <field> <value>` grammar for row edits: `QTY`,
//! `PART` and document-defined extra column keys. The two-token
//! `BOMSET <item> <KEY>` form clears an extra-column override.
//!
//! The session admits a field shaped like a `BomColumn` key (1..=16 uppercase
//! letters/digits/underscores, case-insensitive on input) and leaves whether
//! the column exists (or is derived) to the host. A blank session has no
//! active paper sheet, so a valid line reaches the host's `drawing.no_sheet`
//! refusal; malformed operands stop at their own `drawing.bom_*` marker.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use cad_app::BomSetInput;

use crate::session::drawing_arguments::parse_bomset_argument;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn bomset_parses_qty_part_and_extra_column_keys() {
    for (argument, item, field, value) in [
        ("1 QTY 5", 1, "QTY", "5"),
        ("2 qty 7", 2, "QTY", "7"),
        ("3 PART BRACKET", 3, "PART", "BRACKET"),
        ("4 MATERIAL AL", 4, "MATERIAL", "AL"),
        ("5 material Al", 5, "MATERIAL", "Al"),
        ("6 DESC_1 text", 6, "DESC_1", "text"),
        ("7 A1 12.5", 7, "A1", "12.5"),
        (
            "8 MATERIAL stainless steel",
            8,
            "MATERIAL",
            "stainless steel",
        ),
        ("9 MATERIAL ", 9, "MATERIAL", ""),
        ("10 MATERIAL   ", 10, "MATERIAL", ""),
        ("11 MATERIAL  AL  ", 11, "MATERIAL", "AL"),
        ("12 1A x", 12, "1A", "x"),
        ("13 _X y", 13, "_X", "y"),
        ("14 ABCDEFGHIJKLMNOP z", 14, "ABCDEFGHIJKLMNOP", "z"),
        ("15 ITEM x", 15, "ITEM", "x"),
        ("16 PART ", 16, "PART", ""),
        ("1 MATERIAL", 1, "MATERIAL", ""),
        ("17 material", 17, "MATERIAL", ""),
        ("18 DESCRIPTION", 18, "DESCRIPTION", ""),
        ("19 A1", 19, "A1", ""),
    ] {
        assert_eq!(
            parse_bomset_argument(argument, &format!("BOMSET {argument}")),
            Ok(BomSetInput {
                item,
                field: field.to_string(),
                value: value.to_string(),
            }),
            "{argument:?}"
        );
    }
}

#[test]
fn bomset_refuses_malformed_operands_and_names_the_new_syntax() {
    for (argument, code) in [
        ("", "drawing.bom_argument"),
        ("1", "drawing.bom_argument"),
        ("1 ", "drawing.bom_argument"),
        ("1 QTY", "drawing.bom_argument"),
        ("1 PART", "drawing.bom_argument"),
        ("0 QTY 5", "drawing.bom_argument"),
        ("abc QTY 5", "drawing.bom_argument"),
        ("-1 QTY 5", "drawing.bom_argument"),
        ("1 QTY x", "drawing.bom_quantity"),
        ("1 QTY -1", "drawing.bom_quantity"),
        ("1 QTY ", "drawing.bom_quantity"),
        ("1 BAD-KEY", "drawing.bom_field"),
        ("1 A.B", "drawing.bom_field"),
        ("1 材料", "drawing.bom_field"),
        ("1 ABCDEFGHIJKLMNOPQ", "drawing.bom_field"),
        ("1 BAD-KEY 1", "drawing.bom_field"),
        ("1 A.B 1", "drawing.bom_field"),
        ("1 材料 x", "drawing.bom_field"),
        ("1 ABCDEFGHIJKLMNOPQ 1", "drawing.bom_field"),
        ("1  MATERIAL x", "drawing.bom_field"),
    ] {
        let error =
            parse_bomset_argument(argument, &format!("BOMSET {argument}")).expect_err("refused");
        assert!(error.contains(code), "{argument:?}: {error}");
    }
    for argument in ["", "1", "1 ", "1 QTY", "1 PART"] {
        let error =
            parse_bomset_argument(argument, &format!("BOMSET {argument}")).expect_err("refused");
        assert!(
            error.contains(
                "BOMSET takes <item> QTY <n>, <item> PART <name> or <item> <KEY> [<value>]"
            ),
            "the bom_argument message names the new syntax: {error}"
        );
    }
    for (argument, got) in [
        ("1 BAD-KEY", "BAD-KEY"),
        ("1 A.B", "A.B"),
        ("1 材料", "材料"),
        ("1 ABCDEFGHIJKLMNOPQ", "ABCDEFGHIJKLMNOPQ"),
        ("1 BAD-KEY 1", "BAD-KEY"),
        ("1 A.B 1", "A.B"),
        ("1 材料 x", "材料"),
        ("1 ABCDEFGHIJKLMNOPQ 1", "ABCDEFGHIJKLMNOPQ"),
    ] {
        let error =
            parse_bomset_argument(argument, &format!("BOMSET {argument}")).expect_err("refused");
        assert!(
            error.contains(&format!(
                "drawing.bom_field: expected QTY, PART or an extra column key, got {got}"
            )),
            "{argument:?}: {error}"
        );
    }
}

#[test]
fn bomset_admitted_forms_reach_the_host_and_parse_refusals_do_not() {
    assert_eq!(normalize_command("BOMSET"), Some(CommandId::BomSet));
    assert_eq!(normalize_command("bomset"), Some(CommandId::BomSet));
    assert_eq!(
        typed_command_argument("BOMSET 1 MATERIAL AL"),
        Some(("BOMSET", "1 MATERIAL AL"))
    );
    assert_eq!(
        typed_command_argument("BOMSET 1 MATERIAL"),
        Some(("BOMSET", "1 MATERIAL"))
    );
    assert_eq!(
        typed_command_argument("BOMSET 1 MATERIAL "),
        Some(("BOMSET", "1 MATERIAL")),
        "the command pipeline trims the trailing blank that spelled the clear"
    );
    assert!(ARGUMENT_SELECTORS.contains(&"BOMSET"));

    let session = blank_session();
    for argument in [
        "1 QTY 5",
        "2 PART BRACKET",
        "3 MATERIAL AL",
        "4 material Al",
        "5 DESC_1 text",
        "6 A1 12.5",
        "7 MATERIAL stainless steel",
        "8 MATERIAL ",
        "9 ITEM x",
        "1 MATERIAL",
        "2 material",
        "3 DESCRIPTION",
        "10 MATERIAL ",
    ] {
        let error = session
            .bomset_argument(argument, &format!("BOMSET {argument}"))
            .expect_err("a blank session stops at the sheet gate");
        assert!(
            !error.contains("drawing.bom_argument")
                && !error.contains("drawing.bom_quantity")
                && !error.contains("drawing.bom_field"),
            "{argument} parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet"),
            "{argument} reaches the host: {error}"
        );
    }
    for (argument, code) in [
        ("1 QTY", "drawing.bom_argument"),
        ("1 PART", "drawing.bom_argument"),
        ("0 QTY 5", "drawing.bom_argument"),
        ("1 QTY x", "drawing.bom_quantity"),
        ("1 BAD-KEY", "drawing.bom_field"),
        ("1 BAD-KEY 1", "drawing.bom_field"),
        ("1 ABCDEFGHIJKLMNOPQ", "drawing.bom_field"),
        ("1 ABCDEFGHIJKLMNOPQ 1", "drawing.bom_field"),
    ] {
        let error = session
            .bomset_argument(argument, &format!("BOMSET {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument:?}: {error}");
    }
}
