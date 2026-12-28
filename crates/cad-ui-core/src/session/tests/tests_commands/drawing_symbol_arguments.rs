//! The typed `BALLOON`, `DATUMFEATURE`, `GEOMTOL`, `SURFACEFINISH` and
//! `HOLECALLOUT` paper-annotation lines.
//!
//! These pin the **session** side: the shape is admitted and reaches the
//! application's sheet gate (a blank session has no paper sheet, so the stable
//! `drawing.no_sheet` refusal proves dispatch), while a malformed operand is
//! refused with its own `drawing.*` marker before any command runs.

use super::super::super::*;
use super::super::test_support::*;

fn session_under_test() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn balloon_argument_parses_a_positive_item_and_two_finite_coordinates() {
    let session = session_under_test();
    for argument in [
        "3 35 200",
        "1 -10 2.5",
        "12 0 0",
        "3 35 200 LEADER 80 220",
        "3 35 200 leader 80 220",
        "3 35 200 Leader 80.5 -220",
        "1 -10 2.5 LEADER -5 3.25",
    ] {
        let error = session
            .balloon_argument(argument, &format!("BALLOON {argument}"))
            .expect_err("a blank session stops at the sheet gate");
        assert!(
            !error.contains("drawing.balloon_argument")
                && !error.contains("drawing.balloon_item")
                && !error.contains("drawing.symbol_position"),
            "{argument} parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.missing_layer"),
            "{argument} reaches the host: {error}"
        );
    }
    for (argument, code) in [
        ("3 35", "drawing.balloon_argument"),
        ("3 35 200 4", "drawing.balloon_argument"),
        ("3 35 200 LEADER", "drawing.balloon_argument"),
        ("3 35 200 LEADER 80", "drawing.balloon_argument"),
        ("3 35 200 LEADER 80 220 3", "drawing.balloon_argument"),
        (
            "3 35 200 LEADER 80 220 LEADER 1 2",
            "drawing.balloon_argument",
        ),
        ("3 35 200 TRAILER 80 220", "drawing.balloon_argument"),
        ("3 35 200 LEADER x 220", "drawing.balloon_argument"),
        ("3 35 200 LEADER 80 y", "drawing.balloon_argument"),
        ("3 35 200 LEADER 80 NaN", "drawing.balloon_argument"),
        ("3 35 200 LEADER 80 inf", "drawing.balloon_argument"),
        ("3 35 200 LEADER -inf 220", "drawing.balloon_argument"),
        ("0 35 200", "drawing.balloon_item"),
        ("abc 35 200", "drawing.balloon_item"),
        ("0 35 200 LEADER 80 220", "drawing.balloon_item"),
        ("3 NaN 200", "drawing.symbol_position"),
        ("3 35 inf", "drawing.symbol_position"),
        ("3 35 200 LEADER NaN 220", "drawing.balloon_argument"),
    ] {
        let error = session
            .balloon_argument(argument, &format!("BALLOON {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument}: {error}");
    }
    for argument in [
        "3 35 200 4",
        "3 35 200 LEADER",
        "3 35 200 TRAILER 80 220",
        "3 35 200 LEADER 80 NaN",
    ] {
        let error = session
            .balloon_argument(argument, &format!("BALLOON {argument}"))
            .expect_err("refused");
        assert!(
            error.contains(
                "BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION]"
            ),
            "the balloon_argument refusal names the new syntax: {error}"
        );
    }
}

#[test]
fn balloon_argument_accepts_one_optional_shape_tail_in_any_order() {
    let session = session_under_test();
    for argument in [
        "3 35 200 SHAPE CIRCLE",
        "3 35 200 SHAPE SQUARE",
        "3 35 200 shape triangle",
        "3 35 200 Shape Hexagon",
        "3 35 200 SHAPE DIAMOND",
        "3 35 200 shape flag",
        "3 35 200 Shape DiAmOnD",
        "3 35 200 SHAPE FlAg",
        "3 35 200 LEADER 80 220 SHAPE SQUARE",
        "3 35 200 SHAPE TRIANGLE LEADER 80 220",
        "3 35 200 LEADER 80 220 SHAPE DIAMOND",
        "3 35 200 SHAPE FLAG LEADER 80 220",
        "3 35 200 SHAPE PENTAGON",
        "3 35 200 shape pentagon",
        "3 35 200 Shape PeNtAgOn",
        "3 35 200 LEADER 80 220 SHAPE PENTAGON",
        "3 35 200 SHAPE PENTAGON LEADER 80 220",
        "3 35 200 SHAPE FLAG_TRIANGLE",
        "3 35 200 shape flag_triangle",
        "3 35 200 Shape FlAg_TrIaNgLe",
        "3 35 200 LEADER 80 220 SHAPE FLAG_TRIANGLE",
        "3 35 200 SHAPE FLAG_TRIANGLE LEADER 80 220",
        "3 35 200 SHAPE CIRCULAR_SPLIT_LINE",
        "3 35 200 shape circular_split_line",
        "3 35 200 Shape CiRcUlAr_SpLiT_LiNe",
        "3 35 200 LEADER 80 220 SHAPE CIRCULAR_SPLIT_LINE",
        "3 35 200 SHAPE CIRCULAR_SPLIT_LINE LEADER 80 220",
        "3 35 200 SHAPE BOX",
        "3 35 200 shape box",
        "3 35 200 Shape BoX",
        "3 35 200 LEADER 80 220 SHAPE BOX",
        "3 35 200 SHAPE BOX LEADER 80 220",
        "3 35 200 SHAPE SQUARE_SPLIT_LINE",
        "3 35 200 shape square_split_line",
        "3 35 200 Shape SqUaRe_SpLiT_LiNe",
        "3 35 200 LEADER 80 220 SHAPE SQUARE_SPLIT_LINE",
        "3 35 200 SHAPE SQUARE_SPLIT_LINE LEADER 80 220",
        "3 35 200 SHAPE NONE",
        "3 35 200 shape none",
        "3 35 200 Shape NoNe",
        "3 35 200 LEADER 80 220 SHAPE NONE",
        "3 35 200 SHAPE NONE LEADER 80 220",
        "3 35 200 SHAPE UNDERLINE",
        "3 35 200 shape underline",
        "3 35 200 Shape UnDeRlInE",
        "3 35 200 LEADER 80 220 SHAPE UNDERLINE",
        "3 35 200 SHAPE UNDERLINE LEADER 80 220",
        "3 35 200 SHAPE SQUARE_CIRCLE_INSPECTION",
        "3 35 200 shape square_circle_inspection",
        "3 35 200 Shape SqUaRe_CiRcLe_InSpEcTiOn",
        "3 35 200 LEADER 80 220 SHAPE SQUARE_CIRCLE_INSPECTION",
        "3 35 200 SHAPE SQUARE_CIRCLE_INSPECTION LEADER 80 220",
        "1 -10 2.5 leader -5 3.25 shape hexagon",
        "1 -10 2.5 shape hexagon leader -5 3.25",
        "12 0 0 shape circle",
    ] {
        let error = session
            .balloon_argument(argument, &format!("BALLOON {argument}"))
            .expect_err("a blank session stops at the sheet gate");
        assert!(
            !error.contains("drawing.balloon_argument")
                && !error.contains("drawing.balloon_item")
                && !error.contains("drawing.symbol_position"),
            "{argument} parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.missing_layer"),
            "{argument} reaches the host: {error}"
        );
    }
    for argument in [
        "3 35 200 SHAPE",
        "3 35 200 SHAPE SQUARE SHAPE HEXAGON",
        "3 35 200 SHAPE OCTAGON",
        "3 35 200 SHAPE PENTAGON SHAPE PENTAGON",
        "3 35 200 SHAPE FLAG_TRIANGLE SHAPE FLAG_TRIANGLE",
        "3 35 200 SHAPE CIRCULAR_SPLIT_LINE SHAPE CIRCULAR_SPLIT_LINE",
        "3 35 200 SHAPE CIRCULAR_SPLIT_LINES",
        "3 35 200 SHAPE BOX SHAPE BOX",
        "3 35 200 SHAPE BOXS",
        "3 35 200 SHAPE BOXES",
        "3 35 200 SHAPE SQUARE_SPLIT_LINE SHAPE SQUARE_SPLIT_LINE",
        "3 35 200 SHAPE SQUARE_SPLIT_LINES",
        "3 35 200 SHAPE SQUARE_SPLITS",
        "3 35 200 SHAPE NONE SHAPE NONE",
        "3 35 200 SHAPE NONES",
        "3 35 200 SHAPE UNDERLINE SHAPE UNDERLINE",
        "3 35 200 SHAPE UNDERLINES",
        "3 35 200 SHAPE UNDERLINED",
        "3 35 200 SHAPE SQUARE_CIRCLE_INSPECTION SHAPE SQUARE_CIRCLE_INSPECTION",
        "3 35 200 SHAPE SQUARE_CIRCLE_INSPECTIONS",
        "3 35 200 SHAPE SQUARECIRCLEINSPECTION",
        "3 35 200 SHAPE SQUARE_CIRCLE_INSPECT",
        "3 35 200 SHAPE SQUARE 1",
        "3 35 200 SHAPE SQUARE SHAPE",
        "3 35 200 SHAPE DIAMOND SHAPE FLAG",
        "3 35 200 SHAPE DIAMONDS",
        "3 35 200 SHAPE FLAGGY",
        "3 35 200 SHAPE SQUARE LEADER 80 220 EXTRA",
        "3 35 200 LEADER 80 220 SHAPE",
        "3 35 200 LEADER 80 220 SHAPE SQUARE SHAPE TRIANGLE",
        "3 35 200 SHAPE LEADER 80 220",
        "3 35 200 SHAPE SQUARE LEADER 80 220 LEADER 1 2",
    ] {
        let error = session
            .balloon_argument(argument, &format!("BALLOON {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("drawing.balloon_argument"),
            "{argument}: {error}"
        );
        assert!(
            error.contains(
                "BALLOON takes <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION]"
            ),
            "{argument} names the full syntax: {error}"
        );
    }
}

#[test]
fn datumfeature_argument_parses_a_short_uppercase_letter_and_two_coordinates() {
    let session = session_under_test();
    for argument in [
        "A 10 20",
        "12 0 0",
        "Z -5 3.5",
        "A 10 20 LEADER 80 220",
        "A 10 20 leader 80 220",
        "A 10 20 Leader 80.5 -220",
        "12 0 0 LEADER -5 3.25",
    ] {
        let error = session
            .datumfeature_argument(argument, &format!("DATUMFEATURE {argument}"))
            .expect_err("a blank session stops at the sheet gate");
        assert!(
            !error.contains("drawing.datumfeature_argument")
                && !error.contains("drawing.datum_letter")
                && !error.contains("drawing.symbol_position"),
            "{argument} parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.missing_layer"),
            "{argument} reaches the host: {error}"
        );
    }
    for (argument, code) in [
        ("A 10", "drawing.datumfeature_argument"),
        ("A 10 20 30", "drawing.datumfeature_argument"),
        ("A 10 20 LEADER", "drawing.datumfeature_argument"),
        ("A 10 20 LEADER 80", "drawing.datumfeature_argument"),
        ("A 10 20 LEADER 80 220 3", "drawing.datumfeature_argument"),
        (
            "A 10 20 LEADER 80 220 LEADER 1 2",
            "drawing.datumfeature_argument",
        ),
        ("A 10 20 TRAILER 80 220", "drawing.datumfeature_argument"),
        ("A 10 20 30 40 50", "drawing.datumfeature_argument"),
        ("A 10 20 LEADER x 220", "drawing.datumfeature_argument"),
        ("A 10 20 LEADER 80 y", "drawing.datumfeature_argument"),
        ("A 10 20 LEADER 80 NaN", "drawing.datumfeature_argument"),
        ("A 10 20 LEADER 80 inf", "drawing.datumfeature_argument"),
        ("A 10 20 LEADER -inf 220", "drawing.datumfeature_argument"),
        ("a 10 20", "drawing.datum_letter"),
        ("a 10 20 leader 80 220", "drawing.datum_letter"),
        ("ABC 10 20", "drawing.datum_letter"),
        ("A1B 10 20", "drawing.datum_letter"),
        ("A 10 x", "drawing.symbol_position"),
        ("A 10 inf", "drawing.symbol_position"),
    ] {
        let error = session
            .datumfeature_argument(argument, &format!("DATUMFEATURE {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument}: {error}");
    }
    for argument in [
        "A 10 20 30",
        "A 10 20 LEADER",
        "A 10 20 TRAILER 80 220",
        "A 10 20 LEADER 80 NaN",
    ] {
        let error = session
            .datumfeature_argument(argument, &format!("DATUMFEATURE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("DATUMFEATURE takes <letter> <x> <y> [LEADER <tx> <ty>]"),
            "the datumfeature_argument refusal names the new syntax: {error}"
        );
    }
}

#[test]
fn geomtol_argument_accepts_a_spaced_text_tail_optional_leader_and_refuses_bad_operands() {
    let session = session_under_test();
    for argument in [
        "10 20 0.05",
        "10 20 flatness 0.05",
        "0 0 TWO  SPACES",
        "10 20 LEADER 80 220 flatness 0.05",
        "10 20 leader 80 220 Flatness",
        "10 20 Leader 80.5 -220 profile 0.1",
        // A LEADER-prefixed tail without two finite numbers and trailing text
        // stays the old free text (the text itself may start with LEADER).
        "10 20 LEADER foo",
        "10 20 LEADER NaN 220",
        "10 20 LEADER 80 220",
        "10 20 TRAILER 80 220",
    ] {
        let error = session
            .geomtol_argument(argument, &format!("GEOMTOL {argument}"))
            .expect_err("a blank session stops at the sheet gate");
        assert!(
            !error.contains("drawing.geomtol_argument")
                && !error.contains("drawing.geomtol_text")
                && !error.contains("drawing.symbol_position"),
            "{argument} parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.missing_layer"),
            "{argument} reaches the host: {error}"
        );
    }
    for (argument, code) in [
        ("10", "drawing.geomtol_argument"),
        ("10 20", "drawing.geomtol_text"),
        ("x 20 flatness", "drawing.symbol_position"),
        ("10 NaN flatness", "drawing.symbol_position"),
        ("10 inf flatness", "drawing.symbol_position"),
        ("10 20   ", "drawing.geomtol_text"),
    ] {
        let error = session
            .geomtol_argument(argument, &format!("GEOMTOL {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument}: {error}");
    }
    let error = session
        .geomtol_argument("10", "GEOMTOL 10")
        .expect_err("missing operands");
    assert!(
        error.contains("GEOMTOL takes <x> <y> [LEADER <tx> <ty>] <text>"),
        "the refusal names the new syntax: {error}"
    );
}

#[test]
fn surfacefinish_argument_accepts_a_spaced_text_tail_optional_leader_and_refuses_bad_operands() {
    let session = session_under_test();
    for argument in [
        "10 20 Ra 3.2",
        "10 20 TWO  SPACES",
        "0 0 N7",
        "10 20 LEADER 80 220 Ra 3.2",
        "10 20 leader 80 220 Ra",
        "10 20 Leader 80.5 -220 Ra 0.1",
        // A LEADER-prefixed tail without two finite numbers and trailing text
        // stays the old free text (the text itself may start with LEADER).
        "10 20 LEADER foo",
        "10 20 LEADER NaN 220",
        "10 20 LEADER 80 220",
        "10 20 TRAILER 80 220",
    ] {
        let error = session
            .surfacefinish_argument(argument, &format!("SURFACEFINISH {argument}"))
            .expect_err("a blank session stops at the sheet gate");
        assert!(
            !error.contains("drawing.surfacefinish_argument")
                && !error.contains("drawing.surfacefinish_text")
                && !error.contains("drawing.symbol_position"),
            "{argument} parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.missing_layer"),
            "{argument} reaches the host: {error}"
        );
    }
    for (argument, code) in [
        ("10", "drawing.surfacefinish_argument"),
        ("10 20", "drawing.surfacefinish_text"),
        ("x 20 Ra 3.2", "drawing.symbol_position"),
        ("10 NaN Ra 3.2", "drawing.symbol_position"),
        ("10 inf Ra 3.2", "drawing.symbol_position"),
        ("10 20   ", "drawing.surfacefinish_text"),
    ] {
        let error = session
            .surfacefinish_argument(argument, &format!("SURFACEFINISH {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument}: {error}");
    }
    let error = session
        .surfacefinish_argument("10", "SURFACEFINISH 10")
        .expect_err("missing operands");
    assert!(
        error.contains("SURFACEFINISH takes <x> <y> [LEADER <tx> <ty>] <text>"),
        "the refusal names the new syntax: {error}"
    );
}

#[test]
fn holecallout_argument_accepts_a_spaced_text_tail_optional_leader_and_refuses_bad_operands() {
    let session = session_under_test();
    for argument in [
        "10 20 2X 10 THRU",
        "10 20 TWO  SPACES",
        "0 0 M8x1.25",
        "10 20 LEADER 80 220 2X 10 THRU",
        "10 20 leader 80 220 M6",
        "10 20 Leader 80.5 -220 4x Ø8",
        "10 20 LEADER -5 3.25 M8x1.25",
        // A LEADER-prefixed tail without two finite numbers and trailing text
        // stays the old free text (the text itself may start with LEADER).
        "10 20 LEADER foo",
        "10 20 LEADER NaN 220",
        "10 20 LEADER 80 220",
        "10 20 TRAILER 80 220",
    ] {
        let error = session
            .holecallout_argument(argument, &format!("HOLECALLOUT {argument}"))
            .expect_err("a blank session stops at the sheet gate");
        assert!(
            !error.contains("drawing.holecallout_argument")
                && !error.contains("drawing.holecallout_text")
                && !error.contains("drawing.symbol_position"),
            "{argument} parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.missing_layer"),
            "{argument} reaches the host: {error}"
        );
    }
    for (argument, code) in [
        ("10", "drawing.holecallout_argument"),
        ("10 20", "drawing.holecallout_text"),
        ("x 20 2X 10", "drawing.symbol_position"),
        ("10 NaN 2X 10", "drawing.symbol_position"),
        ("10 inf 2X 10", "drawing.symbol_position"),
        ("10 20   ", "drawing.holecallout_text"),
    ] {
        let error = session
            .holecallout_argument(argument, &format!("HOLECALLOUT {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument}: {error}");
    }
    let error = session
        .holecallout_argument("10", "HOLECALLOUT 10")
        .expect_err("missing operands");
    assert!(
        error.contains("HOLECALLOUT takes <x> <y> [LEADER <tx> <ty>] <text>"),
        "the refusal names the new syntax: {error}"
    );
}
