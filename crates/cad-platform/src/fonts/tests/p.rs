#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
/// Drive a future to completion on a no-op waker (all steps are ready).
pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}
pub(crate) fn text_entity(id: u128, font: Option<&str>, style: StyleId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbText".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Text {
            text: "hello".into(),
            position: p(0.0, 0.0),
            style,
            height: 2.5,
            rotation: 0.0,
            font: font.map(str::to_string),
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: 0,
    }
}
/// Minimal but parseable compiled SHX shape font bytes.
pub(crate) fn synthetic_shx() -> Arc<[u8]> {
    let mut bytes = b"AutoCAD-86 shapes 1.0\r\n\x1a".to_vec();
    let info = b"Synthetic\0\x15\x07\x02\0";
    for value in [0u16, 0, 1, 0, info.len() as u16] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(info);
    Arc::from(bytes)
}
pub(crate) fn database_with_text() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(7),
            name: "Standard".into(),
            resource_keys: vec!["bigfont.shx".into()],
        })
        .unwrap();
    builder
        .insert_entity(text_entity(1, Some("simplex.shx"), StyleId(7)))
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(2),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(2),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(1.0, 1.0),
            },
            draw_order: 1,
        })
        .unwrap();
    builder.finish().unwrap()
}
#[test]
pub(crate) fn collects_font_and_style_resource_keys() {
    let db = database_with_text();
    let mut names = requested_fonts(&db);
    names.sort();
    assert_eq!(names, vec!["bigfont.shx".to_string(), "simplex.shx".into()]);
}
#[test]
pub(crate) fn default_fallback_names_start_with_the_noto_cjk_face() {
    assert_eq!(
        DEFAULT_FALLBACK_NAMES.first().copied(),
        Some("noto sans cjk sc"),
        "Noto Sans CJK SC is the unified default fallback"
    );
    assert_eq!(
        &DEFAULT_FALLBACK_NAMES[1..],
        &["osifont", "arial", "simplex"],
        "the historical outlines remain after Noto"
    );
}
#[test]
pub(crate) fn catalog_url_normalises_trailing_slash() {
    assert_eq!(catalog_url("https://x/fonts"), "https://x/fonts/fonts.json");
    assert_eq!(
        catalog_url("https://x/fonts/"),
        "https://x/fonts/fonts.json"
    );
    assert_eq!(catalog_url("asset://fonts/"), "asset://fonts/fonts.json");
}
/// A loader that serves a canned catalog plus per-URL font bytes.
pub(crate) struct FakeLoader {
    pub(crate) catalog: Arc<[u8]>,
    pub(crate) files: Mutex<HashMap<String, CadResult<Arc<[u8]>>>>,
    pub(crate) seen: Mutex<Vec<String>>,
}
impl FontLoader for FakeLoader {
    fn load_font(&self, url: &str) -> HostFuture<'_, Arc<[u8]>> {
        self.seen.lock().unwrap().push(url.to_string());
        let url = url.to_string();
        if url.ends_with("fonts.json") {
            let catalog = self.catalog.clone();
            return Box::pin(async move { Ok(catalog) });
        }
        let result = self.files.lock().unwrap().remove(&url);
        Box::pin(async move {
            result
                .unwrap_or_else(|| Err(CadError::InvalidInput(format!("no fake bytes for {url}"))))
        })
    }
}
#[test]
pub(crate) fn loads_catalog_and_reports_registration_failure() {
    let catalog: Arc<[u8]> = Arc::from(
        br#"[{ "file": "simplex.shx", "name": ["simplex"], "type": "shx" }]"#
            .to_vec()
            .into_boxed_slice(),
    );
    // Deliberately invalid font bytes: registration must be reported as a
    // failure, never silently counted as success.
    let mut files = HashMap::new();
    files.insert(
        "https://example/fonts/simplex.shx".to_string(),
        Ok(Arc::from(b"not-a-font".to_vec().into_boxed_slice())),
    );
    let loader = FakeLoader {
        catalog,
        files: Mutex::new(files),
        seen: Mutex::new(Vec::new()),
    };
    let requested = vec!["simplex".to_string()];
    let (engine, report) = block_on(load_font_engine(
        &loader,
        &requested,
        false,
        "https://example/fonts",
    ))
    .unwrap();
    assert_eq!(report.catalog_entries, 1);
    assert_eq!(report.planned, vec!["simplex.shx".to_string()]);
    assert!(report.registered.is_empty());
    assert_eq!(report.failed.len(), 1);
    assert!(engine.is_empty());
    assert!(report.summary().contains("failed=1"));
}
#[test]
pub(crate) fn unknown_names_are_skipped_not_faked() {
    let catalog: Arc<[u8]> = Arc::from(
        br#"[{"file":"a.shx","name":["a"],"type":"shx"}]"#
            .to_vec()
            .into_boxed_slice(),
    );
    let loader = FakeLoader {
        catalog,
        files: Mutex::new(HashMap::new()),
        seen: Mutex::new(Vec::new()),
    };
    let requested = vec!["does-not-exist.ttf".to_string()];
    let (_engine, report) = block_on(load_font_engine(
        &loader,
        &requested,
        false,
        "https://example/fonts",
    ))
    .unwrap();
    assert!(report.planned.is_empty());
    assert!(report.registered.is_empty());
    assert!(report.failed.is_empty());
    assert_eq!(report.unresolved, requested);
    // The catalog was fetched (one URL) but no font URL was requested.
    assert_eq!(loader.seen.lock().unwrap().len(), 1);
}
#[test]
pub(crate) fn missing_names_load_explicit_catalog_fallback_without_claiming_resolution() {
    let loader = FakeLoader {
        catalog: Arc::from(
            br#"[{"file":"simplex.shx","name":["simplex"],"type":"shx"}]"#.as_slice(),
        ),
        files: Mutex::new(HashMap::from([(
            "https://example/fonts/simplex.shx".into(),
            Ok(synthetic_shx()),
        )])),
        seen: Mutex::new(Vec::new()),
    };
    let requested = vec!["missing-original.shx".into()];
    let (engine, report) = block_on(load_font_engine(
        &loader,
        &requested,
        false,
        "https://example/fonts",
    ))
    .unwrap();
    assert_eq!(report.unresolved, requested);
    assert_eq!(report.registered, vec!["simplex.shx"]);
    assert!(!engine.contains("missing-original.shx"));
    assert_eq!(engine.fallback_keys(), &["simplex.shx"]);
}
#[test]
pub(crate) fn missing_font_registers_the_default_catalog_face() {
    // The drawing's font is absent; `osifont` (the committed default) is in
    // the catalog and must be registered and reported as the default face.
    let loader = FakeLoader {
        catalog: Arc::from(
            br#"[{"file":"simplex.shx","name":["simplex"],"type":"shx"},
                     {"file":"osifont.ttf","name":["osifont"],"type":"mesh"}]"#
                .as_slice(),
        ),
        files: Mutex::new(HashMap::from([
            (
                "https://example/fonts/simplex.shx".into(),
                Ok(synthetic_shx()),
            ),
            (
                "https://example/fonts/osifont.ttf".into(),
                Ok(synthetic_shx()),
            ),
        ])),
        seen: Mutex::new(Vec::new()),
    };
    let requested = vec!["missing.shx".into()];
    let (engine, report) = block_on(load_font_engine(
        &loader,
        &requested,
        false,
        "https://example/fonts",
    ))
    .unwrap();
    assert_eq!(report.default_face.as_deref(), Some("osifont.ttf"));
    assert!(report.registered.contains(&"osifont.ttf".to_string()));
    assert!(engine.fallback_keys().iter().any(|k| k == "osifont.ttf"));
}
#[test]
pub(crate) fn host_default_face_is_prepended_to_the_fallback_chain() {
    let mut engine = FontEngine::new();
    engine.register("arial.woff", synthetic_shx()).unwrap();
    engine.set_fallback(vec!["arial.woff".into()]);
    register_default_face(&mut engine, synthetic_shx()).unwrap();
    assert_eq!(
        engine.fallback_keys().first().map(String::as_str),
        Some(DEFAULT_FALLBACK_KEY)
    );
    assert!(engine.contains(DEFAULT_FALLBACK_KEY));
    assert!(engine.fallback_keys().contains(&"arial.woff".to_string()));
}
#[test]
pub(crate) fn a_resolved_named_font_does_not_fetch_the_unused_default() {
    // `text_needed` must not turn every text-bearing drawing into an extra
    // default-font fetch: the default is only for text with no usable named
    // font.
    let loader = FakeLoader {
        catalog: Arc::from(
            br#"[{"file":"simplex.shx","name":["simplex"],"type":"shx"},
                     {"file":"osifont.ttf","name":["osifont"],"type":"mesh"}]"#
                .as_slice(),
        ),
        files: Mutex::new(HashMap::from([(
            "https://example/fonts/simplex.shx".into(),
            Ok(synthetic_shx()),
        )])),
        seen: Mutex::new(Vec::new()),
    };
    let requested = vec!["simplex".to_string()];
    let (engine, report) = block_on(load_font_engine(
        &loader,
        &requested,
        true,
        "https://example/fonts",
    ))
    .unwrap();
    assert_eq!(report.registered, vec!["simplex.shx"]);
    assert_eq!(report.default_face, None);
    assert!(engine.contains("simplex.shx"));
    // Catalog + the one font: the unused `osifont` file was never requested.
    assert_eq!(loader.seen.lock().unwrap().len(), 2);
}
#[test]
pub(crate) fn catalog_fetch_error_is_propagated() {
    struct NoCatalog;
    impl FontLoader for NoCatalog {
        fn load_font(&self, url: &str) -> HostFuture<'_, Arc<[u8]>> {
            let url = url.to_string();
            Box::pin(async move { Err(CadError::ResourceMissing(format!("offline: {url}"))) })
        }
    }
    let requested = vec!["simplex".to_string()];
    let result = block_on(load_font_engine(
        &NoCatalog,
        &requested,
        false,
        "https://example/fonts",
    ));
    assert!(matches!(result, Err(CadError::ResourceMissing(_))));
}

// ---------------------------------------------------------------------------
// Code-page-driven locale fallback
// ---------------------------------------------------------------------------
/// A synthetic SHAPES font with one real outline for `A` (code 65).
pub(crate) fn synthetic_ascii_shx() -> Vec<u8> {
    let mut bytes = b"AutoCAD-86 shapes 1.0\r\n\x1a".to_vec();
    let info = b"Synthetic\0\x48\x08\x00\x00"; // height = 72 + 8
    let glyph = b"A\0\x01\x22\x28\x00";
    for value in [0u16, 0, 2, 0, info.len() as u16, 65, glyph.len() as u16] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(info);
    bytes.extend(glyph);
    bytes
}
/// A synthetic BIGFONT with one glyph: `U+4E2D` in GBK (`0xD6D0`).
pub(crate) fn synthetic_gbk_bigfont() -> Vec<u8> {
    let mut bytes = b"AutoCAD-86 bigfont 1.0\r\n\x1a".to_vec();
    let info = b"Big\0\x48\x08\x00\x00"; // height = 72 + 8
    let glyph = b"G\0\x01\x22\x28\x00";
    // Two i16 header fields + count, then two (code, len, offset) entries.
    let table_len = 6 + 2 * 8;
    let info_offset = bytes.len() + table_len;
    let glyph_offset = info_offset + info.len();
    bytes.extend(0u16.to_le_bytes()); // reserved
    bytes.extend(2u16.to_le_bytes()); // count
    bytes.extend(0u16.to_le_bytes()); // skip
    bytes.extend(0u16.to_le_bytes()); // glyph code 0 = metrics
    bytes.extend((info.len() as u16).to_le_bytes());
    bytes.extend((info_offset as u32).to_le_bytes());
    bytes.extend(0xD6D0u16.to_le_bytes()); // U+4E2D in GBK
    bytes.extend((glyph.len() as u16).to_le_bytes());
    bytes.extend((glyph_offset as u32).to_le_bytes());
    bytes.extend(info);
    bytes.extend(glyph);
    bytes
}
pub(crate) fn temp_font_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("yacr-locale-fonts-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
pub(crate) fn write_package(dir: &Path, catalog: &str, files: &[(&str, Vec<u8>)]) {
    std::fs::write(dir.join("fonts.json"), catalog.as_bytes()).unwrap();
    for (name, bytes) in files {
        std::fs::write(dir.join(name), bytes).unwrap();
    }
}
pub(crate) const CJK_PACKAGE: &str = r#"[
    { "file": "osifont.shx", "name": ["osifont"], "type": "shx" },
    { "file": "gbcbig.shx", "name": ["gbcbig"], "type": "shx", "encoding": "gbk" }
]"#;
pub(crate) const LATIN_ONLY_PACKAGE: &str = r#"[
    { "file": "osifont.shx", "name": ["osifont"], "type": "shx" }
]"#;
pub(crate) const NOTO_FIRST_PACKAGE: &str = r#"[
    { "file": "NotoSansCJKsc-Regular.otf", "name": ["Noto Sans CJK SC", "noto sans cjk sc"], "type": "mesh" },
    { "file": "gbcbig.shx", "name": ["gbcbig"], "type": "shx", "encoding": "gbk" },
    { "file": "osifont.shx", "name": ["osifont"], "type": "shx" }
]"#;
pub(crate) fn load(
    dir: &Path,
    requested: &[&str],
    locale: TextLocale,
) -> (Option<Arc<FontEngine>>, FontLoadReport) {
    let requested: Vec<String> = requested.iter().map(|name| (*name).to_string()).collect();
    super::super::local::load_engine_report(Some(dir), &requested, true, &[], &[], locale).unwrap()
}
