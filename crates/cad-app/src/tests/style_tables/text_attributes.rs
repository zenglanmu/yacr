//! Contract tests for the text-style extra fields written by `STYLE SET`.
//!
//! One command writes the row and its extra fields in **one revision** and
//! **one** undo step; a refused value writes nothing at all. The last test is the
//! one that matters most: a field the row already carries must be an authoritative
//! no-op, not a revision bump with an identical row.

use super::*;
use cad_db::StyleAttributes;

fn attributes_of(app: &Application, name: &str) -> StyleAttributes {
    let id = drawing(app).style_by_name(name).expect("style row").id;
    drawing(app).style_attributes(id)
}

fn set(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    pairs: &[(&str, &str)],
) -> CadResult<CommandOutcome> {
    style_command(
        app,
        session,
        StyleTableOp::Modify {
            name: name.into(),
            assignments: pairs
                .iter()
                .map(|(field, value)| ((*field).to_string(), (*value).to_string()))
                .collect(),
        },
    )
}

#[test]
pub(crate) fn style_set_writes_every_extra_field_in_one_revision_and_undo_step() {
    let (mut app, mut session) = style_app();
    let start = revision(&app);
    let depth = undo_depth(&app);

    // One command, one transaction: the font tokens, the size, the effects and
    // the annotative pair land together.
    set(
        &mut app,
        &mut session,
        "Note",
        &[
            ("FONTNAME", "romans.shx"),
            ("FONTSTYLE", "Bold"),
            ("BIGFONT", "bigfont.shx"),
            ("HEIGHT", "2.5"),
            ("WIDTHFACTOR", "0.8"),
            ("OBLIQUE", "15"),
            ("UPSIDEDOWN", "ON"),
            ("BACKWARDS", "1"),
            ("VERTICAL", "yes"),
            ("ANNOTATIVE", "TRUE"),
            ("MATCHORIENTATION", "ON"),
        ],
    )
    .expect("STYLE SET writes the extra fields");

    let written = attributes_of(&app, "Note");
    assert_eq!(written.font_name.as_deref(), Some("romans.shx"));
    assert_eq!(written.font_style.as_deref(), Some("Bold"));
    assert_eq!(written.big_font.as_deref(), Some("bigfont.shx"));
    assert!(written.uses_big_font(), "Use Big Font follows the token");
    assert_eq!(written.height, 2.5);
    assert_eq!(written.fixed_height(), Some(2.5));
    assert_eq!(written.width_factor, 0.8);
    assert_eq!(written.oblique_angle, 15.0);
    assert!(written.backwards);
    assert!(written.upside_down);
    assert!(written.vertical);
    assert!(written.annotative);
    assert!(written.match_orientation);
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");

    // Undo restores the previous (default) field state, and redo re-applies it.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        attributes_of(&app, "Note"),
        StyleAttributes::default(),
        "undo restores the pre-command fields"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(
        attributes_of(&app, "Note").height,
        2.5,
        "redo re-applies the same fields"
    );
    assert_eq!(
        attributes_of(&app, "Note").font_name.as_deref(),
        Some("romans.shx")
    );
}

#[test]
pub(crate) fn a_refused_value_names_the_reason_and_writes_nothing() {
    let cases: Vec<(&str, &str, &str)> = vec![
        ("HEIGHT", "-1", "style.height_range"),
        ("HEIGHT", "abc", "style.height_invalid"),
        ("WIDTHFACTOR", "0", "style.width_factor_range"),
        ("WIDTHFACTOR", "101", "style.width_factor_range"),
        ("OBLIQUE", "90", "style.oblique_range"),
        ("FONTNAME", "fonts/arial.ttf", "style.font_invalid"),
        ("BIGFONT", "big.shx", "style.big_font_requires_font"),
        (
            "MATCHORIENTATION",
            "ON",
            "style.match_orientation_requires_annotative",
        ),
        ("ANNOTATIVE", "maybe", "style.flag_invalid"),
        ("NOPE", "1", "style.unknown_field"),
    ];
    let (mut app, mut session) = style_app();
    let start = revision(&app);
    let depth = undo_depth(&app);
    for (field, value, code) in cases {
        let error = set(&mut app, &mut session, "Note", &[(field, value)])
            .expect_err("the value must be refused");
        assert!(
            format!("{error}").contains(code),
            "{field}={value} should refuse with {code}, got {error}"
        );
    }
    assert_eq!(revision(&app), start, "a refusal bumps no revision");
    assert_eq!(undo_depth(&app), depth, "a refusal records no undo step");
    assert_eq!(
        attributes_of(&app, "Note"),
        StyleAttributes::default(),
        "a refusal leaves the stored fields alone"
    );
}

#[test]
pub(crate) fn use_big_font_toggles_the_stored_big_font_and_needs_one_to_turn_on() {
    let (mut app, mut session) = style_app();
    // Turning the checkbox on without a big-font token is refused, not guessed.
    let error = set(&mut app, &mut session, "Note", &[("USE_BIG_FONT", "ON")])
        .expect_err("no big font to enable");
    assert!(
        format!("{error}").contains("style.big_font_missing"),
        "{error}"
    );
    set(
        &mut app,
        &mut session,
        "Note",
        &[("FONTNAME", "romans.shx"), ("BIGFONT", "bigfont.shx")],
    )
    .expect("a big font with a primary font");
    assert!(attributes_of(&app, "Note").uses_big_font());

    // The token is the checkbox: switching it off clears the stored big font.
    set(&mut app, &mut session, "Note", &[("USE_BIG_FONT", "OFF")]).expect("turn the big font off");
    let written = attributes_of(&app, "Note");
    assert!(!written.uses_big_font());
    assert_eq!(written.big_font, None);
    assert_eq!(
        written.font_name.as_deref(),
        Some("romans.shx"),
        "the primary font survives"
    );
}

#[test]
pub(crate) fn restating_the_stored_value_is_a_no_op() {
    let (mut app, mut session) = style_app();
    set(&mut app, &mut session, "Note", &[("HEIGHT", "2.5")]).expect("first write");
    let after_first = revision(&app);
    let depth = undo_depth(&app);
    let outcome = set(&mut app, &mut session, "Note", &[("HEIGHT", "2.5")])
        .expect("re-stating the stored value succeeds");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| d.code == "style.unchanged"),
        "the command reports the no-op by name: {:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app), after_first, "no revision for a no-op");
    assert_eq!(undo_depth(&app), depth, "no undo step for a no-op");
}

#[test]
pub(crate) fn style_new_from_a_base_copies_the_extra_fields() {
    let (mut app, mut session) = style_app();
    set(
        &mut app,
        &mut session,
        "Note",
        &[
            ("FONTNAME", "romans.shx"),
            ("HEIGHT", "3"),
            ("OBLIQUE", "10"),
        ],
    )
    .expect("seed the base row");

    style_command(
        &mut app,
        &mut session,
        StyleTableOp::Create {
            name: "Header".into(),
            from: Some("Note".into()),
        },
    )
    .expect("STYLE NEW Header Note");
    let copied = attributes_of(&app, "Header");
    assert_eq!(copied.font_name.as_deref(), Some("romans.shx"));
    assert_eq!(copied.height, 3.0);
    assert_eq!(copied.oblique_angle, 10.0);
    // The copy is independent: editing the base leaves it alone.
    set(&mut app, &mut session, "Note", &[("HEIGHT", "1")]).expect("edit the base");
    assert_eq!(attributes_of(&app, "Header").height, 3.0);
}

#[test]
pub(crate) fn the_resource_key_fields_keep_their_meaning_beside_the_new_ones() {
    // `FONT`/`KEYS` are the logical resource keys; they must not be captured by
    // the new `FONTNAME` field, and one command may write both.
    let (mut app, mut session) = style_app();
    set(
        &mut app,
        &mut session,
        "Note",
        &[("KEYS", "a.ttf,b.ttf"), ("FONTNAME", "romans.shx")],
    )
    .expect("keys and a font name in one command");
    let row = drawing(&app).style_by_name("Note").expect("row").clone();
    assert_eq!(
        row.resource_keys,
        vec!["a.ttf".to_string(), "b.ttf".to_string()]
    );
    assert_eq!(
        attributes_of(&app, "Note").font_name.as_deref(),
        Some("romans.shx")
    );
}

#[test]
pub(crate) fn deleting_a_style_drops_its_extra_fields_and_undo_restores_them() {
    let (mut app, mut session) = style_app();
    set(&mut app, &mut session, "Note", &[("HEIGHT", "4")]).expect("seed the base row");
    style_command(
        &mut app,
        &mut session,
        StyleTableOp::Create {
            name: "Extra".into(),
            from: Some("Note".into()),
        },
    )
    .expect("STYLE NEW Extra Note");
    assert_eq!(
        attributes_of(&app, "Extra").height,
        4.0,
        "the new row copies the base fields"
    );

    style_command(
        &mut app,
        &mut session,
        StyleTableOp::Delete {
            name: "Extra".into(),
        },
    )
    .expect("an unused style is deletable");
    assert!(drawing(&app).style_by_name("Extra").is_none());
    assert_eq!(
        attributes_of(&app, "Note").height,
        4.0,
        "an unrelated delete keeps the other row's fields"
    );

    // One undo step restores the row and its fields together.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        attributes_of(&app, "Extra").height,
        4.0,
        "undo restores the deleted row's fields"
    );
}
