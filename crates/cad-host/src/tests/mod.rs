//! UI-free synthetic contracts for the host boundary.
//!
//! These drive `HostCore` directly through the platform contracts and the
//! `EngineClient` surface (no UI handle, no window, no GPU), so they are
//! platform-general. They are not render/run acceptance evidence.
#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::{DrawToolKind, Viewport};
use cad_platform::images::ImageLoadReport;
use cad_platform::{
    ConfigLoad, ConfigStore, FileEvent, FileTarget, HostCapabilities, PlatformFiles, SavePurpose,
    SurfaceMetrics, SurfaceSource,
};
use std::collections::BTreeMap;

mod aliases;
mod api_prompt;
mod area_object_echo;
mod bim_edit;
mod bim_query;
mod box_select;
mod box_select_edge_cases;
mod capture_candidate;
mod chamfer_edge;
mod compat;
mod design_center_folder;
mod design_center_insert_source;
mod display_modes;
mod document_lifecycle;
mod dyn_lock;
mod edit_receipt;
mod engine_config;
mod export_formats;
mod face_inference;
mod file_open_save;
mod fillet_edge;
mod follow_me;
mod fonts;
mod freehand;
mod gate;
mod grid_overlay;
mod grip_drafting;
mod grip_multi;
mod grip_osnap;
mod grip_session;
mod grip_size;
mod grip_transform_session;
mod grips;
mod grips_limit;
mod hover;
mod id_point_echo;
mod inset_canvas;
mod layer_states;
mod materials;
mod mechanical;
mod named_file;
mod navigation;
mod ortho;
mod outer_shell;
mod outliner;
mod p4_origin_dispatch;
mod p4_trace;
mod page_setups;
mod panels;
mod param_list;
mod pdf_layouts;
mod plot_layer_visibility;
mod plot_target_layout;
mod point_cloud_attach;
mod point_style;
mod position_camera;
mod press_pull_repeat;
mod profiles;
mod properties;
mod protractor;
mod purge_candidates;
mod queue;
mod recent_files;
mod recovery;
pub(crate) use recovery::drive_recovery_until;
mod render_batch;
mod render_header_only;
mod save_gate;
mod save_resources;
mod select;
mod select_entities;
// The click → current-table-cell stamp (`cad_status.tableCell`).
mod selection_cycling;
mod selection_phase;
mod settings;
mod settings_appearance;
mod settings_backend;
mod settings_dim_assoc;
mod settings_drafting;
mod settings_dynamic_input;
mod settings_export;
mod settings_gpu;
mod settings_hatch_assoc;
mod settings_hpgap_tol;
mod settings_import;
mod settings_input;
mod settings_layer_settings;
mod settings_msaa;
mod settings_orbit;
mod settings_paths;
mod settings_pinch;
mod settings_quick_properties;
mod settings_quick_properties_customization;
mod settings_support_file_search_paths;
mod settings_tool_palettes_view;
mod settings_units;
mod settings_visretain_mode;
mod settings_zoom_wheel;
mod snap_marker;
mod solid_boolean;
mod split_solid;
mod stretch_lasso;
mod table_cell;
mod text3d;
mod text_tool;
mod texture_round_trip;
mod textures;
mod tolerance;
mod trim_solid;
mod vendor_click;
mod vendor_views;
mod vplayer_overrides_mode;
mod wipeout_frames;
mod xref_path_type_preference;
mod ymodel;
mod ymodel_bim;
mod zoom_window;

// --- synthetic platform contracts -------------------------------------------

mod demo_circle_rim;
mod fake_files;
pub(crate) use demo_circle_rim::{
    active_camera, click_select_at, demo_circle_layer, demo_circle_rim, document_identity,
    hover_cursor, hovered_refs, picked_ref_at, picks_nothing, pointer_with_button,
};
pub(crate) use fake_files::{
    add_two_lines, capabilities, catalog, command, core, core_with, core_with_caps,
    core_with_config, core_with_config_and_render, dispatch_pointer, drive_until_idle, hover_core,
    install_fake_clock, install_hover_clock, line_endpoints, mouse, move_cursor_world, options, p,
    pan_active_camera, run_controller_command, screen_of, select_entity, touch, FakeConfig,
    FakeFiles, FakeSurface, NestedProbeFiles, RecordingConfig, SyncSaveFiles,
};
