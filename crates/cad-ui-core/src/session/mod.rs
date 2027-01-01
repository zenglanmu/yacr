//! Owner-thread CAD session (`CadSession`) shared by the UI hosts.
//!
//! A thin, deliberately `!Send` owner-thread wrapper over [`cad_host::HostCore`]
//! and its [`RenderSessionHandle`]: no CAD authority, no parser; the database
//! stays in `cad-db` behind the host boundary, the frontend sees derived state.
//!
//! Threading: it is created, driven and dropped on the host main thread only.
//! Per-host IPC wiring and the GPU presenter live in each host and call here.
//! The composed [`HostPlatform`] must report a surface when built; unmapped is `Cancelled`.
#![allow(unused_imports, unused_macros)]
mod action_recorder;
mod admission;
mod annot_arguments;
mod api;
mod api_call;
mod api_commit;
mod api_object;
mod api_prompt;
mod api_selection;
mod api_sql;
mod api_submit;
mod application_domain;
mod assembly_arguments;
mod attribute_arguments;
mod attribute_extraction;
mod attribute_file;
mod bim;
mod block_arguments;
mod bytes;
mod camera_arguments;
mod command_log;
mod command_overrides;
mod commands;
mod constraint_arguments;
mod diagnostics;
mod dim_arc_jog;
mod dim_arguments;
mod directory_pick;
mod display_arguments;
mod dist_arguments;
mod document_archive;
mod draw2_arguments;
mod draw3_arguments;
mod drawing_arguments;
mod edge_color_arguments;
pub mod events;
mod file_pick;
mod flip_arguments;
mod fonts;
mod geographiclocation;
mod guide_arguments;
mod hatch_arguments;
mod hatchedit;
mod header_arguments;
pub mod host_read;
mod import_progress;
mod input;
mod layer_arguments;
mod layer_state_file;
mod layers;
mod layout_arguments;
mod layout_tabs;
mod link_model;
mod load_family;
mod load_family_geom;
mod loft_arguments;
mod make2d_progress;
mod material_arguments;
mod measure_arguments;
mod measuregeom;
mod mechanical;
mod mleader_arguments;
mod open_progress;
mod paper_commands;
mod param;
mod payload_options;
mod pedit;
mod performance;
pub mod plugins;
mod point_style;
mod pointcloud_attach_arguments;
mod pointcloud_attach_progress;
mod profile;
mod recent;
mod recovery_list;
mod recovery_progress;
mod reference_status;
mod scene_load;
mod section_arguments;
mod splinedit;
mod walk_arguments;
// Typed WBLOCK/-WBLOCK block-definition export (session grammar + host write).
mod wblock;
// The typed `REFSET ADD|REMOVE` / `REFCLOSE SAVE|DISCARD` option lines.
mod refedit_arguments;
// The typed `BEDIT <block-name>` / `-BEDIT <block-name>` / `BCLOSE SAVE|DISCARD`
// lines of the bounded block-definition editor.
mod block_edit_arguments;
pub mod registry;
mod scale_arguments;
mod select_entities;
mod select_filter;
mod settings;
// SHAPE/MINSERT/ADDSELECTED typed dispatch (grammar in `commands::shape_block`).
mod bim_export;
mod bom_export;
mod data_extraction;
mod design_center_insert_arguments;
mod design_table_csv;
mod design_table_export;
mod design_table_import;
mod exportpdf;
mod field_arguments;
mod matlist_export;
mod paint_arguments;
mod protractor_arguments;
mod publish;
mod revisiontable_export;
mod scene_arguments;
mod set_view;
mod shape_block_arguments;
mod sheetlist_export;
mod shell_settings;
mod snap_unit;
mod snapshot;
mod soften_arguments;
mod space;
mod status;
mod status_view;
mod sysvdlg_dialog;
mod table_export;
mod text3d_arguments;
mod text_batch;
mod text_commands;
mod tool_input;
mod ucs_arguments;
mod util_arguments;
pub mod vendor;
mod view_arguments;
mod weldcutlist_export;
pub mod wire;
mod wire_types;
mod xref_arguments;
mod ymodel_resources;
mod zoom;
use crate::protocol::ProbeInput;
use cad_app::{
    input::CanvasMetrics, CommandPayload, StandardView, ToolParameter, ToolSnapshot, ToolValue,
};
pub use cad_domain::EntityId;
use cad_domain::{CadResult, DocumentIdentity};
use cad_engine::protocol::{EngineClient, EngineRequest, RequestError, RequestId, StatusMessage};
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostOptions, HostPlatform};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::Arc;
// Names referenced only by intra-doc links in this module.
pub use self::admission::{
    admit_layer_write, admit_orbit, admit_selected_property, admit_selected_text, admit_set_view,
    admit_setting, admit_standard_view, admit_tool_parameter, admit_tool_text, check_set_view,
    drain_layer_writes, drain_orbits, drain_set_views, drain_standard_views,
    parse_layer_property_write, parse_orbit, parse_orbit_phase, parse_property_write,
    parse_selection_request, parse_set_view, parse_standard_view, parse_tool_parameter,
    CAD_LAYER_WRITE_CAP, CAD_ORBIT_CAP, CAD_SELECTED_PROPERTY_CAP, CAD_SELECTED_TEXT_CAP,
    CAD_SELECTION_CAP, CAD_SETTING_CAP, CAD_SET_VIEW_CAP, CAD_STANDARD_VIEW_CAP,
    CAD_TOOL_PARAMETER_CAP, CAD_TOOL_TEXT_CAP, SELECTION_EMPTY,
};
pub use self::annot_arguments::*;
pub use self::api::{
    CadApiNamespace, CadApiOperation, CadApiOperationStatus, CadApiStatus, API_STATUS_COMMAND,
    PLUGIN_API_VERSION,
};
pub use self::api_call::{
    api_call_document, api_call_documents, api_call_error, api_call_invalid_argument,
    api_call_revision, api_call_selection, api_call_symbol_tables, api_call_unknown,
    api_call_unknown_object, api_call_unsupported_variant, dispatch_api_call, validate_request_id,
    CadApiBlockRecord, CadApiCamera, CadApiDocument, CadApiLayerRecord, CadApiOutcome,
    CadApiProjection, CadApiResults, CadApiSnapshot, CadApiSubmission, CadApiSymbolTables,
    API_CALL_CAMERA, API_CALL_CAPTURE, API_CALL_COMMAND, API_CALL_CURRENT_SELECTION,
    API_CALL_DATABASE_NAMESPACE, API_CALL_DOCUMENTS, API_CALL_EDITOR_NAMESPACE,
    API_CALL_GET_OBJECT, API_CALL_GET_OBJECT_ID, API_CALL_INVALID_ARGUMENT_DATABASE,
    API_CALL_MDI_ACTIVE_DOCUMENT, API_CALL_NAMESPACE, API_CALL_NO_DOCUMENT, API_CALL_REVISION,
    API_CALL_REVISION_CONFLICT, API_CALL_SET_CAMERA, API_CALL_SYMBOL_TABLES,
    API_CALL_TRANSACTION_COMMIT, API_CALL_UNKNOWN, API_SUBMIT_DUPLICATE,
    API_SUBMIT_INVALID_REQUEST, API_SUBMIT_QUEUE_FULL, CAD_API_RESULT_CAP, CAD_API_SUBMIT_CAP,
};
pub use self::api_prompt::{
    CadPendingPrompt, CadPendingPromptKind, API_CALL_GET_DOUBLE, API_CALL_GET_ENTITY,
    API_CALL_GET_INTEGER, API_CALL_GET_KEYWORD, API_CALL_GET_POINT, API_CALL_GET_SELECTION,
    API_CALL_GET_STRING, API_CALL_SELECT_ALL,
};
pub use self::api_sql::API_CALL_SQL;
pub use self::api_submit::{api_submit_or_wait, push_api_result};
pub use self::block_edit_arguments::{
    invalid_bclose_option_reason, invalid_bedit_name_reason, invalid_bsaveas_name_reason,
    parse_bclose_option, parse_bedit_name_argument, parse_bsaveas_name_argument,
};
pub use self::bytes::BytesDocument;
pub use self::command_log::{
    CadCommandLogEntry, CadCommandLogKind, CadCommandLogPoint, CadMeasurementEcho,
};
pub use self::command_overrides::MAX_ALIAS_LEN;
use self::command_overrides::{
    alias_accepts_argument, runtime_alias_argument, CommandOverrides, RuntimeResolution,
};
pub use self::commands::{
    admissible_names, alias_pairs, canonical_command_name, command_name,
    invalid_dash_layer_argument_reason, invalid_layerpmode_argument_reason,
    invalid_layerstate_argument_reason, invalid_layfrz_argument_reason,
    invalid_laywalk_argument_reason, invalid_ltscale_argument_reason,
    invalid_newview_argument_reason, invalid_pdmode_argument_reason,
    invalid_pdsize_argument_reason, invalid_pedit_argument_reason, invalid_plan_argument_reason,
    invalid_pointcloudattach_argument_reason, invalid_snap_unit_argument_reason,
    invalid_ucs_argument_reason, invalid_ucsicon_argument_reason, invalid_ucsman_argument_reason,
    invalid_view_argument_reason, invalid_viewgo_argument_reason,
    invalid_viewrange_argument_reason, invalid_viewsource_argument_reason,
    invalid_vpoint_argument_reason, invalid_zoom_argument_reason, measurement_selector_kind,
    normalize_command, parse_dash_layer_argument, parse_layerpmode_argument,
    parse_layerstate_argument, parse_layfrz_argument, parse_laywalk_argument,
    parse_leveledit_argument, parse_ltscale_argument, parse_newview_argument,
    parse_pdmode_argument, parse_pdsize_argument, parse_pedit_argument, parse_plan_argument,
    parse_pointcloudattach_argument, parse_snap_unit_argument, parse_ucs_argument,
    parse_ucsicon_argument, parse_ucsman_argument, parse_view_argument, parse_viewgo_argument,
    parse_viewrange_argument, parse_viewsource_argument, parse_vpoint_argument,
    parse_zoom_argument, pointcloudattach_format_reason, pointcloudattach_no_document_reason,
    pointcloudattach_read_failed_reason, pointcloudattach_unsupported_runtime_reason,
    shell_setting_argument, typed_command_argument, unsupported_command_reason, zoom_step_factor,
    LayerStateOption, NewViewArgument, Point3Input, PointCloudAttachArguments, ViewOption,
    ViewRangeOption, ZoomArgument, ALIASEDIT_SELECTOR, AREABOUNDARY_SELECTOR, AREATAG_SELECTOR,
    ARGUMENT_SELECTOR, ARGUMENT_SELECTORS, ASSEMBLYDELETE_SELECTOR, ASSEMBLYLIST_SELECTOR,
    ASSEMBLYRENAME_SELECTOR, ASSEMBLYVIEW_SELECTOR, ASSEMBLY_SELECTOR, COMMAND_ALIASES,
    COMMAND_TABLE, CURTAINGRID_SELECTOR, DASH_LAYER_SELECTOR, DASH_POINTCLOUDATTACH_SELECTOR,
    DESIGNOPTIONS_SELECTOR, ESSENTIAL_COMMANDS, FAMILYTYPE_SELECTOR, GLOBALPARAM_SELECTOR,
    GRIP_BASE_SELECTOR, GRIP_COPY_SELECTOR, GRIP_OPTION_SELECTORS, HATCHEDIT_SELECTOR,
    KEYNOTEKEY_SELECTOR, KEYNOTELEADER_SELECTOR, KEYNOTE_SELECTOR, LAYERPMODE_SELECTOR,
    LAYERSTATE_SELECTOR, LAYFRZ_SELECTOR, LAYWALK_SELECTOR, LEGENDREFRESH_SELECTOR,
    LTSCALE_SELECTOR, MEASUREMENT_SELECTORS, MULLIONH_SELECTOR, MULLION_SELECTOR, NEWVIEW_SELECTOR,
    PDMODE_SELECTOR, PDSIZE_SELECTOR, PEDIT_SELECTOR, PLAN_SELECTOR, POINTCLOUDATTACH_SELECTOR,
    PROJECTBASEPOINT_SELECTOR, PROJECTINFO_SELECTOR, PROPERTYLINE_SELECTOR, REDEFINE_SELECTOR,
    REFUSAL_TABLE, ROOMSEPARATOR_SELECTOR, ROOMTAG_SELECTOR, SCHEDULEREFRESH_SELECTOR,
    SCOPEBOX_SELECTOR, SCOPECROP_SELECTOR, SECTIONBOX_SELECTOR, SESSION_SELECTORS,
    SETTYPE_SELECTOR, SHELL_SETTING_SELECTORS, SNAPUNIT_SELECTOR, SPACETAG_SELECTOR,
    SPACE_SELECTOR, SPOTCOORDINATE_SELECTOR, SPOTELEVATION_SELECTOR, SURVEYPOINT_SELECTOR,
    UCSICON_SELECTOR, UCSMAN_SELECTOR, UCS_SELECTOR, UNDEFINE_SELECTOR, VIEWFILTER_SELECTOR,
    VIEWGO_SELECTOR, VIEWRANGE_SELECTOR, VIEWSOURCE_SELECTOR, VIEWTEMPLATE_SELECTOR, VIEW_SELECTOR,
    VPOINT_SELECTOR, ZOOM_IN_FACTOR, ZOOM_OUT_FACTOR, ZOOM_STEP_SELECTORS,
};
use self::diagnostics::{
    cad_error_text, camera_status, request_error_text, resource_diagnostic_text,
    resource_keys_error, status_error,
};
pub use self::directory_pick::{
    pick_directory_failed, PICK_DIRECTORY_BUSY, PICK_DIRECTORY_COMMAND, PICK_DIRECTORY_LOST,
    UNSUPPORTED_PICK_DIRECTORY,
};
pub use self::draw2_arguments::invalid_draw2_argument_reason;
pub use self::events::{
    cursor_changed, derive_batch, derive_open_ready, same_status_ignoring_volatile, CadEvent,
    CadEventKind, CanvasJson, DocumentReadyVendor, EventBus, EventSink, StatusFrame,
    EVENT_RING_CAPACITY,
};
pub use self::file_pick::{
    pick_file_failed, pick_file_invalid_filter, PICK_FILE_BUSY, PICK_FILE_COMMAND, PICK_FILE_LOST,
    UNSUPPORTED_PICK_FILE,
};
pub use self::fonts::{CadFont, CadFonts};
pub use self::hatch_arguments::{
    hatch_argument_refusal, hatch_fill_not_pattern_reason, hatch_pattern_file_path_reason,
    hatch_pattern_payload, hatch_unknown_pattern_reason, invalid_hatch_argument_reason,
    needs_hatch_pattern_name_reason, parse_hatch_argument, HatchArgumentError,
    HatchPatternArgument, DASH_HATCH_SELECTOR, HATCH_ADD_BOUNDARIES_SELECTOR,
    HATCH_BOUNDARY_SET_SELECTOR, HATCH_PICK_OPTION_SELECTORS, HATCH_REMOVE_BOUNDARIES_SELECTOR,
    HATCH_SELECTOR,
};
pub use self::hatchedit::{
    invalid_hatchedit_argument_reason, needs_pattern_name_reason, parse_hatchedit_argument,
    unknown_pattern_reason, HatchEditArgumentError,
};
#[allow(unused_imports)]
use self::input::{cancel_target, plan_input, CancelTarget, ClickIntent, PointerPress};
pub use self::input::{native_pinch_input, NativePinch, PinchViewport};
pub use self::layers::{CadLayer, CadLayerColor, CadLayerWrite, CadLayers};
pub use self::make2d_progress::CadMake2DProgress;
pub use self::open_progress::{
    CadOpenProgress, CadOpenStage, CadOpenSummary, CadVendorOpenStatus, CadVendorSummary,
    OPEN_SUMMARY_DIAGNOSTIC_CAP,
};
pub use self::performance::CadPerformance;
pub use self::pointcloud_attach_progress::CadPointCloudAttachProgress;
pub use self::profile::{
    wire_status_json, DocumentOwner, HostProfile, HostSurfaceMode, WireStatus,
};
pub use self::recent::{
    open_path_seam_result, CadRecentFiles, OPEN_PATH_COMMAND, OPEN_RECENT_COMMAND,
    RECENT_FILES_COMMAND, SET_RECENT_PINNED_COMMAND,
};
pub use self::recovery_list::{
    CadRecoveryFiles, RecoveryEntry, OPEN_RECOVERY_COMMAND, RECOVERY_FILES_COMMAND,
};
pub use self::recovery_progress::CadRecoveryProgress;
pub use self::refedit_arguments::{
    invalid_refclose_option_reason, invalid_refset_option_reason, parse_refclose_option,
    parse_refset_option,
};
pub use self::registry::{
    SHARED_WIRE_COMMAND_NAMES, TAURI_ONLY_WIRE_COMMAND_NAMES, WASM_EXPORT_WIRE_COMMAND_NAMES,
    WIRE_COMMAND_NAMES,
};
pub use self::scene_load::{
    CadSceneLoad, SCENE_LOAD_COMPLETE, SCENE_LOAD_PAGINATING, SCENE_LOAD_PAUSED,
    SCENE_LOAD_PREPARING, SCENE_LOAD_UNIT, SCENE_LOAD_UPLOADING,
};
pub use self::settings::{
    CadSettingKey, CadSettingValue, CadSettings, ToolPalettesViewSettings,
    SETTINGS_INVALID_PLOT_FORMAT, SETTINGS_INVALID_VALUE, SETTINGS_UNKNOWN_KEY,
};
use self::status::{assemble_status, cad_tool, document_capabilities};
pub use self::status::{
    unsupported_status, CadActiveScaleStatus, CadActiveSpace, CadBlockAttributeBlockStatus,
    CadBlockAttributeDefinitionStatus, CadBlockAttributeFlags, CadBlockAttributes, CadBlockStatus,
    CadCamera, CadCurrentProperties, CadCustomDocumentProperty, CadDimStyleStatus,
    CadDocumentProperties, CadDynamicBlockParameterStatus, CadDynamicBlockParameterValue,
    CadFindOptions, CadGroupMember, CadGroupStatus, CadGuideStyle, CadHatchEdit, CadHatchEditColor,
    CadHatchEditFill, CadHatchEditGradient, CadHatchEditTransparency, CadHatchPick,
    CadImageAdjustStatus, CadImageClipStatus, CadImageStatus, CadImportProgress,
    CadInsertAttributePropertiesStatus, CadInsertAttributeTextStatus,
    CadInsertAttributeValueStatus, CadLayerStateStatus, CadLayerStates, CadLayoutPaperStatus,
    CadLayoutTab, CadMLeaderStyleStatus, CadMultilineStyleStatus, CadNamedUcsStatus, CadNavigation,
    CadPlotMargins, CadPolarSettings, CadPolarTracking, CadPopup, CadReferenceStatus,
    CadRuntimeAliasStatus, CadScaleStatus, CadSelectedInsertAttributesStatus, CadSelection,
    CadSelectionRow, CadSpecVisibility, CadStatus, CadStatusViewport, CadSystemVariableStatus,
    CadTableStyleBorderStatus, CadTableStyleBordersStatus, CadTableStyleColorStatus,
    CadTableStyleRowStatus, CadTableStyleStatus, CadTextStyleStatus, CadTitleField, CadTool,
    CadToolParameters, CadToolParams, CadUcs, CadUnits, CadViewCameraStatus, CadViewCrop,
    CadViewOrientation, CadViewRange, CadViewStatus, CadViewWorkPlaneStatus, CadWeldProfileStatus,
    OpenedSource,
};
pub use self::text_batch::*;
pub use self::text_commands::*;
pub use self::wblock::{
    parse_wblock_argument, WBlockArguments, DASH_WBLOCK_SELECTOR, WBLOCK_SELECTOR,
};
pub use self::wire::{
    aliases, api_call, api_status, close_popup, command, commands, create_layer, delete_layer,
    fonts, layers, open_popup, orbit, parse_setting_request, rename_layer, restore_layers,
    select_entities, set_active_layer, set_layer_property, set_layer_visible,
    set_selected_property, set_selected_text, set_setting, set_tool_parameter, set_tool_text,
    settings, standard_view, AdmissionTarget, CadCommandAck, CadCommandAlias, Channel,
    ControlReads, NoPopups, OrbitDelta, OrbitPhase, PopupTarget, QueueFamily, QueueReads,
    QueueSink, CAD_WAITING, ORBIT_ANGLES_NOT_FINITE, ORBIT_UNKNOWN_PHASE, POPUP_HOST_UNAVAILABLE,
    SELECT_UNAVAILABLE,
};
pub use self::ymodel_resources::{
    CadYmodelResource, CadYmodelResources, EMBED_RESOURCES_COMMAND, UNSUPPORTED_EMBED_RESOURCES,
    UNSUPPORTED_YMODEL, YMODEL_PREVIEW_COMMAND,
};
#[allow(unused_imports)]
use cad_app::interaction::{InteractionRequest, SelectionMode};
#[allow(unused_imports)]
use cad_app::CommandId;
mod capturing;
mod completion_drain;
pub(crate) mod new;
#[cfg(test)]
mod tests;
pub use completion_drain::CadSession;
pub(crate) use completion_drain::{
    COMPLETION_DRAIN, PENDING_RECEIPT_LIMIT, RESOURCE_FAILED_STATUS, RESOURCE_MISSING_CODE,
};
