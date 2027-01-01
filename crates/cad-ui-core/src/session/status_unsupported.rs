//! The explicit "no CAD capability" status used by probe or failed sessions.

use super::*;

/// A `cad_status` snapshot that advertises no CAD capability (probe mode or a
/// failed session): an explicit error, never a fabricated document/count.
///
/// The selection block is present and honest: no session means nothing is
/// selected (`count: 0`), never an omitted key.
pub fn unsupported_status(error: Option<String>) -> CadStatus {
    CadStatus {
        document_label: None,
        entity_count: None,
        loading: false,
        import_progress: None,
        // No session runs no open pipeline: no progress, nothing ready and no
        // terminal summary are invented.
        open_progress: None,
        // No session runs no render session: no scene progress to report.
        scene_load: None,
        document_ready: false,
        open_summary: None,
        // No session means no opened connector: absent, never a fabricated object.
        opened_source: None,
        // No session means no document, hence no interface domain or style token.
        application_domain: None,
        // No document means no mechanical document context either.
        document_kind: None,
        // No document means no active drawing sheet and no paper format.
        sheet_format: None,
        // No document means no worksets record either.
        active_workset: None,
        // No document means no workset list either.
        worksets: None,
        // No document means no view templates either.
        view_templates: None,
        view_filters: None,
        active_view_filters: None,
        // No document means no keynote library either.
        keynote_library: None,
        // No document means no project information either.
        project_info: None,
        // No document means no global parameters either.
        global_parameters: None,
        // No document means no design options record either.
        active_design_option: None,
        design_options: None,
        visual_style: None,
        // No session means no detail-level token at all, never a fabricated
        // default.
        detail_level: None,
        msaa_mode: None,
        guide_style: None,
        body_edges: None,
        body_edge_color: None,
        current_properties: None,
        error,
        // No session means no document/command capability at all.
        can_new: false,
        can_open: false,
        can_save: false,
        can_plot: false,
        can_fit: false,
        backend: None,
        adapter: None,
        camera: None,
        selection: CadSelection::empty(),
        selection_key: None,
        constraint_glyphs: Vec::new(),
        constraint_count: 0,
        // No authoritative document means no paper layouts at all, and the only
        // honest space is model space (never an invented "current" tab).
        layouts: Vec::new(),
        active_space: CadActiveSpace::Model,
        // No document means no layout viewport state and no drawing header
        // MAXACTVP value: both additive keys are absent rather than fabricated.
        viewport: None,
        max_active_viewports: None,
        drawing_bom: None,
        revisions: Vec::new(),
        pending_prompt: None,
        // A session without a document declares no xrefs: the honest empty
        // block, never an omitted key.
        references: Vec::new(),
        blocks: Vec::new(),
        weld_profiles: Vec::new(),
        // No session means no block table: absent, never an empty claim that
        // the drawing stores no attribute definitions.
        block_attributes: None,
        // No session means no selection: no hatch is projected as being edited.
        hatch_edit: None,
        groups: Vec::new(),
        views: Vec::new(),
        source_surfaces: Vec::new(),
        levels: Vec::new(),
        assemblies: Vec::new(),
        bim_families: Vec::new(),
        images: Vec::new(),
        tool: None,
        // No session means no parameter store: the additive block is
        // absent rather than a fabricated set of off switches.
        tool_parameters: None,
        hover_preview: false,
        snap_enabled: false,
        // No session runs no snap mode bitcode at all.
        osnap_mode: 0,
        // The documented session defaults for a status assembled without a
        // session: QPMODE -1 (off, retained) and QPLOCATION 0.
        qp_mode: cad_app::SessionState::DEFAULT_QP_MODE,
        qp_location: cad_app::SessionState::DEFAULT_QP_LOCATION,
        ui_config: None,
        // No session means no SELECTIONCYCLING value and no overlap stack: the
        // additive block is absent rather than a fabricated off state.
        selection_cycling: None,
        grid_enabled: false,
        // No session means no installed grid-snap switch to advertise…
        snap_grid_enabled: false,
        // …but the spacing field must still be a real, usable number for the
        // frozen wire shape (the frontend requires a finite value > 0). The
        // documented session default is reported instead of a meaningless 0/NaN;
        // `snap_grid_enabled: false` keeps it clear that nothing is snapping.
        snap_spacing: cad_app::DEFAULT_SNAP_SPACING,
        ortho_enabled: false,
        // No session holds no polar tokens: the documented session defaults are
        // reported (AUTOSNAP 63, POLARANG 90, no additional angles, POLARMODE 0,
        // POLARDIST 0, SNAPTYPE 0) instead of zeros claiming real switches.
        polar: CadPolarSettings::defaults(),
        polar_tracking: None,
        // No session paints no near-cursor dynamic input: the documented
        // defaults (both halves off/no prompt) are reported.
        dyn_mode: 0,
        dynamic_prompt: false,
        // No session means no preference was read: the assembler reports the
        // documented initial values rather than an invented user choice.
        dyn_pi_vis: 1,
        dyn_pi_coords: 0,
        dyn_pi_format: 0,
        dyn_digrip: 31,
        dyn_di_vis: 1,
        dyn_tooltips: 1,
        dyn_info_tips: 1,
        // No session means no capture, hence no dynamic-input field block: it is
        // absent rather than an empty field list claiming a live prompt.
        dynamic_input: None,
        // No session means no text screen and no status-bar tray to hide: the
        // documented session defaults (text screen closed, tray shown) are
        // reported rather than a fabricated open window.
        text_screen: false,
        tray_settings: true,
        // No session means no FIND switches at all.
        find_options: None,
        // No session means no render switch is installed, so it cannot be
        // reported as image-based. The session default (on) is `assemble_status`'s
        // business, not the probe snapshot's.
        ibl_enabled: false,
        snap_kind: None,
        // No CAD session draws no crosshair, so the system cursor is never
        // hidden: nothing is left pointerless.
        crosshair: false,
        // …and no session has a cursor, so there is no world coordinate to show.
        cursor_world: None,
        import_count: 0,
        frame_count: 0,
        // No host log exists for an unsupported/probe snapshot.
        command_log: Vec::new(),
        // No host builds a popup for an unsupported/probe snapshot; the host
        // projection fills the real value when one is open.
        popup: None,
        // No session means no selection, so no grip display rule can suppress
        // anything: the additive block is absent, never a fabricated zero.
        grip_suppression: None,
        // No session means no settings surface either, so the grip size block is
        // absent rather than a fabricated default.
        grip_size: None,
        // No session means no hot grip: the session block is absent, never a
        // fabricated `stretch` on nothing.
        grip_session: None,
        // No session means no pointer and therefore no grip drag to cancel.
        grip_drag: false,
        // No session means no in-process clipboard: the additive block is
        // absent, never a fabricated empty clipboard.
        clipboard: None,
        // No session means no named-layer-state store: the additive block is
        // absent, never a fabricated empty store.
        layer_states: None,
        // No host sampler produced metrics for a probe/unsupported snapshot:
        // explicit `None`, never an invented zero.
        performance: None,
        // No host preference was read for a probe/unsupported snapshot: the
        // documented theme default is reported rather than an empty string.
        theme: cad_host::THEME_VALUES[0].to_string(),
        // …and no session camera exists, so there is no orientation to report.
        view: None,
        view_range: None,
        ucs: None,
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
        navigation: CadNavigation::default(),
        make2d_progress: None,
        point_cloud_attach_progress: None,
        recovery_progress: None,
    }
}
