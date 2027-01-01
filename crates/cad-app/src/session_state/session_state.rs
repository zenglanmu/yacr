#![allow(unused_imports, unused_macros)]
use super::*;

pub struct SessionState {
    pub document: DocumentId,
    pub(crate) mode: AppMode,
    pub active_space: SpaceId,
    pub selection: SelectionSet,
    /// The current table cell under the pointer (contract: [`crate::table_cell`]),
    /// or `None` when no cell is picked.
    ///
    /// Session-only "where the user is pointing": never persisted, never a
    /// revision bump, and cleared whenever the selection is replaced (so it can
    /// never address a cell of a table that is no longer selected). The click
    /// path stamps it through [`Self::set_table_cell`] after the `SELECT`
    /// command, because that command is what replaces the selection.
    pub table_cell: Option<crate::table_cell::TableCellSelection>,
    /// Session 2D constraint relations (ADR-0054); cleared on New/Open/Close.
    pub constraint_relations: Vec<ConstraintRelation>,
    /// Session assembly mates; persisted in `tables/mates.json`.
    pub assembly_mates: Vec<crate::AssemblyMate>,
    /// Editable BOM table per paper sheet.
    pub drawing_bom: Vec<crate::DrawingBomTable>,
    /// Extra BOM columns.
    pub bom_columns: Vec<crate::BomColumn>,
    /// Derived BOM columns (minor 50).
    pub bom_derived: Vec<crate::BomDerivedColumn>,
    /// Named BOM templates (minor 54).
    pub bom_templates: Vec<crate::BomTemplatePreset>,
    /// Document-level drawing revision rows (minor 80).
    pub revisions: Vec<crate::RevisionRow>,
    /// Rollback marker (`tables/feature-rollback.json`, minor 42).
    pub feature_rollback: Vec<crate::FeatureRollbackMark>,
    /// Weldment rows (`tables/weldment*.json`).
    pub weldment_members: Vec<crate::WeldmentMember>,
    pub weldment_caps: Vec<crate::WeldmentEndCap>,
    pub weldment_gussets: Vec<crate::WeldmentGusset>,
    /// Weldment weld beads (`tables/weldment-welds.json`, minor 47).
    pub weldment_welds: Vec<crate::WeldmentWeld>,
    /// Weldment catalog (minor 48).
    pub weld_profiles: Vec<crate::WeldProfile>,
    /// Weld symbols (`tables/weldment-symbols.json`, minor 53).
    pub weld_symbols: Vec<crate::WeldSymbol>,
    /// Applied history (`tables/feature-history.json`, minor 38).
    pub feature_history: Vec<crate::feature_history::FeatureHistoryRow>,
    /// Temporary layer visibility. Never the drawing's layer table (F03).
    pub layer_overrides: LayerOverrideSet,
    /// Session hidden set (`HIDEOBJECTS`/`ISOLATEOBJECTS`); never persisted; filtered from picking and published as `OverlayInputs.hidden`.
    pub hidden_entities: SelectionSet,
    /// Session active view-filter names (`VIEWFILTER APPLY`/`CLEAR`/
    /// `DELETE`; `VIEWTEMPLATE APPLY`); never persisted. Kept strictly sorted
    /// and unique; projected as `cad_status.activeViewFilters`. An empty list
    /// projects as absent (`None`).
    pub active_view_filters: Vec<String>,
    /// Bounded session-only in-place block edit (`REFEDIT`); contract: [`crate::app_refedit`].
    pub refedit: RefEditSession,
    /// Bounded session-only block-definition edit (`BEDIT`); contract: [`crate::app_block_edit`].
    pub block_edit: BlockEditSession,
    /// The `SSX` Express-Tool selection filter being edited; session-only and applied by replacing [`Self::selection`].
    pub ssx_filter: crate::ssx::SsxFilter,
    /// Bounded `LAYERP` layer-state history; session only.
    pub layer_history: LayerOverrideHistory,
    /// Named layer states (`LAYERSTATE`), saved with the drawing
    /// (`variables.layer_states`); the session store is the live owner.
    pub layer_states: LayerStates,
    /// Named page setups (`PAGESETUP SAVE|RENAME|DELETE`), saved with the
    /// drawing (`variables.page_setups`); the session store is the live owner.
    pub page_setups: PageSetupLibrary,
    /// Session-only named views (`VIEW` / `VIEWGO`), at most 32.
    pub view_states: ViewStates,
    /// The open pan/orbit run for `ZOOM PREVIOUS`; session only.
    pub(crate) navigation_step: Option<NavigationStepKind>,
    /// The explicit continuous gesture bracket (`phase begin`…`phase end`)
    /// currently open, e.g. one frontend pinch gesture; session only.
    ///
    /// While open, the gesture's own pan/zoom/orbit sub-commands merge into one
    /// `ZOOM PREVIOUS`/`VIEWBACK` step and only the explicit end, a cancel, or an
    /// unrelated command closes it.
    pub(crate) navigation_gesture: Option<NavigationStepKind>,
    /// Session-only `TEXTMASK` pairs; group data lives in the document.
    pub textmask_groups: EntityGroups,
    /// Document-wide `REGEN` stamp. REDRAW uses `generation` instead.
    pub regen_generation: u64,
    /// `VPMAX`/`VPMIN` session marker; never drawing data.
    pub(crate) maximized_viewport: Option<LayoutViewportRef>,
    /// Session `CVPORT` markers per paper layout; never persisted.
    pub(crate) viewport_markers: ViewportMarkers,
    /// Session-only `VIEWRES` percentage and `VSCURRENT` style token.
    pub view_extras: ViewExtras,
    /// Session-only drafting flags (`QTEXT`, `FILL`, `TFRAMES`, ...).
    pub drafting_extras: DraftingExtras,
    /// Session-only stored MIRROR/OFFSET capture options (`MIRRTEXT`, erase, OFFSET distance/layer). Defaults keep the legacy payloads exactly.
    pub modify_options: ModifyOptions,
    /// Session-only named UCS table, `UCS Previous` stack and active UCS display
    /// name. The active plane itself is `Viewport::work_plane`.
    pub ucs: UcsState,
    /// Whether the last PressPull face pick was made with Ctrl (copy the face).
    /// Set at the pick, consumed by the command, and reset on the next pick.
    pub press_pull_copy: bool,
    /// The distance of the last successful PressPull (double-click repeat).
    pub last_press_pull_distance: Option<f64>,

    pub tool: ToolState,
    /// The dynamic-input lock set for the live drawing step (`cad_status.dynamicInput.locked`).
    ///
    /// Session-only and transient: set by the `dynLock*` typed tool-parameter keys
    /// while a drawing capture projects the matching field, read by
    /// [`SessionState::dyn_input_hint`] and applied by
    /// [`SessionState::constrained_point`] to the preview and the commit alike.
    /// Every tool/step transition clears it, and it never touches the document.
    pub(crate) dyn_lock: crate::dyn_input::DynLock,
    /// The seven dynamic-input preference tokens (`DYNPIVIS`, `DYNPICOORDS`,
    /// `DYNPIFORMAT`, `DYNDIGRIP`, `DYNDIVIS`, `DYNTOOLTIPS`, `DYNINFOTIPS`).
    ///
    /// Mirrored from the host's persisted `interaction.*` preferences on
    /// startup and document replacement; the command layer reads this mirror and
    /// the host syncs a changed value back to the preference store. Never a
    /// drawing value.
    pub(crate) dyn_settings: crate::session_state::DynInputSettings,
    /// The `DIMASSOC` dimension-associativity switch (`2` default): whether a
    /// newly created entity-picked radial, diameter, arc-length or jogged
    /// large-radius dimension records its bounded CIRCLE/ARC source.
    ///
    /// Mirrored from the host's persisted `dimAssoc` preference on startup and
    /// document replacement; the dimension creation paths read this mirror and
    /// the host settings write (through `SETVAR`/`SYSVDLG`) keeps it in step.
    /// Never a drawing value; `0`/`1` only stop new records and never clear an
    /// existing one.
    pub(crate) dim_assoc: u8,
    /// The `HPASSOC` hatch-associativity switch (`1` default): whether newly
    /// created hatches record their boundary source association.
    ///
    /// Mirrored from the host's persisted `hatchAssoc` preference on startup and
    /// document replacement; the HATCH creation paths read this mirror and the
    /// host settings write (through `SETVAR`/`SYSVDLG`) keeps it in step. Never a
    /// drawing value.
    pub(crate) hatch_assoc: bool,
    /// The `HPGAPTOL` hatch gap tolerance (`0.0` default, world units): open
    /// `LINE`/`ARC` boundary chains whose free endpoints are within this
    /// distance are bridged by straight segments when a new hatch is created.
    ///
    /// Mirrored from the host's persisted `hpgapTol` preference on startup and
    /// document replacement; the HATCH creation paths read this mirror and the
    /// host settings write (through `SETVAR`/`SYSVDLG`) keeps it in step. Never
    /// a drawing value; `0.0` bridges nothing.
    pub(crate) hpgap_tol: f64,
    /// The `VPLAYEROVERRIDESMODE` switch (`1` default): whether paper viewport
    /// layer overrides apply to display and plot.
    ///
    /// Mirrored from the host's persisted `vplayerOverridesMode` preference on
    /// startup and document replacement; the display build and plot paths read
    /// this mirror and the host settings write (through `SETVAR`/`SYSVDLG`)
    /// keeps it in step. Never a drawing value; `0` never prevents storing
    /// overrides.
    pub(crate) vplayer_overrides_mode: bool,
    /// The `ZOOMWHEEL` switch (`0` default): whether the mouse wheel's zoom
    /// direction is reversed (wheel forward zooms out, backward zooms in).
    ///
    /// Mirrored from the host's persisted `zoomWheel` preference on startup and
    /// document replacement; the host's wheel handler reads this mirror and the
    /// settings write (through `SETVAR`/`SYSVDLG`) keeps it in step. Never a
    /// drawing value.
    pub(crate) zoom_wheel_reversed: bool,
    /// The `LAYEREVALCTL` switch (`1` default): mirrored from the host's
    /// persisted `layerEvalCtl` preference. Stored and reported only; this build
    /// has no unreconciled-layer filter or new-layer notification consumer.
    pub(crate) layer_eval_ctl: bool,
    /// The `SHOWLAYERUSAGE` switch (`0` default): mirrored from the host's
    /// persisted `showLayerUsage` preference. The Layers palette reads it to
    /// indicate unused layers.
    pub(crate) show_layer_usage: bool,
    /// The `VISRETAINMODE` bitcode (`0` default): mirrored from the host's
    /// persisted `visRetainMode` preference. When `VISRETAIN` is `1`, each set
    /// bit makes the xref merge reload that one layer property from the
    /// referenced drawing; unset bits keep the host value.
    pub(crate) vis_retain_mode: u16,
    /// The Layer Settings saved in the drawing (`LAYEREVAL`,
    /// `LAYERNOTIFY`, `VISRETAIN`, `XREFOVERRIDE`; minor 76). Carried into and
    /// restored from `variables.file_settings` by [`SessionState::persisted_file_settings`]
    /// and [`SessionState::restore_file_settings`].
    pub(crate) layer_drawing: LayerDrawingSettings,
    /// A block name supplied by the typed `INSERT <name>` / `BLOCK <name>` form.
    ///
    /// Applied as the capture's terminal text as soon as its point complement is complete (one click then places/defines the named block); cleared on every
    /// tool lifecycle transition, so it can never leak into another capture.
    pub(crate) pending_tool_text: Option<String>,
    /// Generation incremented whenever an active tool lifecycle is replaced.
    pub tool_generation: u64,
    pub generation: u64,
    /// Recorded CAD backend preference; the host rebuilds the render session.
    pub backend: BackendChoice,
    /// The session's active layer for new drawing entities (spec F-EDIT).
    ///
    /// Purely session state: it selects where [`CommandId::CreateLine`] / [`CommandId::CreateCircle`] place a new entity and never mutates the
    /// drawing's layer table. The default is layer `0`, which every drawing is required to have; a create naming a layer the database does not contain
    /// is an explicit `InvalidInput` rather than a silent fallback.
    pub active_layer: LayerId,
    /// The session's current **dimension style name** (`DIMSTYLE SET <name>`).
    ///
    /// Creation resolves this row's values through
    /// [`cad_db::DrawingDatabase::resolve_dim_style`]; an absent row is a named
    /// refusal (`dimstyle.missing`), never a fallback to another style.
    pub current_dim_style: String,
    /// The session's current **multileader style name** (`MLEADERSTYLE SET`).
    pub current_mleader_style: String,
    /// The session-scoped typed tool parameters (ADR 0016 decision A).
    ///
    /// Session/display state only — **never** a persisted config. The general
    /// channel replaces ADR 0015 decision C's narrow `polygon_sides` sysvar: every
    /// parameter starts at its documented default ([`ToolParameter::default_value`],
    /// e.g. `PolygonSides` = 4, AutoCAD's `POLYSIDES` initial value) and is set
    /// only through the typed `SetToolParameter` request (per-parameter range/kind
    /// validation, out of range is an explicit refusal, never a silent clamp). The
    /// values survive a tool switch and a cancel (sysvar semantics), are **not**
    /// reset by a document edit, and return to the defaults only when the session
    /// is rebuilt (a new blank document or a document replacement).
    pub(crate) tool_parameters: ToolParameterStore,
    /// Whether object snapping is active for this session (ADR 0014).
    ///
    /// Session state only: toggling it writes no database and creates no
    /// history entry. The default is `true`; it is deliberately independent of
    /// the persisted `view.overlays.snapHints` preference, which only controls
    /// whether resolved hints are drawn.
    pub(crate) snap_enabled: bool,
    /// The session object-snap **mode bitcode** (`OSMODE`), default
    /// [`SessionState::DEFAULT_OSNAP_MODE`] = **4133** — AutoCAD 2024's
    /// documented initial value.
    ///
    /// Session state only: writing it never touches the drawing, the revision
    /// or `cad-history`. The six bits the host snap engine models filter its
    /// candidates by kind: endpoint (1), midpoint (2), center (4), quadrant
    /// (16), intersection (32) and perpendicular (128). The other bits (node 8,
    /// insertion 64, tangent 256, nearest 512, geometric center 1024, apparent
    /// intersection 2048, extension 4096, parallel 8192 and the suppress bit
    /// 16384) are **stored and preserved verbatim** but take no part in the
    /// filter, because the engine produces no candidate kind for them. The
    /// master switch [`Self::snap_enabled`] (F3/`OSNAP`) still wins: when it is
    /// off no candidate is returned regardless of the bitcode.
    pub(crate) osnap_mode: u16,
    /// The session Quick Properties mode (`QPMODE`), default
    /// [`SessionState::DEFAULT_QP_MODE`] = **-1** — AutoCAD 2024's documented
    /// initial value.
    ///
    /// Session state only: writing it never touches the drawing, the revision
    /// or `cad-history`. `0` turns the automatic Quick Properties palette off
    /// for every selected object, `1` turns it on for every object, `2` means
    /// "only objects with CUI-supported quick properties" (this build has no
    /// CUI object list, so its behaviour is the same as `1` for all objects),
    /// and a negative value is stored verbatim with the behaviour of off. The
    /// chrome reads this token; it never mirrors it locally.
    pub(crate) qp_mode: i16,
    /// The session Quick Properties location mode (`QPLOCATION`), default
    /// [`SessionState::DEFAULT_QP_LOCATION`] = **0** (cursor-dependent).
    ///
    /// Session state only: `0` = display relative to the cursor, `1` = fixed
    /// position. Stored and projected verbatim; this build does not yet move
    /// the floating window with the pointer, so the stored value alone does
    /// not change the palette placement.
    pub(crate) qp_location: u8,
    /// The session selection-cycling value (`SELECTIONCYCLING`), default
    /// [`SessionState::DEFAULT_SELECTION_CYCLING`] = **0** — AutoCAD's documented
    /// initial value.
    ///
    /// Session/registry state only: writing it never touches the drawing, the
    /// revision or `cad-history`. `0` turns the overlapping-object display options
    /// off, `1` shows a badge plus the fixed candidate list box, `2` opens the
    /// floating candidate dialog instead of the list box (both drawn from the
    /// real candidate rows), and a negative value is the documented "off, but
    /// the setting is stored". The chrome reads this token; it never mirrors it
    /// locally.
    pub(crate) selection_cycling: i16,
    /// The session `PICKADD` value (`PICKADD`), default
    /// [`SessionState::DEFAULT_PICKADD`] = **2** (add mode; the documented
    /// initial value).
    ///
    /// User-settings / registry-style state only: writing it never touches the
    /// drawing, the revision or `cad-history`. `0`/`3` replace the selection set
    /// on an ordinary click, `1`/`2` add to it; Shift inverts the mode. The
    /// chrome reads this token and the host's `cad_status.systemVariables`
    /// projection; it never mirrors it locally.
    pub(crate) pickadd: i16,
    /// Whether the display grid overlay is enabled for this session (`GRID`,
    /// F7).
    ///
    /// Session state; the host snapshot saves it in the `.ymodel` header
    /// (`variables.file_settings.grid`), and toggling it writes no database,
    /// produces no history entry and schedules no ChangeSet. The default is
    /// `false`. It is
    /// deliberately independent of the persisted `view.overlays.grid`
    /// preference: the host draws the grid only when **both** this switch and
    /// that preference are on (see `cad_host`'s render sync). This is the
    /// **display** grid only — grid snap (AutoCAD's `SNAP`/F9) is the separate
    /// [`SessionState::snap_grid_enabled`] switch.
    pub(crate) grid_enabled: bool,
    /// Whether **grid snap** is active for this session (`SNAP`, F9).
    ///
    /// Session state; the host snapshot saves it in the `.ymodel` header
    /// (`variables.file_settings.snap`), and toggling it writes no database,
    /// produces no history entry and schedules no ChangeSet. The default is **`false`**,
    /// matching AutoCAD's initial `SNAP` off. While on, a captured point is
    /// quantised to the nearest multiple of [`SessionState::snap_spacing`] in X
    /// and Y, before the `ORTHO` constraint — see [`crate::snap`] for the exact
    /// rule, the half-away-from-zero tie rule and the documented
    /// object-snap → grid-snap → ortho order. It never moves a point in Z and it
    /// is neither object snap (`snap_enabled`) nor the display grid
    /// (`grid_enabled`).
    pub(crate) snap_grid_enabled: bool,
    /// The session **snap spacing** in drawing units (AutoCAD's `SNAPUNIT`).
    ///
    /// Session sysvar state saved in the `.ymodel` header
    /// (`variables.file_settings.snap_unit`) and never derived from the
    /// drawing's units. The default is [`crate::snap::DEFAULT_SNAP_SPACING`]
    /// (10.0 drawing units — this build's declared choice, since AutoCAD's
    /// initial value comes from the template and is unknowable here). Only the
    /// typed `SNAPUNIT <value>` path writes it, and only a finite, strictly
    /// positive value is stored: anything else is an explicit refusal, never a
    /// silent clamp. A tool switch, a cancel and a document edit leave it
    /// untouched; only a session rebuild resets it to the default.
    pub(crate) snap_spacing: f64,
    /// Whether the `ORTHO` drafting constraint is active for this session
    /// (`ORTHO`, F8).
    ///
    /// Session state; the host snapshot saves it in the `.ymodel` header
    /// (`variables.file_settings.ortho`), and toggling it writes no database,
    /// produces no history entry and schedules no ChangeSet. The default is **`false`**, matching
    /// AutoCAD's initial `ORTHO` off. While on, the next point entry (a drawing
    /// capture or a measurement pick) is constrained to a horizontal or vertical
    /// direction from the tool's previous captured point — see
    /// [`crate::ortho`] for the exact rule, the horizontal tie rule and the
    /// documented "applied after object snap and grid snap" ordering. It never
    /// moves a point in Z and it is not grid snap
    /// ([`SessionState::snap_grid_enabled`]).
    pub(crate) ortho_enabled: bool,
    /// The `AUTOSNAP` bitcode (initial `63`): the AutoSnap marker/tooltip/magnet
    /// bits stored verbatim, plus polar tracking (bit `8`) and object snap
    /// tracking (bit `16`).
    ///
    /// Only the polar bit changes behaviour in this build; the object snap
    /// tracking bit is stored and preserved (OTRACK is not implemented). Session
    /// state only: no database write, no history entry, no ChangeSet. See
    /// [`crate::polar`] for the tracking rule and
    /// [`SessionState::set_polar_tracking_enabled`] for the `ORTHO` exclusion.
    pub(crate) autosnap: u16,
    /// The polar angle increment in degrees (`POLARANG`, initial `90`).
    pub(crate) polar_increment: f64,
    /// The additional polar angles (`POLARADDANG`, initially empty, at most
    /// [`crate::polar::MAX_POLAR_ADDITIONAL_ANGLES`] entries in `[0, 360)`).
    pub(crate) polar_additional: Vec<f64>,
    /// The `POLARMODE` bitcode (initial `0`): relative measurement (`1`), object
    /// snap tracking with polar settings (`2`), additional angles (`4`) and
    /// SHIFT-to-acquire (`8`).
    pub(crate) polar_mode: u16,
    /// The `POLARDIST` polar-snap distance (initial `0`, meaning "use
    /// `SNAPUNIT`").
    pub(crate) polar_distance: f64,
    /// The `SNAPTYPE` snap style: `0` grid snap (initial), `1` PolarSnap.
    pub(crate) snap_type: u8,
    /// Whether idle pointer movement previews the entity under the cursor.
    ///
    /// Session/display state only: toggling it writes no database, produces no
    /// history entry and schedules no ChangeSet. The default is **`true`**, which
    /// matches AutoCAD's `SELECTIONPREVIEW` initial value `3` (on while no
    /// command is active and at "Select objects" prompts). It can be turned off
    /// with the `HOVERPREVIEW` selector. AutoCAD has no hover timer, so the
    /// dwell (`hover_dwell_ms`) remains an explicit deviation, not parity. The
    /// preview never affects object-snap markers, which stay gated on an active
    /// point prompt.
    pub(crate) hover_preview: bool,
    /// How long a resolved hover must stay stable before it is tinted, in
    /// milliseconds (default **20**).
    ///
    /// **Explicit deviation from AutoCAD**, not a parity claim: AutoCAD defines
    /// no dwell (its highlight is immediate and only distance/pickbox-gated).
    /// The owner asked for a deferred highlight so a fast sweep paints nothing,
    /// then lowered the default from 300 ms to 20 ms — about one frame at 60 Hz,
    /// which filters jitter and tiny sweeps without suppressing a fast sweep.
    /// `0` restores the immediate highlight (the documented escape hatch). Read
    /// only when the preview is enabled; object-snap markers are unaffected.
    pub(crate) hover_dwell_ms: u64,
    /// The last structured measurement result produced in this session (F06).
    ///
    /// Set when a measurement is evaluated (auto-completed or explicitly
    /// confirmed). Cleared when the session is rebuilt for new content.
    pub(crate) last_measurement: Option<MeasurementRecord>,
    /// Last measurement choice retained even while no measurement is active.
    pub(crate) selected_measurement_kind: MeasurementToolKind,
    /// The guide a guide-mode measurement writes on completion, or `None`.
    ///
    /// Cleared by every tool lifecycle transition; consumed by the measurement
    /// commit before `complete_tool` clears the capture.
    pub(crate) guide_mode: Option<crate::GuideMode>,
    /// In-process entity clipboard (Phase 8).
    ///
    /// Holds clones of the selected entities (with their display state); it is
    /// **never** the OS/system clipboard. It is cleared whenever the document
    /// content is replaced (`HostController::reset_for_new_content` rebuilds the
    /// session), so a paste can never cross documents. `COPYCLIP`/`CUTCLIP` and
    /// `COPYBASE`/`CUTBASE` capture here; `PASTECLIP` inserts fresh-id clones
    /// translated by `insertion − clipboard_base` and `PASTEORIG` inserts them at
    /// their original coordinates.
    pub(crate) clipboard: Vec<ClipboardEntry>,
    /// The base point captured by `COPYBASE`/`CUTBASE`, if any (AutoCAD's "Specify
    /// base point").
    ///
    /// `None` for a clipboard captured by `COPYCLIP`/`CUTCLIP`, and also after a
    /// clear (it is reset together with [`Self::clipboard`]). `PASTECLIP`
    /// translates by `insertion − clipboard_base.unwrap_or(origin)`, so a clipboard
    /// with no base pastes relative to the world origin, exactly like the two
    /// commands' documented behaviour; `PASTEORIG` ignores it entirely.
    pub(crate) clipboard_base: Option<Point3>,
    /// The entities removed by the last ERASE, for `OOPS`.
    ///
    /// `None` until an ERASE commits a delete; a second ERASE replaces it, and
    /// the first OOPS consumes it. Restored entities get **fresh ids** — the
    /// database id allocator never reuses an id — so an OOPS restore is a new
    /// copy, not the same row back.
    pub(crate) last_erase: Option<EraseSnapshot>,
    /// The bounded multiline style table (`MLSTYLE`).
    ///
    /// The session owns it while a document is open and it feeds `MLINE`'s
    /// spacing; it is saved in the drawing (`.ymodel`
    /// `variables.multiline_styles`) and restored on open. See
    /// [`crate::ml_style`] for the cap and the exact refusals.
    pub ml_styles: crate::MultilineStyleStore,
    /// `SYSVARMONITOR`'s session-only watch set (never drawing data).
    pub sysvar_monitor: SysVarMonitor,
    /// The `MULTIPLE` repeat request, if one is armed.
    ///
    /// Session state only: the host's capture-confirm funnel reads it and
    /// re-opens the same draw/edit capture until `Esc`/`CANCEL`, a failure or
    /// [`crate::MULTIPLE_MAX_REPEATS`]. Nothing is written to the drawing.
    pub(crate) multiple: Option<MultipleRepeat>,
    /// Repetitions already run by the current `MULTIPLE` arm (the bounded-loop
    /// counter; reset by arming and by clearing).
    pub(crate) multiple_repeats: u32,
}
/// CAD backend preference shared by UI, app state and hosts (spec §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendChoice {
    Auto,
    WebGpu,
    WebGl2,
}
