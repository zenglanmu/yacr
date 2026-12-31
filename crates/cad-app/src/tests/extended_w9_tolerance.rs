//! `TOLERANCE` cell-grammar contracts.
//!
//! The command draws a faithful single-row frame from `|`-separated cells and
//! maps the DXF GDT-font notation (`{\Fgdt;j}` and the bare `\Fgdt;` switch) to
//! deterministic vector glyphs using the acadrust 0.7.0 `gdt_symbols` table.
//! Unknown GDT characters, `%%v` and `^J` stay named refusals, and every refusal
//! writes nothing.

use super::*;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn tolerance_payload(text: &str) -> CommandPayload {
    CommandPayload::Tolerance(Box::new(ToleranceCommand {
        origin: p3(0.0, 0.0, 0.0),
        text: text.into(),
    }))
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    text: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::Tolerance),
            tolerance_payload(text),
        ),
    )
}

fn model_entities(app: &Application) -> Vec<cad_db::DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .into_iter()
        .cloned()
        .collect()
}

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn texts(entities: &[cad_db::DbEntity]) -> Vec<&str> {
    let mut texts: Vec<&str> = entities
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    texts.sort_unstable();
    texts
}

fn text_position(entities: &[cad_db::DbEntity], wanted: &str) -> Point3 {
    entities
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } if text.as_str() == wanted => {
                Some(*position)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing TEXT {wanted:?}"))
}

fn only_circle(entities: &[cad_db::DbEntity]) -> (Point3, f64) {
    entities
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { center, radius, .. } => Some((*center, *radius)),
            _ => None,
        })
        .expect("a CIRCLE glyph primitive")
}

/// The default session text height is 2.5: padding is 1.25, the row centre is
/// y = 2.0 and one character slot is 2.5 * 0.62.
const HEIGHT: f64 = 2.5;
const PADDING: f64 = 1.25;
const ROW_CENTRE: f64 = 2.0;
const ADVANCE: f64 = HEIGHT * 0.62;

#[test]
fn tolerance_refuses_the_dxf_grammar_by_name_without_writing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    for (text, code) in [
        ("A^JB", "tolerance.multiline"),
        ("A%%vB", "tolerance.dxf_separator"),
    ] {
        let error = execute(&mut app, &mut session, text)
            .expect_err("the unsupported DXF separator grammar is refused by name");
        assert!(error.to_string().contains(code), "{text}: {error}");
        assert_eq!(revision(&app), before);
        assert_eq!(undo_depth(&app), 0);
    }
}

#[test]
fn tolerance_accepts_six_plain_cells_and_refuses_seven() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = execute(&mut app, &mut session, "A|B|C|D|E|F")
        .expect("six plain cells are the declared maximum");
    assert_eq!(
        outcome.objects.len(),
        12,
        "1 border + 5 dividers + 6 TEXT rows"
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    let after_six = revision(&app);
    let error = execute(&mut app, &mut session, "A|B|C|D|E|F|G")
        .expect_err("seven cells exceed the declared single-row frame");
    assert!(error.to_string().contains("tolerance.cells"), "{error}");
    assert_eq!(revision(&app), after_six);
    assert_eq!(undo_depth(&app), 1, "the refusal adds no undo step");
}

#[test]
fn tolerance_renders_known_gdt_symbols_as_vector_glyphs() {
    // One case per acadrust 0.7.0 gdt_symbols code, with the number of vector
    // primitives the built-in glyph emits (none of them leaves a letter TEXT).
    for (code, primitives) in [
        ('a', 1),
        ('b', 2),
        ('c', 1),
        ('d', 2),
        ('e', 1),
        ('f', 2),
        ('g', 3),
        ('h', 3),
        ('i', 3),
        ('j', 3),
        ('k', 1),
        ('l', 2),
        ('m', 2),
        ('n', 2),
        ('p', 2),
        ('r', 2),
        ('s', 3),
        ('t', 6),
        ('u', 1),
    ] {
        let (mut app, mut session) = application_with_document();
        let before = revision(&app);
        let text = format!("{{\\Fgdt;{code}}}");
        let outcome = execute(&mut app, &mut session, &text)
            .unwrap_or_else(|error| panic!("GDT code {code} is admitted: {error}"));
        assert_eq!(
            outcome.objects.len(),
            1 + primitives,
            "code {code}: 1 border + {primitives} glyph primitive(s)"
        );
        assert_eq!(revision(&app), Revision(before.0 + 1), "code {code}");
        assert_eq!(undo_depth(&app), 1, "code {code}");
        assert!(
            texts(&model_entities(&app)).is_empty(),
            "code {code}: the symbol must not leave a plain letter TEXT"
        );
    }
}

#[test]
fn tolerance_gdt_symbol_before_and_after_plain_text_keeps_order() {
    let (mut app, mut session) = application_with_document();
    let outcome = execute(&mut app, &mut session, "{\\Fgdt;j}0.05|A")
        .expect("a grouped GDT symbol plus plain text is admitted");
    assert_eq!(
        outcome.objects.len(),
        7,
        "border + divider + two TEXT runs + 3 position glyph primitives"
    );
    let entities = model_entities(&app);
    assert_eq!(texts(&entities), vec!["0.05", "A"]);
    let label = text_position(&entities, "0.05");
    assert!(approx(label.x, PADDING + ADVANCE), "{}", label.x);
    assert!(approx(label.y, ROW_CENTRE), "{}", label.y);
    let (centre, radius) = only_circle(&entities);
    assert!(approx(centre.x, PADDING + ADVANCE * 0.5), "{}", centre.x);
    assert!(approx(centre.y, ROW_CENTRE), "{}", centre.y);
    assert!(approx(radius, 0.26 * ADVANCE), "{radius}");
    assert!(
        entities.iter().any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Line { start, end }
                if approx(start.y, ROW_CENTRE) && approx(end.y, ROW_CENTRE)
        )),
        "the position symbol has a horizontal crosshair through its centre"
    );

    let (mut app, mut session) = application_with_document();
    execute(&mut app, &mut session, "0.05{\\Fgdt;j}|A").expect("text before the symbol");
    let entities = model_entities(&app);
    assert_eq!(texts(&entities), vec!["0.05", "A"]);
    let label = text_position(&entities, "0.05");
    assert!(approx(label.x, PADDING), "{}", label.x);
    let (centre, _) = only_circle(&entities);
    assert!(
        approx(centre.x, PADDING + 4.0 * ADVANCE + ADVANCE * 0.5),
        "{}",
        centre.x
    );
}

#[test]
fn tolerance_gdt_font_switch_and_nested_groups_parse() {
    // A bare `\Fgdt;` lasts to the end of its compartment.
    let (mut app, mut session) = application_with_document();
    execute(&mut app, &mut session, "\\Fgdt;jk|0.05").expect("bare GDT switch");
    let entities = model_entities(&app);
    assert_eq!(
        entities.len(),
        7,
        "border + divider + TEXT 0.05 + position (3) + line profile (1)"
    );
    assert_eq!(texts(&entities), vec!["0.05"]);
    assert!(
        entities
            .iter()
            .any(|entity| matches!(&entity.geometry, SemanticGeometry::Arc { .. })),
        "k is the line-profile arc"
    );
    assert!(
        entities
            .iter()
            .any(|entity| matches!(&entity.geometry, SemanticGeometry::Circle { .. })),
        "j is the position circle"
    );

    // Two symbol groups in one compartment.
    let (mut app, mut session) = application_with_document();
    execute(&mut app, &mut session, "{\\Fgdt;j}{\\Fgdt;b}|0.05")
        .expect("two symbol groups in one cell");
    let entities = model_entities(&app);
    assert_eq!(
        entities.len(),
        8,
        "border + divider + TEXT 0.05 + position (3) + perpendicularity (2)"
    );
    assert_eq!(texts(&entities), vec!["0.05"]);

    // A nested group keeps the plain text on both sides of the symbol.
    let (mut app, mut session) = application_with_document();
    execute(&mut app, &mut session, "{X{\\Fgdt;j}Y}|A").expect("nested group");
    let entities = model_entities(&app);
    assert_eq!(
        entities.len(),
        8,
        "border + divider + X + Y + A + position (3)"
    );
    assert_eq!(texts(&entities), vec!["A", "X", "Y"]);
    let x = text_position(&entities, "X");
    assert!(approx(x.x, PADDING), "{}", x.x);
    let y = text_position(&entities, "Y");
    assert!(approx(y.x, PADDING + 2.0 * ADVANCE), "{}", y.x);
}

#[test]
fn tolerance_gdt_escaped_notation_and_existing_codes_are_preserved() {
    // `\\` escapes the backslash: the notation is literal text, not a symbol.
    let (mut app, mut session) = application_with_document();
    let outcome = execute(&mut app, &mut session, "{\\\\Fgdt;q}|0.05")
        .expect("an escaped GDT notation is ordinary text");
    assert_eq!(
        outcome.objects.len(),
        4,
        "border + divider + two TEXT runs, no symbol primitives"
    );
    let entities = model_entities(&app);
    assert_eq!(texts(&entities), vec!["0.05", "{\\\\Fgdt;q}"]);

    // `%%d` and `\P` survive next to a symbol and inside a plain compartment.
    let (mut app, mut session) = application_with_document();
    execute(&mut app, &mut session, "{\\Fgdt;j}45%%d|A\\PB")
        .expect("special codes remain untouched");
    let entities = model_entities(&app);
    assert_eq!(
        entities.len(),
        7,
        "border + divider + two TEXT runs + 3 position glyph primitives"
    );
    assert_eq!(texts(&entities), vec!["45%%d", "A\\PB"]);
}

#[test]
fn tolerance_gdt_unknown_character_is_refused_by_name_without_writing() {
    for (text, character) in [
        ("{\\Fgdt;q}", "'q'"),
        ("\\Fgdt;x", "'x'"),
        ("{\\Fgdt;A}", "'A'"),
        ("{\\Fgdt;1}", "'1'"),
    ] {
        let (mut app, mut session) = application_with_document();
        let before = revision(&app);
        let error = execute(&mut app, &mut session, text)
            .expect_err("an unknown GDT character is a named refusal");
        let message = error.to_string();
        assert!(
            message.contains("tolerance.gdt_symbol"),
            "{text}: {message}"
        );
        assert!(message.contains(character), "{text}: {message}");
        assert_eq!(revision(&app), before, "{text}");
        assert_eq!(undo_depth(&app), 0, "{text}");
        assert!(model_entities(&app).is_empty(), "{text}");
    }
}
