//! The `cad_settings` wire shape (the typed admission rules themselves live in
//! `cad_ui_core::session` and are pinned by that crate's tests).

use cad_ui_core::session::CadSettings;

#[test]
fn cad_settings_wire_shape_is_a_flat_camel_case_object() {
    let settings = CadSettings {
        grid: true,
        axes: false,
        selection_highlight: true,
        snap_hints: false,
        plot_format: "pdf".to_string(),
        dxf_version: "2013".to_string(),
        acis_version: "21.0".to_string(),
        pdf_include_layers: true,
        snap_enabled: false,
        hover_preview: true,
        grid_snap_enabled: false,
        ortho_enabled: true,
        snap_spacing: 2.5,
        left_drag_pans: true,
        orbit_sensitivity_percent: 150.0,
        orbit_pole_mode: "free".to_string(),
        pinch_pan_deadzone_px: 8,
        pinch_zoom_deadzone_px: 8,
        pinch_switch_channel: false,
        dyn_mode: 2,
        dynamic_prompt: false,
        dyn_pi_vis: 2,
        dyn_pi_coords: 1,
        dyn_pi_format: 1,
        dyn_digrip: 17,
        dyn_di_vis: 2,
        dyn_tooltips: 0,
        dyn_info_tips: 0,
        background_model: "#000000".to_string(),
        background_paper: "#ffffff".to_string(),
        crosshair_percent: 25,
        pickbox_size: 3,
        aperture_size: 12,
        grip_obj_limit: 100,
        grip_size: 5,
        gpu_budget_percent: 80,
        gpu_storage_disabled: false,
        msaa_mode: "4x".to_string(),
        import_max_mesh_edges: 12_345_678,
        wgpu_backend: "dx12".to_string(),
        theme: "light".to_string(),
        navbar_visible: false,
        navvcube_display: 2,
        view_cube_in_2d: false,
        view_cube_in_3d: true,
        format_notice_enabled: false,
        ref_path_type: "none".to_string(),
        zoom_wheel: true,
        tool_palettes_view: cad_ui_core::session::ToolPalettesViewSettings {
            style: "iconOnly".to_string(),
            size: "large".to_string(),
            apply_to: "allPalettes".to_string(),
        },
        drawing_unit: "mm".to_string(),
        display_unit: "cm".to_string(),
        unit_precision: 2,
        recovery_interval: 30,
        fonts_dir: Some("/tmp/yacr-fonts".to_string()),
        fonts_dir_override: Some("/tmp/yacr-user-fonts".to_string()),
        fonts_dir_missing: true,
        support_file_search_paths: vec!["/opt/yacr/support".to_string()],
        quick_properties_customization: None,
        profiles: Default::default(),
    };
    let wire = serde_json::to_value(&settings).expect("settings serialize");
    // Two literals merged: one `json!` over all fifty-six keys exceeds the
    // macro's default recursion budget in this crate, and splitting it changes
    // nothing about the comparison (object equality ignores insertion order).
    let mut expected = serde_json::json!({
        "grid": true,
        "axes": false,
        "selectionHighlight": true,
        "snapHints": false,
        "plotFormat": "pdf",
        "dxfVersion": "2013",
        "acisVersion": "21.0",
        "pdfIncludeLayers": true,
        "snapEnabled": false,
        "hoverPreview": true,
        "gridSnapEnabled": false,
        "orthoEnabled": true,
        "snapSpacing": 2.5,
        "leftDragPans": true,
        "orbitSensitivityPercent": 150.0,
        "orbitPoleMode": "free",
        "pinchPanDeadzonePx": 8,
        "pinchZoomDeadzonePx": 8,
        "pinchSwitchChannel": false,
        "dynMode": 2,
        "dynamicPrompt": false,
        "dynPiVis": 2,
        "dynPiCoords": 1,
        "dynPiFormat": 1,
        "dynDigrip": 17,
        "dynDiVis": 2,
        "dynTooltips": 0,
        "dynInfoTips": 0,
    });
    expected
        .as_object_mut()
        .expect("the first half is an object")
        .extend(
            serde_json::json!({
                "backgroundModel": "#000000",
                "backgroundPaper": "#ffffff",
                "crosshairPercent": 25,
                "pickboxSize": 3,
                "apertureSize": 12,
                "gripObjLimit": 100,
                "gripSize": 5,
                "gpuBudgetPercent": 80,
                "gpuStorageDisabled": false,
                "msaaMode": "4x",
                "importMaxMeshEdges": 12345678,
                "wgpu_backend": "dx12",
                "theme": "light",
                "navbarVisible": false,
                "navvcubeDisplay": 2,
                "viewCubeIn2d": false,
                "viewCubeIn3d": true,
                "formatNoticeEnabled": false,
                "refPathType": "none",
                "zoomWheel": true,
                "toolPalettesView": {
                    "style": "iconOnly",
                    "size": "large",
                    "applyTo": "allPalettes",
                },
                "drawingUnit": "mm",
                "displayUnit": "cm",
                "unitPrecision": 2,
                "recoveryInterval": 30,
                "fontsDir": "/tmp/yacr-fonts",
                "fontsDirOverride": "/tmp/yacr-user-fonts",
                "fontsDirMissing": true,
                "supportFileSearchPaths": ["/opt/yacr/support"],
                "profiles": { "current": "", "entries": [] },
            })
            .as_object()
            .expect("the second half is an object")
            .clone(),
        );
    assert_eq!(wire, expected);
    // Exactly the fifty-six documented fields; no unrelated Options fields.
    assert_eq!(wire.as_object().expect("object").len(), 58);
    // The backend choice keeps the shared snake_case key on the snapshot wire
    // (`settings.wgpu_backend` in the UI), never camelCased into `wgpuBackend`.
    assert!(
        wire.get("wgpuBackend").is_none(),
        "the backend field must not camelCase on the wire: {wire}"
    );
}

#[test]
fn the_options_gpu_budget_is_applied_to_the_render_session() {
    use cad_engine::render::{BackendPreference, RenderSessionHandle};
    // Unit-level (no GPU, no window): the host applies the Options percentage to
    // the engine's render session, which keeps it for the next device attach.
    let render = RenderSessionHandle::new(BackendPreference::Auto);
    assert!(super::super::apply_gpu_budget_percent(&render, 55));
    assert_eq!(render.gpu_budget_config().percent_of_vram, 55);
    // Only the percentage changes: the renderer's `explicit_bytes > percent >
    // estimate` precedence and the refusal fraction are untouched.
    assert_eq!(
        render.gpu_budget_config().refuse_at,
        cad_render_wgpu::GpuBudgetConfig::default().refuse_at
    );
    // A value that cannot be a percentage is refused explicitly, never truncated
    // into a smaller number (the schema validates `10..=100` first).
    assert!(!super::super::apply_gpu_budget_percent(&render, 5000));
    assert_eq!(render.gpu_budget_config().percent_of_vram, 55);
}
