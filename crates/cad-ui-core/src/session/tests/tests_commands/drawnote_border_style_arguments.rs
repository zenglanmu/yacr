//! `DRAWNOTE BORDER <style> x y ...`: the optional border outline style token
//! right after `BORDER`, its case-insensitive admission, the legacy
//! `BORDER 35 200 NOTE` path and the unknown-token refusal boundary.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::drawing_arguments::parse_drawnote_argument;
use cad_app::BorderShape;
use cad_domain::TextAlignH;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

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
fn drawnote_border_reads_all_six_shapes_case_insensitively() {
    use cad_app::DrawNoteInput;
    for (token, shape) in [
        ("BOX", BorderShape::Box),
        ("CIRCLE", BorderShape::Circle),
        ("TRIANGLE", BorderShape::Triangle),
        ("HEXAGON", BorderShape::Hexagon),
        ("DIAMOND", BorderShape::Diamond),
        ("PENTAGON", BorderShape::Pentagon),
    ] {
        for spelling in [token.to_string(), token.to_ascii_lowercase()] {
            let argument = format!("BORDER {spelling} 35 200 NOTE");
            let parsed = parse_drawnote_argument(&argument, &format!("DRAWNOTE {argument}"))
                .expect("border shape");
            assert_eq!(
                parsed,
                DrawNoteInput {
                    x: 35.0,
                    y: 200.0,
                    leader: None,
                    text: "NOTE".into(),
                    border: true,
                    border_shape: Some(shape),
                    height: None,
                    angle: None,
                    justify: None,
                    padding: None,
                },
                "{argument}"
            );
        }
    }
}

#[test]
fn drawnote_border_without_shape_keeps_the_legacy_box_path() {
    let plain = parse_drawnote_argument("BORDER 35 200 NOTE", "DRAWNOTE BORDER 35 200 NOTE")
        .expect("legacy border");
    assert!(plain.border);
    assert_eq!(plain.border_shape, None);
    assert_eq!(plain.x, 35.0);
    assert_eq!(plain.y, 200.0);
    assert_eq!(plain.text, "NOTE");
    let lower = parse_drawnote_argument(
        "border 35.5 -200 TWO  SPACES",
        "DRAWNOTE border 35.5 -200 TWO  SPACES",
    )
    .expect("lower border");
    assert!(lower.border);
    assert_eq!(lower.border_shape, None);
    assert_eq!(lower.text, "TWO SPACES");
    // A `BORDER` after the coordinates stays text.
    let text_border = parse_drawnote_argument("35 200 BORDER", "DRAWNOTE 35 200 BORDER")
        .expect("BORDER after the coordinates is text");
    assert!(!text_border.border);
    assert_eq!(text_border.border_shape, None);
    assert_eq!(text_border.text, "BORDER");
}

#[test]
fn drawnote_border_shape_combines_with_leader_and_keywords() {
    use cad_app::DrawNoteInput;
    let expected = DrawNoteInput {
        x: 35.0,
        y: 200.0,
        leader: Some([80.0, 220.0]),
        text: "SEE DETAIL".into(),
        border: true,
        border_shape: Some(BorderShape::Hexagon),
        height: Some(5.0),
        angle: Some(30.0),
        justify: Some(TextAlignH::Center),
        padding: Some(2.0),
    };
    for argument in [
        "BORDER HEXAGON 35 200 LEADER 80 220 HEIGHT 5 ANGLE 30 JUSTIFY CENTER PADDING 2 SEE DETAIL",
        "BORDER hexagon 35 200 LEADER 80 220 PADDING 2 JUSTIFY CENTER ANGLE 30 HEIGHT 5 SEE DETAIL",
        "border Hexagon 35 200 LEADER 80 220 JUSTIFY CENTER HEIGHT 5 PADDING 2 ANGLE 30 SEE DETAIL",
    ] {
        let parsed = parse_drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect("shape keyword order");
        assert_eq!(parsed, expected, "{argument}");
    }
    let text_after_shape = parse_drawnote_argument(
        "BORDER PENTAGON 35 200 LEADER 80 220 TEXT HEIGHT 5",
        "DRAWNOTE BORDER PENTAGON 35 200 LEADER 80 220 TEXT HEIGHT 5",
    )
    .expect("literal TEXT after a shape");
    assert_eq!(text_after_shape.text, "HEIGHT 5");
    assert_eq!(text_after_shape.border_shape, Some(BorderShape::Pentagon));
    let doubled = parse_drawnote_argument(
        "BORDER DIAMOND 35 200 TEXT TEXT foo",
        "DRAWNOTE BORDER DIAMOND 35 200 TEXT TEXT foo",
    )
    .expect("TEXT marker after a shape");
    assert_eq!(doubled.text, "TEXT foo");
    assert_eq!(doubled.border_shape, Some(BorderShape::Diamond));
}

#[test]
fn drawnote_border_unknown_tokens_keep_the_legacy_coordinate_refusal() {
    let session = blank_session();
    // A token that is neither a known shape nor a coordinate stays the first
    // coordinate: the old `drawing.note_position` refusal is unchanged.
    for argument in [
        "BORDER FOO 35 200 NOTE",
        "BORDER x 200 NOTE",
        "BORDER 35 NOTE",
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_position"),
            "{argument:?}: {error}"
        );
    }
    for (argument, code) in [
        ("BORDER", "drawing.note_argument"),
        ("BORDER 35", "drawing.note_argument"),
        ("BORDER BOX", "drawing.note_argument"),
        ("BORDER BOX 35", "drawing.note_argument"),
        ("BORDER CIRCLE 35", "drawing.note_argument"),
        ("BORDER CIRCLE 35 200", "drawing.note_empty"),
        ("BORDER HEXAGON 35 200 HEIGHT", "drawing.note_height"),
        ("BORDER HEXAGON 35 200 HEIGHT 0 NOTE", "drawing.note_height"),
        (
            "BORDER HEXAGON 35 200 PADDING -1 NOTE",
            "drawing.note_padding",
        ),
        (
            "BORDER HEXAGON 35 200 JUSTIFY MIDDLE NOTE",
            "drawing.note_justify",
        ),
        ("CIRCLE 35 200 NOTE", "drawing.note_position"),
        ("BORDER CIRCLE 35 200 LEADER 80", "drawing.note_argument"),
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument:?}: {error}");
    }
}

#[test]
fn drawnote_border_shapes_reach_the_host_and_valid_lines_parse() {
    let session = blank_session();
    for argument in [
        "BORDER BOX 35 200 NOTE",
        "BORDER CIRCLE 35 200 NOTE",
        "BORDER TRIANGLE 35 200 LEADER 80 220 NOTE",
        "BORDER HEXAGON 35 200 HEIGHT 5 ANGLE 30 TEXT SEE DETAIL",
        "BORDER DIAMOND 35 200 JUSTIFY RIGHT PADDING 2 NOTE",
        "BORDER PENTAGON 35 200 LEADER 80 220 JUSTIFY CENTER NOTE",
    ] {
        assert_parsed(session.drawnote_argument(argument, &format!("DRAWNOTE {argument}")));
    }
}
