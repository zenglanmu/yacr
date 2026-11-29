#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn chinese_document_prefers_a_cjk_face_before_the_latin_defaults() {
    let dir = temp_font_dir("zh-prefers-cjk");
    write_package(
        &dir,
        CJK_PACKAGE,
        &[
            ("osifont.shx", synthetic_ascii_shx()),
            ("gbcbig.shx", synthetic_gbk_bigfont()),
        ],
    );
    let (engine, report) = load(&dir, &["osifont"], TextLocale::SimplifiedChinese);
    let engine = engine.expect("the package installs an engine");
    let keys = engine.fallback_keys();
    let cjk = keys
        .iter()
        .position(|key| key == "gbcbig.shx")
        .unwrap_or_else(|| panic!("gbcbig missing from fallback chain: {keys:?}"));
    let latin = keys
        .iter()
        .position(|key| key == "osifont.shx")
        .unwrap_or_else(|| panic!("osifont missing from fallback chain: {keys:?}"));
    assert!(
        cjk < latin,
        "the CJK face must come before the Latin default: {keys:?}"
    );
    assert_eq!(report.locale_faces, vec!["gbcbig.shx".to_string()]);
    assert!(report.locale_missing.is_none());
    assert!(report.diagnostics().is_empty());
    assert_eq!(engine.locale_tag(), Some("zh-Hans"));

    // The CJK glyph actually shapes through the bigfont face, not a notdef or
    // a Latin fallback marker.
    let shaped = engine
        .shape(
            "gbcbig.shx",
            "\u{4e2d}",
            p(0.0, 0.0),
            10.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            None,
            1.0,
            cad_domain::TextLineSpacing::default(),
        )
        .unwrap();
    assert!(
        !shaped.outlines.is_empty(),
        "the CJK face must supply the glyph outline"
    );
    assert!(
        !shaped
            .issues
            .iter()
            .any(|issue| issue.code == "text.glyph_missing"),
        "the CJK glyph must not be reported missing: {:?}",
        shaped.issues
    );
    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
pub(crate) fn chinese_without_a_cjk_face_reports_one_named_gap_and_shapes_latin_anyway() {
    let dir = temp_font_dir("zh-no-cjk");
    write_package(
        &dir,
        LATIN_ONLY_PACKAGE,
        &[("osifont.shx", synthetic_ascii_shx())],
    );
    let (engine, report) = load(&dir, &["osifont"], TextLocale::SimplifiedChinese);
    let engine = engine.expect("the package still installs an engine");

    let diagnostics = report.diagnostics();
    assert_eq!(diagnostics.len(), 1, "exactly one gap per load/open");
    assert_eq!(diagnostics[0].code, "font.locale_fallback_missing");
    assert!(diagnostics[0].message.contains("zh-Hans"));
    for candidate in ["gbcbig", "hztxt", "chineset", "bigfont", "simhei", "simsun"] {
        assert!(
            diagnostics[0].message.contains(candidate),
            "the diagnostic must name the candidates tried: {}",
            diagnostics[0].message
        );
    }

    // Latin text still shapes through the available fallback: no panic, no
    // empty result disguised as success.
    let latin = engine
        .shape(
            "osifont.shx",
            "A",
            p(0.0, 0.0),
            10.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            None,
            1.0,
            cad_domain::TextLineSpacing::default(),
        )
        .unwrap();
    assert!(
        !latin.outlines.is_empty(),
        "Latin fallback must still shape"
    );

    // A CJK character has no glyph in this package: that is an explicit
    // `text.glyph_missing` issue, never silently rendered as Latin.
    let cjk = engine
        .shape(
            "osifont.shx",
            "\u{4e2d}",
            p(0.0, 0.0),
            10.0,
            0.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            None,
            1.0,
            cad_domain::TextLineSpacing::default(),
        )
        .unwrap();
    assert!(cjk.outlines.is_empty());
    assert!(cjk
        .issues
        .iter()
        .any(|issue| issue.code == "text.glyph_missing"));
    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
pub(crate) fn latin_document_keeps_the_historical_fallback_order() {
    // Pin the pre-locale behaviour: registration order, no CJK face fetched.
    let dir = temp_font_dir("latin-order");
    write_package(
        &dir,
        CJK_PACKAGE,
        &[
            ("osifont.shx", synthetic_ascii_shx()),
            ("gbcbig.shx", synthetic_gbk_bigfont()),
        ],
    );
    let (engine, report) = load(&dir, &["osifont"], TextLocale::Latin);
    let engine = engine.expect("the package installs an engine");
    assert_eq!(engine.fallback_keys(), &["osifont.shx".to_string()]);
    assert!(
        !engine.contains("gbcbig.shx"),
        "a Latin document must not load a CJK face"
    );
    assert_eq!(report.locale, TextLocale::Latin);
    assert!(report.locale_faces.is_empty());
    assert!(report.diagnostics().is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
pub(crate) fn locale_gap_reports_a_reused_engine_without_a_locale_face() {
    let dir = temp_font_dir("gap-reuse");
    write_package(
        &dir,
        LATIN_ONLY_PACKAGE,
        &[("osifont.shx", synthetic_ascii_shx())],
    );
    let (engine, _) = load(&dir, &["osifont"], TextLocale::SimplifiedChinese);
    let engine = engine.expect("engine");
    let gap = locale_gap(&engine, TextLocale::SimplifiedChinese, true)
        .expect("a reused Chinese engine without a CJK face still reports the gap");
    assert_eq!(gap.locale, TextLocale::SimplifiedChinese);
    assert_eq!(gap.candidates.first().map(String::as_str), Some("gbcbig"));
    // No text means no shaping requirement and therefore no gap.
    assert!(locale_gap(&engine, TextLocale::SimplifiedChinese, false).is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// Rich per-face report and the unified Noto CJK last resort
// ---------------------------------------------------------------------------
pub(crate) const NOTO_CATALOG: &str = r#"[
    {
        "file": "NotoSansCJKsc-Regular.otf",
        "name": ["Noto Sans CJK SC", "NotoSansCJKsc", "NotoSansCJKsc-Regular"],
        "type": "mesh"
    }
]"#;
/// A real sfnt used as stand-in bytes for the (not yet committed) Noto face:
/// the catalog entry supplies the name, the engine only needs parseable bytes.
pub(crate) const SYNTHETIC_MESH: &[u8] = include_bytes!("../../../../../fonts/osifont.ttf");
#[test]
pub(crate) fn unresolved_cjk_request_registers_noto_as_the_locale_face_and_records_it_once() {
    let loader = FakeLoader {
        catalog: Arc::from(NOTO_CATALOG.as_bytes()),
        files: Mutex::new(HashMap::from([(
            "https://example/fonts/NotoSansCJKsc-Regular.otf".to_string(),
            Ok(Arc::from(SYNTHETIC_MESH)),
        )])),
        seen: Mutex::new(Vec::new()),
    };
    let requested = vec!["missing-cjk.shx".to_string()];
    let (engine, report) = block_on(load_font_engine_for_locale(
        &loader,
        &requested,
        true,
        "https://example/fonts",
        TextLocale::SimplifiedChinese,
    ))
    .unwrap();

    assert_eq!(report.unresolved, requested);
    assert!(
        report.locale_missing.is_none(),
        "{:?}",
        report.locale_missing
    );
    assert_eq!(
        report.locale_faces,
        vec!["NotoSansCJKsc-Regular.otf".to_string()]
    );
    assert!(engine.contains("NotoSansCJKsc-Regular.otf"));
    assert_eq!(
        engine.fallback_keys().first().map(String::as_str),
        Some("NotoSansCJKsc-Regular.otf"),
        "the CJK fallback must be promoted ahead of the Latin defaults"
    );

    // The missing drawing font is an explicit unresolved row, not a silent gap.
    let unresolved = report
        .faces
        .iter()
        .find(|face| face.status == FontFaceStatus::Unresolved)
        .expect("the missing request has a row");
    assert_eq!(unresolved.key, "missing-cjk.shx");
    assert_eq!(unresolved.file, None);
    assert_eq!(unresolved.kind, "unknown");
    assert_eq!(unresolved.source, FontFaceSource::Package);

    // Default + locale registration of the same file must not duplicate the row.
    let noto: Vec<_> = report
        .faces
        .iter()
        .filter(|face| face.file.as_deref() == Some("NotoSansCJKsc-Regular.otf"))
        .collect();
    assert_eq!(
        noto.len(),
        1,
        "planned/default/locale must not duplicate a face: {:?}",
        report.faces
    );
    assert_eq!(noto[0].status, FontFaceStatus::Loaded);
    assert_eq!(noto[0].source, FontFaceSource::Package);
    assert_eq!(noto[0].kind, "mesh");
}
#[test]
pub(crate) fn explicit_and_system_default_faces_report_their_sources() {
    let dir = temp_font_dir("explicit-system");
    let path = dir.join("explicit.shx");
    std::fs::write(&path, synthetic_ascii_shx()).unwrap();
    let (engine, report) = super::super::local::load_engine_report(
        None,
        &[],
        false,
        &[("MyFont".to_string(), path.clone())],
        &[synthetic_shx()],
        TextLocale::Latin,
    )
    .unwrap();
    let engine = engine.expect("an explicit font installs an engine");
    assert!(engine.contains("MyFont"));

    let explicit = report
        .faces
        .iter()
        .find(|face| face.source == FontFaceSource::Explicit)
        .expect("the explicit font has a row");
    assert_eq!(explicit.key, "MyFont");
    assert_eq!(explicit.file.as_deref(), Some("explicit.shx"));
    assert_eq!(explicit.kind, "shx");
    assert_eq!(explicit.status, FontFaceStatus::Loaded);
    assert_eq!(explicit.detail, None);

    let system = report
        .faces
        .iter()
        .find(|face| face.source == FontFaceSource::System)
        .expect("the system default has a row");
    assert_eq!(system.key, DEFAULT_FALLBACK_KEY);
    assert_eq!(system.kind, "system");
    assert_eq!(system.status, FontFaceStatus::Loaded);
    // The synthetic bytes are not a cached system candidate, so no file name is
    // invented for them; real hosts pass `cached_system_default_candidates()`.
    assert_eq!(system.file, None);

    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
pub(crate) fn default_noto_is_reused_for_the_locale_without_fetching_earlier_candidates() {
    let dir = temp_font_dir("noto-locale-reuse");
    write_package(
        &dir,
        NOTO_FIRST_PACKAGE,
        &[
            ("NotoSansCJKsc-Regular.otf", synthetic_ascii_shx()),
            ("gbcbig.shx", synthetic_gbk_bigfont()),
            ("osifont.shx", synthetic_ascii_shx()),
        ],
    );
    let (engine, report) = load(&dir, &[], TextLocale::SimplifiedChinese);
    let engine = engine.expect("the package installs an engine");
    assert_eq!(
        report.default_face.as_deref(),
        Some("NotoSansCJKsc-Regular.otf")
    );
    assert_eq!(
        report.locale_faces,
        vec!["NotoSansCJKsc-Regular.otf".to_string()]
    );
    assert!(report.locale_missing.is_none());
    assert!(
        engine.contains("NotoSansCJKsc-Regular.otf"),
        "the default Noto face is the locale face"
    );
    assert!(
        !engine.contains("gbcbig.shx"),
        "an earlier locale candidate must not be fetched once Noto is registered"
    );
    assert!(
        !engine.contains("osifont.shx"),
        "the default pass stops at Noto; osifont is not loaded"
    );
}
