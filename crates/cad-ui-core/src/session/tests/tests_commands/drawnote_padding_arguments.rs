//! `DRAWNOTE ... PADDING <mm>`: keyword grammar, the `[0, 1000]` range, the
//! `drawing.note_padding` refusal and the legacy padding-free payloads.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::drawing_arguments::parse_drawnote_argument;
use cad_domain::TextAlignH;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

/// A valid line must not be refused by the session-side grammar. A blank
/// session has no active paper sheet, so the host still refuses it; that
/// refusal is not one of the parse codes.
fn assert_parsed(result: Result<(), String>) {
    if let Err(error) = result {
        for code in [
            "drawing.note_argument",
            "drawing.note_position",
            "drawing.note_empty",
            "drawing.note_height",
            "drawing.note_angle",
            "drawing.note_justify",
            "drawing.note_padding",
        ] {
            assert!(
                !error.contains(code),
                "a valid DRAWNOTE form was refused with {code}: {error}"
            );
        }
    }
}

#[test]
fn drawnote_padding_reads_zero_middle_and_upper_bound() {
    use cad_app::DrawNoteInput;
    for (argument, expected) in [
        ("35 200 PADDING 0 NOTE", 0.0),
        ("35 200 PADDING 2 NOTE", 2.0),
        ("35 200 PADDING 2.5 NOTE", 2.5),
        ("35 200 PADDING 1000 NOTE", 1000.0),
        ("35 200 PADDING 1e3 NOTE", 1000.0),
    ] {
        let parsed = parse_drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect("padding value");
        assert_eq!(
            parsed,
            DrawNoteInput {
                x: 35.0,
                y: 200.0,
                leader: None,
                text: "NOTE".into(),
                border: false,
                height: None,
                angle: None,
                justify: None,
                padding: Some(expected),
                border_shape: None,
            },
            "{argument}"
        );
    }
    for (keyword, value) in [("padding", "2"), ("Padding", "0"), ("pAdDiNg", "1000")] {
        let argument = format!("35 200 {keyword} {value} NOTE");
        let parsed = parse_drawnote_argument(&argument, &format!("DRAWNOTE {argument}"))
            .expect("case-insensitive keyword");
        assert_eq!(
            parsed.padding,
            Some(value.parse::<f64>().unwrap()),
            "{keyword}"
        );
    }
    // Omitting PADDING keeps the legacy default (`None`, which the host maps to
    // 1.0 mm).
    let plain = parse_drawnote_argument("35 200 NOTE", "DRAWNOTE 35 200 NOTE").expect("plain");
    assert_eq!(plain.padding, None);
    // PADDING after the first text word is literal text, not a keyword.
    let inner = parse_drawnote_argument("35 200 NOTE PADDING 2", "DRAWNOTE 35 200 NOTE PADDING 2")
        .expect("PADDING inside the text");
    assert_eq!(inner.text, "NOTE PADDING 2");
    assert_eq!(inner.padding, None);
    // The TEXT marker makes a PADDING-leading note literal.
    let text = parse_drawnote_argument(
        "35 200 TEXT PADDING 2 foo",
        "DRAWNOTE 35 200 TEXT PADDING 2 foo",
    )
    .expect("literal PADDING text");
    assert_eq!(text.text, "PADDING 2 foo");
    assert_eq!(text.padding, None);
}

#[test]
fn drawnote_padding_works_with_height_angle_justify_and_text_in_any_order() {
    use cad_app::DrawNoteInput;
    let expected = DrawNoteInput {
        x: 35.0,
        y: 200.0,
        leader: None,
        text: "SEE DETAIL".into(),
        border: true,
        height: Some(5.0),
        angle: Some(30.0),
        justify: Some(TextAlignH::Center),
        padding: Some(2.0),
        border_shape: None,
    };
    for argument in [
        "BORDER 35 200 HEIGHT 5 PADDING 2 JUSTIFY CENTER ANGLE 30 SEE DETAIL",
        "BORDER 35 200 PADDING 2 JUSTIFY CENTER ANGLE 30 HEIGHT 5 SEE DETAIL",
        "BORDER 35 200 JUSTIFY CENTER PADDING 2 HEIGHT 5 ANGLE 30 SEE DETAIL",
        "BORDER 35 200 ANGLE 30 JUSTIFY CENTER PADDING 2 HEIGHT 5 SEE DETAIL",
        "border 35 200 height 5 angle 30 justify center padding 2 SEE DETAIL",
    ] {
        let parsed = parse_drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect("keyword order");
        assert_eq!(parsed, expected, "{argument}");
    }
    let bordered = parse_drawnote_argument(
        "BORDER 35 200 LEADER 80 220 PADDING 2 TEXT HEIGHT 5",
        "DRAWNOTE BORDER 35 200 LEADER 80 220 PADDING 2 TEXT HEIGHT 5",
    )
    .expect("border leader padding TEXT");
    assert_eq!(
        bordered,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: Some([80.0, 220.0]),
            text: "HEIGHT 5".into(),
            border: true,
            height: None,
            angle: None,
            justify: None,
            padding: Some(2.0),
            border_shape: None,
        }
    );
    let doubled = parse_drawnote_argument(
        "35 200 PADDING 2 TEXT TEXT foo",
        "DRAWNOTE 35 200 PADDING 2 TEXT TEXT foo",
    )
    .expect("TEXT marker after PADDING");
    assert_eq!(doubled.text, "TEXT foo");
    assert_eq!(doubled.padding, Some(2.0));
}

#[test]
fn drawnote_padding_refusals_use_the_padding_and_note_argument_codes() {
    let session = blank_session();
    for argument in [
        "35 200 PADDING -1 NOTE",
        "35 200 PADDING -0.001 NOTE",
        "35 200 PADDING 1000.1 NOTE",
        "35 200 PADDING 1e999 NOTE",
        "35 200 PADDING NaN NOTE",
        "35 200 PADDING inf NOTE",
        "35 200 PADDING x NOTE",
        "35 200 PADDING TEXT NOTE",
        "BORDER 35 200 LEADER 80 220 PADDING -5 NOTE",
    ] {
        let text = format!("DRAWNOTE {argument}");
        let error = session
            .drawnote_argument(argument, &text)
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_padding"),
            "{argument:?}: {error}"
        );
        assert!(
            error.contains("DRAWNOTE PADDING must be finite, at least 0 and at most 1000"),
            "{argument:?}: {error}"
        );
    }
    for (argument, message) in [
        (
            "35 200 PADDING",
            "DRAWNOTE PADDING takes a number of millimetres",
        ),
        (
            "35 200 PADDING 2 PADDING 3 NOTE",
            "DRAWNOTE accepts PADDING at most once",
        ),
        (
            "35 200 PADDING 2 PADDING 2 NOTE",
            "DRAWNOTE accepts PADDING at most once",
        ),
        (
            "35 200 HEIGHT 5 PADDING 2 PADDING 3 NOTE",
            "DRAWNOTE accepts PADDING at most once",
        ),
        (
            "BORDER 35 200 LEADER 80 220 justify center padding 2 PADDING 3 NOTE",
            "DRAWNOTE accepts PADDING at most once",
        ),
    ] {
        let text = format!("DRAWNOTE {argument}");
        let error = session
            .drawnote_argument(argument, &text)
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_argument"),
            "{argument:?}: {error}"
        );
        assert!(error.contains(message), "{argument:?}: {error}");
        assert!(error.contains(&text), "{argument:?}: {error}");
    }
    for argument in [
        "35 200 PADDING 2",
        "BORDER 35 200 PADDING 0",
        "35 200 LEADER 80 220 PADDING 2",
        "35 200 PADDING 2 TEXT",
        "35 200 HEIGHT 5 PADDING 2",
    ] {
        let text = format!("DRAWNOTE {argument}");
        let error = session
            .drawnote_argument(argument, &text)
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_empty"),
            "{argument:?}: {error}"
        );
    }
    // An invalid value is refused before any missing-text check.
    let error = session
        .drawnote_argument("35 200 PADDING -1", "DRAWNOTE 35 200 PADDING -1")
        .expect_err("refused");
    assert!(error.contains("drawing.note_padding"), "{error}");
    // A missing value is refused before any missing-text check.
    let error = session
        .drawnote_argument("35 200 PADDING", "DRAWNOTE 35 200 PADDING")
        .expect_err("refused");
    assert!(error.contains("drawing.note_argument"), "{error}");
}

#[test]
fn drawnote_padding_reaches_the_host_and_old_forms_stay_unchanged() {
    let session = blank_session();
    for argument in [
        "35 200 PADDING 2 SEE DETAIL",
        "35 200 padding 0 SEE DETAIL",
        "BORDER 35 200 LEADER 80 220 PADDING 2 TEXT HEIGHT 5",
        "35 200 HEIGHT 5 ANGLE 30 JUSTIFY CENTER PADDING 2 NOTE",
        "35 200 PADDING 2 TEXT PADDING 3 foo",
    ] {
        assert_parsed(session.drawnote_argument(argument, &format!("DRAWNOTE {argument}")));
    }
    // The old forms parse to the same payloads as before: no PADDING field.
    let plain = parse_drawnote_argument("35 200 NOTE", "DRAWNOTE 35 200 NOTE").expect("plain");
    assert_eq!(plain.padding, None);
    let legacy = parse_drawnote_argument("35 200 NOTE PADDING 2", "DRAWNOTE 35 200 NOTE PADDING 2")
        .expect("PADDING inside the text");
    assert_eq!(legacy.text, "NOTE PADDING 2");
    assert_eq!(legacy.padding, None);
    let error = session
        .drawnote_argument("35", "DRAWNOTE 35")
        .expect_err("refused");
    assert!(
        error.contains(
            "DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] <text>"
        ),
        "the legacy syntax message is unchanged: {error}"
    );
}
