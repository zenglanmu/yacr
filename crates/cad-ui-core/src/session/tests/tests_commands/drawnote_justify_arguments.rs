//! `DRAWNOTE ... JUSTIFY LEFT|CENTER|RIGHT`: keyword grammar, case-insensitive
//! values, arbitrary keyword order, and the new `drawing.note_justify` refusal.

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
fn drawnote_justify_reads_left_center_and_right_case_insensitively() {
    use cad_app::DrawNoteInput;
    for (value, expected) in [
        ("LEFT", TextAlignH::Left),
        ("left", TextAlignH::Left),
        ("Left", TextAlignH::Left),
        ("CENTER", TextAlignH::Center),
        ("center", TextAlignH::Center),
        ("Center", TextAlignH::Center),
        ("RIGHT", TextAlignH::Right),
        ("right", TextAlignH::Right),
        ("Right", TextAlignH::Right),
    ] {
        let argument = format!("35 200 JUSTIFY {value} NOTE");
        let parsed = parse_drawnote_argument(&argument, &format!("DRAWNOTE {argument}"))
            .expect("justify value");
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
                justify: Some(expected),
                padding: None,
                border_shape: None,
            },
            "{value}"
        );
    }
    for (keyword, value) in [("justify", "center"), ("Justify", "Right")] {
        let argument = format!("35 200 {keyword} {value} NOTE");
        let parsed = parse_drawnote_argument(&argument, &format!("DRAWNOTE {argument}"))
            .expect("case-insensitive keyword");
        let expected = if value == "center" {
            TextAlignH::Center
        } else {
            TextAlignH::Right
        };
        assert_eq!(parsed.justify, Some(expected), "{keyword} {value}");
    }
    // Omitting JUSTIFY keeps the legacy default (`None`, which the host maps to
    // left alignment).
    let plain = parse_drawnote_argument("35 200 NOTE", "DRAWNOTE 35 200 NOTE").expect("plain");
    assert_eq!(plain.justify, None);
    // JUSTIFY after the first text word is literal text, not a keyword.
    let inner = parse_drawnote_argument(
        "35 200 NOTE JUSTIFY CENTER",
        "DRAWNOTE 35 200 NOTE JUSTIFY CENTER",
    )
    .expect("JUSTIFY inside the text");
    assert_eq!(inner.text, "NOTE JUSTIFY CENTER");
    assert_eq!(inner.justify, None);
    // The TEXT marker makes a JUSTIFY-leading note literal.
    let text = parse_drawnote_argument(
        "35 200 TEXT JUSTIFY LEFT foo",
        "DRAWNOTE 35 200 TEXT JUSTIFY LEFT foo",
    )
    .expect("literal JUSTIFY text");
    assert_eq!(text.text, "JUSTIFY LEFT foo");
    assert_eq!(text.justify, None);
}

#[test]
fn drawnote_justify_works_with_height_angle_and_text_in_any_order() {
    use cad_app::DrawNoteInput;
    let expected = DrawNoteInput {
        x: 35.0,
        y: 200.0,
        leader: None,
        text: "SEE DETAIL".into(),
        border: false,
        height: Some(5.0),
        angle: Some(30.0),
        justify: Some(TextAlignH::Center),
        padding: None,
        border_shape: None,
    };
    for argument in [
        "35 200 HEIGHT 5 JUSTIFY CENTER ANGLE 30 SEE DETAIL",
        "35 200 JUSTIFY CENTER ANGLE 30 HEIGHT 5 SEE DETAIL",
        "35 200 ANGLE 30 JUSTIFY CENTER HEIGHT 5 SEE DETAIL",
        "35 200 height 5 angle 30 justify center SEE DETAIL",
    ] {
        let parsed = parse_drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect("keyword order");
        assert_eq!(parsed, expected, "{argument}");
    }
    let bordered = parse_drawnote_argument(
        "BORDER 35 200 LEADER 80 220 JUSTIFY RIGHT TEXT HEIGHT 5",
        "DRAWNOTE BORDER 35 200 LEADER 80 220 JUSTIFY RIGHT TEXT HEIGHT 5",
    )
    .expect("border leader justify TEXT");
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
            justify: Some(TextAlignH::Right),
            padding: None,
            border_shape: None,
        }
    );
    let doubled = parse_drawnote_argument(
        "35 200 HEIGHT 5 JUSTIFY LEFT TEXT TEXT foo",
        "DRAWNOTE 35 200 HEIGHT 5 JUSTIFY LEFT TEXT TEXT foo",
    )
    .expect("TEXT marker after JUSTIFY");
    assert_eq!(doubled.text, "TEXT foo");
    assert_eq!(doubled.height, Some(5.0));
    assert_eq!(doubled.justify, Some(TextAlignH::Left));
}

#[test]
fn drawnote_justify_refusals_use_the_justify_and_note_argument_codes() {
    let session = blank_session();
    for argument in [
        "35 200 JUSTIFY MIDDLE NOTE",
        "35 200 JUSTIFY x NOTE",
        "35 200 JUSTIFY 1 NOTE",
        "35 200 JUSTIFY LEFTS NOTE",
        "35 200 JUSTIFY CENTERX NOTE",
        "35 200 JUSTIFY TEXT NOTE",
        "BORDER 35 200 LEADER 80 220 JUSTIFY BOTH NOTE",
    ] {
        let text = format!("DRAWNOTE {argument}");
        let error = session
            .drawnote_argument(argument, &text)
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_justify"),
            "{argument:?}: {error}"
        );
        assert!(
            error.contains("DRAWNOTE JUSTIFY must be LEFT, CENTER or RIGHT"),
            "{argument:?}: {error}"
        );
    }
    for (argument, message) in [
        (
            "35 200 JUSTIFY",
            "DRAWNOTE JUSTIFY takes LEFT, CENTER or RIGHT",
        ),
        (
            "35 200 JUSTIFY LEFT JUSTIFY RIGHT NOTE",
            "DRAWNOTE accepts JUSTIFY at most once",
        ),
        (
            "35 200 JUSTIFY LEFT JUSTIFY LEFT NOTE",
            "DRAWNOTE accepts JUSTIFY at most once",
        ),
        (
            "35 200 HEIGHT 5 JUSTIFY CENTER JUSTIFY RIGHT NOTE",
            "DRAWNOTE accepts JUSTIFY at most once",
        ),
        (
            "BORDER 35 200 LEADER 80 220 justify left JUSTIFY center NOTE",
            "DRAWNOTE accepts JUSTIFY at most once",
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
        "35 200 JUSTIFY CENTER",
        "BORDER 35 200 JUSTIFY LEFT",
        "35 200 LEADER 80 220 JUSTIFY RIGHT",
        "35 200 JUSTIFY CENTER TEXT",
        "35 200 HEIGHT 5 JUSTIFY CENTER",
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
        .drawnote_argument("35 200 JUSTIFY MIDDLE", "DRAWNOTE 35 200 JUSTIFY MIDDLE")
        .expect_err("refused");
    assert!(error.contains("drawing.note_justify"), "{error}");
}

#[test]
fn drawnote_justify_reaches_the_host_and_old_forms_stay_unchanged() {
    let session = blank_session();
    for argument in [
        "35 200 JUSTIFY CENTER SEE DETAIL",
        "35 200 justify right SEE DETAIL",
        "BORDER 35 200 LEADER 80 220 JUSTIFY LEFT TEXT HEIGHT 5",
        "35 200 HEIGHT 5 ANGLE 30 JUSTIFY CENTER NOTE",
        "35 200 JUSTIFY CENTER HEIGHT 5 ANGLE 30 TEXT JUSTIFY foo",
    ] {
        assert_parsed(session.drawnote_argument(argument, &format!("DRAWNOTE {argument}")));
    }
    // The old forms parse to the same payloads as before: no JUSTIFY field.
    let plain = parse_drawnote_argument("35 200 NOTE", "DRAWNOTE 35 200 NOTE").expect("plain");
    assert_eq!(plain.justify, None);
    let legacy = parse_drawnote_argument(
        "35 200 NOTE JUSTIFY CENTER",
        "DRAWNOTE 35 200 NOTE JUSTIFY CENTER",
    )
    .expect("JUSTIFY inside the text");
    assert_eq!(legacy.text, "NOTE JUSTIFY CENTER");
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
