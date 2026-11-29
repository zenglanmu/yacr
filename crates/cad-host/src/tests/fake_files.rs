#![allow(unused_imports, unused_macros)]
use super::*;

/// A fake platform whose file events the test enqueues directly.
#[derive(Default)]
pub(crate) struct FakeFiles {
    pub(crate) events: RefCell<Vec<FileEvent>>,
    pub(crate) source: RefCell<Option<FileTarget>>,
    /// The target the last `set_recent_target` saw (host-hint contract).
    pub(crate) recent_target: RefCell<Option<FileTarget>>,
    /// The location hint `recent_location` answers, set by a test.
    pub(crate) location_hint: RefCell<Option<String>>,
    /// The target the last `begin_open_target` saw.
    pub(crate) opened_target: RefCell<Option<FileTarget>>,
}
impl PlatformFiles for FakeFiles {
    fn begin_open(&self) -> CadResult<()> {
        Ok(())
    }
    fn begin_open_target(&self, target: &FileTarget) -> CadResult<()> {
        *self.opened_target.borrow_mut() = Some(target.clone());
        Ok(())
    }
    fn begin_save(&self, _purpose: SavePurpose, _default_name: &str) -> CadResult<()> {
        Ok(())
    }
    fn write_atomic(&self, _target: &FileTarget, _bytes: &[u8]) -> CadResult<()> {
        Ok(())
    }
    fn set_source(&self, target: Option<&FileTarget>) {
        *self.source.borrow_mut() = target.cloned();
    }
    fn set_recent_target(&self, target: Option<&FileTarget>) {
        *self.recent_target.borrow_mut() = target.cloned();
    }
    fn recent_location(&self, _target: &FileTarget) -> Option<String> {
        self.location_hint.borrow().clone()
    }
    fn poll(&self) -> Vec<FileEvent> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
}
/// A fake platform that synthesizes the save target synchronously, the way the
/// browser host does (no native dialog).
#[derive(Default)]
pub(crate) struct SyncSaveFiles {
    pub(crate) events: RefCell<Vec<FileEvent>>,
    pub(crate) written: RefCell<Vec<(String, Vec<u8>)>>,
}
impl PlatformFiles for SyncSaveFiles {
    fn begin_open(&self) -> CadResult<()> {
        Ok(())
    }
    fn begin_open_target(&self, _target: &FileTarget) -> CadResult<()> {
        Ok(())
    }
    fn begin_save(&self, purpose: SavePurpose, default_name: &str) -> CadResult<()> {
        self.events.borrow_mut().push(FileEvent::SaveTarget {
            purpose,
            target: FileTarget {
                display_name: default_name.to_string(),
                opaque: format!("download://{default_name}"),
            },
        });
        Ok(())
    }
    fn write_atomic(&self, target: &FileTarget, bytes: &[u8]) -> CadResult<()> {
        self.written
            .borrow_mut()
            .push((target.display_name.clone(), bytes.to_vec()));
        Ok(())
    }
    fn set_source(&self, _target: Option<&FileTarget>) {}
    fn poll(&self) -> Vec<FileEvent> {
        std::mem::take(&mut *self.events.borrow_mut())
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
/// A config store that records every persisted preference projection, so a
/// clear's durable write can be asserted without a UI.
#[derive(Default)]
pub(crate) struct RecordingConfig {
    pub(crate) persisted: RefCell<Vec<String>>,
}
impl ConfigStore for RecordingConfig {
    fn load_config(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn load_preference(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn persist_preference(&self, text: &str) -> CadResult<()> {
        self.persisted.borrow_mut().push(text.to_string());
        Ok(())
    }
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
pub(crate) fn options() -> HostOptions {
    HostOptions {
        fonts: Vec::new(),
        fonts_dir: None,
        images_dir: None,
        headless: false,
        drawing: None,
        // tests keep the historical demo document
        document_at_start: StartDocument::Demo,
        size: [800.0, 600.0],
    }
}
pub(crate) fn capabilities(import_worker: bool) -> HostCapabilities {
    HostCapabilities {
        open: true,
        new: true,
        save: true,
        plot: true,
        import_worker,
    }
}
pub(crate) fn core_with_caps(
    files: Rc<dyn PlatformFiles>,
    capabilities: HostCapabilities,
) -> HostCore {
    let platform = HostPlatform {
        files,
        config_store: Rc::new(FakeConfig),
        surface: Rc::new(FakeSurface),
        resources: Rc::new(UnsupportedResources),
        capabilities,
    };
    HostCore::new(options(), platform, RenderSessionHandle::default()).unwrap()
}
pub(crate) fn core_with(files: Rc<FakeFiles>, import_worker: bool) -> HostCore {
    core_with_caps(files, capabilities(import_worker))
}
pub(crate) fn core() -> HostCore {
    core_with(Rc::new(FakeFiles::default()), false)
}
/// A core whose session has the idle hover preview explicitly pinned ON (it now
/// defaults on, but the pin keeps these contracts independent of the default)
/// and the dwell disabled (immediate highlight), so the existing aperture/tint
/// contracts are about the pickbox alone. The dwell has its own tests below.
pub(crate) fn hover_core() -> HostCore {
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.set_hover_preview(true);
        controller.session.set_hover_dwell_ms(0);
    }
    core
}
/// Install a deterministic instant source for the hover dwell and return the
/// millisecond counter the test advances. The seam returns
/// `base_instant + counter`; production uses `Instant::now`.
pub(crate) fn install_hover_clock(core: &mut HostCore) -> Rc<Cell<u64>> {
    let now_ms = Rc::new(Cell::new(0_u64));
    let clock = now_ms.clone();
    let base = std::time::Instant::now();
    core.set_hover_clock_for_test(Rc::new(move || {
        base + std::time::Duration::from_millis(clock.get())
    }));
    now_ms
}
pub(crate) fn core_with_config(config_store: Rc<dyn ConfigStore>) -> HostCore {
    core_with_config_and_render(config_store).0
}
/// [`core_with_config`] that also hands back the render session, so a settings
/// write can be shown to reach the renderer-policy seam without a device.
pub(crate) fn core_with_config_and_render(
    config_store: Rc<dyn ConfigStore>,
) -> (HostCore, RenderSessionHandle) {
    let platform = HostPlatform {
        files: Rc::new(FakeFiles::default()),
        config_store,
        surface: Rc::new(FakeSurface),
        resources: Rc::new(UnsupportedResources),
        capabilities: capabilities(false),
    };
    let render = RenderSessionHandle::default();
    let core = HostCore::new(options(), platform, render.clone()).unwrap();
    (core, render)
}
pub(crate) fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
pub(crate) fn select_entity(core: &HostCore, entity: cad_domain::EntityId) {
    let document = core.controller.borrow().document_id;
    core.controller
        .borrow_mut()
        .session
        .selection
        .replace([cad_app::selection::model_ref(document, entity)]);
}
pub(crate) fn line_endpoints(
    core: &HostCore,
    entity: cad_domain::EntityId,
) -> (cad_domain::Point3, cad_domain::Point3) {
    let drawing = core.controller.borrow().drawing().unwrap();
    match &drawing.entity(entity).unwrap().geometry {
        cad_domain::SemanticGeometry::Line { start, end } => (*start, *end),
        other => panic!("expected LINE geometry, got {other:?}"),
    }
}
pub(crate) fn add_two_lines(core: &HostCore) -> (cad_domain::EntityId, cad_domain::EntityId) {
    let mut controller = core.controller.borrow_mut();
    let first = controller.create_line(p(0.0, 0.0), p(1.0, 0.0)).unwrap();
    let second = controller.create_line(p(0.0, 10.0), p(1.0, 10.0)).unwrap();
    (
        cad_domain::EntityId(first.objects[0].0),
        cad_domain::EntityId(second.objects[0].0),
    )
}
pub(crate) fn run_controller_command(core: &HostCore, id: CommandId, payload: CommandPayload) {
    let mut controller = core.controller.borrow_mut();
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .execute(Command {
            schema_version: 1,
            id,
            document,
            viewport,
            payload,
        })
        .unwrap();
}
pub(crate) fn catalog(status: &StatusMessage) -> (&str, BTreeMap<String, String>) {
    match status {
        StatusMessage::Catalog { key, args } => (
            key.as_str(),
            args.iter()
                .map(|arg| (arg.key.clone(), arg.value.clone()))
                .collect(),
        ),
        other => panic!("expected a catalog status, got {other:?}"),
    }
}
pub(crate) fn touch(
    id: u64,
    phase: cad_app::interaction::PointerPhase,
    position: [f64; 2],
    metrics_revision: u64,
) -> InteractionRequest {
    InteractionRequest::Pointer {
        id: PointerId(id),
        kind: cad_app::interaction::PointerKind::Touch,
        phase,
        button: None,
        position: PointInput::CanvasLocal {
            logical_position: position,
            metrics_revision,
        },
        modifiers: cad_app::interaction::Modifiers::default(),
    }
}
pub(crate) fn mouse(
    id: u64,
    phase: cad_app::interaction::PointerPhase,
    position: [f64; 2],
    metrics_revision: u64,
) -> InteractionRequest {
    InteractionRequest::Pointer {
        id: PointerId(id),
        kind: cad_app::interaction::PointerKind::Mouse,
        phase,
        button: Some(PointerButton::Primary),
        position: PointInput::CanvasLocal {
            logical_position: position,
            metrics_revision,
        },
        modifiers: cad_app::interaction::Modifiers::default(),
    }
}
pub(crate) fn dispatch_pointer(core: &HostCore, request: InteractionRequest) {
    EngineClient::dispatch(core, EngineRequest::Interaction(request)).unwrap();
}
pub(crate) fn command(core: &HostCore, id: CommandId, payload: CommandPayload) -> Command {
    let c = core.controller.borrow();
    Command {
        schema_version: 1,
        id,
        document: c.document_id,
        viewport: c.viewport_id,
        payload,
    }
}
pub(crate) fn move_cursor_world(x: f64, y: f64) -> EngineRequest {
    EngineRequest::Interaction(InteractionRequest::MoveCursor(PointInput::World(p(x, y))))
}
pub(crate) fn install_fake_clock(core: &HostCore, value: Rc<Cell<f64>>) {
    let clock: Rc<dyn Fn() -> f64> = Rc::new(move || value.get());
    core.set_request_clock(clock).unwrap();
}
/// A platform whose `begin_open` re-enters the engine, to prove a service
/// callback cannot jump the synchronous write guard.
#[derive(Default)]
pub(crate) struct NestedProbeFiles {
    pub(crate) core: RefCell<Option<HostCore>>,
    pub(crate) reentries: Rc<Cell<usize>>,
}
impl PlatformFiles for NestedProbeFiles {
    fn begin_open(&self) -> CadResult<()> {
        if let Some(core) = self.core.borrow().as_ref() {
            assert!(matches!(
                EngineClient::dispatch(
                    core,
                    EngineRequest::Interaction(InteractionRequest::Cancel)
                ),
                Err(RequestError::Busy)
            ));
            assert!(matches!(
                EngineClient::submit(
                    core,
                    EngineClient::request_context(core),
                    EngineRequest::Interaction(InteractionRequest::Cancel)
                ),
                Err(RequestError::Busy)
            ));
            assert!(matches!(EngineClient::pump(core), Err(RequestError::Busy)));
            self.reentries.set(self.reentries.get() + 1);
        }
        Ok(())
    }
    fn begin_open_target(&self, _target: &FileTarget) -> CadResult<()> {
        Ok(())
    }
    fn begin_save(&self, _purpose: SavePurpose, _default_name: &str) -> CadResult<()> {
        Ok(())
    }
    fn write_atomic(&self, _target: &FileTarget, _bytes: &[u8]) -> CadResult<()> {
        Ok(())
    }
    fn set_source(&self, _target: Option<&FileTarget>) {}
    fn poll(&self) -> Vec<FileEvent> {
        Vec::new()
    }
}
pub(crate) fn drive_until_idle(core: &HostCore) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while core.loading() {
        assert!(
            std::time::Instant::now() < deadline,
            "open did not reach a terminal"
        );
        core.poll_loading().unwrap();
        core.render.poll_preparation().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}
/// Pan the active 2D viewport's camera by `dx` world units (what a drag produces).
pub(crate) fn pan_active_camera(core: &HostCore, dx: f64) {
    let mut c = core.controller.borrow_mut();
    let id = c.viewport_id;
    let viewport = c
        .application
        .workspace
        .viewports
        .get_mut(&id)
        .expect("the host always has an active viewport");
    viewport.camera.target.x += dx;
}
/// The canvas-local logical pixel a world point projects to in the active view.
pub(crate) fn screen_of(core: &HostCore, world: Point3) -> [f64; 2] {
    let c = core.controller.borrow();
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    viewport
        .camera
        .world_to_screen(world, viewport.logical_size)
        .expect("the 2D plan view projects the world point")
}
