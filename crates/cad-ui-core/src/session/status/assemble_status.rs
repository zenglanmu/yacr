#![allow(unused_imports, unused_macros)]
use super::*;

/// Assemble the frozen frontend status from already-derived inputs.
///
/// Pure so the empty-document capability rules are directly testable: without a
/// document there is no label, no entity count, no camera and no `FIT`. The
/// `selection` block is always carried, even when nothing is selected.
///
/// `capabilities` is the already-projected document capability block (see
/// [`document_capabilities`]); it is carried verbatim, never re-derived here.
/// `grip_drag` is likewise the host's own [`cad_host::HostCore::grip_drag_active`]
/// answer, passed in by the session that owns the host.
#[allow(clippy::too_many_arguments)]
pub(crate) fn assemble_status(
    has_document: bool,
    label: String,
    entity_count: Option<u64>,
    loading: bool,
    can_open: bool,
    capabilities: DocumentCapabilities,
    error: Option<String>,
    camera: Option<CadCamera>,
    backend: Option<String>,
    adapter: Option<String>,
    selection: CadSelection,
    import_count: u64,
    frame_count: u64,
    tool: Option<CadTool>,
    hover_preview: bool,
    snap_enabled: bool,
    grid_enabled: bool,
    snap_grid_enabled: bool,
    snap_spacing: f64,
    ortho_enabled: bool,
    ibl_enabled: bool,
    snap_kind: Option<String>,
    crosshair: bool,
    cursor_world: Option<[f64; 3]>,
    grip_drag: bool,
    layouts: Vec<CadLayoutTab>,
    active_space: CadActiveSpace,
    document_kind: Option<String>,
    sheet_format: Option<String>,
    drawing_bom: Option<CadDrawingBom>,
    theme: String,
    view: Option<CadViewOrientation>,
    ucs: Option<CadUcs>,
    navigation: CadNavigation,
    pending_prompt: Option<super::super::api_prompt::CadPendingPrompt>,
    document_ready: bool,
    open_summary: Option<CadOpenSummary>,
) -> CadStatus {
    CadStatus {
        document_label: has_document.then_some(label),
        entity_count,
        loading,
        import_progress: None,
        // The carrier overlays the live open stage; the assembler never invents
        // one, exactly like `import_progress`.
        open_progress: None,
        // The render session owns the live page/gate state; `CadSession::snapshot`
        // projects it (never inferred here).
        scene_load: None,
        document_ready,
        open_summary,
        // The session owns the document: `CadSession::snapshot` projects the
        // opened source's provenance and the interface domain onto these fields
        // (never inferred here).
        opened_source: None,
        application_domain: None,
        // Derived by `CadSession::snapshot` from the authoritative document;
        // the assembler carries the caller's honest value (None when there is
        // no document or document context to derive from).
        document_kind,
        // Derived by `CadSession::snapshot` from the active sheet's drawn
        // standard frame; `None` without a document, in model space or when
        // the active layout carries no standard frame.
        sheet_format,
        // Derived by `CadSession::snapshot` from the drawing's
        // `tables/worksets.json` record; `None` without a document or without a
        // worksets record.
        active_workset: None,
        // Derived by `CadSession::snapshot` from the same worksets record's
        // ordered list; `None` without a document or without a worksets record.
        worksets: None,
        // Derived by `CadSession::snapshot` from the drawing's
        // `tables/view-templates.json` rows; `None` without a document or
        // without a view template table.
        view_templates: None,
        // Derived by `CadSession::snapshot` from the drawing's
        // `tables/view-filters.json` rows; `None` without a document or
        // without a view filter table.
        view_filters: None,
        // Derived by `CadSession::snapshot` from the session active view-filter
        // list; `None` when no filter is active.
        active_view_filters: None,
        // Derived by `CadSession::snapshot` from the drawing's
        // `tables/keynote-library.json` rows; `None` without a document or
        // without a keynote library table.
        keynote_library: None,
        // Derived by `CadSession::snapshot` from the drawing's
        // `tables/project-info.json` record; `None` without a document or
        // without a project information record.
        project_info: None,
        // Derived by `CadSession::snapshot` from the drawing's
        // `tables/global-parameters.json` rows; `None` without a document or
        // without a global parameter table.
        global_parameters: None,
        // Derived by `CadSession::snapshot` from the drawing's
        // `tables/design-options.json` record; `None` without a document or
        // without a design options record.
        active_design_option: None,
        // Derived by `CadSession::snapshot` from the same design options
        // record's ordered list; `None` without a document or without a design
        // options record.
        design_options: None,
        visual_style: None,
        // Projected by `CadSession::snapshot` from the session detail level
        // (the default is `medium`); no session means absent.
        detail_level: None,
        msaa_mode: None,
        guide_style: None,
        body_edges: None,
        body_edge_color: None,
        current_properties: None,
        error,
        can_new: capabilities.can_new,
        can_open,
        can_save: capabilities.can_save,
        can_plot: capabilities.can_plot,
        can_fit: has_document && !loading,
        backend,
        adapter,
        camera: if has_document { camera } else { None },
        selection,
        selection_key: None,
        constraint_glyphs: Vec::new(),
        constraint_count: 0,
        layouts,
        active_space,
        viewport: None,
        max_active_viewports: None,
        drawing_bom,
        revisions: Vec::new(),
        // The session owns the drawing: `CadSession::snapshot` projects the
        // authoritative references onto this field (never inferred here).
        references: Vec::new(),
        blocks: Vec::new(),
        // The session owns the document catalog: `CadSession::snapshot`
        // projects the real weldment profiles onto this field (never inferred).
        weld_profiles: Vec::new(),
        // The session owns the drawing: `CadSession::snapshot` projects the
        // real block-attribute rows onto this field (never inferred here).
        block_attributes: None,
        // The session owns the selection: `CadSession::snapshot` projects the one
        // selected hatch onto this field (never inferred here).
        hatch_edit: None,
        groups: Vec::new(),
        views: Vec::new(),
        source_surfaces: Vec::new(),
        levels: Vec::new(),
        // The session owns the document: `CadSession::snapshot` projects the
        // real `assembly` BIM rows onto this field (always an array, empty
        // without a document or assemblies).
        assemblies: Vec::new(),
        bim_families: Vec::new(),
        images: Vec::new(),
        tool,
        // The session owns the parameter store: `CadSession::snapshot` overlays
        // the retained Flag set it really holds; the assembler never invents a
        // session's values.
        tool_parameters: None,
        hover_preview,
        snap_enabled,
        // `CadSession::snapshot` overlays the live session token; this is the
        // documented AutoCAD 2024 initial value for a status assembled without
        // one.
        osnap_mode: cad_app::SessionState::DEFAULT_OSNAP_MODE,
        qp_mode: cad_app::SessionState::DEFAULT_QP_MODE,
        qp_location: cad_app::SessionState::DEFAULT_QP_LOCATION,
        // The session owns the selection-cycling token and the host owns the live
        // overlap stack: `CadSession::snapshot` overlays the real block, and the
        // assembler never invents a candidate count.
        selection_cycling: None,
        grid_enabled,
        snap_grid_enabled,
        snap_spacing,
        ortho_enabled,
        // `CadSession::snapshot` overlays the live polar tokens and the live
        // tracking hint; the assembler's block is the documented session default.
        polar: CadPolarSettings::defaults(),
        polar_tracking: None,
        // `CadSession` overwrites these from the effective interaction config;
        // the assembler's defaults are the documented AutoCAD values (both
        // dynamic-input halves on).
        dyn_mode: 3,
        dynamic_prompt: true,
        // The seven dynamic-input preference tokens: the documented defaults for
        // a status assembled without a session; `CadSession::snapshot` overlays
        // the effective preference.
        dyn_pi_vis: 1,
        dyn_pi_coords: 0,
        dyn_pi_format: 0,
        dyn_digrip: 31,
        dyn_di_vis: 1,
        dyn_tooltips: 1,
        dyn_info_tips: 1,
        // No capture is active in an assembled status, so the near-cursor fields
        // have nothing to project: `CadSession::snapshot` overlays the real block.
        dynamic_input: None,
        // The session owns the two chrome-facing session tokens: `CadSession`
        // projects their real values onto the snapshot it returns. These are the
        // documented session defaults for a status assembled without them.
        text_screen: false,
        tray_settings: true,
        // The session owns the FIND switches: `CadSession::snapshot` projects
        // them when a document is open (never inferred here).
        find_options: None,
        ibl_enabled,
        snap_kind,
        crosshair,
        cursor_world,
        import_count,
        frame_count,
        // The session owns no command log: `CadSession::snapshot` projects the
        // host's real bounded log onto this field (never inferred here).
        command_log: Vec::new(),
        // The session owns no window: the host projects its live popup state
        // onto the snapshot it returns (never inferred here).
        popup: None,
        // The host owns the grip display rules: `CadSession::snapshot` projects
        // the live suppression facts (never inferred from a selection count).
        grip_suppression: None,
        // The host owns the grip square size too: `CadSession::snapshot`
        // projects the effective `GRIPSIZE` (never re-derived in the assembler).
        grip_size: None,
        // The live grip session is pure host state: `CadSession::snapshot`
        // projects it while a handle is hot and leaves it absent otherwise, so an
        // assembled status never invents a mode for a session that does not exist.
        grip_session: None,
        // Carried verbatim from the host's own gesture state; this assembler
        // never derives a drag from the tool/pointer fields.
        grip_drag,
        // The session owns the in-process clipboard: `CadSession::snapshot`
        // projects its real size, so an assembled status without a session says
        // "not published" instead of inventing an empty clipboard.
        clipboard: None,
        // The session owns the named-layer-state store: `CadSession::snapshot`
        // projects its real summary, so an assembled status without a session
        // says "not published" instead of inventing an empty store.
        layer_states: None,
        // The session owns no sampler: the host projects its live metrics onto
        // this field on the snapshot it returns (never inferred here).
        performance: None,
        // The host's persisted theme and navigation switches, carried verbatim.
        theme,
        // The authoritative viewport orientation, or `null` when there is no
        // trustworthy camera basis.
        view,
        // Projected by `CadSession::snapshot` from the authoritative viewport.
        view_range: None,
        ucs,
        ucs_named: Vec::new(),
        runtime_aliases: Vec::new(),
        system_variables: Vec::new(),
        table_style: None,
        table_cell: None,
        units: None,
        document_properties: CadDocumentProperties::default(),
        dim_style: None,
        dim_styles: Vec::new(),
        mleader_styles: Vec::new(),
        text_styles: Vec::new(),
        fonts: None,
        scales: Vec::new(),
        active_scale: None,
        multiline_styles: Vec::new(),
        navigation,
        ui_config: None,
        pending_prompt,
        // The host owns no Make 2D job here: `CadSession::snapshot` projects the
        // live job progress (never inferred).
        make2d_progress: None,
        point_cloud_attach_progress: None,
        recovery_progress: None,
    }
}
