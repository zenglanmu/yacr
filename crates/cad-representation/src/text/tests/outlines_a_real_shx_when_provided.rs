#![allow(unused_imports, unused_macros)]
use super::*;

/// Opt-in SHX test: run with `YACR_TEST_SHX=/path/to/txt.shx`.
#[test]
pub(crate) fn outlines_a_real_shx_when_provided() {
    let Ok(path) = std::env::var("YACR_TEST_SHX") else {
        return;
    };
    let bytes = std::fs::read(path).unwrap();
    let mut engine = FontEngine::new();
    engine
        .register("txt.shx", Arc::from(bytes.into_boxed_slice()))
        .unwrap();
    let shaped = engine
        .shape(
            "txt.shx",
            "AB",
            Point3::default(),
            10.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            None,
            1.0,
            cad_domain::TextLineSpacing::default(),
        )
        .unwrap();
    let polys = shaped.polylines;
    assert!(shaped.meshes.is_empty(), "SHX remains linework");
    assert!(!polys.is_empty(), "no SHX glyph outlines");
    let max_x = polys
        .iter()
        .flatten()
        .map(|p| p.x)
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(max_x > 0.0, "SHX advance produced no horizontal extent");
}
/// Opt-in fallback test: a missing primary font uses a registered fallback.
#[test]
pub(crate) fn missing_primary_uses_registered_fallback_when_provided() {
    let Ok(path) = std::env::var("YACR_TEST_SHX") else {
        return;
    };
    let bytes = std::fs::read(&path).unwrap();
    let mut engine = FontEngine::new();
    engine.set_fallback(vec!["fallback.shx".into()]);
    engine
        .register("fallback.shx", Arc::from(bytes.into_boxed_slice()))
        .unwrap();
    let polys = engine
        .outline(
            "not-installed.shx",
            "A",
            Point3::default(),
            10.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
        )
        .unwrap();
    assert!(!polys.is_empty(), "fallback did not render");
}
/// Outline a run with the standard test parameters.
pub(crate) fn outline_run(engine: &FontEngine, key: &str, text: &str) -> Vec<Vec<Point3>> {
    engine
        .outline(
            key,
            text,
            Point3::default(),
            10.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
        )
        .unwrap()
}
pub(crate) fn max_x(polys: &[Vec<Point3>]) -> f64 {
    polys
        .iter()
        .flatten()
        .map(|p| p.x)
        .fold(f64::NEG_INFINITY, f64::max)
}
/// Opt-in per-glyph fallback test (needs both `YACR_TEST_FONT` and
/// `YACR_TEST_SHX`).
///
/// The SHX face is the primary and the sfnt face the fallback, so this also
/// exercises the branch where the sfnt face is only consulted for glyphs the
/// primary lacks.
#[test]
pub(crate) fn per_glyph_fallback_uses_first_face_with_the_glyph() {
    let (Ok(sfnt_path), Ok(shx_path)) = (
        std::env::var("YACR_TEST_FONT"),
        std::env::var("YACR_TEST_SHX"),
    ) else {
        return;
    };
    let sfnt_bytes = std::fs::read(sfnt_path).unwrap();
    let shx_bytes = std::fs::read(shx_path).unwrap();

    let mut sfnt_only = FontEngine::new();
    sfnt_only
        .register(
            "arial.woff",
            Arc::from(sfnt_bytes.clone().into_boxed_slice()),
        )
        .unwrap();
    let mut shx_only = FontEngine::new();
    shx_only
        .register(
            "simplex.shx",
            Arc::from(shx_bytes.clone().into_boxed_slice()),
        )
        .unwrap();

    // Find a probe glyph the SHX primary lacks but the sfnt fallback has.
    let probe = ['Ω', 'Ж', 'é', '→', '∑']
        .into_iter()
        .find(|p| {
            let text = p.to_string();
            !outline_run(&sfnt_only, "arial.woff", &text).is_empty()
                && outline_run(&shx_only, "simplex.shx", &text).is_empty()
        })
        .expect("no probe glyph shared by the supplied test fonts");

    let mut mixed = FontEngine::new();
    mixed
        .register("simplex.shx", Arc::from(shx_bytes.into_boxed_slice()))
        .unwrap();
    mixed
        .register("arial.woff", Arc::from(sfnt_bytes.into_boxed_slice()))
        .unwrap();
    mixed.set_fallback(vec!["arial.woff".into()]);

    // The glyph missing from the primary is supplied by the fallback.
    let probe_text = probe.to_string();
    let fallback_polys = outline_run(&mixed, "simplex.shx", &probe_text);
    assert!(
        !fallback_polys.is_empty(),
        "fallback did not supply {probe:?}"
    );

    // A glyph the primary has still renders exactly as the primary alone.
    let primary_only = outline_run(&shx_only, "simplex.shx", "A");
    let primary_mixed = outline_run(&mixed, "simplex.shx", "A");
    assert_eq!(primary_only, primary_mixed);

    // A run mixing both sources advances past either source alone.
    let mixed_run = outline_run(&mixed, "simplex.shx", &format!("A{probe}"));
    assert!(max_x(&mixed_run) > max_x(&primary_mixed));
    assert!(max_x(&mixed_run) > max_x(&fallback_polys));
}
#[test]
pub(crate) fn alignment_shifts_the_run_relative_to_its_anchor() {
    let lines = vec![ShapedLine {
        polys: vec![vec![[0.0, 0.0], [10.0, 0.0]]],
        width: 10.0,
        height: 2.0,
    }];
    let left = finalize_lines(
        lines.clone(),
        2.0,
        Point3::default(),
        0.0,
        TextAlignH::Left,
        TextAlignV::Baseline,
        cad_domain::TextLineSpacing::default(),
    );
    let center = finalize_lines(
        lines.clone(),
        2.0,
        Point3::default(),
        0.0,
        TextAlignH::Center,
        TextAlignV::Baseline,
        cad_domain::TextLineSpacing::default(),
    );
    let right = finalize_lines(
        lines,
        2.0,
        Point3::default(),
        0.0,
        TextAlignH::Right,
        TextAlignV::Baseline,
        cad_domain::TextLineSpacing::default(),
    );
    assert_eq!(left[0][0].x, 0.0);
    assert_eq!(center[0][0].x, -5.0);
    assert_eq!(right[0][0].x, -10.0);
}

// ---- MTEXT formatting ----
/// Deterministic font-independent glyph metrics: each non-space character
/// is a rectangle `0.5 * height` wide and `height` tall, advancing by its
/// width. Lets the layout tests assert advances/shear without a font.
pub(crate) fn mock_measure(run: &TextRun, text: &str) -> Option<(Vec<Vec<[f64; 2]>>, f64)> {
    let height = run.effective_height(1.0);
    let mut polys = Vec::new();
    let mut x = 0.0f64;
    for ch in text.chars() {
        let width = if ch == ' ' {
            0.4 * height
        } else {
            0.5 * height
        };
        polys.push(vec![
            [x, 0.0],
            [x + width, 0.0],
            [x + width, height],
            [x, height],
        ]);
        x += width;
    }
    Some((polys, x))
}
pub(crate) fn line_text(line: &TextLine) -> String {
    line.runs.iter().map(TextRun::rendered_text).collect()
}
#[test]
pub(crate) fn parse_mtext_keeps_grouping_height_and_color() {
    let parsed = parse_mtext("{\\fArial|b0;Hello}\\P{\\H2x;Big} \\C1;red", 10.0);
    assert_eq!(parsed.lines.len(), 2);
    assert_eq!(line_text(&parsed.lines[0]), "Hello");
    assert!(parsed.lines[0]
        .runs
        .iter()
        .any(|run| run.font.as_deref() == Some("Arial")));
    assert_eq!(line_text(&parsed.lines[1]), "Big red");
    // The grouped `\H2x;` sets 2x the base height for that run only.
    let big = parsed.lines[1]
        .runs
        .iter()
        .find(|run| run.text == "Big")
        .expect("Big run");
    assert!((big.height - 20.0).abs() < 1e-9, "height {}", big.height);
    let red = parsed.lines[1]
        .runs
        .iter()
        .find(|run| run.text == "red")
        .expect("red run");
    assert_eq!(red.color, Some(TextColor::Aci(1)));
    assert!((red.height - 10.0).abs() < 1e-9);
}
#[test]
pub(crate) fn parse_mtext_combines_absolute_and_relative_height() {
    let parsed = parse_mtext("\\H5;A\\H2x;B", 10.0);
    let runs = &parsed.lines[0].runs;
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].text, "A");
    assert!((runs[0].height - 5.0).abs() < 1e-9);
    // A relative factor compounds the active absolute height: 5 * 2.
    assert_eq!(runs[1].text, "B");
    assert!((runs[1].height - 10.0).abs() < 1e-9);
}
#[test]
pub(crate) fn parse_mtext_keeps_true_color_and_aci_range() {
    let parsed = parse_mtext("\\c255;R\\C256;S", 10.0);
    assert_eq!(
        parsed.lines[0].runs[0].color,
        Some(TextColor::Rgb([255, 0, 0]))
    );
    assert_eq!(parsed.lines[0].runs[1].color, Some(TextColor::Aci(256)));
}
#[test]
pub(crate) fn parse_mtext_handles_escapes_specials_and_cjk() {
    // `%%%%` is a literal percent; `%%%` leaves one percent and the code
    // char as literal text.
    let parsed = parse_mtext("a\\~b\\{c\\}d%%d%%p%%c%%%%", 10.0);
    assert_eq!(line_text(&parsed.lines[0]), "a\u{00A0}b{c}d°±⌀%");
    // CJK code points are kept whole; run splitting is by style, not bytes.
    let cjk = parse_mtext("中\\H20;文", 10.0);
    let runs = &cjk.lines[0].runs;
    assert_eq!(runs[0].text, "中");
    assert_eq!(runs[1].text, "文");
    assert!((runs[1].height - 20.0).abs() < 1e-9);
}
#[test]
pub(crate) fn parse_mtext_reports_malformed_and_unknown_codes() {
    // Missing terminator/value: the code is consumed, not misframed.
    let malformed = parse_mtext("a\\Hb", 10.0);
    assert_eq!(line_text(&malformed.lines[0]), "a");
    assert!(malformed
        .issues
        .iter()
        .any(|issue| issue.code == text_issue::MALFORMED_CODE));
    // Unknown codes degrade to literal text with a diagnostic.
    let unknown = parse_mtext("a\\Zx", 10.0);
    assert_eq!(line_text(&unknown.lines[0]), "a\\Zx");
    assert!(unknown
        .issues
        .iter()
        .any(|issue| issue.code == text_issue::UNKNOWN_CODE));
    // A trailing backslash is literal, never a panic.
    let dangling = parse_mtext("a\\", 10.0);
    assert_eq!(line_text(&dangling.lines[0]), "a\\");
    assert!(dangling
        .issues
        .iter()
        .any(|issue| issue.code == text_issue::MALFORMED_CODE));
}
#[test]
pub(crate) fn parse_mtext_keeps_stacked_fractions_structured_but_flat() {
    let parsed = parse_mtext("x\\S1/2;y", 10.0);
    assert_eq!(line_text(&parsed.lines[0]), "x1/2y");
    let fraction = parsed.lines[0]
        .runs
        .iter()
        .find_map(|run| run.fraction.as_ref())
        .expect("fraction run");
    assert_eq!(fraction.numerator, "1");
    assert_eq!(fraction.denominator, "2");
    assert_eq!(fraction.separator, '/');
    assert!(parsed
        .issues
        .iter()
        .any(|issue| issue.code == text_issue::STACKED_FRACTION_FLAT));
}
#[test]
pub(crate) fn layout_applies_width_factor_and_oblique_to_advances_and_glyphs() {
    // Width factor scales both the glyph x and the line advance.
    let narrow = parse_mtext("\\W0.5;AB", 10.0);
    let lines = layout_parsed(&narrow, 10.0, None, mock_measure);
    assert!(
        (lines[0].width - 5.0).abs() < 1e-9,
        "width {}",
        lines[0].width
    );
    let max_x = lines[0]
        .polys
        .iter()
        .flatten()
        .map(|p| p[0])
        .fold(f64::NEG_INFINITY, f64::max);
    assert!((max_x - 5.0).abs() < 1e-9, "max_x {max_x}");

    // Oblique shears glyph x by y*tan(angle); the baseline stays put.
    let oblique = parse_mtext("\\Q45;A", 10.0);
    let lines = layout_parsed(&oblique, 10.0, None, mock_measure);
    let max_x = lines[0]
        .polys
        .iter()
        .flatten()
        .map(|p| p[0])
        .fold(f64::NEG_INFINITY, f64::max);
    // Glyph is 0.5*10 = 5 wide, 10 tall; top shears by 10 * tan(45) = 10.
    assert!((max_x - 15.0).abs() < 1e-9, "max_x {max_x}");
    let baseline_x = lines[0]
        .polys
        .iter()
        .flatten()
        .filter(|p| p[1].abs() < 1e-9)
        .map(|p| p[0])
        .fold(f64::NEG_INFINITY, f64::max);
    assert!((baseline_x - 5.0).abs() < 1e-9, "baseline_x {baseline_x}");
}
#[test]
pub(crate) fn layout_counts_lines_and_advances_them_by_line_spacing() {
    let parsed = parse_mtext("AB\\PCDE", 10.0);
    let lines = layout_parsed(&parsed, 10.0, None, mock_measure);
    assert_eq!(lines.len(), 2);
    assert!((lines[0].width - 10.0).abs() < 1e-9, "{}", lines[0].width);
    assert!((lines[1].width - 15.0).abs() < 1e-9, "{}", lines[1].width);

    let out = finalize_lines(
        lines,
        10.0,
        Point3::default(),
        0.0,
        TextAlignH::Left,
        TextAlignV::Baseline,
        cad_domain::TextLineSpacing::default(),
    );
    let (min_y, max_y) = out
        .iter()
        .flatten()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p.y), hi.max(p.y))
        });
    // Line 0 sits in [0, 10]; line 1 is shifted down by 1.2 * 10.
    assert!((max_y - 10.0).abs() < 1e-9, "max_y {max_y}");
    assert!((min_y + 12.0).abs() < 1e-9, "min_y {min_y}");
}
#[test]
pub(crate) fn layout_applies_per_run_height_to_line_spacing() {
    // A taller run on line 0 pushes line 1 down by the taller height.
    let parsed = parse_mtext("{\\H2x;Big}\\Psmall", 10.0);
    let lines = layout_parsed(&parsed, 10.0, None, mock_measure);
    assert!((lines[0].height - 20.0).abs() < 1e-9);
    assert!((lines[1].height - 10.0).abs() < 1e-9);
    let out = finalize_lines(
        lines,
        10.0,
        Point3::default(),
        0.0,
        TextAlignH::Left,
        TextAlignV::Baseline,
        cad_domain::TextLineSpacing::default(),
    );
    let min_y = out
        .iter()
        .flatten()
        .map(|p| p.y)
        .fold(f64::INFINITY, f64::min);
    assert!((min_y + 24.0).abs() < 1e-9, "min_y {min_y}");
}
