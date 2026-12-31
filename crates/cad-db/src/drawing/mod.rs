//! The authoritative, read-only-after-import drawing database.
//!
//! The implementation is split across the submodules of this directory; every
//! moved item is re-exported here under its original name, so the module path
//! `crate::drawing::…` (and therefore the crate's public surface) is unchanged.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, RwLock};

use cad_domain::*;

use crate::bim::{BimDefinitions, BimElement, BimRelations};
use crate::dim_style::DimStyle;
use crate::entity::{DbEntity, EntityRenderAttributes};
use crate::mleader_style::MLeaderStyle;
use crate::tables::{
    ActiveAnnotationScale, BlockDefinition, BlockMetadata, DynamicBlockParameter, Layer,
    LayerAttributes, Layout, LineType, PlotSettingsRecord, Scale, Style, StyleAttributes,
};
use crate::xref::ExternalReference;

mod access;
mod attributes;
mod bim;
mod bim_definitions;
mod bim_edit;
mod block_edit;
mod bounds;
mod color_scheme;
mod current_plot_style;
mod design_options;
pub(crate) mod dimension_rebind;
mod display;
mod document_metadata;
mod document_times;
mod edit;
mod field;
mod file_settings;
mod georeference;
mod global_parameters;
mod group;
mod guide;
pub(crate) mod hatch_rebind;
mod header_geometry;
mod header_meta;
mod header_values;
mod keynote_library;
mod layer_edit;
mod layer_inherit;
mod layer_patch;
mod layer_pmode;
mod layer_states;
mod layout_edit;
mod linetype_edit;
mod linetype_scale;
mod lock;
mod material;
mod max_act_viewports;
mod multiline_style;
mod named_delete;
mod page_setups;
pub(crate) mod param;
pub(crate) mod param_build;
mod phasing;
mod point_style;
mod project_info;
mod rebar_cover;
mod scale_edit;
mod scene;
mod section;
mod source_surfaces;
mod style_edit;
mod transaction;
mod units_display;
mod view_filters;
mod view_templates;
mod views;
mod worksets;

#[cfg(test)]
mod test_support;

pub use self::bim::BimPatch;
pub use self::bim_definitions::{BimDefinitionsPatch, BIM_DEFINITIONS_NO_CHANGE};
pub(crate) use crate::snapshot::material::validate_materials;
pub use access::{EntityDisplayState, VisibilityMembership, VisibilityStateMembership};
pub use block_edit::{BlockPatch, BlockRow};
pub use color_scheme::{
    normalize_color, ColorScheme, ColorSchemePatch, ColorSchemeRule, COLOR_SCHEME_LABEL_MAX_CHARS,
    COLOR_SCHEME_MAX_AREA, COLOR_SCHEME_MAX_RULES, COLOR_SCHEME_NAME,
};
pub use current_plot_style::{
    CurrentPlotStyle, DocumentPlotStyle, PlotStyleMode, PLOT_STYLE_NAME_MAX_CHARS,
};
pub use design_options::{
    DesignOptions, DesignOptionsPatch, DESIGN_OPTIONS_MAX_OPTIONS, DESIGN_OPTIONS_NAME_MAX_CHARS,
};
pub use display::DisplayPatch;
pub use document_metadata::{DocumentMetadata, DocumentMetadataField};
pub use document_times::DocumentTimes;
pub(crate) use file_settings::validate_named_ucs;
pub use file_settings::{
    DocumentFileSettings, NamedUcsEntry, CURRENT_TOKEN_MAX_CHARS, DEFAULT_CURRENT_COLOR,
    DEFAULT_CURRENT_LINETYPE, DEFAULT_CURRENT_LINEWEIGHT, DEFAULT_CURRENT_TEXT_STYLE,
    DEFAULT_CURRENT_TRANSPARENCY, DEFAULT_SNAP_UNIT, DEFAULT_TEXT_SIZE, DEFAULT_WIPEOUT_FRAME,
    NAMED_UCS_NAME_MAX_CHARS,
};
pub use georeference::GeoReferencePatch;
pub use global_parameters::{
    evaluate_global_parameters, format_global_parameter_value, is_global_parameter_identifier,
    GlobalParameter, GlobalParameterEvalError, GlobalParameterEvalErrorKind, GlobalParameters,
    GlobalParametersPatch, GLOBAL_PARAMETERS_FORMULA_MAX_CHARS, GLOBAL_PARAMETERS_MAX_PARAMETERS,
    GLOBAL_PARAMETERS_NAME_MAX_CHARS, GLOBAL_PARAMETERS_VALUE_LIMIT,
    GLOBAL_PARAMETERS_VALUE_TOLERANCE,
};
pub(crate) use group::validate_groups;
pub use group::{GroupPatch, GroupRow, GroupSeq};
pub use guide::GuidePatch;
pub use header_values::HeaderValuesPatch;
pub use keynote_library::{
    KeynoteLibrary, KeynoteLibraryEntry, KeynoteLibraryPatch, KEYNOTE_LIBRARY_KEY_MAX_CHARS,
    KEYNOTE_LIBRARY_MAX_ENTRIES, KEYNOTE_LIBRARY_TEXT_MAX_CHARS,
};
pub use layer_edit::{DEFAULT_LAYER_NAME, ILLEGAL_LAYER_NAME_CHARS};
pub use layer_inherit::LayerScope;
pub use layer_patch::{LayerPatch, LayerRow};
pub use layer_states::{
    DocumentLayerStates, NamedLayerStateRecord, LAYER_STATE_CAP, LAYER_STATE_MASK_COLOR,
    LAYER_STATE_MASK_CURRENT_VIEWPORT, LAYER_STATE_MASK_FROZEN, LAYER_STATE_MASK_LINETYPE,
    LAYER_STATE_MASK_LINEWEIGHT, LAYER_STATE_MASK_LOCKED, LAYER_STATE_MASK_NEW_VIEWPORT,
    LAYER_STATE_MASK_ON_OFF, LAYER_STATE_MASK_PLOT, LAYER_STATE_MASK_PLOT_STYLE,
    LAYER_STATE_MASK_TRANSPARENCY, LAYER_STATE_RESTORE_MASK_ALL, LAYER_STATE_SPACE_MODEL,
};
pub(crate) use layout_edit::{validate_viewport_frames, validate_viewport_frames_after_batch};
pub use layout_edit::{LayoutPatch, LayoutRow, ILLEGAL_LAYOUT_NAME_CHARS, MAX_LAYOUT_NAME_CHARS};
pub use linetype_edit::LinetypePatch;
pub use material::MaterialPatch;
pub use max_act_viewports::{
    DEFAULT_MAX_ACT_VIEWPORTS, MAX_MAX_ACT_VIEWPORTS, MIN_MAX_ACT_VIEWPORTS,
};
pub use multiline_style::{
    DocumentMultilineStyles, MultilineStyleEntry, DEFAULT_MULTILINE_SPACING,
    DEFAULT_MULTILINE_STYLE_NAME, MULTILINE_STYLE_CAP, MULTILINE_STYLE_NAME_MAX_CHARS,
};
pub use page_setups::{
    paper_units_from_token, paper_units_token, plot_type_from_token, plot_type_token,
    validate_page_setup_name, DocumentPageSetups, NamedPageSetup, PAGE_SETUP_CAP,
    PAGE_SETUP_NAME_MAX_CHARS, PAGE_SETUP_PAPER_NAME_MAX_CHARS,
};
pub use param::{
    ParamBindingPatch, ParamDiagnostic, ParamPatch, ParametricOutcome, PARAM_MAX_CONFIGS,
    PARAM_MAX_CONFIG_BYTES, PARAM_MAX_TABLE_BYTES,
};
pub use phasing::{Phasing, PhasingPatch, PHASING_MAX_PHASES, PHASING_NAME_MAX_CHARS};
pub use project_info::{
    ProjectInfo, ProjectInfoField, ProjectInfoPatch, PROJECT_INFO_VALUE_MAX_CHARS,
};
pub use rebar_cover::{
    RebarCover, RebarCoverPatch, REBAR_COVER_DEFAULT_NAME, REBAR_COVER_MAX_DISTANCE,
    REBAR_COVER_NAME_MAX_CHARS,
};
pub use scale_edit::{ScalePatch, ScaleReferenceCounts};
pub use scene::{ScenePatch, SceneRename, SceneWrite};
pub use section::SectionPatch;
pub use style_edit::{
    DimStylePatch, MLeaderStylePatch, StyleAttributesPatch, StylePatch, StyleTableChanges,
    DEFAULT_DIM_STYLE_NAME,
};
pub use transaction::DrawingTransaction;
pub use units_display::{AngleFormat, LengthFormat, UnitsDisplay, UNITS_MAX_PRECISION};
pub use view_filters::{
    ViewFilter, ViewFilters, ViewFiltersPatch, VIEW_FILTERS_CATEGORY_MAX_CHARS,
    VIEW_FILTERS_MAX_FILTERS, VIEW_FILTERS_NAME_MAX_CHARS, VIEW_FILTERS_PARAMETER_MAX_CHARS,
    VIEW_FILTERS_VALUE_MAX_CHARS, VIEW_FILTERS_WILDCARD,
};
pub use view_templates::{
    ViewTemplate, ViewTemplates, ViewTemplatesPatch, VIEW_TEMPLATES_MAX_TEMPLATES,
    VIEW_TEMPLATES_NAME_MAX_CHARS, VIEW_TEMPLATE_DETAIL_LEVELS, VIEW_TEMPLATE_VISUAL_STYLES,
};
pub use views::{ViewPatch, ViewWrite};
pub use worksets::{Worksets, WorksetsPatch, WORKSETS_MAX_WORKSETS, WORKSETS_NAME_MAX_CHARS};
include!("entity_geometry.rs");
