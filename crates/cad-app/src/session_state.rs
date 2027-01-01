//! Per-document CAD session state and its recorded backend preference.
//! Split out of the crate root (which keeps `lib.rs` within the size limit).

#![allow(unused_imports, unused_macros)]
use cad_db::MeasurementRecord;
use cad_domain::*;
mod accessors;
mod clipboard;
mod drafting_extras;
mod draw_plan;
// SLICE cutting-plane options (`3points`/`XY`/`YZ`/`ZX`/`Zaxis`/`View`) on the
// active capture: capture state only, never a document write.
mod draw_slice_plane;
// HATCH *Pick points* creation-time boundary options (boundary set / Remove /
// Add) carried on the active capture and its confirmed `HatchPoints` payload.
mod draw_hatch_options;
// The dynamic-input field projection (`cad_status.dynamicInput`): the pending
// step's fields, their relative base and the constraint-free cursor delta.
mod dyn_input;
// The seven dynamic-input preference tokens (`DYNPIVIS`..`DYNINFOTIPS`).
mod dyn_settings;
mod erase_snapshot;
mod file_settings;
// The `DIMASSOC` dimension-associativity switch (persisted root preference mirror).
mod dim_assoc;
// The `HPASSOC` hatch-associativity switch (persisted root preference mirror).
mod hatch_assoc;
// The `HPGAPTOL` hatch gap tolerance (persisted root preference mirror).
mod hpgap_tol;
// The `LAYEREVALCTL`/`SHOWLAYERUSAGE`/`VISRETAINMODE` preference mirrors.
mod layer_preferences;
// The stored-only Layer Settings saved in the drawing (`LAYEREVAL`,
// `LAYERNOTIFY`, `VISRETAIN`, `XREFOVERRIDE`).
mod layer_drawing_settings;
// The `VPLAYEROVERRIDESMODE` switch (persisted root preference mirror) and
// the read-only `VPLAYEROVERRIDES` current-viewport query.
mod viewport_overrides_mode;
// The `ZOOMWHEEL` mouse-wheel zoom direction (persisted root preference mirror).
mod zoom_wheel;
// The bounded named layer-state store's `.ymodel` half
// (`variables.layer_states`).
mod layer_states;
mod modify_options;
mod page_setups;
// The bounded multiline style table's `.ymodel` half (`variables.multiline_styles`).
mod multiline_style;
mod navigation;
// The polar-tracking session tokens (`AUTOSNAP`/`POLARANG`/`POLARADDANG`/`POLARMODE`/
// `POLARDIST`/`SNAPTYPE`) and the `ORTHO` exclusion, split out so this file stays
// inside the code-size gate.
mod polar_tracking;
// The `PICKADD` session variable (click selection add/replace), split out so
// this file stays inside the code-size ceiling.
mod pickadd;
// The bounded session-only in-place block edit (`REFEDIT`), split out so this
// file stays inside the code-size ceiling.
mod refedit;
// The bounded session-only block-definition edit (`BEDIT`), split out for the
// same reason.
mod block_edit;
// The `SELECTIONCYCLING` session variable (overlapping-object badge and the
// Ctrl+W off/remembered toggle), split out so this file stays inside the
// code-size ceiling.
mod selection_cycling;
mod sysvar_monitor;
mod toggles;
mod ucs;
mod view_extras;
// Session active view-filter names (`cad_status.activeViewFilters`), split out
// so this file stays inside the code-size gate.
mod view_filters;
// The session `CVPORT` marker (one current viewport per paper layout), split
// out so this file stays inside the code-size gate.
mod viewport_marker;
use crate::constraint::ConstraintRelation;
use crate::draw_tool::{
    DrawIntent, DrawPreview, DrawTool, DrawToolKind, SlicePlane, ToolParameter, ToolParameterStore,
    ToolValue, DEFAULT_POLYGON_SIDES,
};
use crate::groups::EntityGroups;
use crate::layer_history::LayerOverrideHistory;
use crate::layer_states::LayerStates;
use crate::layers::LayerOverrideSet;
use crate::measure_tool::{MeasurementPreview, MeasurementTool, MeasurementToolKind};
use crate::page_setups::PageSetupLibrary;
use crate::selection::SelectionSet;
use crate::tool_state::{DrawCapture, ToolSnapshot, ToolState};
use crate::view_states::ViewStates;
use crate::{AppMode, CommandId};
pub use block_edit::{BlockEditActive, BlockEditMember, BlockEditSession};
pub use clipboard::ClipboardEntry;
pub use drafting_extras::{ChamferMethod, DraftingExtras, IsoPlane, WipeoutFrames};
pub use dyn_settings::{parse_dyn_input_setting, DynInputSetting, DynInputSettings};
pub use erase_snapshot::{EraseEntry, EraseSnapshot};
pub use layer_drawing_settings::LayerDrawingSettings;
pub use modify_options::ModifyOptions;
pub(crate) use navigation::NavigationStepKind;
pub use refedit::{RefEditActive, RefEditMember, RefEditSession};
pub use sysvar_monitor::SysVarMonitor;
pub use ucs::{NamedUcs, UcsState, UCS_NAME_MAX_CHARS, UCS_PREVIOUS_CAP};
pub use view_extras::{DetailLevel, PbrEnvironment, ViewExtras, VisualStyleToken};
pub use viewport_marker::{LayoutViewportRef, ViewportMarkers};
pub use viewport_overrides_mode::current_viewport_has_layer_overrides;

// The viewport-targeting resolver the `CVPORT` consumers (`LAYVPI`, `VPSCALE`,
// `VPCLIP`) share. Crate-internal: it is a command-layer helper, not session API.
pub(crate) use viewport_marker::target_viewport;

// `MultipleRepeat`/`MultipleTarget` and their accessors live in
// `session_multiple` so this file stays inside the code-size ceiling; the public
// paths are re-exported below.
pub use crate::session_multiple::{MultipleRepeat, MultipleTarget, MULTIPLE_MAX_REPEATS};

mod inspection;
mod tool_authorization;
mod typed_dimensions;

pub(crate) use tool_authorization::authorizing_commands;
mod begin_pan;
pub(crate) mod new;
#[allow(clippy::module_inception)]
mod session_state;
pub use session_state::{BackendChoice, SessionState};
