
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
