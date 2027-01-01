#![allow(unused_imports, unused_macros)]
use super::*;

pub struct Document {
    pub id: DocumentId,
    pub drawing: Arc<DrawingDatabase>,
    pub identity: DocumentIdentity,
    pub units: UnitContext,
    pub resource_keys: Vec<String>,
    /// Object-level compatibility report records for this document
    /// (ADR-0037 D11/D14).
    ///
    /// Persisted host metadata, not database content: `DrawingDatabase` never
    /// reads it. One record per import, plus one per successful Save As export
    /// (`record_export_report`, bounded to the newest `host::MAX_EXPORT_RECORDS`
    /// rows) so the file just written carries its own report into the next
    /// `.ymodel` save.
    pub compat: Vec<serde_json::Value>,
    /// Import provenance rows (`tables/sources.json`, ADR-0037 D11).
    ///
    /// Persisted host metadata: one row per import naming the source identity,
    /// the connector and the source checksum. It **never** stores raw source
    /// bytes — those stay a separate, explicit `raw/source-*.bin` decision.
    pub sources: Vec<serde_json::Value>,
    /// Where this document stands relative to its file (ADR-0037 D2/D12).
    ///
    /// Not drawing content: the database never sees an archive (D1). It stays on
    /// the document slot because `saved_revision`/`open_revision` are per-document
    /// facts, not per-command ones.
    pub persistence: PersistenceState,
}

impl Document {
    /// The document revision the save/dirty layer uses.
    ///
    /// A real database commit advances `drawing.revision`; a header-only write
    /// advances `metadata_offset`. Both are one document revision.
    pub fn revision(&self) -> Revision {
        Revision(
            self.drawing
                .revision()
                .0
                .saturating_add(self.persistence.header.revision_offset),
        )
    }

    /// Record one header-only edit and return its new document revision.
    pub fn note_header_change(&mut self) -> Revision {
        self.persistence.header.revision_offset =
            self.persistence.header.revision_offset.saturating_add(1);
        self.revision()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayStyle {
    Wireframe,
    Shaded,
    ShadedWithEdges,
}
#[derive(Debug)]
pub struct Viewport {
    pub id: ViewportId,
    pub document: DocumentId,
    pub camera: Camera,
    /// The observation mode; `TwoD` stores the camera to restore on switch-back.
    pub view_mode: ViewMode2d3d,
    pub work_plane: WorkPlane,
    pub logical_size: [f64; 2],
    pub dpi_scale: f64,
    pub clip: Option<Bounds3>,
    pub style: DisplayStyle,
    /// The BIM plan view's view range (top/cut/bottom/depth and optional
    /// crop), or `None` for no range.
    ///
    /// This is **view state**, not drawing data: it never writes `cad-db`, the
    /// document revision or history. It applies only in 2D plan mode; the scene
    /// builder clips above the cut and below the view depth and draws the cut
    /// contour.
    pub view_range: Option<cad_domain::ViewRange>,
    /// Bounded history of discrete view snapshots for `ZOOM PREVIOUS`
    /// ([`crate::zoom_history`]): per viewport, session state only, never
    /// persisted.
    pub zoom_history: ZoomHistory,
    /// `REDRAW` refresh stamp: advanced without touching the camera, the
    /// drawing or the `ZOOM PREVIOUS` history.
    pub refresh_generation: u64,
    /// `REGEN` regeneration stamp: the host may invalidate its derived scene
    /// cache when this advances. No database write or revision bump.
    pub regen_generation: u64,
}
/// Whether the viewport observes the drawing in 2D (plan) or 3D.
///
/// The switch is *lossless*: entering 3D snapshots the exact 2D camera, and a
/// switch back restores it bit-for-bit rather than re-deriving a top view
/// (audit F13 "回到 2D"). A fresh viewport starts in 2D.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewMode2d3d {
    /// Plan view. Carries the camera to restore after a 3D excursion.
    TwoD { saved: Camera },
    /// 3D orbit view. Carries the 2D camera captured when the excursion began.
    ThreeD { saved_2d: Camera },
}
impl ViewMode2d3d {
    /// The kind without the saved camera payload.
    pub fn kind(&self) -> ProjectionKind {
        match self {
            ViewMode2d3d::TwoD { .. } => ProjectionKind::TwoD,
            ViewMode2d3d::ThreeD { .. } => ProjectionKind::ThreeD,
        }
    }

    /// The 2D camera that a switch back to plan will restore.
    pub fn saved_2d_camera(&self) -> Camera {
        match self {
            ViewMode2d3d::TwoD { saved } => *saved,
            ViewMode2d3d::ThreeD { saved_2d } => *saved_2d,
        }
    }
}
impl Viewport {
    pub fn new(id: ViewportId, document: DocumentId, logical_size: [f64; 2]) -> Self {
        let camera = Camera::top_view_2d();
        Viewport {
            id,
            document,
            camera,
            view_mode: ViewMode2d3d::TwoD { saved: camera },
            work_plane: xy_work_plane(0.0),
            logical_size,
            dpi_scale: 1.0,
            clip: None,
            style: DisplayStyle::Wireframe,
            view_range: None,
            zoom_history: ZoomHistory::new(),
            refresh_generation: 0,
            regen_generation: 0,
        }
    }

    /// World units per logical pixel in the top-down 2D view.
    pub fn world_per_px(&self) -> f64 {
        match self.camera.projection {
            Projection::Orthographic { scale } => scale.max(camera::MIN_ORTHO_SCALE),
            Projection::Perspective { .. } => 1.0,
        }
    }

    /// Map a canvas point in logical pixels to a world point on the work plane.
    ///
    /// `logical` is measured from the top-left of the CAD content rectangle with
    /// y growing downwards (the screen/pointer convention); the world y axis
    /// points up, so the sign flips. The camera target sits at the rectangle
    /// centre. This is the inverse of the 2D view mapping and is the function a
    /// host uses to turn a measurement pick into a real point.
    ///
    /// Returns `None` for a non-finite or degenerate input rather than producing
    /// a fabricated point (audit B17/B24).
    pub fn screen_to_world(
        &self,
        logical: [f64; 2],
        canvas_logical_size: [f64; 2],
    ) -> Option<Point3> {
        if self.work_plane.is_world_xy() {
            // Preserve the exact historical 2D plan mapping for the canonical
            // world XY orientation (all existing fixtures and pixel tests).
            return self
                .camera
                .screen_to_plan_world(logical, canvas_logical_size)
                .map(|p| Point3 {
                    z: self.work_plane.origin.z,
                    ..p
                });
        }
        // A tilted/rotated UCS: intersect the camera ray with the active plane.
        // In a 3D perspective view this is the true pick; a camera looking
        // edge-on at the plane has no defined pick (None, never a guess).
        let ray = self.camera.screen_to_ray(logical, canvas_logical_size)?;
        cad_domain::ray_work_plane(ray, &self.work_plane)
    }

    /// Switch the observation mode, preserving the 2D camera on a round trip.
    ///
    /// Entering `ThreeD` snapshots the current 2D camera and promotes the
    /// projection to perspective. Returning `TwoD` restores the exact camera
    /// captured on the way in, so the round trip is lossless.
    pub fn set_view_mode(&mut self, mode: ViewMode2d3d) -> CadResult<()> {
        match mode {
            ViewMode2d3d::ThreeD { saved_2d } => {
                if self.camera.projection.is_orthographic() {
                    self.camera.projection =
                        Projection::perspective(camera::DEFAULT_PERSPECTIVE_FOV_RADIANS)?;
                }
                self.view_mode = ViewMode2d3d::ThreeD { saved_2d };
                Ok(())
            }
            ViewMode2d3d::TwoD { saved } => {
                self.camera = saved;
                self.view_mode = ViewMode2d3d::TwoD { saved };
                Ok(())
            }
        }
    }
}
pub struct PreviewState {
    pub viewport: ViewportId,
    pub geometry: Vec<SemanticGeometry>,
}
#[derive(Default)]
pub struct Workspace {
    pub documents: BTreeMap<DocumentId, Document>,
    pub viewports: BTreeMap<ViewportId, Viewport>,
}
pub struct Command {
    pub schema_version: u32,
    pub id: CommandId,
    pub document: DocumentId,
    pub viewport: ViewportId,
    pub payload: CommandPayload,
}
#[derive(Debug)]
pub struct CommandOutcome {
    pub objects: Vec<ObjectId>,
    pub changes: Option<Arc<ChangeSet>>,
    pub diagnostics: Vec<Diagnostic>,
    /// Structured measurement result, when the command produced one (spec F06).
    ///
    /// Strictly a **measurement**: `ID` produces [`PointReport`] instead, so a
    /// consumer can never mistake a coordinate report for a measured scalar.
    pub measurement: Option<MeasurementRecord>,
    /// The `ID` point-coordinate report, when the command produced one.
    ///
    /// `None` for every other command, including every real measurement.
    pub point_report: Option<PointReport>,
}
impl CommandOutcome {
    pub fn none() -> Self {
        CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: Vec::new(),
            measurement: None,
            point_report: None,
        }
    }
}
/// Independent undo/redo availability for one document.
///
/// UI layers must bind undo and redo to their own flags (audit U11); reading
/// this snapshot is a pure operation and never emits a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HistoryAvailability {
    pub can_undo: bool,
    pub can_redo: bool,
}
pub struct Application {
    pub workspace: Workspace,
    pub history: BTreeMap<DocumentId, History>,
    pub measurement: MeasurementEngine,
    pub query: QueryService,
    /// Open SQL transactions (one per document). `COMMIT` replays the staged
    /// diff through the ordinary drawing transaction; this field never holds
    /// archive bytes and is never persisted.
    pub(crate) sql_sessions: crate::sql::SqlSessions,
    /// Latest settled vendor derived-representation snapshot.
    ///
    /// Display and measurement both read this same immutable store; it is not
    /// document state and is replaced/cleared with the pass. `None` means the
    /// carrier has no settled vendor pass (or the document was replaced).
    pub vendor_representations: Option<Arc<crate::vendor::VendorRepresentationStore>>,
    /// The injected solid modeler (ADR-0036 phase C1).
    ///
    /// Injected by the **carrier**, never built here: `cad-app` links no
    /// modelling kernel. `None` means this carrier has none, and every primitive
    /// command refuses with `unsupported-runtime: solid-modeler` instead of
    /// fabricating a body. The modeler is stateless (content in, content out), so
    /// it is shared as `Arc` and holds no document state.
    pub(crate) solid_modeler: Option<Arc<dyn cad_kernel_adapter::SolidModeler>>,
    /// The injected solid tessellator (ADR-0036 P2.1c part 1).
    ///
    /// Injected by the **carrier** exactly like the modeler, and `None` is the
    /// honest default: without it a body keeps the neutral tessellator, which
    /// draws a NURBS face as a missing face by name instead of a mesh. The seam is
    /// trait-only, so no kernel type crosses into `cad-app`.
    pub(crate) solid_tessellator: Option<Arc<dyn cad_kernel_adapter::SolidTessellator>>,
    /// The single current background solid boolean (ADR-0036 phase C2).
    ///
    /// One slot per live controller (`Application` is 1:1 with a
    /// `HostController`). The worker only computes; the host publishes the body
    /// when it polls a current, non-stale result.
    pub(crate) solid_booleans: crate::tasks::SolidBooleanManager,
    /// The injected mesh modeler (ADR-0061, P-MESH-1a/1b).
    ///
    /// Injected by the **carrier** exactly like the solid modeler. `None` means
    /// this carrier has no mesh kernel and every mesh boolean/repair refuses
    /// with `unsupported-runtime: mesh-modeler` instead of fabricating geometry.
    pub(crate) mesh_modeler: Option<Arc<dyn cad_kernel_adapter::MeshModeler>>,
    /// The single current background mesh boolean/repair job.
    ///
    /// Booleans and repairs share one slot so they can never run at once; the
    /// host publishes the mesh only for a current, non-stale result.
    pub(crate) mesh_jobs: crate::tasks::MeshJobManager,
    /// The single current background `MAKE2D` job.
    ///
    /// The worker owns a frozen document snapshot; the application commits the
    /// flat polylines only when that snapshot is still current. One slot per
    /// controller: starting another MAKE2D supersedes the old job.
    pub(crate) make2d_jobs: crate::app_make2d::Make2DManager,
    /// The single current background `POINTCLOUDATTACH` decode job.
    ///
    /// The worker owns the host-read bytes and a frozen UCS/drawing identity;
    /// the host embeds the resource and creates the entity only when that
    /// identity is still current.
    pub(crate) point_cloud_attach_jobs: crate::tasks::PointCloudAttachManager,
    /// In-session `DRAWVIEW ... ROTATE <deg>` records keyed by
    /// `(document, layout, projected VIEW_<dir> copy layer)`: the rotation
    /// angle in degrees and the pre-rotation projected bounds centre the
    /// `DRAWVIEW` copy was spun about. `DRAWMODELITEMS` replays this extra
    /// paper-plane rotation on model points before mapping through the selected
    /// viewport. The records are saved in `tables/drawing-view-rotations.json`
    /// (`.ymodel` minor 99) for the current document and restored on archive
    /// install; they are cleared when the document is replaced or closed. An
    /// unrotated view or `ROTATE 0` records nothing and removes any stale entry
    /// for that layer.
    pub(crate) drawing_view_rotations:
        BTreeMap<(DocumentId, cad_domain::LayoutId, cad_domain::LayerId), (f64, (f64, f64))>,
    /// In-session model-document source-view records (`VIEWBASE`/`VIEWPROJ`)
    /// keyed by `(document, layout, visible copy layer)`: the recorded
    /// direction, scale, hidden flag, source entity ids, parent view layer and
    /// the own hidden copy layer. `VIEWPROJ` reads the parent's recorded
    /// sources and `VIEWUPDATE` rebuilds every record from the sources' current
    /// geometry. The records are saved in `tables/drawing-view-records.json`
    /// (`.ymodel` minor 127) for the current document and restored on archive
    /// install; they are cleared when the document is replaced or closed. A
    /// record whose copy layer no longer exists is stale session state: ignored
    /// by the commands and filtered out of saves until a redo restores the
    /// layer.
    pub(crate) drawing_view_records: BTreeMap<
        (DocumentId, cad_domain::LayoutId, cad_domain::LayerId),
        crate::app_drawing_viewbase::SourceViewRecord,
    >,
    /// Bytes of the last successful typed `WBLOCK` export, awaiting the
    /// session's host named-file write. Transient handoff, never persisted and
    /// cleared at the start of every WBLOCK command and when taken.
    pub(crate) wblock_output: Option<crate::WBlockOutput>,
    /// Bytes of the last successful typed `FLATSHOT EXPORT`, awaiting the
    /// session's host named-file write. Transient handoff, never persisted and
    /// cleared at the start of every FLATSHOT command and when taken.
    pub(crate) flatshot_output: Option<crate::FlatShotOutput>,
}
impl Default for Application {
    fn default() -> Self {
        Application::new()
    }
}
pub enum InputEvent {
    Pointer {
        logical_position: [f64; 2],
        contacts: u8,
    },
    Confirm,
    Cancel,
    Key {
        key: String,
        composing: bool,
        text_focus: bool,
    },
    ViewMetrics {
        logical_size: [f64; 2],
        dpi_scale: f64,
    },
}
pub trait Tool {
    fn handle(
        &mut self,
        event: InputEvent,
        session: &mut SessionState,
        preview: &mut PreviewState,
    ) -> CadResult<Option<Command>>;
}
