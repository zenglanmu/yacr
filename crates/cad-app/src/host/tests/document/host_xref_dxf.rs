#![allow(unused_imports, unused_macros)]
use super::*;

// A hand-written minimal AC1015 DXF (no vendor sample): one xref block record
// named BASE whose BLOCK carries the xref flag (70 = 4) and path (group 1), and
// one model-space INSERT of it. Generated/validated against acadrust's own DXF
// reader; only the fields the xref pipeline reads are present.
pub(crate) const HOST_XREF_DXF: &str = "\
0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nBLOCK_RECORD\n5\n1\n100\nAcDbSymbolTable\n70\n1\n\
0\nBLOCK_RECORD\n5\n1F\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Model_Space\n70\n0\n\
0\nBLOCK_RECORD\n5\n1B\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\nBASE\n70\n0\n\
0\nENDTAB\n0\nENDSEC\n\
0\nSECTION\n2\nBLOCKS\n\
0\nBLOCK\n5\n21\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\nBASE\n70\n4\n10\n0.0\n20\n0.0\n30\n0.0\n3\nBASE\n1\nbase.dxf\n\
0\nENDBLK\n5\n22\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n\
0\nINSERT\n5\n20\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockReference\n2\nBASE\n10\n0.0\n20\n0.0\n30\n0.0\n\
0\nENDSEC\n0\nEOF\n";
// A minimal referenced drawing with a single model-space LINE.
pub(crate) const REFERENCED_LINE_DXF: &str = "\
0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
0\nSECTION\n2\nTABLES\n0\nENDSEC\n\
0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n\
0\nLINE\n5\n20\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n1.0\n21\n0.0\n31\n0.0\n\
0\nENDSEC\n0\nEOF\n";
pub(crate) const XREF_DIR: &str = "/drawings";
/// In-memory carrier: no filesystem and no fixture file, just bytes keyed by
/// the lexically approved path the importer hands to the source.
pub(crate) struct MemorySource {
    files: HashMap<PathBuf, Arc<[u8]>>,
    reads: std::sync::Mutex<Vec<PathBuf>>,
}
impl MemorySource {
    fn with_referenced_line() -> Self {
        let mut files = HashMap::new();
        files.insert(
            Path::new(XREF_DIR).join("base.dxf"),
            Arc::from(REFERENCED_LINE_DXF.as_bytes().to_vec().into_boxed_slice()),
        );
        Self {
            files,
            reads: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn read_count(&self) -> usize {
        self.reads.lock().unwrap().len()
    }
}
impl XrefFileSource for MemorySource {
    fn read(&self, path: &Path) -> Result<Option<Arc<[u8]>>, XrefSourceError> {
        self.reads.lock().unwrap().push(path.to_path_buf());
        self.files.get(path).cloned().map(Some).ok_or_else(|| {
            XrefSourceError::Missing(format!("missing in-memory xref: {}", path.display()))
        })
    }
}
pub(crate) fn host_xref_bytes() -> Arc<[u8]> {
    Arc::from(HOST_XREF_DXF.as_bytes().to_vec().into_boxed_slice())
}
#[test]
pub(crate) fn open_bytes_with_xref_merges_the_referenced_file() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let source = Arc::new(MemorySource::with_referenced_line());
    let options = XrefOptions::new(Arc::clone(&source) as Arc<dyn XrefFileSource>, XREF_DIR);

    controller
        .open_bytes_with_xref(host_xref_bytes(), "host.dxf", Some(Arc::new(options)))
        .expect("host opens");

    let drawing = controller.drawing().unwrap();
    let reference = drawing.external_reference("BASE").expect("recorded");
    assert_eq!(reference.status, ExternalReferenceStatus::Loaded);
    assert_eq!(source.read_count(), 1, "the referenced file was read once");
    assert_eq!(
        drawing.entity_count(),
        2,
        "host INSERT plus the merged LINE"
    );
}
#[test]
pub(crate) fn open_bytes_without_xref_keeps_every_reference_unavailable() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller
        .open_bytes(host_xref_bytes(), "host.dxf")
        .expect("host opens");

    let drawing = controller.drawing().unwrap();
    let reference = drawing.external_reference("BASE").expect("recorded");
    assert_eq!(
        reference.status,
        ExternalReferenceStatus::BrowserUnavailable,
        "the path-less entry must not read the filesystem"
    );
}
#[test]
pub(crate) fn begin_async_open_with_xref_carries_the_policy_to_the_worker() {
    use std::time::{Duration, Instant};

    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let source = Arc::new(MemorySource::with_referenced_line());
    let options = XrefOptions::new(Arc::clone(&source) as Arc<dyn XrefFileSource>, XREF_DIR);
    controller.begin_async_open_with_xref(host_xref_bytes(), "host.dxf", Some(Arc::new(options)));

    let deadline = Instant::now() + Duration::from_secs(30);
    let poll = loop {
        match controller.poll_async_open() {
            crate::AsyncOpenPoll::Running { .. } => {
                assert!(Instant::now() < deadline, "import worker did not finish");
                std::thread::sleep(Duration::from_millis(5));
            }
            other => break other,
        }
    };
    assert!(
        matches!(poll, crate::AsyncOpenPoll::Opened { .. }),
        "worker open must publish, got {poll:?}"
    );
    let drawing = controller.drawing().unwrap();
    let reference = drawing.external_reference("BASE").expect("recorded");
    assert_eq!(reference.status, ExternalReferenceStatus::Loaded);
    assert_eq!(source.read_count(), 1);
}
#[test]
pub(crate) fn open_bytes_failure_keeps_the_current_document() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let before = controller.drawing().unwrap().id();
    let garbage: Arc<[u8]> = Arc::from(vec![0u8, 1, 2, 3].into_boxed_slice());
    assert!(controller.open_bytes(garbage, "bad.dwg").is_err());
    assert_eq!(controller.drawing().unwrap().id(), before);
}
#[test]
pub(crate) fn opening_new_content_resets_history_and_session_state() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.create_line(p(0.0, 0.0), p(100.0, 0.0)).unwrap();
    assert!(controller.application.can_undo(&controller.document_id));

    controller.reset_for_new_content();
    assert!(!controller.application.can_undo(&controller.document_id));
    assert!(matches!(controller.session.tool, crate::ToolState::Idle));
    assert!(controller.session.selection.is_empty());
    assert!(controller.session.layer_overrides.is_empty());
}
#[test]
pub(crate) fn replacing_the_document_clears_the_in_process_clipboard() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let drawing = controller.drawing().unwrap();
    let entity = drawing.model_space()[0].to_owned();
    let display = drawing.entity_display_state(entity.id);
    controller.session.clipboard = vec![crate::ClipboardEntry { entity, display }];
    assert_eq!(controller.session.clipboard_len(), 1);

    // New content rebuilds the session; the same reset path runs on a
    // successful open, so a paste can never carry entities across documents.
    controller.new_blank_document().unwrap();
    assert_eq!(controller.session.clipboard_len(), 0);
}
#[test]
pub(crate) fn new_blank_document_has_layer_zero_and_no_extent() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    // Make the demo dirty so the content reset is observable.
    controller.create_line(p(0.0, 0.0), p(100.0, 0.0)).unwrap();
    assert!(controller.application.can_undo(&controller.document_id));

    let report = controller.new_blank_document().unwrap();
    assert_eq!(report.entities, 0);
    assert!(!report.has_extent);

    let drawing = controller.drawing().unwrap();
    assert_eq!(drawing.entity_count(), 0);
    assert!(drawing.bounds().is_none());

    let rows = controller.layer_rows().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "0");
    assert!(rows[0].database_visible);

    // Derived state is rebuilt for the new content.
    assert!(!controller.application.can_undo(&controller.document_id));
    assert!(controller.session.selection.is_empty());
    assert!(controller.session.layer_overrides.is_empty());
    assert!(matches!(controller.session.tool, crate::ToolState::Idle));
    assert_eq!(controller.document_name_hint, "untitled");
    assert!(controller.last_import_report.is_none());
}
#[test]
pub(crate) fn new_blank_document_identities_are_fresh() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let identity = |controller: &HostController| {
        controller
            .application
            .workspace
            .documents
            .get(&controller.document_id)
            .unwrap()
            .identity
            .clone()
    };
    controller.new_blank_document().unwrap();
    let first = identity(&controller);
    controller.new_blank_document().unwrap();
    let second = identity(&controller);
    assert_ne!(first, second);
    assert!(matches!(second, DocumentIdentity::Temporary(id) if id >= 2));
}
#[test]
pub(crate) fn fit_on_a_blank_drawing_is_a_documented_no_op() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.new_blank_document().unwrap();
    let generation = controller.session.generation;
    controller.fit().unwrap();
    assert_eq!(
        controller.session.generation, generation,
        "an empty drawing has nothing to frame; fit must not pretend to"
    );
}
/// Replace the open document's drawing with one model-space polyline spanning
/// `min..max`, so the open path has a known extent to default-frame.
pub(crate) fn install_extent(controller: &mut HostController, min: Point3, max: Point3) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbPolyline".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Polyline {
                points: vec![min, max],
                bulges: Vec::new(),
                closed: false,
                width: 0.0,
            },
            draw_order: 0,
        })
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&controller.document_id)
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());
}
#[test]
pub(crate) fn fit_opened_document_enters_the_isometric_3d_view_for_a_3d_model() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let min = Point3 {
        x: -4.0,
        y: -2.0,
        z: -3.0,
    };
    let max = Point3 {
        x: 4.0,
        y: 2.0,
        z: 3.0,
    };
    install_extent(&mut controller, min, max);
    let steps =
        controller.application.workspace.viewports[&controller.viewport_id].zoom_history_len();

    controller.fit_opened_document().unwrap();

    let viewport = &controller.application.workspace.viewports[&controller.viewport_id];
    assert_eq!(
        viewport.view_mode.kind(),
        ProjectionKind::ThreeD,
        "a 3D model opens in the 3D observation"
    );
    assert!(matches!(
        viewport.camera.projection,
        Projection::Perspective { .. }
    ));
    // The eye sits on the isometric direction at a positive distance.
    let distance = viewport.camera.distance();
    assert!(distance.is_finite() && distance > 0.0, "{distance}");
    let offset = StandardView::Isometric.eye_offset();
    for (axis, expected) in [
        (viewport.camera.eye.x - viewport.camera.target.x, offset.x),
        (viewport.camera.eye.y - viewport.camera.target.y, offset.y),
        (viewport.camera.eye.z - viewport.camera.target.z, offset.z),
    ] {
        assert!(
            (axis / distance - expected).abs() < 1e-9,
            "{axis} vs {expected}"
        );
    }
    // The target is the bounds centre, z included.
    for (axis, expected) in [
        (viewport.camera.target.x, 0.0),
        (viewport.camera.target.y, 0.0),
        (viewport.camera.target.z, 0.0),
    ] {
        assert!((axis - expected).abs() < 1e-12, "{axis} != {expected}");
    }
    // The plan fit recorded its one ZOOM PREVIOUS; entering 3D by default must
    // not add another (the user never saw a pre-3D frame).
    assert_eq!(viewport.zoom_history_len(), steps + 1);
}
#[test]
pub(crate) fn fit_opened_document_keeps_a_flat_drawing_in_plan() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let min = Point3 {
        x: -4.0,
        y: -2.0,
        z: 0.0,
    };
    let max = Point3 {
        x: 4.0,
        y: 2.0,
        z: 0.0,
    };
    install_extent(&mut controller, min, max);

    controller.fit_opened_document().unwrap();

    let viewport = &controller.application.workspace.viewports[&controller.viewport_id];
    assert_eq!(viewport.view_mode.kind(), ProjectionKind::TwoD);
    assert!(viewport.camera.projection.is_orthographic());
    assert!((viewport.camera.target.x - 0.0).abs() < 1e-12);
    assert!((viewport.camera.target.y - 0.0).abs() < 1e-12);
    assert!((viewport.camera.eye.x - viewport.camera.target.x).abs() < 1e-12);
}
#[test]
pub(crate) fn fit_opened_document_keeps_a_dwg_in_plan_even_with_3d_geometry() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    // A 2D sheet that also contains a catalog 3D solid: the geometry-based rule
    // would choose the isometric observation. A DWG/DXF open must not.
    install_extent(
        &mut controller,
        Point3 {
            x: -4.0,
            y: -2.0,
            z: -3.0,
        },
        Point3 {
            x: 4.0,
            y: 2.0,
            z: 3.0,
        },
    );
    // The viewport is reused across documents: leave it in the 3D observation a
    // previous drawing could have selected, so the DWG branch must actively
    // reset it rather than merely skip the isometric step.
    controller.fit_opened_document().unwrap();
    assert_eq!(
        controller.application.workspace.viewports[&controller.viewport_id]
            .view_mode
            .kind(),
        ProjectionKind::ThreeD,
        "precondition: a 3D document left the viewport in 3D"
    );
    controller.last_import_report = Some(ImportReport {
        identity: DocumentIdentity::Temporary(1),
        capabilities: Vec::new(),
        completeness: Completeness::Complete,
        diagnostics: Vec::new(),
        connector: Some("dwg"),
        parse_ms: None,
        object_xdata: Vec::new(),
    });

    controller.fit_opened_document().unwrap();

    let viewport = &controller.application.workspace.viewports[&controller.viewport_id];
    assert_eq!(
        viewport.view_mode.kind(),
        ProjectionKind::TwoD,
        "a DWG/DXF open stays in the plan view"
    );
    assert!(viewport.camera.projection.is_orthographic());
    assert!((viewport.camera.eye.x - viewport.camera.target.x).abs() < 1e-12);
    assert!((viewport.camera.eye.y - viewport.camera.target.y).abs() < 1e-12);
}
