//! Native iOS host for the CAD viewer/measure/annotation app.
//!
//! The host is a **transparent WKWebView (React chrome) above an in-process
//! native CAD child `UIView`** (`surfaceMode = "native-below"`,
//! `documentOwner = "native"`): the shared React chrome (`apps/desktop-ui`,
//! built with `YACR_RUNTIME=ios`) runs in the Tauri iOS WKWebView and the
//! **native Rust [`cad_ui_core::session::CadSession`] owns `cad-db`**, presented
//! by `cad-render-wgpu` with Metal to the child `UIView` beneath the WKWebView.
//! The wasm session is never instantiated; the native shell never creates a
//! second document authority (AGENTS.md iron rule 8).
//!
//! What the host owns:
//!
//! * [`entry`] + [`host`] — the Tauri mobile entry point, shared command
//!   registry, popup/recent/host-read seams and the `MainEventsCleared` tick;
//! * [`ios_surface`] — the child `UIView` (display-only, below the WKWebView) and
//!   the `SurfaceProbePresenter` lifecycle over wgpu/Metal (`UiKitWindowHandle`);
//! * [`platform`] — `PlatformFiles` (UIDocumentPicker import for OPEN; atomic
//!   save into the app Documents directory), config/preference/recovery paths
//!   under the app sandbox, and the DOM surface source;
//! * [`ymodel_archive`] / [`recovery_store`] — the carrier's `.ymodel`
//!   `DocumentArchive` over `cad-store-zip` and recovery snapshots;
//! * [`main_thread`] / [`redraw`] — the shared `cad-desktop-shell` main-thread
//!   scheduling seam and the event-loop wake pump.
//!
//! **iOS only**: `tauri`, `objc2*` and the CAD crates are `target_os = "ios"`
//! dependencies; every other target compiles the documented empty shell below
//! (never a pretended runnable app).
//!
//! Verification reality: the unsigned IPA build and compile evidence come from
//! the GitHub Actions `ios.yml` workflow (`macos-latest`); on-device runtime,
//! Metal presentation, document picker and Files-app behaviour are **NOT
//! VERIFIED**.

#[cfg(target_os = "ios")]
pub mod host;
#[cfg(target_os = "ios")]
pub mod ios_surface;
#[cfg(target_os = "ios")]
pub mod main_thread;
#[cfg(target_os = "ios")]
pub mod redraw;

pub mod entry;

// The file/config/surface contracts, `.ymodel` archive adapter and recovery
// store are plain std-fs/trait code: compiled for iOS and for unit tests on any
// host, so their contracts stay verifiable on Linux.
#[cfg(any(test, target_os = "ios"))]
pub mod platform;
#[cfg(any(test, target_os = "ios"))]
pub mod recovery_store;
#[cfg(any(test, target_os = "ios"))]
pub mod ymodel_archive;

/// What this crate reports when asked to run somewhere it cannot: an iOS host
/// is only buildable for iOS targets.
pub const NON_IOS_DIAGNOSTIC: &str =
    "app-ios: an iOS host; build with `tauri ios build` (NOT IMPLEMENTED for this target)";

/// Explicit refusal for non-iOS targets.
#[cfg(not(target_os = "ios"))]
pub fn start() -> Result<(), String> {
    Err(NON_IOS_DIAGNOSTIC.to_string())
}
