#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn backend_kind(actual: ActiveBackend) -> ActiveBackendKind {
    match actual {
        ActiveBackend::WebGpu => ActiveBackendKind::WebGpu,
        ActiveBackend::WebGl2 => ActiveBackendKind::WebGl2,
        ActiveBackend::Native => ActiveBackendKind::Native,
    }
}
pub(crate) fn preference_choice(preference: BackendPreference) -> cad_app::BackendChoice {
    match preference {
        BackendPreference::Auto => cad_app::BackendChoice::Auto,
        BackendPreference::WebGpu => cad_app::BackendChoice::WebGpu,
        BackendPreference::WebGl2 => cad_app::BackendChoice::WebGl2,
    }
}
pub type IncomingDocument = Rc<RefCell<Option<Arc<DrawingDatabase>>>>;
pub fn space_selection(space: &SpaceId) -> Option<SpaceSelection> {
    match space {
        SpaceId::Model => Some(SpaceSelection::Model),
        SpaceId::Paper(layout) => Some(SpaceSelection::Paper(*layout)),
        SpaceId::Block(_) => None,
    }
}
/// Host scheduling boundary. Implementations may enqueue a redraw or arrange a
/// CPU preparation poll, but the engine never owns or invokes a UI event loop.
pub trait RenderWake {
    fn request_redraw(&self);
    fn request_preparation(&self);
}
#[derive(Clone, Debug, PartialEq)]
pub struct ViewSnapshot {
    pub document: DocumentId,
    pub space: SpaceSelection,
    pub camera: Camera,
    pub mode: ProjectionKind,
    pub canvas_size: [f64; 2],
    /// Placement of the camera canvas inside the render target, in logical px
    /// from the target's top-left.
    ///
    /// `None` means "the canvas is the target" (legacy/direct renderer callers
    /// and every host whose native child surface is exactly the CAD rect).
    /// `Some(origin)` means `canvas_size` is a visible sub-rect of a larger
    /// target (Android's full-window surface under the WebView chrome); the
    /// orthographic camera centre is translated so the rect, not the target,
    /// is framed centred. A `Some` origin of `[0,0]` with equal sizes is
    /// accepted and is a no-op.
    pub canvas_origin: Option<[f64; 2]>,
    /// The colour this view's frames clear the canvas to, as linear channel
    /// values (the renderer's own colour space). It is a display preference the
    /// host resolves per active space — a plain value, not a configuration
    /// dependency — and the default is the renderer's documented opaque black.
    pub clear_color: [f32; 4],
    /// Procedural analytic image-based lighting for the PBR channel (ADR-0044).
    ///
    /// The renderer hands this straight to `Renderer::set_ibl_enabled` before
    /// encoding the frame, so it is uniform data only: a change repaints through
    /// the ordinary snapshot inequality/`view_revision` path and never rebuilds
    /// the scene or a pipeline. `false` (the default) is the legacy
    /// `AMBIENT`-floor shading.
    pub ibl_enabled: bool,
    /// SketchUp **Shadows**: unit vector toward the document sun, in world
    /// space, or `None` for the renderer's camera-relative key light.
    ///
    /// Uniform data only (`Camera.light`), so a change repaints through the
    /// ordinary snapshot path and never rebuilds the scene. When
    /// [`Self::cast_shadows`] is set this vector also defines the shadow-map
    /// light direction; the two travel together because the host resolves both
    /// from the same document display record.
    pub sun: Option<[f64; 3]>,
    /// Whether this frame draws hard-edged cast shadows from [`Self::sun`].
    ///
    /// Resolved by the host from the document's `cast` flag **only for a 3D
    /// view**; the renderer additionally refuses it on a non-perspective
    /// projection. `false` is the default and renders exactly the pre-shadow
    /// pixels (the mesh shaders return a shadow factor of 1.0). Per-frame input:
    /// a change repaints without rebuilding the scene.
    pub cast_shadows: bool,
    /// SketchUp **Fog**: the distance band and colour, or `None`.
    ///
    /// Uniform data only (`Camera.fog_color`/`Camera.fog_range`): the visible
    /// shaders blend toward the colour as the fragment's distance from the eye
    /// goes from `start` to `end` model units.
    pub fog: Option<FogSnapshot>,
    /// Requested MSAA sample count for this frame: `1` (off), `2` or `4`.
    ///
    /// The host resolves `view.msaa.mode` into this value; it is a per-frame
    /// render input, not scene identity, so a change repaints through the ordinary
    /// snapshot inequality/`view_revision` path. The renderer clamps the request
    /// to what the device supports and reports the effective count. `1` is the
    /// default for direct/test renderer callers.
    pub msaa_samples: u32,
}
/// One frame's distance fog (SketchUp's Fog), in model units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogSnapshot {
    /// Target colour, linear channels in `[0, 1]`.
    pub color: [f32; 3],
    /// Distance where the fog begins.
    pub start: f64,
    /// Distance where geometry is fully fogged (`> start`).
    pub end: f64,
}
impl Default for ViewSnapshot {
    fn default() -> Self {
        Self {
            document: DocumentId(0),
            space: SpaceSelection::Model,
            camera: Camera::top_view_2d(),
            mode: ProjectionKind::TwoD,
            canvas_size: [1280.0, 800.0],
            canvas_origin: None,
            clear_color: [0.0, 0.0, 0.0, 1.0],
            ibl_enabled: false,
            sun: None,
            cast_shadows: false,
            fog: None,
            msaa_samples: 1,
        }
    }
}
/// Honest label for the deferred camera-only reference-grid refresh (never a fake
/// final-commit claim).
pub(crate) fn grid_refresh_label(pending: bool) -> &'static str {
    if pending {
        "grid-refresh-pending"
    } else {
        "grid-refresh-idle"
    }
}
pub(crate) fn viewport_world_bounds(snapshot: &ViewSnapshot) -> Option<(Point3, Point3)> {
    if snapshot.mode != ProjectionKind::TwoD
        || !snapshot
            .canvas_size
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
    {
        return None;
    }
    let params = snapshot.camera.camera2d_params().ok()?;
    if !params.world_per_px.is_finite() || params.world_per_px <= 0.0 {
        return None;
    }
    let half_width = snapshot.canvas_size[0] * params.world_per_px * 0.5;
    let half_height = snapshot.canvas_size[1] * params.world_per_px * 0.5;
    let bounds = (
        Point3 {
            x: params.center.x - half_width,
            y: params.center.y - half_height,
            z: params.center.z,
        },
        Point3 {
            x: params.center.x + half_width,
            y: params.center.y + half_height,
            z: params.center.z,
        },
    );
    [bounds.0.x, bounds.0.y, bounds.1.x, bounds.1.y]
        .iter()
        .all(|v| v.is_finite())
        .then_some(bounds)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BaseInputIdentity {
    pub(crate) drawing: usize,
    /// Authoritative database revision at the moment the identity was taken.
    ///
    /// Mixed in as an O(1) discriminator on top of the pointer so a base built
    /// from a different revision is a different base. Database edits go through
    /// the transaction/copy-on-write path (revision-bumping); the pointer alone
    /// is not treated as sufficient identity.
    pub(crate) revision: Option<cad_domain::Revision>,
    pub(crate) document: DocumentId,
    pub(crate) space: SpaceSelection,
    pub(crate) fonts_generation: u64,
    pub(crate) images_generation: u64,
    pub(crate) layers: LayerOverrideSet,
    /// The session display tokens the base build consumes (`WIPEOUTFRAME`,
    /// `FILL`, `QTEXT`, `VIEWRES`). Session state, but part of this identity
    /// because each changes the derived base primitives.
    pub(crate) display: DisplaySettings,
    /// Revision of the installed vendor derived-representation snapshot.
    ///
    /// The vendor overlay merges plugin-decoded primitives into the *base*
    /// batches without touching `cad-db` (so the authoritative revision stays
    /// the same). It must still be part of this identity: otherwise a settled
    /// plugin pass replaces the resident base content while the base
    /// publication revision does not advance, the upload is misclassified as a
    /// suffix-only commit (only the overlay is staged), and the next
    /// selection/flags commit asks the renderer to keep more base batches than
    /// it actually holds (`StaleResult` → the presenter fails the GPU device).
    pub(crate) vendor: Option<u64>,
    /// Allocation identity of the installed vendor snapshot (catches a
    /// replacement that happens to reuse a revision number).
    pub(crate) vendor_identity: usize,
}
impl BaseInputIdentity {
    pub(crate) fn from_state(state: &State) -> Self {
        // The published base is built from `scene_drawing`, not the newest
        // `incoming`: a header-only document publish must not invalidate the
        // resident scene (and `resident_scene_presentable` must stay true).
        let incoming = state.scene_drawing.borrow();
        let drawing = incoming.as_ref();
        Self {
            drawing: drawing.map_or(0, |drawing| Arc::as_ptr(drawing) as usize),
            revision: drawing.map(|drawing| drawing.revision()),
            document: state.view.document,
            space: state.view.space,
            fonts_generation: state.fonts_generation,
            images_generation: state.images_generation,
            layers: state.layers.clone(),
            display: state.display,
            vendor: state.vendor.as_ref().map(|store| store.revision()),
            vendor_identity: state
                .vendor
                .as_ref()
                .map_or(0, |store| std::sync::Arc::as_ptr(store) as usize),
        }
    }
}
/// Default camera-settle timeout for the deferred reference-grid refresh
/// (camera-only pan/zoom/rotate). See [`State::grid_refresh_pending`].
pub(crate) const CAMERA_SETTLE_TIMEOUT: Duration = Duration::from_millis(250);
/// Default navigation-pause timeout: while camera changes keep arriving, the
/// progressive walk draws at most the first page per change and pauses; after
/// this much quiet it resumes to completion. Kept separate from the 250 ms grid
/// settle so the final image starts filling before the grid refresh commits.
pub(crate) const NAVIGATION_SETTLE_TIMEOUT: Duration = Duration::from_millis(120);
pub(crate) struct State {
    /// The newest authoritative document, including document-header-only
    /// updates. Reads that need the latest metadata (space validation, entity
    /// flags) use this.
    pub(crate) incoming: IncomingDocument,
    /// The document allocation the **published/prepared scene** was built from.
    ///
    /// A header-only write publishes a new [`Self::incoming`] without touching
    /// this field: the scene content is unchanged, so the published base stays
    /// current (`BaseInputIdentity`, the preparation key and
    /// `resident_scene_presentable` all read this, not `incoming`). A real scene
    /// change updates both.
    pub(crate) scene_drawing: IncomingDocument,
    pub(crate) controller: CadSceneController,
    pub(crate) view: ViewSnapshot,
    pub(crate) fonts: Option<Arc<FontEngine>>,
    pub(crate) images: Option<Arc<DecodedImageCache>>,
    /// Derived vendor display snapshot (display-only; never `cad-db` state).
    pub(crate) vendor: Option<Arc<VendorRepresentationStore>>,
    pub(crate) fonts_generation: u64,
    pub(crate) images_generation: u64,
    pub(crate) layers: LayerOverrideSet,
    /// The session display tokens fed to the scene controller (`WIPEOUTFRAME`,
    /// `FILL`, `QTEXT`, `VIEWRES`). A flip rebuilds the base, because each
    /// changes the derived primitives the base is made of.
    pub(crate) display: DisplaySettings,
    pub(crate) overlays: OverlayInputs,
    pub(crate) overlay_revision: u64,
    /// Monotonic revision of the **scene identity**. Advances only when an input
    /// that changes the published scene advances (drawing, document, space, layer
    /// overrides, font/image resources, or overlay batches). Camera-only changes
    /// (pan/zoom, mode, canvas size) deliberately do **not** advance it: the
    /// published scene stays valid because every overlay batch is world-space
    /// geometry that renders correctly under any camera.
    pub(crate) input_revision: u64,
    /// Monotonic revision of the **flags publication** (entity-level
    /// selection/hover/hidden). It advances only when the resolved flag set
    /// changes and is stamped onto the published scene as
    /// [`controller::PreparedScene::flags_revision`]. It deliberately does not
    /// touch `input_revision` (scene identity) or `content_revision` (preparation
    /// token): a flags-only change keeps the published scene current and never
    /// schedules a worker preparation. A global counter (not the controller's)
    /// keeps it monotonic across worker candidates that carry stale counters.
    pub(crate) flags_publication_revision: u64,
    /// Monotonic revision of the **full preparation input**, including the
    /// camera-derived `viewport_bounds`. It is the async preparation token and
    /// publication gate: it advances on every input change (scene-identity
    /// changes *and* camera-only viewport-bounds changes), so a pan still
    /// schedules a background re-prepare of the reference grid without
    /// invalidating the current ready scene.
    pub(crate) content_revision: u64,
    /// Monotonic revision of the authoritative view (camera/space). Advances only
    /// when the view actually changes, and tags every presented frame.
    pub(crate) view_revision: u64,
    /// Content revision of the last published scene; guards against publishing
    /// the same preparation input twice.
    pub(crate) prepared_token: Option<u64>,
    /// Scene-identity revision (`input_revision`) at the moment the last scene was
    /// published. The published scene is current iff this equals the live
    /// `input_revision`, which is what carves camera-only changes out of scene
    /// invalidation.
    pub(crate) prepared_identity: Option<u64>,
    pub(crate) observed_drawing: usize,
    /// Latest admitted drawing-edit receipt (see [`DrawingEditReceipt`]).
    ///
    /// Retained until the authoritative drawing `Arc` changes (a new/unrelated
    /// drawing clears it) or a newer receipt replaces it. A same-`Arc`
    /// `sync_render` never erases it: the receipt is an append hint for the
    /// *next* preparation, not a one-shot side effect of a sync call.
    pub(crate) latest_edit: Option<DrawingEditReceipt>,
    pub(crate) scene_publication_revision: u64,
    pub(crate) base_publication_revision: u64,
    pub(crate) published_base_identity: Option<BaseInputIdentity>,
    pub(crate) runtime: CadRenderRuntime,
    /// The GPU memory budget policy a host configured through
    /// [`RenderSessionHandle::set_gpu_budget_config`].
    ///
    /// `None` until a host sets one: the renderer then keeps its own
    /// environment-derived policy ([`GpuBudgetConfig::from_env`]). A stored
    /// policy is re-applied after every device attach, because
    /// [`CadRenderRuntime::attach_with_gpu_time`] constructs a **fresh**
    /// renderer that would otherwise silently fall back to the environment.
    pub(crate) gpu_budget_config: Option<GpuBudgetConfig>,
    /// Whether the accelerated vertex-stage storage copy of the scene is
    /// allowed (`view.gpuStorage.disabled` inverted).
    ///
    /// The draw tier is chosen **once per device**, and
    /// [`CadRenderRuntime::attach_with_gpu_time`] constructs a fresh renderer,
    /// so the choice is recorded here and re-applied at every attach. A live
    /// change therefore applies at the next device attach (a new window or a
    /// restart), never mid-frame.
    pub(crate) gpu_storage_enabled: bool,
    /// The host's requested MSAA sample count for the next device attach
    /// (`1`/`2`/`4`). A fresh renderer is constructed on every attach, so the
    /// request is re-applied there.
    pub(crate) msaa_samples: u32,
    /// Adapter-reported MSAA counts (empty = WebGPU guarantee `1`/`4`), also
    /// re-applied on every attach.
    pub(crate) msaa_supported_samples: Vec<u32>,
    pub(crate) preference: BackendPreference,
    pub(crate) redraw_requests: u64,
    pub(crate) stopped: bool,
    pub(crate) view_diagnostic: Option<String>,
    /// A camera-only (pan/zoom/rotate) change moved the viewport world bounds and
    /// its reference-grid re-prepare is **deferred** until the navigation settles:
    /// during a gesture the published scene keeps its old grid extent instead of
    /// re-preparing on every step. Cleared only when the content revision advances
    /// (a settle commit, or any immediate/non-camera input), so it can never report
    /// a fake final commit.
    pub(crate) grid_refresh_pending: bool,
    /// When the deferred camera-only refresh was last (re)armed.
    pub(crate) last_camera_change: Option<Instant>,
    /// Camera-settle timeout. `Duration::ZERO` disables the deferral entirely
    /// (today's immediate behaviour); it is also the test kill-switch.
    pub(crate) settle_timeout: Duration,
    /// A camera-only navigation gesture is active: the progressive walk is
    /// paused after the first page of each camera change and resumes once the
    /// view has been quiet for `navigation_settle_timeout`.
    pub(crate) navigation_pause_pending: bool,
    /// Navigation-pause timeout. `Duration::ZERO` disables the pause (immediate
    /// continuation) and is the test kill-switch.
    pub(crate) navigation_settle_timeout: Duration,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) preparation: NativePreparation,
}
impl Default for State {
    fn default() -> Self {
        Self {
            incoming: Rc::new(RefCell::new(None)),
            scene_drawing: Rc::new(RefCell::new(None)),
            controller: CadSceneController::default(),
            view: ViewSnapshot::default(),
            fonts: None,
            images: None,
            vendor: None,
            fonts_generation: 0,
            images_generation: 0,
            layers: LayerOverrideSet::new(),
            display: DisplaySettings::default(),
            overlays: OverlayInputs::default(),
            overlay_revision: 0,
            input_revision: 0,
            flags_publication_revision: 0,
            content_revision: 0,
            view_revision: 0,
            prepared_token: None,
            prepared_identity: None,
            observed_drawing: 0,
            latest_edit: None,
            scene_publication_revision: 0,
            base_publication_revision: 0,
            published_base_identity: None,
            runtime: CadRenderRuntime::default(),
            gpu_budget_config: None,
            gpu_storage_enabled: true,
            msaa_samples: 1,
            msaa_supported_samples: Vec::new(),
            preference: BackendPreference::Auto,
            redraw_requests: 0,
            stopped: false,
            view_diagnostic: None,
            grid_refresh_pending: false,
            last_camera_change: None,
            settle_timeout: CAMERA_SETTLE_TIMEOUT,
            navigation_pause_pending: false,
            navigation_settle_timeout: NAVIGATION_SETTLE_TIMEOUT,
            #[cfg(not(target_arch = "wasm32"))]
            preparation: NativePreparation::default(),
        }
    }
}
