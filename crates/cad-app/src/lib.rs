//! Shared commands and sessions. Hosts assemble services, not CAD business logic.
//!
//! Spec v2.0 §4.7, §4.10: commands express intent; transactions guard data;
//! history restores it; the change set notifies downstream. Mode permissions are
//! enforced here at the command layer, not by hiding UI buttons.

#![allow(unused_imports, unused_macros)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::field_reassign_with_default,
    clippy::large_enum_variant,
    clippy::if_same_then_else
)]

use cad_db::{ChangeSet, DrawingDatabase, MeasurementAlgorithm, MeasurementRecord};
use cad_domain::*;
use cad_history::History;
use cad_measure::{MeasurementEngine, MeasurementRequest, MeasurementSpace};
/// Re-exported so the host read (`cad-host`) and the UI wire layer
/// (`cad-ui-core`) can name the query service's public types (`QueryService`,
/// `bim::BimFilter`, …) without a new manifest edge: both already depend on this
/// crate, and a dependency on a workspace member would otherwise be a
/// `Cargo.toml`/`Cargo.lock` change for a read-only projection.
pub use cad_query;
use cad_query::QueryService;
use cad_representation::{enumerate_layouts, viewport_transform, SpaceSelection, ViewportState};
use std::{collections::BTreeMap, sync::Arc};

pub mod acad_info;
pub mod api;
/// The read-only block-attribute projection behind `cad_status.blockAttributes`.
pub mod block_attribute_status;
pub mod camera;
/// Read-only style usage counts behind `cad_status` (`Styles in Use` filters).
pub mod style_usage;
pub mod view_placement;
// The ordered import/export connector table (Phase 1: contract + registry only).
mod connector;
pub mod draw_tool;
/// Read-only PUBLISH sheet-list (`.dsd`) parsing for the Publish dialog
/// preview and the current-drawing `PUBLISH DSD` subset.
pub mod dsd;
// The dynamic-input field projection (`cad_status.dynamicInput`): which fields
// the pending capture step accepts, their relative base and the live delta.
pub mod dyn_input;
pub mod grips;
pub mod groups;
/// The read-only selected-hatch projection behind `cad_status.hatchEdit` (the
/// Hatch Edit dialog's seed values).
pub mod hatch_edit_status;
pub mod host;
pub mod import;
pub mod input;
pub mod interaction;
pub mod layer_property;
pub mod layers;
pub mod measure_tool;
pub mod ortho;
pub mod picking;
pub mod plugin_api;
pub mod plugin_prompt;
pub mod point_cloud;
pub mod point_report;
pub mod polar;
pub mod property_value;
pub mod recovery;
pub mod render_scene;
mod select_all;
mod select_box;
mod select_filter;
mod select_similar;
// `MULTIPLE` session repeat state (split out of `session_state`).
mod session_multiple;
// SSX: the Express-Tool selection-filter builder (criteria + apply).
pub mod selection;
// The BIM property rows (ADR-0042 D4) plus the dynamic PSet key grammar the wire
// admission checks. Public because `cad-ui-core`'s property-write admission asks
// `is_bim_property_key` before queueing; the rows themselves are wired from
// `selection` only.
pub mod selection_bim;
// The parameter property rows (ADR-0043 D9) plus the `param.<name>` key grammar
// the wire admission and the property dispatch check. Public for the same reason
// as `selection_bim`.
pub mod selection_param;
pub mod snap;
pub mod sql;
mod sql_commands;
pub use sql_commands::SqlExecution;
mod ssx;
// The current table cell (`cad_status.tableCell`): the 1-based cell a click on a
// table resolves to. Public because the host stamps the session state with it and
// `cad-ui-core` projects it.
pub mod table_cell;
// Pure table cell-format and row/column models (no wire/command/UI wiring).
pub mod table_entity;
pub mod tasks;
pub mod tool_state;
pub mod vendor;
pub mod viewer_config;
pub mod zoom_history;

mod app_action_recorder;
mod app_audit;
// ADR-0036 P2.0: the real one-pick `CHAMFEREDGE` command.
mod app_camera_two_point;
mod app_chamfer_edge;
mod app_concept_shapes;
mod app_display;
mod app_explode;
mod app_extrude;
mod app_fillet_edge;
mod app_flip;
mod app_follow_me;
mod app_guide;
mod app_hole;
mod app_make2d;
mod app_materials;
mod app_panels;
mod app_point_cloud;
mod app_press_pull;
mod app_revolve;
mod app_scene;
mod app_section;
mod app_text3d;
mod app_xref;
mod app_xref_attach;
mod app_xref_bind;
mod app_xref_insert;
mod app_xref_reload;
// The extended-command wrapper: dispatch, session toggles and reports.
mod app_dispatch;
mod app_dispatch_late;
mod app_drafting;
mod app_ucs;
// The Wave 2 extended-command handlers (session tokens, reports, refusals).
mod app_extended_refusals;
// The Wave 17-24 data-driven named refusals (one registry, one handler).
mod app_extended_refusal_names;
mod app_extended_reports2;
mod app_extended_session2;
// The session-only SYSVARMONITOR watch set.
mod app_extended_sysvar;
mod app_extended_sysvar_dialog;
mod app_layer_settings;
pub use app_extended_sysvar::{
    is_read_only_system_variable, modelled_system_variable, ModelledValue,
    MODELLED_SYSTEM_VARIABLES, READ_ONLY_SYSTEM_VARIABLES,
};
// The Wave 3 extended-command handlers (reports/session and refusals).
mod app_annotation_scale;
mod app_extended_refusals3;
mod app_extended_reports3;
mod app_extended_scale_list;
// The Wave 4 extended-command handlers (real selection edits and refusals).
mod app_extended_edit4;
mod app_extended_refusals4;
// The Wave 5 extended-command handlers (attribute/xref token+reports+refusals).
mod app_extended_attrs5;
mod app_extended_refusals5;
// The Wave 6 extended-command handlers (file/plot/export token+reports+refusals).
mod app_extended_file6;
mod app_extended_refusals6;
// The Wave 7 extended-command handlers (dynamic-block visibility reports+refusals).
mod app_extended_dyn7;
mod app_extended_refusals7;
// The Wave 8 extended-command handlers (session tokens+refusals).
mod app_extended_refusals8;
mod app_extended_session8;
// The Wave 9 extended-command handlers (2D draw/modify, aliases, reports).
mod app_extended_w9_alias;
mod app_extended_w9_draw;
mod app_extended_w9_reports;
// The Wave 10 extended-command handlers (layer/view/session reports, refusals).
mod app_extended_w10_layer;
mod app_extended_w10_refusals;
mod app_extended_w10_session;
// The Wave 11 extended-command handlers (3D/mesh/surface refusals).
mod app_extended_w11_refusals;
// The Wave 12 extended-command handlers (file/import/export refusals).
mod app_extended_w12_refusals;
// The Wave 13 extended-command handlers (2D/table/page-setup reports+refusals).
mod app_extended_w13_refusals;
mod app_extended_w13_reports;
mod app_extended_w14_refusals;
mod app_extended_w15_refusals;
mod app_extended_w16_refusals;
// `FIELD`: create one MTEXT host with a supported AcVar field row.
mod app_field;
// The Wave 16 read-only raster-image report (`IMAGE` / `-IMAGE`).
mod app_extended_w16_reports;
// The 2026-11-07 extras batch dispatcher and its view-only commands.
mod app_extras;
mod app_layout;
mod app_layout_geometry;
mod app_layout_layvpi;
mod app_layout_names;
mod app_layout_session;
mod app_layout_viewport_frames;
// The Wave 27 read-only AutoCAD 2026 reports (`RECOVER`, `RECOVERALL`,
// `PURGEAECDATA`, `SHOWURLS`).
mod app_recovery;
// The bounded 2D in-place block-reference edit (`REFEDIT`/`REFSET`/`REFCLOSE`).
mod app_refedit;
mod app_reports;
mod app_reports_ext;
mod app_utility;
mod app_vendor_snapshot;
mod app_view;
mod app_view_extras;
mod app_zoom;
mod layer_history;
pub mod layer_state_las;
mod layer_states;
mod page_setups;
mod persistence;
mod space;
mod view_persist;
pub mod view_states;

pub use api::{
    ApiOutcome, ApiRequest, ApiTarget, EntityEdit, NewEntity, RawCommandTrace, TracedCommandOutcome,
};
pub use app_drawing_bom_columns::BomColumnInput;
pub use app_drawing_detail::DetailViewInput;
pub use app_drawing_note::{BorderShape, DrawNoteInput};
pub use app_drawing_revisions::{
    is_valid_revision_approved, is_valid_revision_date, is_valid_revision_description,
    is_valid_revision_label, next_revision_label, RevisionRow, REVISION_DETAIL_MAX_BYTES,
    REVISION_ROW_CAP,
};
pub use app_drawing_section::{SectionPattern, SectionViewInput, SECTION_HATCH_SCALE_MAX};
pub use app_drawing_view::DrawingViewInput;
pub use app_extended_scale_list::ScaleListCommand;
pub use app_make2d::Make2DInput;
pub use app_make2d::{Make2DPhase, Make2DProgressSnapshot};
pub use app_weldment::{
    weldment_cut_rows, WeldProfile, WeldProfileInput, WeldSymbol, WeldmentCutRow, WeldmentEndCap,
    WeldmentGusset, WeldmentMember, WeldmentWeld,
};
pub use assembly::{AssemblyMate, AssemblyMateSpec};
pub use command_payload::{
    ArchCommand, AssemblyInsertComponent, ColumnInput, DatumAxisInput, DatumPlaneInput,
    DraftCheckInput, DuctInput, ElevationInput, FootingInput, GridInput, HostedOpeningInput,
    LevelEditInput, LevelInput, MemberInput, PipeInput, RampInput, ReplaceComponentInput,
    RoomInput, SketchDimensionKind, SlabInput, SlabOpeningInput, StairInput, WallInput,
    WeldSymbolInput,
};
pub use command_payload::{
    BalloonInput, BalloonShape, BalloonSize, BalloonStackDirection, BalloonStackInput,
    DatumFeatureInput, DesignCenterFileError, DesignCenterFileSource, DesignCenterInsertCommand,
    DesignTableImportCommand, DesignTableImportRow, FeatureOrderInput, FeatureReorderInput,
    GeomTolInput, HoleCalloutInput, PaperTableInput, PaperTablePayload, RevisionInput,
    SurfaceFinishInput, BALLOON_STACK_DEFAULT_SPACING, BALLOON_STACK_MAX_ITEMS,
    BALLOON_STACK_MAX_SPACING, DESIGN_CENTER_INSERT_MAX_BYTES,
};
pub use constraint::{ConstraintRelation, SketchConstraint};
pub use drawing_bom::{
    BomColumn, BomCopyInput, BomDerivedColumn, BomDerivedInput, BomInsertInput, BomMoveInput,
    BomRow, BomSetInput, BomSortField, BomSortInput, BomTemplate, BomTemplateInput,
    BomTemplatePreset, BomTemplatePresetInput, DrawingBomTable, DEFAULT_DERIVED_WIDTH,
    DEFAULT_EXTRA_WIDTH,
};
pub use drawing_title::{
    title_fields as drawing_title_fields, DrawingTitleInput, DrawingTitleValue,
};
pub use feature_edit::{FeatureEditInput, FeatureEditMode};
pub use feature_history::{live_feature_history, FeatureHistoryRow, FeatureRollbackMark};
pub(crate) use feature_history::{reconcile_extrude_values, reconcile_suppression};

pub use app_extended_w9_reports::install_outline_fonts;
pub use app_measure_object::FULL_TURN_TOLERANCE_RADIANS;
pub use app_zoom::{canonical_logical_rect, FIT_MARGIN, WINDOW_MARGIN};
/// Read-only DesignCenter content index over the DXF/DWG import path.
/// Re-exported so the shared UI layer can parse a user-named drawing without a
/// new manifest edge; it builds only a temporary `ImportedDrawing` and never
/// touches the open document, its revision or undo.
pub use cad_connector_acadrust::design_center;
/// Read-only CTB/STB plot style table inspection (acadrust's `plot_style`
/// codec). Re-exported so the shared UI layer can parse a user-named table
/// without a new manifest edge; it writes no document and applies no table.
pub use cad_connector_acadrust::plot_style;
/// Read-only Sheet Set (DST) inspection (acadrust's `sheet_set` codec).
/// Re-exported so the shared UI layer can parse a user-named `.dst` without a
/// new manifest edge; it writes no document, opens no referenced drawing and
/// publishes nothing.
pub use cad_connector_acadrust::sheet_set;
/// Read-only source-unit and path inspection for the XREF Attach dialog.
/// Re-exported so the shared UI layer can read one referenced drawing's
/// `$INSUNITS` and resolved path through the same connector seam without a new
/// dependency edge.
pub use cad_connector_acadrust::xref_attach_info;
pub use cad_connector_acadrust::{VendorRecord, VendorSource, VendorXData};
pub use cad_spatial::{
    BackFacePolicy, GeometryHit, PickItem, PickOptions, PickOutcome, PickReport, SkippedGeometry,
};
pub use camera::{
    orthonormal_work_plane, xy_work_plane, Camera, Camera2dParams, Camera3dParams, OrbitPoleMode,
    Projection, ProjectionKind, StandardView, ViewBasis,
};
pub use view_placement::{ViewModeRequest, ViewPlacement, ViewPreset};
pub mod command_aliases;
pub mod command_id;
pub use app_chamfer_edge::{
    chamfer_edge_target, fillet_edge_target, press_pull_target, ChamferEdgeTarget, SolidEditTarget,
};
pub use app_drawing::solids::SOLID_MODELER_UNSUPPORTED;
pub use command_id::{ActionRecorderCommandId, AppMode, CommandId, ExtendedCommandId, RefusalId};
#[cfg(feature = "formats-dgn")]
pub use connector::DESCRIPTOR_DGN;
#[cfg(feature = "formats-gltf")]
pub use connector::DESCRIPTOR_GLTF;
#[cfg(feature = "formats-ifc")]
pub use connector::DESCRIPTOR_IFC;
#[cfg(feature = "formats-rvt")]
pub use connector::DESCRIPTOR_RVT;
#[cfg(feature = "formats-skp")]
pub use connector::DESCRIPTOR_SKP;
#[cfg(feature = "formats-step")]
pub use connector::DESCRIPTOR_STEP;
pub use connector::{
    absent_export_reason, absent_import_reason, unclaimed_input, ConnectorRegistry, ExportSettings,
    OpenedSource, ALL_FORMATS_COMPILED, DESCRIPTOR_DWG, DESCRIPTOR_DXF, KNOWN_EXPORT_KEYS,
};
#[cfg(feature = "formats-mesh")]
pub use connector::{DESCRIPTOR_OBJ, DESCRIPTOR_OFF, DESCRIPTOR_PLY, DESCRIPTOR_STL};
pub use draw_tool::{
    circle_radius, AlignPairSet, DrawIntent, DrawPreview, DrawTool, DrawToolKind, PointArity,
    StretchWindowMode, StretchWindowStep, ToolParameter, ToolParameterStore, ToolValue,
    ToolValueKind, DEFAULT_POLYGON_SIDES, HATCH_GRADIENT_DEFAULT_ACI_A,
    HATCH_GRADIENT_DEFAULT_ACI_B, HATCH_GRADIENT_LINEAR, HATCH_GRADIENT_SPHERICAL,
    HATCH_PATTERN_TYPE_GRADIENT, HATCH_PATTERN_TYPE_PREDEFINED, HATCH_PATTERN_TYPE_SOLID,
    HATCH_PATTERN_TYPE_USER_DEFINED, HATCH_STYLE_IGNORE, HATCH_STYLE_NORMAL, HATCH_STYLE_OUTER,
    MAX_TOOL_TEXT_CHARS, STRETCH_MIN_WINDOW_VERTICES, STRETCH_WINDOW_LASSO, STRETCH_WINDOW_POLYGON,
    STRETCH_WINDOW_RECT,
};
pub use groups::{EntityGroup, EntityGroups, ENTITY_GROUP_CAP};
pub use input::{
    apply_canvas_metrics, classify_key, escape_action, CancelReason, CanvasMetrics,
    DiagnosticsDrawer, EscapeAction, InputOutcome, InputPolicy, KeyAction, LoadingState,
    PointerPhase, PointerUpdate, StatusModel, ToolStatus, ViewMetrics, DRAG_THRESHOLD_LOGICAL_PX,
};
pub use layer_history::{LayerOverrideHistory, LayerPreviousState, LAYER_OVERRIDE_HISTORY_CAP};
pub use layer_state_las::{
    decode_layer_state_las, encode_layer_state_las, LasEncodeError, LasError, LasLayerData,
    LasLayerRow, LasLayerState, LayerStateImportCommand, LAS_MAX_LAYERS,
};
pub use layer_states::{LayerStateRename, LayerStates, NamedLayerState, LAYER_STATE_CAP};
pub use measure_tool::{GuideMode, MeasurementPreview, MeasurementTool, MeasurementToolKind};
pub use ortho::{ortho_constrain, ortho_constrain_point};
pub use page_setups::{PageSetupLibrary, PAGE_SETUP_CAP};
pub use persistence::{DocumentHeaderMetadata, PersistenceState};
pub use picking::{
    drawing_pick_items, filter_by_index, last_pick_stats, pick_at_screen, pick_ray,
    pick_ray_exhaustive, pick_ray_with_index, pick_tolerance, PickIndex, PickStats,
};
pub use plugin_api::PluginDocument;
pub use point_report::{unit_symbol, IdSpace, InputSnap, PointReport};
pub use polar::{
    additional_angle_is_valid, angular_distance, direction_degrees, nearest_tracking_angle,
    normalize_degrees, polar_constrain, polar_distance_is_valid, polar_distance_snap,
    polar_increment_is_valid, polar_tracking_hint, PolarSettings, PolarSnap, PolarTrackingHint,
    AUTOSNAP_MAX, AUTOSNAP_OBJECT_SNAP_TRACKING, AUTOSNAP_POLAR_TRACKING, DEFAULT_AUTOSNAP,
    DEFAULT_POLARMODE, DEFAULT_POLAR_ACQUISITION_DEGREES, DEFAULT_POLAR_DISTANCE,
    DEFAULT_POLAR_INCREMENT_DEGREES, MAX_POLAR_ADDITIONAL_ANGLES, POLARMODE_ADDITIONAL_ANGLES,
    POLARMODE_MAX, POLARMODE_OBJECT_SNAP_TRACKING_POLAR, POLARMODE_RELATIVE_TO_LAST_SEGMENT,
    POLARMODE_SHIFT_TO_ACQUIRE, POLAR_ANGLE_PRESETS, SNAP_TYPE_GRID, SNAP_TYPE_POLAR,
};
pub use recovery::{ActiveBackendKind, BackendFailure, BackendOutcome};
pub use selection::{
    entity_property_rows, enum_options, property_row_editable, PropertyGroup, PropertyKind,
    PropertyRow, SelectionProperties, SelectionSet, MAX_ENUM_OPTIONS,
};
pub use snap::{snap_point, snap_spacing_is_valid, snap_to_grid, DEFAULT_SNAP_SPACING};
pub use space::*;
pub use tasks::{
    import_phase_key, AsyncOpenPoll, ImportJob, ImportManager, ImportProgressSnapshot,
    ImportTerminal, PointCloudAttachPhase, PointCloudAttachProgressSnapshot,
    POINT_CLOUD_ATTACH_WORKER_PANICKED,
};
pub use tool_state::{DrawCapture, ToolSnapshot, ToolState};
pub use view_states::{NamedView, ViewStates, VIEW_STATE_CAP};
pub use zoom_history::{ViewSnapshot, ZoomHistory, ZOOM_HISTORY_CAP};

use interaction::SelectionMode;

mod session_state;

pub use session_state::{
    parse_dyn_input_setting, BackendChoice, ChamferMethod, ClipboardEntry, DynInputSetting,
    DynInputSettings, IsoPlane, LayerDrawingSettings, LayoutViewportRef, ModifyOptions,
    MultipleRepeat, MultipleTarget, PbrEnvironment, RefEditActive, RefEditMember, RefEditSession,
    SessionState, ViewExtras, VisualStyleToken, WipeoutFrames, MULTIPLE_MAX_REPEATS,
};

#[cfg(test)]
mod p2_interaction_tests {
    use super::*;

    pub(crate) fn point(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    #[test]
    fn set_measurement_kind_does_not_start_or_replace_capture() {
        let mut session = SessionState::new(DocumentId(1), AppMode::Work);
        session
            .set_measurement_kind(MeasurementToolKind::Area)
            .unwrap();
        assert_eq!(
            session.selected_measurement_kind(),
            MeasurementToolKind::Area
        );
        assert!(session.measurement_preview().is_none());
        assert_eq!(session.tool_generation, 0);

        session
            .begin_measurement(MeasurementToolKind::Distance)
            .unwrap();
        session.capture_point(point(1.0, 2.0)).unwrap();
        let generation = session.tool_generation;
        session
            .set_measurement_kind(MeasurementToolKind::Area)
            .unwrap();
        let preview = session.measurement_preview().unwrap();
        assert_eq!(preview.kind, MeasurementToolKind::Distance);
        assert_eq!(preview.points, vec![point(1.0, 2.0)]);
        assert_eq!(
            session.selected_measurement_kind(),
            MeasurementToolKind::Area
        );
        assert_eq!(session.tool_generation, generation);
    }

    #[test]
    fn begin_pan_replaces_capture_and_advances_tool_generation() {
        let mut session = SessionState::new(DocumentId(1), AppMode::Work);
        session
            .begin_measurement(MeasurementToolKind::Distance)
            .unwrap();
        session.capture_point(point(1.0, 2.0)).unwrap();
        let generation = session.tool_generation;
        session.begin_pan();
        assert!(matches!(session.tool_snapshot(), ToolSnapshot::Panning));
        assert!(session.measurement_preview().is_none());
        assert_eq!(session.tool_generation, generation + 1);
    }

    #[test]
    fn clear_cursor_preserves_captured_points_and_tool_generation() {
        let mut session = SessionState::new(DocumentId(1), AppMode::Work);
        session
            .begin_measurement(MeasurementToolKind::Distance)
            .unwrap();
        session.capture_point(point(1.0, 2.0)).unwrap();
        session.move_cursor(point(3.0, 4.0)).unwrap();
        let generation = session.tool_generation;
        session.clear_cursor();
        let preview = session.measurement_preview().unwrap();
        assert_eq!(preview.points, vec![point(1.0, 2.0)]);
        assert_eq!(preview.cursor, None);
        assert_eq!(session.tool_generation, generation);

        session.begin_draw(DrawToolKind::Line).unwrap();
        session.capture_point(point(5.0, 6.0)).unwrap();
        session.move_cursor(point(7.0, 8.0)).unwrap();
        let generation = session.tool_generation;
        session.clear_cursor();
        let ToolSnapshot::Drawing(preview) = session.tool_snapshot() else {
            panic!("draw capture must remain active");
        };
        assert_eq!(preview.points, vec![point(5.0, 6.0)]);
        assert_eq!(preview.cursor, None);
        assert_eq!(session.tool_generation, generation);
    }
}

mod command_payload;
mod draw2_payload;
mod layout_payload;
pub mod ml_style;

pub use draw2_payload::{Draw2Payload, DrawOrderMode, MlStyleCommand, TrexMode};
pub use layout_payload::{
    LayoutPayload, PaperSetup, StandardViewportConfiguration, UnavailableWizardStep,
    WizardArrangement,
};
pub use ml_style::{MultilineStyle, MultilineStyleStore, MULTILINE_STYLE_CAP};

pub use cad_db::XrefPathType;
pub use command_payload::{
    AddSelectedCommand, AngularDimensionInput, AnnotationBatchPayload, AttributeAssignment,
    AttributeCommand, AttributeDefinitionCommand, AttributeDisplayMode, AttributeEditCommand,
    AttributeEditScope, AttributeImportCommand, AttributeImportRow, AttributeManagerApplyCommand,
    AttributeManagerEditCommand, AttributeManagerRemoveCommand, AttributeOrderCommand,
    AttributeSyncCommand, CenterArm, CenterEditPayload, CenterLineCommand, CenterMarkCommand,
    ChangePropertiesRequest, ClipCommand, CommandPayload, ComponentPatternInput,
    ComponentPatternMode, DashLayerOps, DeclaredUnits, DimEditCommand, DimJogLineCommand,
    DimOverrideCommand, DimStyleCommand, DimTextEditCommand, DimensionBatchPayload,
    DimensionChainCommand, DisplayCommand, DwgPropsCommand, EdgeColorCommand, EntityPropertyWrite,
    ExplodeInput, FieldCreate, FilterExpression, FilterLogic, FilterRequest, FlipAxis,
    GripStretchCommand, GroupCommand, GroupEditCommand, GuideCommand, HatchDrawOrder,
    HatchEditOption, HatchOriginCommand, HoleCounterbore, HoleCountersink, HoleInput,
    ImageAdjustCommand, ImageAttachCommand, ImageClipCommand, JoinMode, JoinOptions,
    JustifyTextCommand, LayerSettingsWrite, LayerStateCommand, LeaderCommand, LinetypeCommand,
    LookAroundCommand, MInsertCommand, MLeaderAlignCommand, MLeaderAlignMode, MLeaderAttachment,
    MLeaderContentSpec, MLeaderEditAction, MLeaderEditCommand, MLeaderLineOverrideField,
    MatchPropSettings, MaterialCommand, MeasureGeomOption, Mirror3DInput, MirrorComponentInput,
    MirrorOptions, MlEditCommand, MlEditMode, MocoroCommand, NamedObjectKind, OffsetGapType,
    OffsetLayer, OffsetMode, OffsetOptions, OrdinateAxis, OrdinateDimensionCommand, ParamOp,
    PatternFileText, PeditEditCommand, PeditEditOption, PeditOption, PeditVertexAction,
    PeditVertexCommand, PlanCircle, PlanLength, PointCloudAttachCommand, PurgeTarget, QDimCommand,
    QDimMode, QDimSnap, QSelectRequest, RadialDimensionCommand, RefCloseOption, RefSetOption,
    RenameCommand, RevCloudStyle, RevisionCloudMode, RevisionCloudOptions, Rotate3DInput,
    RotatedLinearDimensionCommand, SceneCommand, SectionCommand, SelectSimilarSettings,
    SelectionApply, SelectionOperator, SelectionPredicate, SelectionProperty, SelectionScope,
    SelectionToolPayload, SetByLayerSettings, ShapeCommand, SheetFormat, SketchChamferInput,
    SlotCenterMode, SlotInput, SolidPrimitiveCommand, StretchPolygonCommand, StyleTableCommand,
    StyleTableKind, StyleTableOp, SysVarAssignment, SysVarDialogCommand, SysVarMonitorAction,
    TCircleCommand, TCircleSizeMode, TCountCommand, TableCreateCommand, TableEditCommand,
    Text3dInput, TextAlignAxis, TextAlignCommand, TextAlignEdge, TextAlignSpacing,
    TextAlignSpacingCommand, TextBoundaryShape, TextCaseMode, TextFitCommand, TextMaskKind,
    TextMaskOptions, TextOrder, TextScaleCommand, ToleranceCommand, TwoLineCommand,
    Txt2MTextOptions, UnitsCommand, UtilityPayload, VPointInput, ViewCommand, ViewRangeCommand,
    WalkCommand, WipeoutPayload, XClipCommand, XPlodeSettings, XrefAttachSpec, XrefRuntimeAction,
    XrefRuntimeCommand,
};
pub use command_payload::{PlanCommand, UcsCommand, UcsIconCommand};

pub use app_audit::AuditRequest;
pub use app_drawing::table_payload::{
    TableCellAddress, TableCellBorderCommand, TableCellLockScope, TableColorValue,
    TableDataFormatCommand, TableLineweightValue, TableMarginValue, TablePayload,
    TableRowStyleCommand, TableStyleCommand, TableStyleEdge, TableStyleRowScope,
};
pub use app_drawing::OverkillSettings;
pub use app_drawing_paper_tables::{material_list_rows, revision_table_rows, sheet_list_rows};
pub use app_drawing_sheet::current_sheet_format;
pub use ssx::{SsxCriterion, SsxCriterionKind, SsxFilter, SsxRequest};

mod app_arch;
mod app_datum;
mod app_design_table_import;
mod app_draft_check;
mod app_drawing;
mod app_interference;
mod app_loft;
mod app_loft_geom;
mod app_section_props;
mod app_section_props_arc;
mod app_section_props_geom;
mod app_section_props_spline;
mod app_sweep;
mod app_sweep_geom;
mod app_sweep_guide;
mod app_thicken;
mod design_center_definition;
mod design_center_insert;
mod design_center_redefine;

mod app_assembly;
mod app_assembly_mirror;
mod app_assembly_pattern;
mod app_drawing_bom;
mod app_drawing_bom_columns;
mod app_drawing_bom_derived;
mod app_drawing_bom_edit;
mod app_drawing_bom_rollup;
mod app_drawing_bom_templates;
mod app_drawing_detail;
mod app_drawing_detail_body;
mod app_drawing_detail_curves;
mod app_drawing_detail_ellipse;
mod app_drawing_detail_geom;
mod app_drawing_detail_layout;
mod app_drawing_detail_poly;
mod app_drawing_items;
mod app_drawing_items_model;
mod app_drawing_items_tilted_ellipse;
mod app_drawing_note;
mod app_drawing_paper_tables;
mod app_drawing_revisions;
mod app_drawing_section;
mod app_drawing_section_hatch;
mod app_drawing_sheet;
mod app_drawing_symbols;
mod app_drawing_symbols_balloon;
mod app_drawing_symbols_leader;
mod app_drawing_symbols_stack;
mod app_drawing_view;
mod app_drawing_view_body;
mod app_drawing_view_curves;
mod app_drawing_view_hlr;
mod app_drawing_view_hlr_rotation;
mod app_drawing_view_letter_scope;
mod app_drawing_view_more;
mod app_drawing_view_owner;
mod app_drawing_view_rotation;
mod app_drawing_view_rotations;
mod app_feature_delete;
mod app_feature_reorder;
mod app_feature_rollback;
mod app_history;
mod app_massprop;
mod app_measure;
mod app_measure_object;
mod app_measure_vendor;
mod app_shell;
mod app_weldment;
mod application;
mod assembly;
mod constraint;
mod drawing_bom;
mod drawing_title;
mod feature_edit;
mod feature_history;
mod feature_rebuild;
mod feature_suppress;
mod layers_isolate;

#[cfg(not(target_arch = "wasm32"))]
pub mod background;
#[path = "lib/lib_document.rs"]
mod lib_document;
#[cfg(test)]
mod tests;
pub use lib_document::{
    Application, Command, CommandOutcome, DisplayStyle, Document, HistoryAvailability, InputEvent,
    PreviewState, Tool, ViewMode2d3d, Viewport, Workspace,
};
