//! The typed `DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] <text>` line:
//! admission, grammar and the plain-text/leader ambiguity boundary.
//!
//! These pin only the session-side parse; the host owns whether a paper sheet
//! is active, the leader geometry and its finite/distinct checks. A parse
//! refusal is a stable `drawing.note_*` code; an accepted line reaches the
//! host, whose own refusal (`drawing.no_sheet` in a blank session) is a
//! different code.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::drawing_arguments::parse_drawnote_argument;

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
        ] {
            assert!(
                !error.contains(code),
                "a valid DRAWNOTE form was refused with {code}: {error}"
            );
        }
    }
}

#[test]
fn drawnote_is_an_admitted_work_command_with_a_plain_text_form() {
    assert_eq!(normalize_command("DRAWNOTE"), Some(CommandId::DrawNote));
    assert_eq!(normalize_command("drawnote"), Some(CommandId::DrawNote));
    assert!(CommandId::DrawNote.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"DRAWNOTE"));
    assert_eq!(
        typed_command_argument("DRAWNOTE 35 200 ROUGH MACHINED FINISH"),
        Some(("DRAWNOTE", "35 200 ROUGH MACHINED FINISH"))
    );

    let session = blank_session();
    for argument in [
        "35 200 ROUGH MACHINED FINISH",
        "35 200 TWO  SPACES",
        "35 200 LEADERED NOTE",
        "35 200 LEADERSHIP NOTE",
    ] {
        assert_parsed(session.drawnote_argument(argument, &format!("DRAWNOTE {argument}")));
    }
}

#[test]
fn drawnote_leader_form_reads_two_finite_targets_then_the_text() {
    let session = blank_session();
    for argument in [
        "35 200 LEADER 80 220 SEE DETAIL",
        "35 200 leader 80 220 SEE DETAIL",
        "35 200 Leader 80.5 -220 SEE DETAIL",
        "35 200 LEADER 80 220 TWO  SPACES",
    ] {
        assert_parsed(session.drawnote_argument(argument, &format!("DRAWNOTE {argument}")));
    }
}

#[test]
fn drawnote_parse_refusals_keep_their_stable_codes_and_show_the_new_syntax() {
    let session = blank_session();
    for (argument, code) in [
        ("", "drawing.note_argument"),
        ("35", "drawing.note_argument"),
        ("x 200 NOTE", "drawing.note_position"),
        ("35 NaN NOTE", "drawing.note_position"),
        ("35 inf NOTE", "drawing.note_position"),
        ("35 200", "drawing.note_empty"),
        ("35 200 LEADER", "drawing.note_argument"),
        ("35 200 LEADER 80", "drawing.note_argument"),
        ("35 200 LEADER x 220 SEE", "drawing.note_argument"),
        ("35 200 LEADER 80 NaN SEE", "drawing.note_argument"),
        ("35 200 LEADER 80 220", "drawing.note_empty"),
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument:?}: {error}");
    }
    for argument in ["35", "35 200 LEADER 80"] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains(
                "DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] <text>"
            ),
            "the note_argument message names the new syntax: {error}"
        );
    }
    for argument in ["35 200 LEADER x 220 SEE", "35 200 LEADER 80 NaN SEE"] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("DRAWNOTE LEADER takes finite <tx> <ty>"),
            "the leader parse refusal names the leader grammar: {error}"
        );
    }
}

#[test]
fn drawnote_text_starting_with_leader_enters_the_leader_form() {
    let session = blank_session();
    // A plain note whose first word is `LEADER` is no longer plain text: the
    // following tokens must be two finite target numbers, and the rest is the
    // note text. This pins the documented ambiguity boundary.
    let error = session
        .drawnote_argument(
            "35 200 LEADER NOTES NOW",
            "DRAWNOTE 35 200 LEADER NOTES NOW",
        )
        .expect_err("the leader form is entered");
    assert!(error.contains("drawing.note_argument"), "{error}");
    let error = session
        .drawnote_argument("35 200 LEADER 80 220", "DRAWNOTE 35 200 LEADER 80 220")
        .expect_err("the leader form needs text");
    assert!(error.contains("drawing.note_empty"), "{error}");
    // The two numbers become the target and the remaining word is the text.
    assert_parsed(session.drawnote_argument(
        "35 200 LEADER 80 220 NOTES",
        "DRAWNOTE 35 200 LEADER 80 220 NOTES",
    ));
}

#[test]
fn drawnote_parses_a_leading_border_into_the_payload_flag() {
    use cad_app::DrawNoteInput;
    let plain = parse_drawnote_argument("35 200 NOTE", "DRAWNOTE 35 200 NOTE").expect("plain");
    assert_eq!(
        plain,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "NOTE".into(),
            border: false,
            height: None,
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let bordered = parse_drawnote_argument("BORDER 35 200 NOTE", "DRAWNOTE BORDER 35 200 NOTE")
        .expect("border");
    assert_eq!(
        bordered,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "NOTE".into(),
            border: true,
            height: None,
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let lower = parse_drawnote_argument(
        "border 35.5 -200 TWO  SPACES",
        "DRAWNOTE border 35.5 -200 TWO  SPACES",
    )
    .expect("lower border");
    assert_eq!(
        lower,
        DrawNoteInput {
            x: 35.5,
            y: -200.0,
            leader: None,
            text: "TWO SPACES".into(),
            border: true,
            height: None,
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let leader = parse_drawnote_argument(
        "BORDER 35 200 LEADER 80 220 SEE DETAIL",
        "DRAWNOTE BORDER 35 200 LEADER 80 220 SEE DETAIL",
    )
    .expect("border leader");
    assert_eq!(
        leader,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: Some([80.0, 220.0]),
            text: "SEE DETAIL".into(),
            border: true,
            height: None,
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let text_border = parse_drawnote_argument("35 200 BORDER", "DRAWNOTE 35 200 BORDER")
        .expect("BORDER after the coordinates is text");
    assert_eq!(
        text_border,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "BORDER".into(),
            border: false,
            height: None,
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
}

#[test]
fn drawnote_border_form_keeps_the_plain_grammar_after_the_keyword() {
    let session = blank_session();
    for argument in [
        "BORDER 35 200 NOTE",
        "border 35 200 NOTE",
        "Border 35 200 LEADER 80 220 SEE DETAIL",
        "BORDER 35 200 TWO  SPACES",
        "35 200 BORDER",
    ] {
        assert_parsed(session.drawnote_argument(argument, &format!("DRAWNOTE {argument}")));
    }
    for (argument, code) in [
        ("BORDER", "drawing.note_argument"),
        ("BORDER 35", "drawing.note_argument"),
        ("BORDER x 200 NOTE", "drawing.note_position"),
        ("BORDER 35 200", "drawing.note_empty"),
        ("BORDER 35 200 LEADER", "drawing.note_argument"),
        ("BORDER 35 200 LEADER 80", "drawing.note_argument"),
        ("BORDER 35 200 LEADER x 220 SEE", "drawing.note_argument"),
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument:?}: {error}");
    }
    let error = session
        .drawnote_argument("BORDER 35", "DRAWNOTE BORDER 35")
        .expect_err("refused");
    assert!(
        error.contains(
            "DRAWNOTE takes [BORDER] <x> <y> [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] <text>"
        ),
        "{error}"
    );
}

#[test]
fn drawnote_height_form_reads_one_positive_height_before_the_text() {
    use cad_app::DrawNoteInput;
    let plain = parse_drawnote_argument(
        "35 200 HEIGHT 5 SEE DETAIL",
        "DRAWNOTE 35 200 HEIGHT 5 SEE DETAIL",
    )
    .expect("height");
    assert_eq!(
        plain,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "SEE DETAIL".into(),
            border: false,
            height: Some(5.0),
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let lower = parse_drawnote_argument(
        "35 200 height 5.5 TWO  SPACES",
        "DRAWNOTE 35 200 height 5.5 TWO  SPACES",
    )
    .expect("lower height");
    assert_eq!(
        lower,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "TWO SPACES".into(),
            border: false,
            height: Some(5.5),
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let leader = parse_drawnote_argument(
        "35 200 LEADER 80 220 HEIGHT 5 SEE DETAIL",
        "DRAWNOTE 35 200 LEADER 80 220 HEIGHT 5 SEE DETAIL",
    )
    .expect("leader height");
    assert_eq!(
        leader,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: Some([80.0, 220.0]),
            text: "SEE DETAIL".into(),
            border: false,
            height: Some(5.0),
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let bordered = parse_drawnote_argument(
        "BORDER 35 200 LEADER 80 220 HEIGHT 5 SEE DETAIL",
        "DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 SEE DETAIL",
    )
    .expect("border leader height");
    assert_eq!(
        bordered,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: Some([80.0, 220.0]),
            text: "SEE DETAIL".into(),
            border: true,
            height: Some(5.0),
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let text_height =
        parse_drawnote_argument("35 200 NOTE HEIGHT 5", "DRAWNOTE 35 200 NOTE HEIGHT 5")
            .expect("HEIGHT after the text stays text");
    assert_eq!(
        text_height,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "NOTE HEIGHT 5".into(),
            border: false,
            height: None,
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
}

#[test]
fn drawnote_height_refusals_keep_the_height_code_and_do_not_fall_back_to_text() {
    let session = blank_session();
    for argument in [
        "35 200 HEIGHT",
        "35 200 HEIGHT abc",
        "35 200 HEIGHT 0",
        "35 200 HEIGHT -1",
        "35 200 HEIGHT 1000.1",
        "35 200 HEIGHT NaN",
        "35 200 HEIGHT inf",
        "35 200 LEADER 80 220 HEIGHT",
        "35 200 LEADER 80 220 HEIGHT abc",
        "BORDER 35 200 HEIGHT 0 SEE DETAIL",
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_height"),
            "{argument:?}: {error}"
        );
    }
    for argument in [
        "35 200 HEIGHT 5",
        "35 200 LEADER 80 220 HEIGHT 5",
        "BORDER 35 200 HEIGHT 5",
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_empty"),
            "{argument:?}: {error}"
        );
    }
    for argument in [
        "35 200 HEIGHT 5 SEE DETAIL",
        "35 200 height 5.5 SEE DETAIL",
        "35 200 LEADER 80 220 HEIGHT 5 SEE DETAIL",
        "BORDER 35 200 LEADER 80 220 HEIGHT 5 SEE DETAIL",
        "BORDER 35 200 HEIGHT 1000 SEE DETAIL",
        "35 200 NOTE HEIGHT 5",
    ] {
        assert_parsed(session.drawnote_argument(argument, &format!("DRAWNOTE {argument}")));
    }
}

#[test]
fn drawnote_angle_form_reads_one_finite_angle_before_the_text() {
    use cad_app::DrawNoteInput;
    let plain = parse_drawnote_argument(
        "35 200 ANGLE 30 ROTATED",
        "DRAWNOTE 35 200 ANGLE 30 ROTATED",
    )
    .expect("angle");
    assert_eq!(
        plain,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "ROTATED".into(),
            border: false,
            height: None,
            angle: Some(30.0),
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let height = parse_drawnote_argument(
        "35 200 HEIGHT 5 angle -45 ROTATED",
        "DRAWNOTE 35 200 HEIGHT 5 angle -45 ROTATED",
    )
    .expect("height angle");
    assert_eq!(
        height,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "ROTATED".into(),
            border: false,
            height: Some(5.0),
            angle: Some(-45.0),
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let leader = parse_drawnote_argument(
        "35 200 LEADER 80 220 ANGLE 1e2 NOTE",
        "DRAWNOTE 35 200 LEADER 80 220 ANGLE 1e2 NOTE",
    )
    .expect("leader angle");
    assert_eq!(leader.leader, Some([80.0, 220.0]));
    assert_eq!(leader.angle, Some(100.0));
    assert_eq!(leader.text, "NOTE");
    let bordered = parse_drawnote_argument(
        "BORDER 35 200 HEIGHT 5 ANGLE 0 ROTATED",
        "DRAWNOTE BORDER 35 200 HEIGHT 5 ANGLE 0 ROTATED",
    )
    .expect("border height zero angle");
    assert_eq!(
        bordered,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "ROTATED".into(),
            border: true,
            height: Some(5.0),
            angle: Some(0.0),
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let after_text =
        parse_drawnote_argument("35 200 NOTE ANGLE 30", "DRAWNOTE 35 200 NOTE ANGLE 30")
            .expect("ANGLE after the text stays text");
    assert_eq!(after_text.angle, None);
    assert_eq!(after_text.text, "NOTE ANGLE 30");
}

#[test]
fn drawnote_angle_forms_reach_the_host_and_bad_angles_keep_the_angle_code() {
    let session = blank_session();
    for argument in [
        "35 200 ANGLE 30 ROTATED",
        "35 200 angle 30 ROTATED",
        "35 200 HEIGHT 5 ANGLE -45 ROTATED",
        "35 200 HEIGHT 5 angle 0 ROTATED",
        "35 200 HEIGHT 5 ANGLE 1e2 ROTATED",
        "35 200 ANGLE 0 ROTATED",
        "BORDER 35 200 ANGLE 90 ROTATED",
        "35 200 LEADER 80 220 ANGLE 30 NOTE",
        "BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE 30 NOTE",
    ] {
        assert_parsed(session.drawnote_argument(argument, &format!("DRAWNOTE {argument}")));
    }
    for argument in [
        "35 200 HEIGHT 5 ANGLE 30",
        "35 200 ANGLE 30",
        "BORDER 35 200 ANGLE 30",
        "35 200 LEADER 80 220 ANGLE 30",
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_empty"),
            "{argument:?}: {error}"
        );
    }
    for argument in [
        "35 200 ANGLE",
        "35 200 ANGLE abc",
        "35 200 ANGLE NaN",
        "35 200 ANGLE inf",
        "35 200 ANGLE -inf",
        "35 200 ANGLE 1e999",
        "35 200 ANGLE NOTE",
        "35 200 HEIGHT 5 ANGLE",
        "35 200 HEIGHT 5 ANGLE abc",
        "BORDER 35 200 ANGLE",
        "35 200 LEADER 80 220 ANGLE",
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_angle"),
            "{argument:?}: {error}"
        );
    }
    for argument in [
        "35 200 ANGLE",
        "35 200 HEIGHT 5 ANGLE",
        "BORDER 35 200 HEIGHT 5 ANGLE",
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("DRAWNOTE ANGLE must be a finite number of degrees"),
            "{argument:?}: {error}"
        );
    }
}

#[test]
fn drawnote_height_and_angle_keywords_work_in_either_order() {
    use cad_app::DrawNoteInput;
    let fixed = parse_drawnote_argument(
        "35 200 HEIGHT 5 ANGLE 30 SEE DETAIL",
        "DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 SEE DETAIL",
    )
    .expect("canonical order");
    let reversed = parse_drawnote_argument(
        "35 200 ANGLE 30 HEIGHT 5 SEE DETAIL",
        "DRAWNOTE 35 200 ANGLE 30 HEIGHT 5 SEE DETAIL",
    )
    .expect("reversed order");
    assert_eq!(
        reversed,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "SEE DETAIL".into(),
            border: false,
            height: Some(5.0),
            angle: Some(30.0),
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    assert_eq!(fixed, reversed, "keyword order does not change the payload");
    let negative = parse_drawnote_argument(
        "35 200 ANGLE -45 HEIGHT 7.5 NOTE",
        "DRAWNOTE 35 200 ANGLE -45 HEIGHT 7.5 NOTE",
    )
    .expect("negative angle first");
    assert_eq!(negative.angle, Some(-45.0));
    assert_eq!(negative.height, Some(7.5));
    assert_eq!(negative.text, "NOTE");
    let bordered = parse_drawnote_argument(
        "BORDER 35 200 LEADER 80 220 ANGLE 1e2 HEIGHT 5 NOTE",
        "DRAWNOTE BORDER 35 200 LEADER 80 220 ANGLE 1e2 HEIGHT 5 NOTE",
    )
    .expect("border leader angle height");
    assert_eq!(
        bordered,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: Some([80.0, 220.0]),
            text: "NOTE".into(),
            border: true,
            height: Some(5.0),
            angle: Some(100.0),
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let angle_only =
        parse_drawnote_argument("35 200 ANGLE 30 NOTE", "DRAWNOTE 35 200 ANGLE 30 NOTE")
            .expect("angle without height");
    assert_eq!(angle_only.height, None);
    assert_eq!(angle_only.angle, Some(30.0));
    assert_eq!(angle_only.text, "NOTE");
    for (lower, upper) in [
        (
            "35 200 angle 30 height 5 NOTE",
            "35 200 ANGLE 30 HEIGHT 5 NOTE",
        ),
        (
            "35 200 Height 5 Angle 30 NOTE",
            "35 200 HEIGHT 5 ANGLE 30 NOTE",
        ),
    ] {
        assert_eq!(
            parse_drawnote_argument(lower, &format!("DRAWNOTE {lower}")).expect("mixed case"),
            parse_drawnote_argument(upper, &format!("DRAWNOTE {upper}")).expect("upper case"),
            "{lower:?} matches its upper-case form"
        );
    }
    let text_keywords = parse_drawnote_argument(
        "35 200 NOTE HEIGHT 5 ANGLE 30",
        "DRAWNOTE 35 200 NOTE HEIGHT 5 ANGLE 30",
    )
    .expect("keywords after the text stay text");
    assert_eq!(text_keywords.height, None);
    assert_eq!(text_keywords.angle, None);
    assert_eq!(text_keywords.text, "NOTE HEIGHT 5 ANGLE 30");
    let after_angle = parse_drawnote_argument(
        "35 200 ANGLE 30 NOTE HEIGHT 5",
        "DRAWNOTE 35 200 ANGLE 30 NOTE HEIGHT 5",
    )
    .expect("a keyword after the first text word stays text");
    assert_eq!(after_angle.height, None);
    assert_eq!(after_angle.angle, Some(30.0));
    assert_eq!(after_angle.text, "NOTE HEIGHT 5");
}

#[test]
fn drawnote_repeated_height_or_angle_keywords_are_refused() {
    let session = blank_session();
    for argument in [
        "35 200 HEIGHT 5 HEIGHT 6 NOTE",
        "35 200 ANGLE 30 ANGLE 40 NOTE",
        "35 200 ANGLE 30 HEIGHT 5 ANGLE 40 NOTE",
        "35 200 HEIGHT 5 ANGLE 30 HEIGHT 7 NOTE",
        "35 200 height 5 HEIGHT 6 NOTE",
        "BORDER 35 200 LEADER 80 220 ANGLE 0 ANGLE 1 NOTE",
    ] {
        let text = format!("DRAWNOTE {argument}");
        let error = session
            .drawnote_argument(argument, &text)
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_argument"),
            "{argument:?}: {error}"
        );
        assert!(
            error.contains("DRAWNOTE accepts HEIGHT and ANGLE at most once each"),
            "{argument:?}: {error}"
        );
        assert!(error.contains(&text), "{argument:?}: {error}");
    }
    // The first occurrence reports its own value error before any duplicate
    // check can run: `HEIGHT HEIGHT` is a missing height value.
    for (argument, code) in [
        ("35 200 HEIGHT HEIGHT NOTE", "drawing.note_height"),
        ("35 200 ANGLE ANGLE NOTE", "drawing.note_angle"),
        ("35 200 ANGLE 30 HEIGHT", "drawing.note_height"),
        ("35 200 HEIGHT 5 ANGLE", "drawing.note_angle"),
        ("35 200 ANGLE 30 HEIGHT 0 NOTE", "drawing.note_height"),
        ("35 200 HEIGHT 5 ANGLE abc NOTE", "drawing.note_angle"),
        ("35 200 ANGLE 30 HEIGHT 1000.1 NOTE", "drawing.note_height"),
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument:?}: {error}");
    }
    for argument in [
        "35 200 ANGLE 30 HEIGHT 5",
        "BORDER 35 200 LEADER 80 220 ANGLE 30 HEIGHT 5",
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_empty"),
            "{argument:?}: {error}"
        );
    }
    for argument in [
        "35 200 ANGLE 30 HEIGHT 5 SEE DETAIL",
        "35 200 ANGLE 30 HEIGHT 5 NOTE",
        "35 200 ANGLE 30 HEIGHT 5 NOTE HEIGHT 6",
        "35 200 Height 5 Angle 30 SEE DETAIL",
    ] {
        assert_parsed(session.drawnote_argument(argument, &format!("DRAWNOTE {argument}")));
    }
}

#[test]
fn drawnote_text_marker_keeps_keyword_leading_notes_literal() {
    use cad_app::DrawNoteInput;
    let height_text =
        parse_drawnote_argument("35 200 TEXT HEIGHT 5", "DRAWNOTE 35 200 TEXT HEIGHT 5")
            .expect("TEXT makes HEIGHT literal");
    assert_eq!(
        height_text,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "HEIGHT 5".into(),
            border: false,
            height: None,
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let keyword_text = parse_drawnote_argument(
        "35 200 HEIGHT 5 ANGLE 30 TEXT ANGLE 2 NOTE",
        "DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 TEXT ANGLE 2 NOTE",
    )
    .expect("keywords then TEXT");
    assert_eq!(
        keyword_text,
        DrawNoteInput {
            x: 35.0,
            y: 200.0,
            leader: None,
            text: "ANGLE 2 NOTE".into(),
            border: false,
            height: Some(5.0),
            angle: Some(30.0),
            justify: None,
            padding: None,
            border_shape: None,
        }
    );
    let lower = parse_drawnote_argument("35 200 text HEIGHT 5", "DRAWNOTE 35 200 text HEIGHT 5")
        .expect("lower-case text stays legacy text");
    assert_eq!(lower.text, "text HEIGHT 5");
    assert_eq!(lower.height, None);
    assert_eq!(lower.angle, None);
    let doubled = parse_drawnote_argument("35 200 TEXT TEXT foo", "DRAWNOTE 35 200 TEXT TEXT foo")
        .expect("TEXT text");
    assert_eq!(doubled.text, "TEXT foo");
    let only_word = parse_drawnote_argument(
        "35 200 HEIGHT 5 TEXT TEXT",
        "DRAWNOTE 35 200 HEIGHT 5 TEXT TEXT",
    )
    .expect("single TEXT word");
    assert_eq!(only_word.text, "TEXT");
    assert_eq!(only_word.height, Some(5.0));
    let inner = parse_drawnote_argument(
        "35 200 TEXT NOTE TEXT HEIGHT 5",
        "DRAWNOTE 35 200 TEXT NOTE TEXT HEIGHT 5",
    )
    .expect("TEXT inside the text is literal");
    assert_eq!(inner.text, "NOTE TEXT HEIGHT 5");
    assert_eq!(inner.height, None);
    let bordered = parse_drawnote_argument(
        "BORDER 35 200 LEADER 80 220 TEXT HEIGHT 5",
        "DRAWNOTE BORDER 35 200 LEADER 80 220 TEXT HEIGHT 5",
    )
    .expect("border leader TEXT");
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
            padding: None,
            border_shape: None,
        }
    );
    let session = blank_session();
    for argument in [
        "35 200 TEXT HEIGHT 5",
        "35 200 HEIGHT 5 ANGLE 30 TEXT ANGLE 2 NOTE",
        "35 200 TEXT TEXT foo",
        "35 200 text HEIGHT 5",
        "BORDER 35 200 LEADER 80 220 TEXT HEIGHT 5",
    ] {
        assert_parsed(session.drawnote_argument(argument, &format!("DRAWNOTE {argument}")));
    }
}

#[test]
fn drawnote_text_marker_without_text_is_empty_and_legacy_forms_stay_unchanged() {
    let session = blank_session();
    for argument in [
        "35 200 TEXT",
        "35 200 HEIGHT 5 TEXT",
        "35 200 ANGLE 30 TEXT",
        "BORDER 35 200 LEADER 80 220 TEXT",
        "35 200 HEIGHT 5 ANGLE 30 TEXT",
    ] {
        let error = session
            .drawnote_argument(argument, &format!("DRAWNOTE {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("drawing.note_empty"),
            "{argument:?}: {error}"
        );
    }
    // Without the marker, the old keyword form and its ambiguity boundary are
    // unchanged: `HEIGHT 5` is still a height with no text, not literal text.
    let error = session
        .drawnote_argument("35 200 HEIGHT 5", "DRAWNOTE 35 200 HEIGHT 5")
        .expect_err("old keyword form");
    assert!(error.contains("drawing.note_empty"), "{error}");
    let error = session
        .drawnote_argument("35 200 ANGLE 30", "DRAWNOTE 35 200 ANGLE 30")
        .expect_err("old angle form");
    assert!(error.contains("drawing.note_empty"), "{error}");
    let legacy = parse_drawnote_argument("35 200 NOTE HEIGHT 5", "DRAWNOTE 35 200 NOTE HEIGHT 5")
        .expect("keywords after the text stay text");
    assert_eq!(legacy.text, "NOTE HEIGHT 5");
    assert_eq!(legacy.height, None);
    assert_eq!(legacy.angle, None);
}
