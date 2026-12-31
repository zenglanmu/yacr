//! Unit contracts for the shared GDT-font parsing and vector glyphs.

use super::*;

#[test]
fn gdt_symbol_table_matches_acadrust_0_7_codes() {
    for (code, symbol) in [
        ('a', GdtSymbol::Angularity),
        ('b', GdtSymbol::Perpendicularity),
        ('c', GdtSymbol::Flatness),
        ('d', GdtSymbol::SurfaceProfile),
        ('e', GdtSymbol::Circularity),
        ('f', GdtSymbol::Parallelism),
        ('g', GdtSymbol::Cylindricity),
        ('h', GdtSymbol::CircularRunout),
        ('i', GdtSymbol::Symmetry),
        ('j', GdtSymbol::Position),
        ('k', GdtSymbol::LineProfile),
        ('l', GdtSymbol::Lmc),
        ('m', GdtSymbol::Mmc),
        ('n', GdtSymbol::Diameter),
        ('p', GdtSymbol::ProjectedToleranceZone),
        ('r', GdtSymbol::Concentricity),
        ('s', GdtSymbol::Rfs),
        ('t', GdtSymbol::TotalRunout),
        ('u', GdtSymbol::Straightness),
    ] {
        assert_eq!(GdtSymbol::from_code(code), Some(symbol), "code {code}");
    }
    for code in ['o', 'q', 'v', 'w', 'x', 'y', 'z', 'A', '0', ' '] {
        assert_eq!(GdtSymbol::from_code(code), None, "code {code}");
    }
}

#[test]
fn parser_maps_grouped_and_bare_font_switches_and_preserves_escapes() {
    let grouped = parse_gdt_cell("{\\Fgdt;j}0.05");
    assert_eq!(
        grouped.tokens,
        vec![
            GdtToken::Symbol(GdtSymbol::Position),
            GdtToken::Text("0.05".into()),
        ]
    );
    assert_eq!(grouped.width, 5);
    assert!(grouped.has_gdt);
    assert!(grouped.unknown.is_empty());

    let bare = parse_gdt_cell("\\Fgdt;ab");
    assert_eq!(
        bare.tokens,
        vec![
            GdtToken::Symbol(GdtSymbol::Angularity),
            GdtToken::Symbol(GdtSymbol::Perpendicularity),
        ]
    );

    let escaped = parse_gdt_cell("{\\\\Fgdt;q}");
    assert!(!escaped.has_gdt);
    assert_eq!(escaped.tokens, vec![GdtToken::Text("{\\\\Fgdt;q}".into())]);

    let mixed = parse_gdt_cell("{\\Fgdt;j}45%%d");
    assert_eq!(
        mixed.tokens,
        vec![
            GdtToken::Symbol(GdtSymbol::Position),
            GdtToken::Text("45%%d".into()),
        ]
    );
    assert_eq!(mixed.width, 1 + 3);
}

#[test]
fn parser_records_an_unknown_gdt_character_by_name_and_keeps_it() {
    let parsed = parse_gdt_cell("{\\Fgdt;q}");
    assert!(parsed.has_gdt);
    assert_eq!(parsed.unknown, vec![UnknownGdtChar { ch: 'q' }]);
    // The unknown character stays a drawn text run, never silently dropped.
    assert_eq!(parsed.tokens, vec![GdtToken::Text("q".into())]);
    assert_eq!(parsed.width, 1);
    let message = parsed.first_unknown().expect("unknown recorded").message();
    assert!(message.contains("tolerance.gdt_symbol"), "{message}");
    assert!(message.contains("'q'"), "{message}");
    assert!(message.contains("U+0071"), "{message}");
}

#[test]
fn frame_builder_draws_gdt_symbols_in_their_character_slots() {
    let height = 2.5;
    let cells = vec!["{\\Fgdt;j}0.05".to_string(), "A".to_string()];
    let parsed = parse_gdt_cells(&cells);
    let geometries = tolerance_frame_geometries_parsed(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        &cells,
        &parsed,
        height,
        StyleId(0),
        None,
    )
    .expect("the frame builds");
    let advance = height * TOLERANCE_CHAR_WIDTH_FACTOR;
    let padding = height * 0.5;
    let row_centre = height * 1.6 * 0.5;
    // Border + divider + position glyph (circle + 2 lines) + TEXT "0.05" + TEXT "A".
    assert_eq!(geometries.len(), 1 + 1 + 3 + 2);
    let circle = geometries
        .iter()
        .find_map(|geometry| match geometry {
            SemanticGeometry::Circle { center, radius, .. } => Some((*center, *radius)),
            _ => None,
        })
        .expect("the position circle");
    assert!(
        (circle.0.x - (padding + advance * 0.5)).abs() < 1e-9,
        "{}",
        circle.0.x
    );
    assert!((circle.0.y - row_centre).abs() < 1e-9, "{}", circle.0.y);
    assert!((circle.1 - 0.26 * advance).abs() < 1e-9, "{}", circle.1);
    let label = geometries
        .iter()
        .find_map(|geometry| match geometry {
            SemanticGeometry::Text { text, position, .. } if text == "0.05" => Some(*position),
            _ => None,
        })
        .expect("the tolerance text");
    assert!((label.x - (padding + advance)).abs() < 1e-9, "{}", label.x);
    assert!((label.y - row_centre).abs() < 1e-9, "{}", label.y);
}

#[test]
fn strict_builder_refuses_unknown_gdt_character_and_plain_builder_is_unchanged() {
    let height = 2.5;
    let unknown = vec!["{\\Fgdt;q}".to_string()];
    let error = tolerance_frame_geometries_gdt(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        &unknown,
        height,
        StyleId(0),
        None,
    )
    .expect_err("q is not a gdt.shx symbol");
    assert!(error.to_string().contains("tolerance.gdt_symbol"));
    assert!(error.to_string().contains("'q'"));

    let plain = vec!["0.05".to_string(), "A".to_string()];
    let gdt = tolerance_frame_geometries_gdt(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        &plain,
        height,
        StyleId(0),
        None,
    )
    .expect("plain cells build");
    let reference = crate::tolerance_frame_geometries(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        &plain,
        height,
        StyleId(0),
        None,
    )
    .expect("the shared frame rule builds");
    assert_eq!(gdt, reference);
}
