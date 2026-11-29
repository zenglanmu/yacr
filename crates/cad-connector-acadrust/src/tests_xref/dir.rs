#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const DIR: &str = "/drawings";

// ---------------------------------------------------------------------------
// In-memory loader
// ---------------------------------------------------------------------------
pub(crate) struct MemorySource {
    files: HashMap<PathBuf, Arc<[u8]>>,
    browser: bool,
    fail: bool,
    reads: Mutex<Vec<PathBuf>>,
}
impl MemorySource {
    pub(crate) fn new(files: &[(&str, Arc<[u8]>)]) -> Self {
        Self::from_owned(
            files
                .iter()
                .map(|(name, bytes)| ((*name).to_string(), Arc::clone(bytes)))
                .collect(),
        )
    }

    pub(crate) fn from_owned(files: Vec<(String, Arc<[u8]>)>) -> Self {
        let files = files
            .into_iter()
            .map(|(name, bytes)| (Path::new(DIR).join(name), bytes))
            .collect();
        Self {
            files,
            browser: false,
            fail: false,
            reads: Mutex::new(Vec::new()),
        }
    }

    fn browser() -> Self {
        Self {
            files: HashMap::new(),
            browser: true,
            fail: false,
            reads: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn failing() -> Self {
        Self {
            files: HashMap::new(),
            browser: false,
            fail: true,
            reads: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn read_count(&self) -> usize {
        self.reads.lock().unwrap().len()
    }
}
impl XrefFileSource for MemorySource {
    fn read(&self, path: &Path) -> Result<Option<Arc<[u8]>>, XrefSourceError> {
        self.reads.lock().unwrap().push(path.to_path_buf());
        if self.browser {
            return Ok(None);
        }
        if self.fail {
            return Err(XrefSourceError::Missing(path.display().to_string()));
        }
        self.files.get(path).cloned().map(Some).ok_or_else(|| {
            XrefSourceError::Missing(format!("missing in-memory xref: {}", path.display()))
        })
    }
}
pub(crate) fn options(source: Arc<MemorySource>) -> XrefOptions {
    XrefOptions::new(source, DIR)
}

// ---------------------------------------------------------------------------
// Synthetic acadrust documents
// ---------------------------------------------------------------------------
pub(crate) fn dxf_bytes(document: &acadrust::CadDocument) -> Arc<[u8]> {
    let bytes = acadrust::DxfWriter::new(document)
        .write_to_vec()
        .expect("synthetic DXF writes");
    Arc::from(bytes.into_boxed_slice())
}
pub(crate) fn add_layer(document: &mut acadrust::CadDocument, name: &str, color: acadrust::Color) {
    if document.layers.get(name).is_some() {
        return;
    }
    let mut layer = acadrust::tables::Layer::new(name);
    layer.handle = document.allocate_handle();
    layer.color = color;
    document.layers.add(layer).expect("add layer");
}
#[derive(Clone, Copy, Default)]
pub(crate) struct XrefSpec<'a> {
    pub(crate) path: &'a str,
    pub(crate) overlay: bool,
    pub(crate) unloaded: bool,
}
pub(crate) fn add_xref_block(
    document: &mut acadrust::CadDocument,
    name: &str,
    spec: XrefSpec<'_>,
) -> acadrust::Handle {
    let handle = document.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new(name);
    record.handle = handle;
    record.block_entity_handle = document.allocate_handle();
    record.block_end_handle = document.allocate_handle();
    record.flags.is_xref = true;
    record.flags.is_xref_overlay = spec.overlay;
    record.flags.is_xref_unloaded = spec.unloaded;
    record.xref_path = spec.path.to_string();
    document
        .block_records
        .add(record)
        .expect("add xref block record");
    handle
}
pub(crate) fn add_block(document: &mut acadrust::CadDocument, name: &str) -> acadrust::Handle {
    let handle = document.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new(name);
    record.handle = handle;
    record.block_entity_handle = document.allocate_handle();
    record.block_end_handle = document.allocate_handle();
    document
        .block_records
        .add(record)
        .expect("add block record");
    handle
}
pub(crate) fn add_block_line(
    document: &mut acadrust::CadDocument,
    block: acadrust::Handle,
    layer: &str,
    y: f64,
) -> acadrust::Handle {
    let mut line = acadrust::entities::Line::new();
    line.start = acadrust::types::Vector3::new(0.0, y, 0.0);
    line.end = acadrust::types::Vector3::new(1.0, y, 0.0);
    line.common.layer = layer.to_string();
    line.common.owner_handle = block;
    document
        .add_entity(EntityType::Line(line))
        .expect("add block line")
}
pub(crate) fn add_model_insert(
    document: &mut acadrust::CadDocument,
    block: &str,
    at: acadrust::types::Vector3,
) -> acadrust::Handle {
    let insert = acadrust::entities::Insert::new(block, at);
    document
        .add_entity(EntityType::Insert(insert))
        .expect("add model insert")
}
pub(crate) fn add_model_line(
    document: &mut acadrust::CadDocument,
    layer: &str,
    start: acadrust::types::Vector3,
    end: acadrust::types::Vector3,
) {
    let mut line = acadrust::entities::Line::new();
    line.start = start;
    line.end = end;
    line.common.layer = layer.to_string();
    document
        .add_entity(EntityType::Line(line))
        .expect("add line");
}
pub(crate) fn run_import(
    document: &acadrust::CadDocument,
    xref: Option<Arc<XrefOptions>>,
) -> CadResult<ImportedDrawing> {
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(Vec::<u8>::new().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref,
    };
    ImporterBuilder::new(
        &request,
        document,
        ReadStats::default(),
        compute_identity(&[]),
    )
    .run()
}
pub(crate) fn reference<'a>(drawing: &'a ImportedDrawing, name: &str) -> &'a ExternalReference {
    drawing
        .database
        .external_reference(name)
        .unwrap_or_else(|| panic!("external reference '{name}' is recorded"))
}
pub(crate) fn has_diagnostic(drawing: &ImportedDrawing, code: &str) -> bool {
    drawing.report.diagnostics.iter().any(|d| d.code == code)
}
pub(crate) fn block_named<'a>(drawing: &'a ImportedDrawing, name: &str) -> &'a BlockDefinition {
    drawing
        .database
        .block_by_name(name)
        .unwrap_or_else(|| panic!("block '{name}' exists"))
}
pub(crate) fn entity(drawing: &ImportedDrawing, id: EntityId) -> &DbEntity {
    drawing.database.entity(id).expect("entity exists")
}

// ---------------------------------------------------------------------------
// Host documents
// ---------------------------------------------------------------------------
pub(crate) fn host_with_xref(
    name: &str,
    spec: XrefSpec<'_>,
    insert_at: acadrust::types::Vector3,
) -> acadrust::CadDocument {
    let mut document = acadrust::CadDocument::new();
    add_xref_block(&mut document, name, spec);
    add_model_insert(&mut document, name, insert_at);
    document
}
pub(crate) fn reference_line_doc(layer: &str, y: f64) -> acadrust::CadDocument {
    let mut document = acadrust::CadDocument::new();
    add_layer(&mut document, layer, acadrust::Color::WHITE);
    add_model_line(
        &mut document,
        layer,
        acadrust::types::Vector3::new(0.0, y, 0.0),
        acadrust::types::Vector3::new(1.0, y, 0.0),
    );
    document
}

// ---------------------------------------------------------------------------
// Loader/path/depth/budget contract
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn browser_source_reports_unavailable_not_empty_success() {
    let document = host_with_xref(
        "BASE",
        XrefSpec {
            path: "base.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    let source = Arc::new(MemorySource::browser());
    let drawing = run_import(&document, Some(Arc::new(options(Arc::clone(&source)))))
        .expect("import succeeds");
    assert_eq!(
        reference(&drawing, "BASE").status,
        ExternalReferenceStatus::BrowserUnavailable
    );
    assert!(has_diagnostic(&drawing, "import.xref_unavailable"));
    assert_eq!(source.read_count(), 1);
}
#[test]
pub(crate) fn missing_file_is_missing_and_never_a_silent_empty_block() {
    let document = host_with_xref(
        "BASE",
        XrefSpec {
            path: "base.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    let source = Arc::new(MemorySource::failing());
    let drawing = run_import(&document, Some(Arc::new(options(Arc::clone(&source)))))
        .expect("import succeeds");
    assert_eq!(
        reference(&drawing, "BASE").status,
        ExternalReferenceStatus::Missing
    );
    assert!(has_diagnostic(&drawing, "import.xref_unreadable"));
    assert!(!matches!(
        drawing.report.completeness,
        Completeness::Complete
    ));

    // The report and capability must reflect the terminal status, not the
    // pre-resolution classification (the pending placeholder looked `Complete`
    // when `read_entities` ran).
    assert!(has_diagnostic(&drawing, "import.xref_insert_missing"));
    let capability = drawing
        .report
        .capabilities
        .iter()
        .find(|capability| capability.type_key == "AcDbBlockReference")
        .expect("the INSERT capability row exists");
    assert_ne!(
        capability.semantic,
        SupportStatus::Verified,
        "{capability:?}"
    );
    assert_ne!(capability.render, SupportStatus::Verified, "{capability:?}");
}
#[test]
pub(crate) fn run_level_missing_xref_weakens_the_insert_and_report() {
    // Production order: blocks, entities (INSERT classified as Complete while
    // the xref is still pending), then resolution. The post-resolution pass must
    // expose the real loss.
    let document = host_with_xref(
        "BASE",
        XrefSpec {
            path: "base.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    let source = Arc::new(MemorySource::failing());
    let drawing = run_import(&document, Some(Arc::new(options(source)))).expect("import succeeds");

    let block = block_named(&drawing, "BASE");
    assert!(block.entities.is_empty(), "{block:?}");
    let insert = drawing
        .database
        .entities()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Insert { .. }))
        .expect("the host INSERT is present");
    assert!(matches!(insert.space, SpaceId::Model));
    assert!(has_diagnostic(&drawing, "import.xref_insert_missing"));

    let capability = drawing
        .report
        .capabilities
        .iter()
        .find(|capability| capability.type_key == "AcDbBlockReference")
        .expect("the INSERT capability row exists");
    assert_ne!(
        capability.semantic,
        SupportStatus::Verified,
        "{capability:?}"
    );
    assert_ne!(
        capability.measure,
        SupportStatus::Verified,
        "{capability:?}"
    );
    assert!(!matches!(
        drawing.report.completeness,
        Completeness::Complete | Completeness::Unverified
    ));
}
#[test]
pub(crate) fn loader_refusal_is_refused_path_not_missing() {
    struct RefusingSource;
    impl XrefFileSource for RefusingSource {
        fn read(&self, _path: &Path) -> Result<Option<Arc<[u8]>>, XrefSourceError> {
            Err(XrefSourceError::Refused(
                "canonical path outside allowed roots".into(),
            ))
        }
    }
    let document = host_with_xref(
        "BASE",
        XrefSpec {
            path: "base.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    let drawing = run_import(
        &document,
        Some(Arc::new(XrefOptions::new(Arc::new(RefusingSource), DIR))),
    )
    .expect("import succeeds");
    assert_eq!(
        reference(&drawing, "BASE").status,
        ExternalReferenceStatus::RefusedPath
    );
    assert!(has_diagnostic(&drawing, "import.xref_refused"));
}
#[test]
pub(crate) fn unsafe_absolute_path_is_refused_without_reading() {
    let document = host_with_xref(
        "ESCAPE",
        XrefSpec {
            path: "/etc/passwd",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    let source = Arc::new(MemorySource::new(&[]));
    let drawing = run_import(&document, Some(Arc::new(options(Arc::clone(&source)))))
        .expect("import succeeds");
    assert_eq!(
        reference(&drawing, "ESCAPE").status,
        ExternalReferenceStatus::RefusedPath
    );
    assert!(has_diagnostic(&drawing, "import.xref_refused"));
    assert_eq!(source.read_count(), 0);
}
