#![allow(unused_imports, unused_macros)]
use super::*;

/// Synthetic SHAPES font (no third-party bytes embedded).
pub(crate) fn synthetic_shapes_font() -> Arc<[u8]> {
    let info = b"Synthetic\0\x78\x14\x02\0";
    let glyph = b"H\0\x01\x08\0\x78\0";
    let mut bytes = b"AutoCAD-86 shapes 1.0\r\n\x1a".to_vec();
    for value in [0u16, 72, 2, 0, info.len() as u16, 72, glyph.len() as u16] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(info);
    bytes.extend(glyph);
    Arc::from(bytes.into_boxed_slice())
}
#[test]
pub(crate) fn shape_glyph_outlines_an_shx_shape_at_its_code() {
    let mut engine = FontEngine::new();
    engine
        .register("ltypeshp.shx", synthetic_shapes_font())
        .unwrap();
    let polylines = engine
        .shape_glyph(
            "ltypeshp.shx",
            72,
            Point3 {
                x: 1.0,
                y: 2.0,
                z: 0.0,
            },
            14.0,
            0.0,
        )
        .unwrap();
    assert!(!polylines.is_empty());
    assert!(polylines.iter().all(|p| p.len() >= 2));
    // The glyph is translated to the entity position.
    assert!(polylines
        .iter()
        .flatten()
        .any(|p| (p.x - 1.0).abs() > 1e-9 || (p.y - 2.0).abs() > 1e-9));
    assert!(engine
        .shape_glyph("ltypeshp.shx", 999, Point3::default(), 14.0, 0.0)
        .is_err());
    assert!(engine
        .shape_glyph("missing", 72, Point3::default(), 14.0, 0.0)
        .is_err());
}
#[test]
pub(crate) fn sanitize_handles_mtext_and_text_codes() {
    assert_eq!(sanitize_text("a\\Pb"), "a\nb");
    assert_eq!(sanitize_text("{\\fArial|b0;Hi}"), "Hi");
    assert_eq!(sanitize_text("45%%d"), "45°");
    assert_eq!(sanitize_text("plain"), "plain");
    assert_eq!(sanitize_text("a\\~b"), "a b");
}
#[test]
pub(crate) fn sanitize_stacks_fractions_on_two_lines() {
    // `^`, `/` and `#` all render as numerator over denominator.
    assert_eq!(sanitize_text("\\S1/2;"), "1\n2");
    assert_eq!(sanitize_text("x\\Sa^b;y"), "xa\nby");
    assert_eq!(sanitize_text("\\S10#3;"), "10\n3");
    // No separator: the payload is emitted verbatim (sans the code).
    assert_eq!(sanitize_text("\\Sabc;"), "abc");
    // Missing terminator is tolerated.
    assert_eq!(sanitize_text("\\S1/2"), "1\n2");
}
#[test]
pub(crate) fn sanitize_expands_tabs() {
    let four = " ".repeat(TAB_STEP);
    assert_eq!(sanitize_text("a\\tb"), format!("a{four}b"));
    assert_eq!(sanitize_text("a^Ib"), format!("a{four}b"));
    // A caret that is not `^I` is left alone.
    assert_eq!(sanitize_text("a^b"), "a^b");
}
#[test]
pub(crate) fn sanitize_consumes_style_toggles_without_swallowing_text() {
    // No-argument toggles must consume exactly two characters.
    assert_eq!(sanitize_text("\\Lunder\\l"), "under");
    assert_eq!(sanitize_text("\\Oover\\o"), "over");
    assert_eq!(sanitize_text("\\Kstrike\\k"), "strike");
    // Regression: `\L` must not scan the rest of the run for a `;`.
    assert_eq!(sanitize_text("a\\Lb"), "ab");
}
#[test]
pub(crate) fn sanitize_consumes_parameter_codes() {
    assert_eq!(sanitize_text("\\H2.5;Hi"), "Hi");
    assert_eq!(sanitize_text("\\W0.8;Hi"), "Hi");
    assert_eq!(sanitize_text("\\A1;Hi"), "Hi");
    assert_eq!(sanitize_text("\\Q45;Hi"), "Hi");
    assert_eq!(sanitize_text("\\C1;Hi"), "Hi");
    assert_eq!(sanitize_text("{\\fArial|b0;Hi}"), "Hi");
    // Codes may follow one another without corrupting the text.
    assert_eq!(sanitize_text("\\H1;\\W2;\\C3;ok"), "ok");
}
#[test]
pub(crate) fn unregistered_font_is_reported_not_faked() {
    let engine = FontEngine::new();
    let err = engine
        .outline(
            "arial.ttf",
            "hi",
            Point3::default(),
            2.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
        )
        .unwrap_err();
    assert!(matches!(err, CadError::ResourceMissing(_)));
    assert!(engine.is_empty());
}
#[test]
pub(crate) fn garbage_font_bytes_are_rejected() {
    let mut engine = FontEngine::new();
    assert!(engine
        .register("bad.ttf", Arc::from(vec![0u8; 128]))
        .is_err());
    assert!(engine.is_empty());
}
#[test]
pub(crate) fn woff2_is_explicitly_unsupported() {
    let mut engine = FontEngine::new();
    // Registration keeps the face so it can be reported; outlining it fails.
    engine
        .register("x.woff2", Arc::from(b"wOF2....".to_vec()))
        .unwrap();
    let err = engine
        .outline(
            "x.woff2",
            "hi",
            Point3::default(),
            2.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
        )
        .unwrap_err();
    assert!(matches!(err, CadError::Unsupported(_)));
}
#[test]
pub(crate) fn missing_font_uses_the_fallback_chain() {
    // No real face registered: outline must not invent glyphs.
    let engine = FontEngine::new();
    assert!(matches!(
        engine
            .outline(
                "arial.ttf",
                "hi",
                Point3::default(),
                2.0,
                0.0,
                TextAlignH::Left,
                TextAlignV::Baseline
            )
            .unwrap_err(),
        CadError::ResourceMissing(_)
    ));
}
#[test]
pub(crate) fn unsupported_primary_falls_through_to_fallback() {
    let mut engine = FontEngine::new();
    engine
        .register("bad.woff2", Arc::from(b"wOF2....".to_vec()))
        .unwrap();
    // A usable autumn font is not present here, so the chain exposes the
    // unsupported reason rather than a missing-font error.
    engine.set_fallback(vec!["also-missing".into()]);
    let err = engine
        .outline(
            "bad.woff2",
            "x",
            Point3::default(),
            2.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
        )
        .unwrap_err();
    assert!(matches!(err, CadError::Unsupported(_)));
}
/// Opt-in glyph test: run with `YACR_TEST_FONT=/path/to/font.woff`.
///
/// Proves WOFF decoding, key stemming and outline generation against a real
/// face without committing font binaries (see `docs/fonts.md`).
#[test]
pub(crate) fn outlines_a_real_font_when_provided() {
    let Ok(path) = std::env::var("YACR_TEST_FONT") else {
        return;
    };
    let bytes = std::fs::read(path).unwrap();
    let mut engine = FontEngine::new();
    // Registered as `arial.woff`; the run asks for `arial.ttf`, which must
    // resolve through the shared file stem.
    engine
        .register("arial.woff", Arc::from(bytes.into_boxed_slice()))
        .unwrap();
    let polys = engine
        .outline(
            "arial.ttf",
            "AB",
            Point3::default(),
            10.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
        )
        .unwrap();
    assert!(!polys.is_empty(), "no glyph outlines produced");
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    for poly in &polys {
        assert!(poly.len() >= 2);
        for p in poly {
            assert!(p.x.is_finite() && p.y.is_finite());
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
        }
    }
    // Two glyphs at height 10 stay within a modest horizontal span.
    assert!(min_x >= -1.0 && max_x <= 30.0, "span {min_x}..{max_x}");
}
#[test]
pub(crate) fn bundled_osifont_sfnt_glyphs_fill_faces_and_preserve_even_odd_holes() {
    let mut engine = FontEngine::new();
    engine
        .register(
            "osifont.ttf",
            Arc::from(include_bytes!("../../../../../fonts/osifont.ttf").as_slice()),
        )
        .unwrap();
    engine.set_fallback(vec!["osifont.ttf".into()]);
    let shaped = engine
        .shape(
            "osifont.ttf",
            "O",
            Point3::default(),
            20.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            None,
            1.0,
            cad_domain::TextLineSpacing::default(),
        )
        .unwrap();
    assert!(
        !shaped.meshes.is_empty(),
        "SFNT O must produce a filled mesh"
    );
    assert!(
        shaped.polylines.is_empty(),
        "successful SFNT faces must not be emitted as wireframe"
    );
    assert!(
        !shaped.outlines.is_empty(),
        "outline data remains available to callers"
    );
    assert!(!engine
        .outline(
            "osifont.ttf",
            "O",
            Point3::default(),
            20.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline
        )
        .unwrap()
        .is_empty());
    assert!(shaped
        .issues
        .iter()
        .all(|issue| issue.code != "text.sfnt_fill_partial"));
    let xs: Vec<f64> = shaped.meshes[0].vertices.iter().map(|p| p.x).collect();
    let ys: Vec<f64> = shaped.meshes[0].vertices.iter().map(|p| p.y).collect();
    let hole = [
        (xs.iter().copied().fold(f64::INFINITY, f64::min)
            + xs.iter().copied().fold(f64::NEG_INFINITY, f64::max))
            / 2.0,
        (ys.iter().copied().fold(f64::INFINITY, f64::min)
            + ys.iter().copied().fold(f64::NEG_INFINITY, f64::max))
            / 2.0,
    ];
    let contains = |point: [f64; 2], triangle: [u32; 3]| {
        let [a, b, c] = triangle.map(|i| shaped.meshes[0].vertices[i as usize]);
        let cross = |p: Point3, q: Point3, r: [f64; 2]| {
            (q.x - p.x) * (r[1] - p.y) - (q.y - p.y) * (r[0] - p.x)
        };
        let values = [cross(a, b, point), cross(b, c, point), cross(c, a, point)];
        values.iter().all(|v| *v >= -1e-9) || values.iter().all(|v| *v <= 1e-9)
    };
    // The glyph's central cavity is not covered by any triangle.
    assert!(!shaped.meshes[0]
        .triangles
        .iter()
        .copied()
        .any(|t| contains(hole, t)));
    let mixed = engine
        .shape(
            "osifont.ttf",
            "{\\fmissing|b0|i0;A}O",
            Point3::default(),
            20.0,
            0.0,
            TextAlignH::Center,
            TextAlignV::Middle,
            None,
            1.0,
            cad_domain::TextLineSpacing::default(),
        )
        .unwrap();
    assert!(
        mixed.meshes.len() >= 2,
        "MTEXT run fallback must retain both glyphs"
    );
    assert!(mixed.polylines.is_empty());
}
#[test]
pub(crate) fn sfnt_fill_failure_is_retained_as_partial_diagnostic() {
    let line = ShapedLine {
        polys: vec![Vec::new(), vec![[0.0, 0.0], [1.0, 0.0]], Vec::new()],
        width: 1.0,
        height: 1.0,
    };
    let finalized = finalize_text(
        vec![line],
        1.0,
        Point3::default(),
        0.0,
        TextAlignH::Left,
        TextAlignV::Baseline,
        cad_domain::TextLineSpacing::default(),
    );
    assert!(finalized.meshes.is_empty());
    assert_eq!(finalized.fill_failures.len(), 1);
    assert_eq!(
        finalized.polylines.len(),
        1,
        "failed glyph keeps its available contour fallback"
    );
}
#[test]
pub(crate) fn even_odd_fill_is_refused_for_same_winding_nested_sfnt_contours() {
    let outer = vec![
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 10.0],
        [0.0, 10.0],
        [0.0, 0.0],
    ];
    let inner = vec![[3.0, 3.0], [7.0, 3.0], [7.0, 7.0], [3.0, 7.0], [3.0, 3.0]];
    assert_eq!(
        validate_nonzero_fill_equivalence(&[outer.clone(), inner.clone()]),
        Err("nested contour winding does not alternate")
    );
    let line = ShapedLine {
        polys: vec![Vec::new(), outer, inner, Vec::new()],
        width: 10.0,
        height: 10.0,
    };
    let finalized = finalize_text(
        vec![line],
        10.0,
        Point3::default(),
        0.0,
        TextAlignH::Left,
        TextAlignV::Baseline,
        cad_domain::TextLineSpacing::default(),
    );
    assert!(finalized.meshes.is_empty());
    assert_eq!(
        finalized.polylines.len(),
        2,
        "failed fill keeps boundary line fallback"
    );
    assert!(finalized.fill_failures[0].contains("winding does not alternate"));
}
#[test]
pub(crate) fn sfnt_contour_components_with_intersections_are_refused() {
    let a = vec![[0.0, 0.0], [3.0, 0.0], [3.0, 3.0], [0.0, 3.0], [0.0, 0.0]];
    let b = vec![[2.0, 2.0], [5.0, 2.0], [5.0, 5.0], [2.0, 5.0], [2.0, 2.0]];
    assert_eq!(
        validate_nonzero_fill_equivalence(&[a, b]),
        Err("intersecting or overlapping contours")
    );
}
#[test]
pub(crate) fn opposite_winding_nested_sfnt_contours_are_fill_equivalent() {
    let outer = vec![
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 10.0],
        [0.0, 10.0],
        [0.0, 0.0],
    ];
    let hole = vec![[3.0, 3.0], [3.0, 7.0], [7.0, 7.0], [7.0, 3.0], [3.0, 3.0]];
    assert_eq!(validate_nonzero_fill_equivalence(&[outer, hole]), Ok(()));
}
