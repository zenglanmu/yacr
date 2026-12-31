#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) struct FakeFiles {
    pub(crate) events: RefCell<Vec<FileEvent>>,
}
impl PlatformFiles for FakeFiles {
    fn begin_open(&self) -> CadResult<()> {
        Ok(())
    }
    fn begin_open_target(&self, _target: &FileTarget) -> CadResult<()> {
        Ok(())
    }
    fn begin_save(&self, _purpose: SavePurpose, _name: &str) -> CadResult<()> {
        Err(CadError::Unsupported("save unsupported".into()))
    }
    fn write_atomic(&self, _target: &FileTarget, _bytes: &[u8]) -> CadResult<()> {
        Err(CadError::Unsupported("write unsupported".into()))
    }
    fn set_source(&self, _target: Option<&FileTarget>) {}
    fn poll(&self) -> Vec<FileEvent> {
        std::mem::take(&mut self.events.borrow_mut())
    }
}
pub(crate) struct FakeConfig;
impl ConfigStore for FakeConfig {
    fn load_config(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn load_preference(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn persist_preference(&self, _text: &str) -> CadResult<()> {
        Ok(())
    }
}
/// A config store returning fixed texts, for the startup-seeding contracts.
pub(crate) struct StaticConfig {
    pub(super) config: ConfigLoad,
    pub(super) preference: ConfigLoad,
}
impl StaticConfig {
    pub(crate) fn preference(text: &str) -> Self {
        Self {
            config: ConfigLoad::Absent,
            preference: ConfigLoad::Text {
                path: "preference.json".to_string(),
                text: text.to_string(),
            },
        }
    }
}
impl ConfigStore for StaticConfig {
    fn load_config(&self) -> ConfigLoad {
        self.config.clone()
    }
    fn load_preference(&self) -> ConfigLoad {
        self.preference.clone()
    }
    fn persist_preference(&self, _text: &str) -> CadResult<()> {
        Ok(())
    }
}
/// Build a session with an injected config store.
pub(crate) fn session_with_config(config: Rc<dyn ConfigStore>) -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.config_store = config;
    CadSession::new(options(), host_platform, RenderSessionHandle::default())
        .expect("session builds")
}
pub(crate) struct FakeSurface;
impl SurfaceSource for FakeSurface {
    fn surface(&self) -> Option<SurfaceMetrics> {
        Some(SurfaceMetrics {
            logical: [800.0, 600.0],
            origin: [0.0, 0.0],
            scale: 1.0,
            safe_insets: [0.0; 4],
        })
    }
}
/// A `SurfaceSource` whose metrics a test mutates, standing in for a live
/// host surface (each app host owns its own platform surface).
#[derive(Clone, Default)]
pub(crate) struct MutableSurface {
    metrics: Rc<Cell<Option<SurfaceMetrics>>>,
}
impl MutableSurface {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn set_metrics(&self, metrics: SurfaceMetrics) {
        self.metrics.set(Some(metrics));
    }
}
impl SurfaceSource for MutableSurface {
    fn surface(&self) -> Option<SurfaceMetrics> {
        self.metrics.get()
    }
}
pub(crate) struct FakeResources;
impl cad_host::HostResources for FakeResources {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
}
/// A strategy that always refuses, so `CadSession::new` must propagate.
pub(crate) struct FailingResources;
impl cad_host::HostResources for FailingResources {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Err(CadError::Unsupported("no font resolver".into()))
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Err(CadError::Unsupported("no image resolver".into()))
    }
}
pub(crate) fn platform(files: Rc<FakeFiles>) -> HostPlatform {
    HostPlatform {
        files,
        config_store: Rc::new(FakeConfig),
        surface: Rc::new(FakeSurface),
        resources: Rc::new(FakeResources),
        capabilities: HostCapabilities {
            open: true,
            new: true,
            save: false,
            plot: false,
            import_worker: false,
        },
    }
}
/// A file sink whose save picker **opens but never resolves**, so the host holds
/// its pending-save slot exactly like a live desktop dialog awaiting a target.
pub(crate) struct PendingSaveFiles;
impl PlatformFiles for PendingSaveFiles {
    fn begin_open(&self) -> CadResult<()> {
        Ok(())
    }
    fn begin_open_target(&self, _target: &FileTarget) -> CadResult<()> {
        Ok(())
    }
    fn begin_save(&self, _purpose: SavePurpose, _name: &str) -> CadResult<()> {
        Ok(())
    }
    fn write_atomic(&self, _target: &FileTarget, _bytes: &[u8]) -> CadResult<()> {
        Err(CadError::Unsupported("write unsupported".into()))
    }
    fn set_source(&self, _target: Option<&FileTarget>) {}
    fn poll(&self) -> Vec<FileEvent> {
        Vec::new()
    }
}
pub(crate) fn options() -> HostOptions {
    HostOptions {
        fonts: Vec::new(),
        fonts_dir: None,
        images_dir: None,
        headless: true,
        drawing: None,
        // tests keep the historical demo document
        document_at_start: StartDocument::Demo,
        size: [800.0, 600.0],
    }
}
pub(crate) fn session(files: Rc<FakeFiles>) -> CadSession {
    CadSession::new(options(), platform(files), RenderSessionHandle::default())
        .expect("session builds")
}
/// A session built over a caller-supplied platform (e.g. different capability
/// flags or a different file sink).
pub(crate) fn session_with_platform(host_platform: HostPlatform) -> CadSession {
    CadSession::new(options(), host_platform, RenderSessionHandle::default())
        .expect("session builds")
}
/// A session whose authoritative drawing carries the given paper layouts.
///
/// Each entry is `(layout id, display name, partial reason)`: `None` creates a
/// drawable layout with **no** viewports (supported), while `Some(reason)` adds
/// one `Partial` viewport so `layout_descriptors` reports its own stable,
/// code-prefixed reason. The drawing is installed directly (tests only); the
/// session's document slot stays the same.
pub(crate) fn session_with_layouts(layouts: &[(u128, &str, Option<&str>)]) -> CadSession {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    for (id, name, partial) in layouts {
        let viewports = partial
            .map(|reason| {
                vec![cad_db::PaperViewport {
                    clip: vec![
                        cad_domain::Point3 {
                            x: 0.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        cad_domain::Point3 {
                            x: 100.0,
                            y: 50.0,
                            z: 0.0,
                        },
                        cad_domain::Point3 {
                            x: 100.0,
                            y: 0.0,
                            z: 0.0,
                        },
                    ],
                    model_to_paper: cad_domain::Transform3::scale(100.0),
                    completeness: cad_domain::Completeness::Partial(vec![(*reason).to_string()]),
                    layer_overrides: std::collections::BTreeMap::new(),
                    frame: None,
                    source_handle: None,
                    locked: false,
                    hide_plot: false,
                    off: false,
                }]
            })
            .unwrap_or_default();
        builder
            .insert_layout(cad_db::Layout {
                id: cad_domain::LayoutId(*id),
                name: (*name).to_string(),
                viewports,
            })
            .expect("layout fixture inserts");
    }
    let drawing = builder.finish().expect("layout fixture builds");
    {
        let mut controller = session.core.controller.borrow_mut();
        let document_id = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the session's document")
            .drawing = Arc::new(drawing);
    }
    session
}
/// A session whose authoritative drawing carries the given external references.
///
/// Each entry is `(name, raw path, resolved path, status, reason, overlay,
/// depth)`. The drawing is installed directly (tests only); the session's
/// document slot stays the same.
pub(crate) type ReferenceFixture<'a> = (
    &'a str,
    &'a str,
    Option<&'a str>,
    cad_db::ExternalReferenceStatus,
    Option<&'a str>,
    bool,
    u32,
);
/// Build a session over a drawing carrying the given xref metadata.
pub(crate) fn session_with_references(references: &[ReferenceFixture<'_>]) -> CadSession {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    for (name, raw_path, resolved_path, status, reason, overlay, depth) in references {
        builder
            .insert_external_reference(cad_db::ExternalReference {
                name: (*name).to_string(),
                raw_path: (*raw_path).to_string(),
                resolved_path: resolved_path.map(str::to_string),
                // Fixtures carry no xref-owned block: the projection does not
                // read provenance, only the metadata fields.
                block: None,
                overlay: *overlay,
                depth: *depth,
                status: *status,
                reason: reason.map(str::to_string),
                path_type: None,
            })
            .expect("xref fixture inserts");
    }
    let drawing = builder.finish().expect("xref fixture builds");
    {
        let mut controller = session.core.controller.borrow_mut();
        let document_id = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the session's document")
            .drawing = Arc::new(drawing);
    }
    session
}
/// A session with the idle hover preview explicitly pinned ON (it now defaults
/// on, but the pin keeps these contracts independent of the default) and the
/// dwell disabled, so the existing hover contracts observe the immediate
/// highlight.
pub(crate) fn hover_enabled_session(files: Rc<FakeFiles>) -> CadSession {
    let session = session(files);
    {
        let mut controller = session.core.controller.borrow_mut();
        controller.session.set_hover_preview(true);
        controller.session.set_hover_dwell_ms(0);
    }
    assert!(
        session.core.controller.borrow().hover_preview_enabled(),
        "the helper pinned the preview flag on"
    );
    session
}
/// A session whose surface source is mutable, so a test can change the
/// reported CAD rect exactly like a frontend resize handler.
pub(crate) fn session_with_surface(files: Rc<FakeFiles>, surface: MutableSurface) -> CadSession {
    let mut host_platform = platform(files);
    host_platform.surface = Rc::new(surface);
    CadSession::new(options(), host_platform, RenderSessionHandle::default())
        .expect("session builds")
}
/// The active viewport's logical canvas size (what `Camera::zoom_at` anchors
/// against).
pub(crate) fn canvas_logical_size(session: &CadSession) -> [f64; 2] {
    let c = session.core.controller.borrow();
    c.application
        .workspace
        .viewports
        .get(&c.viewport_id)
        .expect("an active viewport")
        .logical_size
}
pub(crate) fn probe(kind: InputKind) -> ProbeInput {
    ProbeInput {
        sequence: 1,
        kind,
        x: None,
        y: None,
        dx: None,
        dy: None,
        scale: None,
        width: None,
        height: None,
        dpr: None,
        button: None,
        shift: None,
        control: None,
        device: None,
        phase: None,
    }
}
pub(crate) fn move_input(x: f32, y: f32) -> ProbeInput {
    let mut input = probe(InputKind::PointerMove);
    input.x = Some(x);
    input.y = Some(y);
    input
}
/// A pointer input of `kind` at a canvas-local logical position.
pub(crate) fn pointer_at(
    kind: InputKind,
    sequence: u64,
    position: [f64; 2],
    button: Option<i32>,
) -> ProbeInput {
    let mut input = probe(kind);
    input.sequence = sequence;
    input.x = Some(position[0] as f32);
    input.y = Some(position[1] as f32);
    input.button = button;
    input
}
/// The press state of a fresh primary press at `down`.
pub(crate) fn primary_press(down: [f64; 2]) -> PointerPress {
    PointerPress {
        button: PointerButton::Primary,
        down,
        dragged: false,
    }
}
/// The canvas-local logical pixel a world point projects to in the session's
/// active view (the same projection the host picks with).
pub(crate) fn screen_of(session: &CadSession, world: cad_domain::Point3) -> [f64; 2] {
    let c = session.core.controller.borrow();
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    viewport
        .camera
        .world_to_screen(world, viewport.logical_size)
        .expect("the 2D plan view projects the world point")
}
/// The session's active viewport camera.
pub(crate) fn viewport_camera(session: &CadSession) -> cad_app::Camera {
    let c = session.core.controller.borrow();
    c.application.workspace.viewports[&c.viewport_id].camera
}
/// A world point on the demo document's circle rim (a circle is pickable on
/// its circumference only, per ADR-0012 §8).
pub(crate) fn demo_circle_rim(session: &CadSession) -> cad_domain::Point3 {
    let c = session.core.controller.borrow();
    let drawing = c.drawing().expect("the demo document");
    let (center, radius) = drawing
        .model_space()
        .iter()
        .find_map(|entity| match &entity.geometry {
            cad_domain::SemanticGeometry::Circle { center, radius, .. } => Some((*center, *radius)),
            _ => None,
        })
        .expect("the demo document has a circle");
    cad_domain::Point3 {
        x: center.x + radius,
        y: center.y,
        z: center.z,
    }
}
