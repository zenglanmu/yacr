#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn resources_refuse_only_when_the_drawing_asks_for_something() {
    // The synthetic fixture's case: no faces, no shaping, no images — a real
    // no-op, not a fabricated install.
    BrowserResources::fonts_decision(&[], false).expect("nothing requested is a no-op");
    BrowserResources::images_decision(&[], 0).expect("no images is a no-op");

    let font_error = BrowserResources::fonts_decision(&["simplex".into()], false).unwrap_err();
    let CadError::Unsupported(reason) = font_error else {
        panic!("an unwired font package must refuse explicitly");
    };
    assert!(reason.starts_with(UNSUPPORTED_RESOURCES), "{reason}");
    assert!(
        reason.contains('1'),
        "the requested face count is named: {reason}"
    );

    let shaping_error = BrowserResources::fonts_decision(&[], true).unwrap_err();
    assert!(shaping_error.to_string().contains("text_shaping=true"));

    let image_error = BrowserResources::images_decision(&["logo.png".into()], 0).unwrap_err();
    let CadError::Unsupported(reason) = image_error else {
        panic!("an unwired image decoder must refuse explicitly");
    };
    assert!(reason.starts_with(UNSUPPORTED_RESOURCES), "{reason}");
    assert!(reason.contains("logo") || reason.contains('1'), "{reason}");

    // A mesh texture is document state, not a file, but this carrier has no
    // decoder for either: a texture-only drawing must be refused by name rather
    // than drawn untextured behind the user's back (ADR-0038 D10).
    let texture_error = BrowserResources::images_decision(&[], 2).unwrap_err();
    let CadError::Unsupported(reason) = texture_error else {
        panic!("an unwired image decoder must refuse a document texture too");
    };
    assert!(reason.starts_with(UNSUPPORTED_RESOURCES), "{reason}");
    assert!(reason.contains("2 document texture(s)"), "{reason}");
    assert!(
        !reason.contains("referenced image(s)"),
        "a texture-only drawing has no file references: {reason}"
    );
}
#[test]
pub(crate) fn image_edit_commands_are_refused_by_the_no_decoder_carrier() {
    // Both bare selectors and both typed forms: accepting either would write an
    // image entity this carrier cannot render.
    for line in [
        "IMAGEATTACH",
        "imageattach",
        "IMAGEATTACH textures/logo.png 0 0 10 10 1",
        "IMAGECLIP",
        "IMAGECLIP 0 0 10 10",
        "IMAGECLIP OFF",
    ] {
        let refusal = check_image_command(line).expect_err(line);
        assert!(refusal.starts_with(UNSUPPORTED_IMAGES), "{line}: {refusal}");
        assert!(
            refusal.contains(IMAGE_COMMAND_UNSUPPORTED),
            "{line}: {refusal}"
        );
    }
    // Other commands (and unknown names) stay the router's authority.
    for line in ["LINE", "ZOOM ALL", "NOTACOMMAND"] {
        check_image_command(line).expect(line);
    }
}
#[test]
pub(crate) fn the_direct_wire_sink_refuses_imageattach_with_the_stable_reason() {
    use cad_ui_core::session::AdmissionTarget;
    let (_platform, session) = open(BROWSER_CAPABILITIES);
    let before = session.snapshot(None, None, 0).entity_count;
    let mut sink = crate::direct::DirectSink::with_gates(&session, true, false);
    let error = sink
        .command("IMAGEATTACH textures/logo.png 0 0 10 10 1".into())
        .expect_err("the browser carrier has no image decoder");
    assert!(error.contains(UNSUPPORTED_IMAGES), "{error}");
    assert!(error.contains(IMAGE_COMMAND_UNSUPPORTED), "{error}");
    assert_eq!(
        session.snapshot(None, None, 0).entity_count,
        before,
        "a refused image command writes nothing"
    );
}

// ------------------------------------------------------- font package install
pub(crate) fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
/// A drawing with one text entity and no named font: the exact draw-then-install
/// case the browser package has to resolve through its fallback chain.
pub(crate) fn text_drawing() -> DrawingDatabase {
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
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbText".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Text {
                text: "hello".into(),
                position: p(0.0, 0.0),
                style: StyleId(0),
                height: 2.5,
                rotation: 0.0,
                font: None,
                h_align: TextAlignH::Left,
                v_align: TextAlignV::Baseline,
                wrap_width: None,
                width_factor: 1.0,
                line_spacing: cad_domain::TextLineSpacing::default(),
                mirrored: false,
            },
            draw_order: 0,
        })
        .unwrap();
    builder.finish().unwrap()
}
/// A host core over the browser platform whose document is the text drawing.
///
/// `HostCore` owns its controller, so this is the same state the real session
/// reaches after an open; no GPU is attached.
pub(crate) fn core_with_text_drawing() -> HostCore {
    let platform = BrowserPlatform::new();
    let core = HostCore::new(
        options(),
        platform.host_platform(BROWSER_CAPABILITIES),
        RenderSessionHandle::new(BackendPreference::WebGl2),
    )
    .expect("the browser host core builds");
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the host always has a document")
            .drawing = Arc::new(text_drawing());
    }
    core
}
pub(crate) fn committed_font_package() -> (String, Vec<(String, Vec<u8>)>) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fonts");
    let catalog = std::fs::read_to_string(dir.join("fonts.json")).expect("committed catalog");
    let parsed = cad_resources::FontCatalog::from_json(&catalog).expect("catalog parses");
    let files = parsed
        .faces()
        .map(|face| {
            let path = dir.join(&face.file);
            let bytes = std::fs::read(&path)
                .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
            (face.file.clone(), bytes)
        })
        .collect();
    (catalog, files)
}
#[test]
pub(crate) fn without_a_package_a_text_drawing_is_refused_explicitly() {
    crate::fonts::clear();
    let core = core_with_text_drawing();

    let error = core
        .install_fonts()
        .expect_err("no staged package must refuse a text drawing");
    let CadError::Unsupported(reason) = error else {
        panic!("the refusal stays a real Unsupported diagnostic");
    };
    assert!(reason.starts_with(UNSUPPORTED_RESOURCES), "{reason}");
    assert!(
        core.render.fonts().is_none(),
        "the refusal installs no engine"
    );
    assert!(
        core.last_font_report().is_none(),
        "nothing was loaded, so nothing is reported as loaded"
    );
}
#[test]
pub(crate) fn an_installed_package_resolves_the_text_drawing_and_retires_stale_failure() {
    crate::fonts::clear();
    let (catalog, files) = committed_font_package();
    let summary = crate::fonts::install_package(&catalog, files).expect("package installs");
    assert_eq!(summary.catalog_entries, 2);
    let core = core_with_text_drawing();

    // A previous document's failure is the status the session's stale-resource
    // guard watches; a successful install must not leave it behind.
    core.set_catalog_status("fonts.failed", &[("error", "stale")])
        .expect("status records");

    core.install_fonts()
        .expect("the staged package resolves text");

    let engine = core
        .render
        .fonts()
        .expect("a text-bearing drawing installs the package engine");
    assert!(
        engine.contains("NotoSansCJKsc-Regular.otf"),
        "the published engine holds the default face: {:?}",
        engine.fallback_keys()
    );
    let report = core
        .last_font_report()
        .expect("the real per-face report is published");
    assert!(
        report
            .registered
            .iter()
            .any(|file| file == "NotoSansCJKsc-Regular.otf"),
        "{:?}",
        report.registered
    );
    assert!(
        !matches!(core.last_status(), Some(cad_engine::protocol::StatusMessage::Catalog { ref key, .. }) if key == "fonts.failed"),
        "a successful install retires the stale fonts.failed status"
    );
    crate::fonts::clear();
}
#[test]
pub(crate) fn a_drawing_without_text_is_still_a_real_no_op_with_a_package_installed() {
    crate::fonts::clear();
    let (catalog, files) = committed_font_package();
    crate::fonts::install_package(&catalog, files).expect("package installs");
    let (_platform, session) = open(BROWSER_CAPABILITIES);

    // The session's fixture has no text, so the engine stays absent even though
    // the package is available: install nothing rather than an empty engine.
    let render = session.render_session();
    assert!(render.fonts().is_none());
    crate::fonts::clear();
}

// ------------------------------------------------------------ the session entry
#[test]
pub(crate) fn the_bytes_entry_opens_the_fixture_and_reports_truthful_status() {
    // A carrier that advertises no session-side open (the page's own picker is a
    // DOM capability) must report `canOpen: false` even with a document open.
    let (_platform, session) = open(HostCapabilities::default());
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.document_label.as_deref(), Some(SYNTHETIC_LABEL));
    assert!(
        status.entity_count.unwrap_or(0) > 0,
        "the imported fixture has entities: {:?}",
        status.entity_count
    );
    assert!(status.can_fit, "a delivered document can be refit");
    assert!(!status.can_open, "no advertised open => canOpen is false");
    assert!(!status.can_new && !status.can_save && !status.can_plot);
    assert!(!status.loading, "a synchronous install is not 'loading'");
    assert_eq!(status.error, None, "a clean open reports no error");
}
#[test]
pub(crate) fn an_advertised_open_is_reported_as_can_open() {
    let capabilities = HostCapabilities {
        open: true,
        ..HostCapabilities::default()
    };
    let (_platform, session) = open(capabilities);
    assert!(
        session.snapshot(None, None, 0).can_open,
        "canOpen follows the advertised capability, not a guess"
    );
}
#[test]
pub(crate) fn line_reaches_the_command_router() {
    // The whole point of this phase: the desktop command vocabulary must be
    // admitted by a session built inside the browser carrier.
    let (_platform, session) = open(HostCapabilities::default());
    session.command("LINE").expect("LINE must be admitted");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.error, None, "LINE started no error");
    let tool = status.tool.expect("LINE begins a draw capture");
    assert!(
        tool.key.starts_with("draw."),
        "the active tool is a draw capture: {}",
        tool.key
    );
    // The capture really owns the session: a second LINE is refused by the host
    // (one capture at a time), not by this layer.
    session
        .command("CANCEL")
        .expect("an active capture cancels");
    assert!(session.snapshot(None, None, 0).tool.is_none());
}
#[test]
pub(crate) fn an_unknown_command_is_refused_by_name_and_changes_nothing() {
    let (_platform, session) = open(HostCapabilities::default());
    let before = session.snapshot(None, None, 0);
    let error = session.command("FLOOPY").unwrap_err();
    assert!(
        error.starts_with("unsupported CAD command") && error.contains("FLOOPY"),
        "the refusal names the command: {error}"
    );
    let after = session.snapshot(None, None, 0);
    assert_eq!(after.document_label, before.document_label);
    assert_eq!(after.error, None, "a refused name is not a session error");
    assert!(after.tool.is_none(), "a refused name starts no tool");
}
#[test]
pub(crate) fn tick_and_canvas_metrics_are_callable_once_a_surface_is_reported() {
    let (platform, session) = open(HostCapabilities::default());
    // The host's own contract: an unmapped surface is an explicit refusal, never
    // a canvas of invented size.
    let refused = session.tick().unwrap_err();
    assert!(!refused.is_empty(), "the refusal carries a reason");

    platform.surface().report([800.0, 600.0], 1.0);
    session
        .set_canvas_metrics([800.0, 600.0], 1.0)
        .expect("valid logical metrics are accepted");
    session.tick().expect("a mapped surface ticks");
    // A clear/restore cycle is the real resize path and must stay tickable.
    platform.surface().clear();
    assert!(session.tick().is_err());
    platform.surface().report([1024.0, 768.0], 2.0);
    session.set_canvas_metrics([1024.0, 768.0], 2.0).unwrap();
    session.tick().expect("the resized surface ticks");
}
#[test]
pub(crate) fn the_bytes_entry_refuses_a_contradictory_or_unnamed_document() {
    let platform = BrowserPlatform::new();
    let mut with_path = options();
    with_path.drawing = Some(std::path::PathBuf::from("/tmp/other.dwg"));
    let refused = CadSession::from_bytes(
        with_path,
        platform.host_platform(HostCapabilities::default()),
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        BytesDocument::new(SYNTHETIC_LABEL, SYNTHETIC),
    );
    assert!(
        matches!(refused, Err(CadError::InvalidInput(_))),
        "a path plus bytes is a contradictory document source"
    );

    let refused = CadSession::from_bytes(
        options(),
        platform.host_platform(HostCapabilities::default()),
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        BytesDocument::new("   ", SYNTHETIC),
    );
    assert!(
        matches!(refused, Err(CadError::InvalidInput(_))),
        "a blank label is refused"
    );
}
#[test]
pub(crate) fn an_unparseable_document_fails_the_bytes_entry_explicitly() {
    // Never a fake success: garbage bytes fail the construction (the previous
    // document is untouched, which is what the caller's live session relies on).
    let platform = BrowserPlatform::new();
    let refused = CadSession::from_bytes(
        options(),
        platform.host_platform(HostCapabilities::default()),
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        BytesDocument::new("garbage.dwg", b"this is not a DWG file"),
    );
    assert!(
        refused.is_err(),
        "an unparseable file must not report success"
    );
}
