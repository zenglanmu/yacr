#![allow(unused_imports, unused_macros)]
use super::*;
use crate::session::CadDocumentProperties;

use super::*;
use crate::protocol::InputKind;
use crate::session::{CadActiveSpace, CadPolarSettings, CadSelection};

#[test]
fn input_activity_opens_the_faster_frame_gate_only_for_live_input() {
    // Idle: no queued work and no recent input keeps the 16 ms cap.
    assert!(!input_active(false, None));
    assert_eq!(frame_interval(false), FRAME_INTERVAL);

    // Pending work is active regardless of age.
    assert!(input_active(true, None));
    assert!(input_active(
        true,
        Some(INPUT_ACTIVE_WINDOW + Duration::from_secs(1))
    ));

    // The exact window boundary is still active; one nanosecond past it is
    // idle (the rule is inclusive).
    assert!(input_active(false, Some(INPUT_ACTIVE_WINDOW)));
    assert!(!input_active(
        false,
        Some(INPUT_ACTIVE_WINDOW + Duration::from_nanos(1))
    ));

    // The active cadence is strictly faster than idle (and matches the pump).
    assert_eq!(frame_interval(true), FRAME_INTERVAL_ACTIVE);
    assert!(
        FRAME_INTERVAL_ACTIVE < FRAME_INTERVAL,
        "input must never be slower than idle"
    );
}

#[test]
fn shell_input_active_reads_the_real_queues_and_receive_times() {
    let mut state = ShellState::new(true);
    let now = Instant::now();
    assert!(!state.input_active(now));

    // A queued command/input is pending regardless of receive age.
    state.cad_commands.push("OPEN".into());
    assert!(state.input_active(now));
    state.cad_commands.clear();

    // A recent admitted input keeps the gate open until the window elapses.
    state.cad_input_recv.push((1, now));
    assert!(state.input_active(now));
    let past_window = now + INPUT_ACTIVE_WINDOW + Duration::from_nanos(1);
    assert!(!state.input_active(past_window));
}

fn input(kind: InputKind) -> ProbeInput {
    ProbeInput {
        sequence: 1,
        kind,
        x: Some(1.0),
        y: Some(2.0),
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

fn sample_status(error: Option<&str>) -> CadStatus {
    CadStatus {
        document_label: Some("demo".into()),
        entity_count: Some(1),
        loading: false,
        import_progress: None,
        open_progress: None,
        scene_load: None,
        document_ready: true,
        open_summary: None,
        opened_source: None,
        application_domain: Some("cad2d".into()),
        document_kind: Some("part".into()),
        sheet_format: None,
        active_workset: None,
        worksets: None,
        view_templates: None,
        view_filters: None,
        active_view_filters: None,
        keynote_library: None,
        project_info: None,
        global_parameters: None,
        active_design_option: None,
        design_options: None,
        visual_style: Some("SHADED".into()),
        detail_level: Some("medium".into()),
        msaa_mode: None,
        guide_style: None,
        body_edges: None,
        body_edge_color: None,
        current_properties: None,
        error: error.map(str::to_string),
        can_new: true,
        can_open: true,
        can_save: true,
        can_plot: true,
        can_fit: true,
        backend: Some("vulkan".into()),
        adapter: Some("P600".into()),
        camera: None,
        selection: CadSelection::empty(),
        selection_key: None,
        constraint_glyphs: Vec::new(),
        constraint_count: 0,
        layouts: Vec::new(),
        active_space: CadActiveSpace::Model,
        viewport: None,
        max_active_viewports: None,
        drawing_bom: None,
        revisions: Vec::new(),
        references: Vec::new(),
        blocks: Vec::new(),
        weld_profiles: Vec::new(),
        block_attributes: None,
        hatch_edit: None,
        groups: Vec::new(),
        views: Vec::new(),
        source_surfaces: Vec::new(),
        levels: Vec::new(),
        assemblies: Vec::new(),
        bim_families: Vec::new(),
        images: Vec::new(),
        tool: None,
        tool_parameters: None,
        hover_preview: false,
        snap_enabled: false,
        osnap_mode: 0,
        qp_mode: -1,
        qp_location: 0,
        ui_config: None,
        selection_cycling: None,
        grid_enabled: false,
        snap_grid_enabled: false,
        snap_spacing: cad_app::DEFAULT_SNAP_SPACING,
        ortho_enabled: false,
        polar: CadPolarSettings::defaults(),
        polar_tracking: None,
        dyn_mode: 3,
        dynamic_prompt: true,
        dyn_pi_vis: 1,
        dyn_pi_coords: 0,
        dyn_pi_format: 0,
        dyn_digrip: 31,
        dyn_di_vis: 1,
        dyn_tooltips: 1,
        dyn_info_tips: 1,
        dynamic_input: None,
        text_screen: false,
        tray_settings: true,
        find_options: None,
        ibl_enabled: true,
        snap_kind: None,
        crosshair: false,
        cursor_world: None,
        import_count: 0,
        frame_count: 0,
        command_log: Vec::new(),
        popup: None,
        grip_suppression: None,
        grip_size: None,
        grip_session: None,
        grip_drag: false,
        clipboard: None,
        layer_states: None,
        performance: None,
        theme: "dark".into(),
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
        navigation: crate::session::CadNavigation::default(),
        pending_prompt: None,
        make2d_progress: None,
        point_cloud_attach_progress: None,
        recovery_progress: None,
    }
}

#[test]
fn unsupported_status_is_explicit_and_not_fake() {
    let status = unsupported_status(None);
    assert_eq!(status.document_label, None);
    assert_eq!(status.entity_count, None);
    assert_eq!(status.camera, None);
    assert!(!status.can_open && !status.can_fit && !status.loading);
    assert!(
        !status.can_new && !status.can_save && !status.can_plot,
        "a snapshot with no session advertises no NEW/SAVE/PLOT either"
    );
    assert_eq!(status.import_count, 0);
    assert_eq!(status.frame_count, 0);
    assert!(
        !status.snap_enabled,
        "no session means no installed switch to advertise"
    );
    assert!(
        !status.grid_enabled,
        "no session means no installed display-grid switch either"
    );
    assert!(
        !status.snap_grid_enabled,
        "no session means no installed grid-snap switch either"
    );
    assert_eq!(
        status.snap_spacing,
        cad_app::DEFAULT_SNAP_SPACING,
        "the spacing field is always a usable positive number (the documented \
         default); `snap_grid_enabled: false` says nothing is snapping"
    );
    assert!(
        !status.ortho_enabled,
        "no session means no installed ORTHO switch either"
    );
    // The selection block is present and honest: nothing can be selected
    // when no CAD session exists.
    assert_eq!(status.selection, CadSelection::empty());
    assert_eq!(status.selection.count, 0);
    assert!(status.selection.empty);
    let with_error = unsupported_status(Some("boom".into()));
    assert_eq!(with_error.error.as_deref(), Some("boom"));
}

#[test]
fn command_admission_normalizes_and_is_bounded() {
    assert_eq!(canonical_command_name(" open "), Some("OPEN"));
    assert_eq!(canonical_command_name("FIT"), Some("FIT"));
    assert_eq!(canonical_command_name("line"), Some("LINE"));
    for rejected in ["", "BOGUS", "OPEN FIT", "OPENX"] {
        assert_eq!(canonical_command_name(rejected), None, "{rejected:?}");
    }

    let mut state = ShellState::new(true);
    assert!(state.cad_mode && !state.cad_ready);
    assert!(admit_command(&mut state, "BOGUS").is_err());
    assert!(admit_command(&mut state, "OPEN").is_ok());
    assert_eq!(state.cad_commands, vec!["OPEN".to_string()]);
    for _ in 1..CAD_COMMAND_CAP {
        admit_command(&mut state, "FIT").unwrap();
    }
    assert_eq!(state.cad_commands.len(), CAD_COMMAND_CAP);
    assert!(
        admit_command(&mut state, "FIT").is_err(),
        "the command queue is bounded at {CAD_COMMAND_CAP}"
    );
}

#[allow(deprecated)] // the frozen `cad_status` wire label
fn about_popup() -> CadPopup {
    CadPopup {
        kind: "about".into(),
        label: "popup-1".into(),
        modal: true,
    }
}

#[test]
fn modal_popup_refuses_commands_and_input_until_cleared() {
    let mut state = ShellState::new(true);
    state.cad_ready = true;
    // No popup: the normal admission path applies.
    assert!(admit_command(&mut state, "OPEN").is_ok());
    assert!(queue_cad_input(&mut state, &input(InputKind::PointerDown)).is_ok());
    assert!(!modal_gate_open(&state));

    state.popup = Some(about_popup());
    assert!(modal_gate_open(&state));
    // Every command/input is refused by the named modal reason — including
    // an unknown command, which never reaches the router behind the gate.
    assert_eq!(
        admit_command(&mut state, "BOGUS").unwrap_err(),
        POPUP_MODAL_OPEN
    );
    assert_eq!(
        admit_command(&mut state, "OPEN").unwrap_err(),
        POPUP_MODAL_OPEN
    );
    assert_eq!(
        queue_cad_input(&mut state, &input(InputKind::PointerDown)).unwrap_err(),
        POPUP_MODAL_OPEN
    );
    assert_eq!(state.cad_commands, vec!["OPEN".to_string()]);
    assert_eq!(state.cad_inputs.len(), 1);

    // Clearing the host gate (an explicit close) admits both paths again
    // without any UI-side action.
    state.popup = None;
    assert!(!modal_gate_open(&state));
    assert!(admit_command(&mut state, "FIT").is_ok());
    assert!(queue_cad_input(&mut state, &input(InputKind::PointerDown)).is_ok());
}

#[test]
fn projected_popup_reports_the_real_state_and_clears_it() {
    let status = projected_popup(unsupported_status(None), None);
    assert_eq!(status.popup, None);

    let popup = about_popup();
    let status = projected_popup(unsupported_status(None), Some(&popup));
    assert_eq!(status.popup, Some(popup.clone()));

    // After a close the block is `null` again, never a stale popup.
    let status = projected_popup(status, None);
    assert_eq!(status.popup, None);
}

#[test]
fn input_queue_waits_for_cad_then_bounds() {
    let mut state = ShellState::new(true);
    // Before the CAD session exists an input is refused explicitly.
    assert_eq!(
        queue_cad_input(&mut state, &input(InputKind::PointerDown)).unwrap_err(),
        "cad_waiting"
    );
    state.cad_ready = true;
    for _ in 0..CAD_INPUT_CAP {
        queue_cad_input(&mut state, &input(InputKind::PointerMove)).unwrap();
    }
    assert_eq!(state.cad_inputs.len(), CAD_INPUT_CAP);
    assert_eq!(
        queue_cad_input(&mut state, &input(InputKind::PointerMove)).unwrap_err(),
        "input_queue_full"
    );
}

#[test]
fn probe_mode_reports_cad_unsupported() {
    let state = ShellState::new(false);
    assert!(!state.cad_mode);
    let status = state.cad_status.clone().expect("probe status present");
    assert!(status.error.is_some());
    assert!(!status.can_open && !status.can_fit);
    assert_eq!(status.import_count, 0);
}

#[test]
fn bind_error_is_visible_and_never_marks_ready() {
    let mut state = ShellState::new(true);
    assert!(!state.cad_ready);
    note_host_error(
        &mut state,
        HostErrorKind::Bind,
        "cad bind failed: attach".into(),
    );
    // A bind failure never marks the session ready.
    assert!(!state.cad_ready);
    let projected = projected_status(
        sample_status(None),
        state.cad_host_error.as_ref().map(|e| e.text.as_str()),
    );
    assert_eq!(projected.error.as_deref(), Some("cad bind failed: attach"));
    assert!(
        projected.can_fit,
        "the session document capability is preserved"
    );
    assert!(projected.can_open);
}

#[test]
fn present_failure_is_visible_without_business_error_then_clears() {
    let mut state = ShellState::new(true);
    note_host_error(
        &mut state,
        HostErrorKind::Present,
        "cad present failed: gpu".into(),
    );
    let projected = projected_status(
        sample_status(None),
        state.cad_host_error.as_ref().map(|e| e.text.as_str()),
    );
    assert_eq!(projected.error.as_deref(), Some("cad present failed: gpu"));
    clear_host_error(&mut state, HostErrorKind::Present);
    let projected = projected_status(
        sample_status(None),
        state.cad_host_error.as_ref().map(|e| e.text.as_str()),
    );
    assert_eq!(projected.error, None);
}

#[test]
fn open_failure_persists_despite_present_success() {
    let mut state = ShellState::new(true);
    // While both exist they are both shown.
    note_host_error(
        &mut state,
        HostErrorKind::Present,
        "cad present failed: gpu".into(),
    );
    let projected = projected_status(
        sample_status(Some("read failed")),
        state.cad_host_error.as_ref().map(|e| e.text.as_str()),
    );
    assert_eq!(
        projected.error.as_deref(),
        Some("cad present failed: gpu; read failed")
    );
    // A successful present clears only the present error; the open failure stays.
    clear_host_error(&mut state, HostErrorKind::Present);
    let projected = projected_status(
        sample_status(Some("read failed")),
        state.cad_host_error.as_ref().map(|e| e.text.as_str()),
    );
    assert_eq!(projected.error.as_deref(), Some("read failed"));
}

#[test]
fn host_error_clear_is_kind_specific() {
    let mut state = ShellState::new(true);
    note_host_error(&mut state, HostErrorKind::Bind, "cad bind failed: x".into());
    clear_host_error(&mut state, HostErrorKind::Present);
    assert!(
        state.cad_host_error.is_some(),
        "a present clear never clears a bind error"
    );
    clear_host_error(&mut state, HostErrorKind::Bind);
    assert!(state.cad_host_error.is_none());
}

#[test]
fn previous_host_error_does_not_stick_once_corrected() {
    let mut state = ShellState::new(true);
    note_host_error(&mut state, HostErrorKind::Tick, "cad tick failed: y".into());
    clear_host_error(&mut state, HostErrorKind::Tick);
    let projected = projected_status(
        sample_status(None),
        state.cad_host_error.as_ref().map(|e| e.text.as_str()),
    );
    assert_eq!(projected.error, None);
}

#[test]
fn bind_attempts_are_bounded_per_generation() {
    // Once a generation has failed, 100 further ticks never re-attempt it.
    let failed = Some(3u64);
    for _ in 0..100 {
        assert!(
            !bind_allowed(false, failed, 3),
            "no repeated bind in the same generation"
        );
    }
    // A new presenter generation allows exactly one fresh attempt.
    assert!(bind_allowed(false, failed, 4));
    // A generation 0 failure is also fail-stopped until the generation changes.
    assert!(!bind_allowed(false, Some(0), 0));
    assert!(bind_allowed(false, Some(0), 1));
    // Ready never attempts; no failure yet is allowed.
    assert!(!bind_allowed(true, None, 4));
    assert!(bind_allowed(false, None, 0));
}

#[test]
fn bind_error_survives_a_waiting_present() {
    let mut state = ShellState::new(true);
    note_host_error(&mut state, HostErrorKind::Bind, "cad bind failed: x".into());
    // An explicit-waiting present (`Ok(None)`) clears nothing, so the bind
    // error stays visible.
    clear_host_error(&mut state, HostErrorKind::Present);
    assert!(state.cad_host_error.is_some());
    let projected = projected_status(
        sample_status(None),
        state.cad_host_error.as_ref().map(|e| e.text.as_str()),
    );
    assert_eq!(projected.error.as_deref(), Some("cad bind failed: x"));
}
