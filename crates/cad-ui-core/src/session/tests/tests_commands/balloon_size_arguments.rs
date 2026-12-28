//! The optional `BALLOON ... SIZE TIGHT|<mm>` tail.
//!
//! `SIZE` may appear in any order with `LEADER`/`SHAPE`, each at most once.
//! `TIGHT` (case-insensitive) or a finite `0 < size <= 1000` millimetre
//! diameter is admitted and reaches the host's sheet gate; any other value is
//! refused with `drawing.balloon_size`, while a missing value or a repeated
//! `SIZE` keeps the legacy `drawing.balloon_argument` refusal (and the legacy
//! refusal text stays verbatim without mentioning `SIZE`).

use super::super::super::*;
use super::super::test_support::*;

fn session_under_test() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

const LEGACY_SYNTAX: &str = "BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION]";

#[test]
fn balloon_size_accepts_tight_and_numbers_in_any_order() {
    let session = session_under_test();
    for argument in [
        "3 35 200 SIZE TIGHT",
        "3 35 200 size tight",
        "3 35 200 Size TiGhT",
        "3 35 200 SIZE 10",
        "3 35 200 size 0.5",
        "3 35 200 SIZE 12.5",
        "3 35 200 SIZE 1000",
        "3 35 200 SIZE 1000.0",
        "3 35 200 SIZE 1e2",
        "3 35 200 SIZE TIGHT LEADER 80 220",
        "3 35 200 LEADER 80 220 SIZE TIGHT",
        "3 35 200 SHAPE BOX SIZE 12.5",
        "3 35 200 SIZE 12.5 SHAPE BOX",
        "3 35 200 LEADER 80 220 SHAPE CIRCLE SIZE 7",
        "3 35 200 SIZE 7 SHAPE CIRCLE LEADER 80 220",
        "3 35 200 SHAPE NONE SIZE 50",
        "3 35 200 size 25 shape underline",
        "1 -10 2.5 LEADER -5 3.25 SHAPE SQUARE_CIRCLE_INSPECTION SIZE TIGHT",
    ] {
        let error = session
            .balloon_argument(argument, &format!("BALLOON {argument}"))
            .expect_err("a blank session stops at the sheet gate");
        assert!(
            !error.contains("drawing.balloon_argument")
                && !error.contains("drawing.balloon_item")
                && !error.contains("drawing.balloon_size")
                && !error.contains("drawing.symbol_position"),
            "{argument} parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.missing_layer"),
            "{argument} reaches the host: {error}"
        );
    }
}

#[test]
fn balloon_size_refuses_out_of_range_and_non_numeric_values() {
    let session = session_under_test();
    for argument in [
        "3 35 200 SIZE 0",
        "3 35 200 SIZE 0.0",
        "3 35 200 SIZE -0.5",
        "3 35 200 SIZE -10",
        "3 35 200 SIZE 1000.0001",
        "3 35 200 SIZE 1001",
        "3 35 200 SIZE NaN",
        "3 35 200 SIZE nan",
        "3 35 200 SIZE inf",
        "3 35 200 SIZE -inf",
        "3 35 200 SIZE abc",
        "3 35 200 SIZE 10mm",
        "3 35 200 SIZE 0x10",
        "3 35 200 SIZE 1e999",
        "3 35 200 SHAPE BOX SIZE 0",
        "3 35 200 SIZE -1 SHAPE BOX",
        "3 35 200 LEADER 80 220 SIZE 1000.5",
        "3 35 200 SIZE SHAPE LEADER 80 220",
    ] {
        let error = session
            .balloon_argument(argument, &format!("BALLOON {argument}"))
            .expect_err("refused size");
        assert!(
            error.contains("drawing.balloon_size"),
            "{argument} names the size refusal: {error}"
        );
        assert!(
            error.contains(
                "BALLOON SIZE must be TIGHT or a finite number greater than 0 and at most 1000"
            ),
            "{argument} names the size rule: {error}"
        );
    }
}

#[test]
fn balloon_size_keeps_the_legacy_argument_refusal_for_missing_and_duplicate_tails() {
    let session = session_under_test();
    for argument in [
        "3 35 200 SIZE",
        "3 35 200 size",
        "3 35 200 SIZE SIZE",
        "3 35 200 SIZE SIZE TIGHT",
        "3 35 200 SIZE TIGHT SIZE TIGHT",
        "3 35 200 SIZE TIGHT SIZE 5",
        "3 35 200 SIZE 10 SIZE 20",
        "3 35 200 SIZE 10 LEADER 80 220 SIZE TIGHT",
        "3 35 200 LEADER 80 220 SIZE TIGHT SIZE 5",
        "3 35 200 SIZE TIGHT LEADER",
        "3 35 200 SIZE TIGHT EXTRA",
    ] {
        let error = session
            .balloon_argument(argument, &format!("BALLOON {argument}"))
            .expect_err("refused argument");
        assert!(
            error.contains("drawing.balloon_argument"),
            "{argument}: {error}"
        );
        assert!(
            error.contains(LEGACY_SYNTAX),
            "{argument} keeps the legacy refusal text: {error}"
        );
        assert!(
            !error.contains("[SIZE"),
            "{argument} keeps the legacy refusal grammar without a SIZE tail: {error}"
        );
    }
}

#[test]
fn balloon_legacy_syntax_and_refusals_are_unchanged() {
    let session = session_under_test();
    for argument in ["3 35 200", "3 35 200 LEADER 80 220", "3 35 200 SHAPE BOX"] {
        let error = session
            .balloon_argument(argument, &format!("BALLOON {argument}"))
            .expect_err("a blank session stops at the sheet gate");
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.missing_layer"),
            "{argument}: {error}"
        );
    }
    for (argument, code) in [
        ("3 35", "drawing.balloon_argument"),
        ("3 35 200 TRAILER 80 220", "drawing.balloon_argument"),
        ("3 35 200 SHAPE OCTAGON", "drawing.balloon_argument"),
        ("3 35 200 LEADER 80 NaN", "drawing.balloon_argument"),
        ("0 35 200", "drawing.balloon_item"),
        ("3 NaN 200", "drawing.symbol_position"),
    ] {
        let error = session
            .balloon_argument(argument, &format!("BALLOON {argument}"))
            .expect_err("legacy refusal");
        assert!(error.contains(code), "{argument}: {error}");
        if code == "drawing.balloon_argument" {
            assert!(
                error.contains(LEGACY_SYNTAX),
                "{argument} keeps the legacy grammar text: {error}"
            );
            assert!(
                !error.contains("[SIZE"),
                "{argument} keeps the legacy grammar text without a SIZE tail: {error}"
            );
        }
    }
}
