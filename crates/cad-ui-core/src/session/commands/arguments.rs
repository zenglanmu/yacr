//! Typed-argument grammars for the command-line selectors.
//!
//! Split out of `commands.rs` (which is at the file-size ceiling). Every parser
//! here is pure: it decides whether the trimmed argument is inside its selector's
//! founded grammar and, when it is, returns the typed value the session
//! dispatches. Nothing is clamped, defaulted or silently repaired.
//!
//! `ARGUMENT_SELECTORS` in the parent module is the admission list; an argument
//! parser only ever sees text for a selector that list already admitted.

#![allow(unused_imports, unused_macros)]
use cad_app::{
    DashLayerOps, LevelEditInput, NamedObjectKind, PeditOption, PurgeTarget, RenameCommand,
    StandardView, SysVarMonitorAction,
};

mod invalid_pdmode_argument_reason;
mod layerstate_selector;
mod single_name;
pub use invalid_pdmode_argument_reason::{
    invalid_dash_layer_argument_reason, invalid_layerpmode_argument_reason,
    invalid_layerstate_argument_reason, invalid_layerstatesave_argument_reason,
    invalid_laywalk_argument_reason, invalid_ltscale_argument_reason,
    invalid_mredo_argument_reason, invalid_multiple_argument_reason,
    invalid_pdmode_argument_reason, invalid_pdsize_argument_reason, invalid_purge_argument_reason,
    invalid_rename_argument_reason, invalid_sysvarmonitor_argument_reason,
    invalid_view_argument_reason, invalid_viewgo_argument_reason,
    invalid_viewrange_argument_reason, invalid_viewsource_argument_reason,
    invalid_vpoint_argument_reason, parse_dash_layer_argument, parse_mredo_argument,
    parse_multiple_argument, parse_purge_argument, parse_rename_argument, parse_setvar_argument,
    parse_sysvarmonitor_argument, PurgeArgument, DASH_LAYER_SELECTOR, DASH_SCALELIST_SELECTOR,
    JULIAN_SELECTOR, MREDO_SELECTOR, MULTIPLE_SELECTOR, PURGE_SELECTOR, RENAME_SELECTOR,
    SCALELIST_SELECTOR, SETVAR_SELECTOR, SYSVARMONITOR_SELECTOR,
};
pub(crate) use invalid_pdmode_argument_reason::{
    parse_positive_decimal, parse_signed_decimal, split_keyword,
};
pub(crate) use layerstate_selector::parse_paper_scale;
pub use layerstate_selector::{
    invalid_pedit_argument_reason, invalid_snap_unit_argument_reason, invalid_zoom_argument_reason,
    parse_layerpmode_argument, parse_layerstate_argument, parse_layerstatesave_argument,
    parse_laywalk_argument, parse_leveledit_argument, parse_ltscale_argument,
    parse_pdmode_argument, parse_pdsize_argument, parse_pedit_argument, parse_snap_unit_argument,
    parse_view_argument, parse_viewgo_argument, parse_viewrange_argument,
    parse_viewsource_argument, parse_vpoint_argument, parse_zoom_argument, LayerStateOption,
    Point3Input, ViewOption, ViewRangeOption, ZoomArgument, LAYERPMODE_SELECTOR,
    LAYERSTATESAVE_SELECTOR, LAYERSTATE_SELECTOR, LAYWALK_SELECTOR, LTSCALE_SELECTOR,
    PAINT_SELECTOR, VIEWGO_SELECTOR, VIEWRANGE_SELECTOR, VIEWSOURCE_SELECTOR, VIEW_SELECTOR,
    VPOINT_SELECTOR,
};
pub use single_name::{invalid_setvar_value_reason, parse_sysvar_toggle};
pub(crate) use single_name::{
    parse_layer_name_list, parse_plottable_value, single_name, split_quoted_tokens,
    split_quoted_value_and_rest,
};
