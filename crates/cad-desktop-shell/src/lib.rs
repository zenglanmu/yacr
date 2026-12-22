//! Desktop host shell shared by the Tauri apps.
//!
//! `cad-desktop-shell` is the **only** shared layer allowed to depend on
//! `tauri`. It sits above `cad-ui-core` and below the concrete `apps/app-*`
//! hosts, and owns:
//!
//! - [`state`]: the shell half of the host's shared state ([`state::Shared`]),
//!   the [`state::ShellTelemetry`] and [`state::ShellPopupHost`] platform seams,
//!   and the frozen lock-order invariant (`Shared` before render telemetry).
//! - [`commands`]: every `#[tauri::command]` IPC function plus the single
//!   `generate_handler!` registration (`commands::register_commands`).
//! - [`directory`]: the Options > Files folder picker (single-flight admission,
//!   the pending slot the owner tick drains, and the cancel-vs-failure answer
//!   mapping; the blocking chooser is injected by each host).
//! - [`plugins`]: the five native plugin-manager commands, the durable store
//!   seam and the startup gate (persist now, apply next launch).
//! - [`popup`]: the shared modal-popup lifecycle (gate mapping and the
//!   four-trigger clear contract); popups are in-DOM overlays, so it owns no
//!   window.
//! - [`probe_log`]: the single presence-based evidence-log gate
//!   (`YACR_PROBE_CAD_LOG`) every host uses for its `[probe]` diagnostics, so a
//!   normal session's stderr stays quiet and evidence runs stay unchanged.
//! - [`release`]: the release-page shell capability (fixed download URL + the
//!   platform `ShellReleaseOpener` seam; a carrier without an opener refuses by
//!   name).
//! - [`threading`]: the shared main-thread marshalling (probe + dispatch seam),
//!   so every desktop host reuses one channel protocol instead of copying it.
//!
//! It is deliberately **toolkit-, portal- and GPU-free**: no
//! `gtk`/`gdk`/`gdkx11`/`ashpd`/`wgpu`/`cad-render-wgpu`/`cad-engine` (enforced
//! by `scripts/check-architecture.py`). Window creation, the GTK overlay
//! bridge and renderer telemetry stay in the concrete host.
//!
//! **Target gating**: `tauri` is a Linux/Windows/macOS/Android/iOS-target dependency,
//! and every module is compiled out elsewhere. On wasm the crate is an empty
//! shell, so `cargo check --workspace --lib --target wasm32-unknown-unknown` keeps
//! validating isolation. Android is included because the `native-below` host
//! (`app-android`) serves its CAD commands from this shared registry; nothing here
//! is desktop-only.

#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod commands;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod directory;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod events;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod file_pick;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod mcp;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod performance;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod plugins;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod popup;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod probe_log;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod release;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod state;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod threading;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub mod vendor;

#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub use commands::{register_commands, CadCommandAck, CadCommandAlias, COMMAND_NAMES};
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub use events::TauriEventSink;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub use popup::DesktopPopupTarget;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub use release::ShellReleaseOpener;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub use state::{lock, new_shared, ProbeShared, Shared, ShellPopupHost, ShellTelemetry};
