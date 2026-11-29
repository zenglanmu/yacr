#![allow(unused_imports, unused_macros)]
use super::*;

/// Opt-in MTEXT integration: run with `YACR_TEST_FONT=/path/to/font.woff`.
#[test]
pub(crate) fn shapes_mtext_runs_and_reports_approximations_when_font_provided() {
    let Ok(path) = std::env::var("YACR_TEST_FONT") else {
        return;
    };
    let bytes = std::fs::read(path).unwrap();
    let mut engine = FontEngine::new();
    engine
        .register("arial.woff", Arc::from(bytes.into_boxed_slice()))
        .unwrap();

    let shaped = engine
        .shape(
            "arial.ttf",
            "AB\\P{\\H2x;CD}\\C1;E\\S1/2;",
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
    // Two paragraphs plus a stacked-fraction run.
    assert!(shaped.runs.iter().any(|run| run.text == "CD"));
    assert!(shaped.runs.iter().any(|run| run.fraction.is_some()));
    assert_eq!(
        shaped
            .runs
            .iter()
            .find(|run| run.text == "CD")
            .unwrap()
            .height,
        20.0
    );
    assert!(shaped
        .issues
        .iter()
        .any(|issue| issue.code == text_issue::COLOR_NOT_APPLIED));
    assert!(shaped
        .issues
        .iter()
        .any(|issue| issue.code == text_issue::STACKED_FRACTION_FLAT));
    assert!(!shaped.outlines.is_empty());
    // Compare just the height-overridden run so paragraph baseline spacing
    // cannot mask its larger glyph extent.
    let tall_run = engine
        .shape(
            "arial.ttf",
            "{\\H2x;CD}",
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
    let plain = engine
        .outline(
            "arial.ttf",
            "CD",
            Point3::default(),
            10.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
        )
        .unwrap();
    let height = |polys: &[Vec<Point3>]| {
        let min = polys
            .iter()
            .flatten()
            .map(|p| p.y)
            .fold(f64::INFINITY, f64::min);
        let max = polys
            .iter()
            .flatten()
            .map(|p| p.y)
            .fold(f64::NEG_INFINITY, f64::max);
        max - min
    };
    let tall_height = height(&tall_run.outlines);
    let plain_height = height(&plain);
    assert!(
        tall_height > plain_height * 1.5,
        "2x MTEXT run height {tall_height} should exceed plain glyph height {plain_height}"
    );
}
#[test]
pub(crate) fn committed_noto_cjk_cff_face_outlines_chinese_glyphs() {
    // The committed fallback face is a CFF-flavoured OTF (no `glyf` table).
    // Registration and outlining must accept it and produce real CJK contours,
    // not an empty success.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fonts/NotoSansCJKsc-Regular.otf"
    );
    let bytes = std::fs::read(path).expect("committed Noto Sans CJK SC face is present");
    let mut engine = FontEngine::new();
    engine
        .register("NotoSansCJKsc-Regular.otf", Arc::from(bytes.as_slice()))
        .expect("CFF OTF must register with ttf-parser");
    engine.set_fallback(vec!["NotoSansCJKsc-Regular.otf".into()]);
    let shaped = engine
        .shape(
            "NotoSansCJKsc-Regular.otf",
            "中文",
            Point3::default(),
            20.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            None,
            1.0,
            cad_domain::TextLineSpacing::default(),
        )
        .expect("CJK text must shape through the committed face");
    assert!(shaped.has_renderable_content, "CJK run must be renderable");
    assert!(
        !shaped.outlines.is_empty(),
        "CFF glyph outlines must be emitted"
    );
    assert!(
        !shaped.meshes.is_empty(),
        "CJK glyphs must fill (not degrade to an outline-only success)"
    );
    assert!(
        shaped.polylines.is_empty(),
        "a fully filled CJK run must not emit wireframe polylines"
    );
}
