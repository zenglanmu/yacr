//! Typed, closed settings surface for the Options dialog.
//!
//! Only the settings this host actually honours are representable: the four
//! `view.overlays.*` leaves drawn by the render path, the model/paper canvas
//! backgrounds and the crosshair size those frames really use, the
//! grip display limit (`view.grip.objLimit`) and the grip square size
//! (`view.grip.size`, `GRIPSIZE`, the one value both the marker and the press
//! hit radius derive from),
//! `ui.export.plotFormat` default, the five persisted session interaction
//! values (object snap, hover preview, `SNAP` grid snap, `ORTHO` and the
//! `SNAPUNIT` spacing), the persisted 2D left-drag input scheme, the renderer
//! backend preference (`wgpu_backend`, read by the next presenter construction),
//! the GPU memory budget percentage the renderer lane reads
//! (`view.gpuBudget.percent`), the import edge-segment budget the next open
//! reads (`import.maxMeshEdges`), the accelerated-GPU-storage opt-out
//! (`view.gpuStorage.disabled`), the canvas anti-aliasing choice
//! (`view.msaa.mode`, resolved into the next `ViewSnapshot`'s sample count), the
//! six host-owned appearance/navigation/notice leaves (`theme`, `navbarVisible`,
//! `navvcubeDisplay`, `viewCubeIn2d`, `viewCubeIn3d`, `formatNoticeEnabled`), the
//! 3D orbit sensitivity percentage
//! (`interaction.orbitSensitivityPercent`) and pole policy
//! (`interaction.orbitPoleMode`), the two-finger gesture policy
//! (`interaction.pinchPanDeadzonePx`, `interaction.pinchZoomDeadzonePx` and
//! `interaction.pinchSwitchChannel`), the drawing/display units and their
//! precision (`ui.units.*`, applied to the document header), the recovery
//! interval (`ui.recovery.intervalSeconds`) and the persisted CAD font directory
//! (`ui.paths.fontsDir`, which selects the directory the next font load reads;
//! `--fonts-dir` still wins over it).
//! Every write goes through the same validated store/persistence path as
//! [`HostCore::apply_user_preference_json`] — the backend leaf and the six
//! appearance/navigation/notice leaves are merged into the same durable preference
//! document (see [`merge_wgpu_backend_into_preference`] and
//! [`crate::settings_root::merge_root_preferences_into_preference`]); no raw JSON
//! is accepted from a UI.
#![allow(unused_imports, unused_macros)]
use super::*;

pub use crate::settings_snapshot::HostSettings;

use cad_app::viewer_config::HexColor;

// The persisted font-directory preference: a child module so both files stay
// inside the file-size gate.
mod gpu;
pub(crate) use gpu::migrate_persisted_gpu_budget_percent;
mod import;
pub(crate) mod paths;
mod support_file_search_paths;
mod tool_palettes_view;
pub use support_file_search_paths::SUPPORT_FILE_SEARCH_PATHS_PREFERENCE_KEY;
pub(crate) use support_file_search_paths::{
    normalize_support_file_search_paths, support_file_search_paths_from_value,
};
pub use tool_palettes_view::{
    ToolPalettesViewSettings, TOOL_PALETTES_APPLY_TO, TOOL_PALETTES_APPLY_TO_DEFAULT,
    TOOL_PALETTES_IMAGE_DEFAULT_SIZE, TOOL_PALETTES_IMAGE_SIZES, TOOL_PALETTES_VIEW_DEFAULT_STYLE,
    TOOL_PALETTES_VIEW_STYLES,
};

use crate::settings_root::RootPreferences;
pub(crate) use crate::settings_root::{
    merge_wgpu_backend_into_preference, wgpu_backend_from_preference, without_wgpu_backend,
};
pub use crate::settings_root::{
    normalize_wgpu_backend, WGPU_BACKEND_PREFERENCE_KEY, WGPU_BACKEND_VALUES,
};

mod cad_setting_value;
mod preference_persist_refusal;
mod settings_unknown_key;
pub use cad_setting_value::CadSettingValue;
pub(crate) use preference_persist_refusal::{preference_persist_refusal, store_error_reason};
pub use settings_unknown_key::{
    CadSettingKey, DEFAULT_ORBIT_SENSITIVITY_PERCENT, SETTINGS_INVALID_PLOT_FORMAT,
    SETTINGS_INVALID_VALUE, SETTINGS_NOT_PERSISTED, SETTINGS_UNKNOWN_KEY,
};
