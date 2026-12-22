//! Platform-common host orchestration.
//!
//! [`HostCore`] owns the application session, renderer session, semantic updates,
//! and open/save/plot funnels. It is a cloneable owner-thread handle over `Rc` state.
//!
//! All platform I/O is expressed through the `cad-platform` contracts
//! ([`cad_platform::PlatformFiles`], [`cad_platform::ConfigStore`],
//! [`cad_platform::SurfaceSource`]); this crate never imports `wgpu`, a UI
//! framework, `web-sys` or any Android type, and carries no host `cfg`.
//!
//! The database remains authoritative; application commands and host-owned file
//! operations share one synchronous dispatch boundary.
#![allow(unused_imports, unused_macros)]
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::Arc,
};

// `std::time::Instant::now()` panics on wasm32-unknown-unknown ("time not
// implemented on this platform"); `web-time` re-exports std elsewhere, so this
// is a no-op off wasm.
use web_time::Instant;

use cad_app::host::HostController;
use cad_app::render_scene::{BoxSelectionPreview, OverlayInputs};
use cad_app::{
    input::CanvasMetrics,
    interaction::{
        InteractionRequest, Modifiers, PointInput, PointerButton, PointerId, PointerKind,
        SelectionMode,
    },
    viewer_config::ViewerConfigStore,
    Command, CommandId, CommandOutcome, CommandPayload, ImportProgressSnapshot, ImportTerminal,
    RawCommandTrace, ToolState,
};
use cad_db::DrawingDatabase;
use cad_domain::{CadError, CadResult, Point3, SelectionRef, SpaceId};
use cad_engine::{
    api::{ApiOutcome, ApiRequest, ApiTarget},
    events::EventRing,
    protocol::{
        ConfigSnapshot, EngineClient, EngineRequest, HostCapabilitiesState, HostState, HostUpdates,
        ImportState, InteractionOutcome, NavigationState, PumpReport, RawDiagnostic,
        RawDiagnosticParameter, RawEntityCapability, RenderBackendState, RequestCompletion,
        RequestContext, RequestError, RequestOrigin, RequestResult, ResourceState,
        SharedRequestResult, SnapHint, StatusArgument, StatusMessage, SubmissionReceipt,
    },
    queue::RequestQueue,
    render::{CapturedPng, FogSnapshot, OverlayVisibility, RenderSessionHandle, ViewSnapshot},
};
use cad_platform::{
    ConfigLoad, ConfigStore, FileTarget, HostCapabilities, PlatformFiles, SavePurpose,
    SurfaceMetrics, SurfaceSource,
};
mod aliases;
mod bim;
mod command_log;
mod command_log_echo;
mod core;
mod dispatch;
mod display;
mod document_archive;
mod domain;
mod fonts;
mod input;
mod layer_states;
mod match_photo;
mod material;
mod mechanical;
mod open;
mod opened_source_path;
mod orbit_sensitivity;
mod outliner;
mod overlays;
mod p4;
mod page_setup_import;
mod page_setups;
pub mod param;
pub mod policy;
mod profiles;
mod purge;
mod quick_properties_customization;
mod recent;
mod recovery;
pub mod save;
mod scene;
mod selection;
mod settings;
mod settings_export;
mod settings_root;
mod settings_snapshot;
mod settings_units;
mod startup;
mod state;
mod texture;

pub use bim::BimPage;
pub use command_log::{
    CommandLogEntry, CommandLogKind, CommandLogMeasurement, CommandLogPoint, COMMAND_LOG_CAPACITY,
};
pub(crate) use document_archive::sha256_hex;
pub use layer_states::{LayerStateLayerSummary, LayerStateList, LayerStateSummary};
pub use match_photo::{MatchPhotoStatus, MATCH_PHOTO_NOT_MODELED};
pub use material::{MaterialFaceRow, MaterialList, MaterialListRow, MATERIAL_LIST_MAX_ROWS};
pub use mechanical::{MechanicalTree, MechanicalTreeRow, MECHANICAL_TREE_MAX_ROWS};
pub use open::PathOpenOutcome;
pub use outliner::{OutlinerRow, OutlinerTree, OUTLINER_MAX_ROWS};
pub use overlays::{OverlayList, OverlayRow, OVERLAY_ROW_KEYS};
pub use page_setups::{PageSetupBinding, PageSetupImportStatus, PageSetupList, PageSetupSummary};
pub use param::{ParamList, ParamListRow};
pub use profiles::{
    ProfileEntryView, ProfilesView, DEFAULT_PROFILE_NAME, PROFILES_MAX_ENTRIES,
    PROFILE_DESCRIPTION_MAX_CHARS, PROFILE_EXCLUDED_SETTING_KEYS, PROFILE_NAME_MAX_CHARS,
    PROFILE_SETTING_KEYS,
};
pub use purge::{PurgeCandidateList, PurgeCandidateSummary};
pub use quick_properties_customization::{
    QuickPropertiesCustomization, QuickPropertiesCustomizationView,
    QUICK_PROPERTIES_CANDIDATE_KEYS, QUICK_PROPERTIES_CUSTOMIZATION_PREFERENCE_KEY,
    QUICK_PROPERTIES_GENERAL_KEYS, QUICK_PROPERTIES_SUPPORTED_TYPES,
};
pub use recent::{
    recent_files_from_preference, RecentEntry, RECENT_FILES_CAP, RECENT_FILES_PREFERENCE_KEY,
};
pub use scene::{SceneList, SceneListRow, SCENE_LIST_MAX_ROWS};
pub use settings::{
    normalize_wgpu_backend, CadSettingKey, CadSettingValue, HostSettings, ToolPalettesViewSettings,
    DEFAULT_ORBIT_SENSITIVITY_PERCENT, SETTINGS_INVALID_PLOT_FORMAT, SETTINGS_INVALID_VALUE,
    SETTINGS_NOT_PERSISTED, SETTINGS_UNKNOWN_KEY, SUPPORT_FILE_SEARCH_PATHS_PREFERENCE_KEY,
    WGPU_BACKEND_PREFERENCE_KEY, WGPU_BACKEND_VALUES,
};
pub use settings_root::{
    HOST_ALLOWED_PATHS_JSON, ROOT_PREFERENCE_KEYS, THEME_DARK_BACKGROUND, THEME_LIGHT_BACKGROUND,
    THEME_VALUES,
};
pub use texture::{TextureList, TextureListRow, TEXTURE_LIST_MAX_ROWS};
#[cfg(test)]
mod tests;
#[cfg(test)]
mod zoom_anchor_tests;

pub use cad_app::{VendorRecord, VendorSource};
pub(crate) use core::{
    ActiveGuard, BoxGesture, FileAbort, HoverOverlap, HoverState, LassoGesture, NavInner,
    PendingHover, PendingSave, RecoveryState, SelectionCycleState, SelectionCycleStep,
};
pub use core::{HostCore, HostOptions, HostPlatform, RequestClock, StartDocument};
#[cfg(not(target_arch = "wasm32"))]
pub use fonts::DesktopResources;
pub use fonts::{HostDrawingFileError, HostResources, UnsupportedResources};
pub use recovery::{RecoveryProgressSnapshot, RECOVERY_INTERVAL};
pub use selection::{SELECTION_NO_DOCUMENT, SELECTION_UNKNOWN_ENTITY};

#[path = "lib/lib_command.rs"]
mod lib_command;
#[path = "lib/lib_error_text.rs"]
mod lib_error_text;
#[path = "lib/lib_new.rs"]
mod lib_new;
pub(crate) use lib_error_text::{error_text, select_canvas_metrics};
