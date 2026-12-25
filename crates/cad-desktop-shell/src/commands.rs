//! Tauri IPC commands shared by every desktop host.
//!
//! These are thin `#[tauri::command]` wrappers. The **semantics** — wire argument
//! parsing, the modal/probe-mode gates, the queue bounds, every refusal string and
//! the `{accepted:true}` acknowledgement — live in `cad_ui_core::session::wire`
//! (one function per command) on top of `cad_ui_core::session::admission` and
//! `cad_ui_core::shell`; this module only moves the Tauri arguments into those
//! functions and hands them [`crate::state::Shared::queue_sink`] (the bounded-queue sink) or
//! [`crate::state::Shared::queue_reads`] (the owner-tick mirror). The same `wire::*` functions
//! are what the `dom-canvas` (direct wasm) host calls, so the two hosts cannot
//! answer differently for the same request.
//!
//! The renderer telemetry that `cad_status`/`probe_input` used to read directly
//! is behind [`ShellTelemetry`]; no `cad-render-wgpu`/`cad-engine` type is named
//! here.
//!
//! ## The queued shape
//!
//! `CadSession` is `!Send` and owned by the host main thread, so nothing here
//! touches it: an admitted request is pushed onto a bounded queue and the owner
//! tick applies it. `{accepted:true}` therefore means **queued**, never
//! completed; the real outcome (including a session refusal) surfaces through
//! `cad_status.error`. The reads (`cad_settings`, `cad_layers`, `cad_fonts`)
//! answer from the tick's mirror for the same reason.
//!
//! ## Registration
//!
//! [`register_commands`] is the single `generate_handler!` list and
//! [`COMMAND_NAMES`] is the same set, both generated from
//! `cad_ui_core::session::registry`. The three desktop-only commands
//! (`probe_status`, `probe_input`, `cad_status`) stay handwritten because their
//! bodies read host state that the shared registry deliberately does not name.
//!
//! ## Where the bodies live
//!
//! `#[tauri::command]` generates `__cmd__*`/`__tauri_command_name_*` macros in
//! the module that declares the function, and the one `generate_handler!` list
//! here expands to calls of those macros, so every wrapper must stay in this
//! module. The bodies they call use no Tauri state and live in
//! [`impls`] (re-exported here, so every existing `commands::*_impl` path is
//! unchanged).

use cad_ui_core::protocol::{ProbeInput, ProbeInputAck, ProbeStatus};
use cad_ui_core::session::{CadRecentFiles, CadRecoveryFiles, CadYmodelResources, WireStatus};

use crate::popup::DesktopPopupTarget;
use crate::state::{lock, ProbeShared};

mod impls;
pub use impls::{
    cad_bim_query_impl, cad_command_aliases_impl, cad_create_layer_impl, cad_delete_layer_impl,
    cad_fonts_impl, cad_layers_impl, cad_open_path_impl, cad_open_recent_impl,
    cad_open_recovery_impl, cad_pick_directory_impl, cad_pick_file_impl, cad_recent_files_impl,
    cad_recovery_files_impl, cad_rename_layer_impl, cad_set_embed_resources_impl,
    cad_set_layer_property_impl, cad_set_recent_pinned_impl, cad_set_setting_impl,
    cad_settings_impl, cad_status_impl, cad_status_wire_impl, cad_ymodel_resource_preview_impl,
    probe_input_impl, probe_status_impl,
};

// Re-exported for the evidence driver, which must queue through the **same**
// selected-text admission `cad_set_selected_text` runs.
pub use cad_ui_core::session::admit_selected_text;
// Re-exported for the owner tick, which drains the queue with the shared rule.
pub use cad_ui_core::session::drain_standard_views;
// Re-exported for the owner tick, which drains the typed camera-placement queue.
pub use cad_ui_core::session::drain_set_views;
// Re-exported for the owner tick, which drains the ViewCube orbit queue with the
// shared rule.
pub use cad_ui_core::session::drain_orbits;
// Re-exported for the owner tick, which drains the layer-write queue with the
// shared rule (the React layer panel's three mutations).
pub use cad_ui_core::session::drain_layer_writes;
// The wire shapes moved into `cad_ui_core::session::wire` so both hosts answer
// the identical JSON; these aliases keep every existing import path working.
pub use cad_ui_core::session::wire::{parse_setting_request, CadCommandAck, CadCommandAlias};

// ---------------------------------------------------------------------------
// Generated transport: the shared registry rows become the typed wrappers,
// the `COMMAND_NAMES` constant and the one `generate_handler!` list.
// ---------------------------------------------------------------------------

/// Emit one typed `#[tauri::command]` wrapper per shared registry row.
macro_rules! tauri_wire_wrappers {
    ($sink:ident, $reads:ident, $popups:ident; $($rows:tt)*) => {
        tauri_wire_wrappers!(@munch $sink $reads $popups; $($rows)*);
    };
    (@munch $sink:ident $reads:ident $popups:ident;) => {};
    (@munch $sink:ident $reads:ident $popups:ident;
        @row(shared, sink, $args:ident, $fn_name:ident, { $(arg($kind:ident, $field:ident, $ty:ty))* }, $reply:ty, { $($body:tt)* })
        $($rest:tt)*) => {
        #[tauri::command]
        pub fn $fn_name(
            shared: tauri::State<'_, ProbeShared>
            $(, $field: $ty)*
        ) -> Result<$reply, String> {
            let mut state = lock(&shared.0);
            let mut queue = state.queue_sink();
            let $sink = &mut queue;
            $($body)*
        }
        tauri_wire_wrappers!(@munch $sink $reads $popups; $($rest)*);
    };
    (@munch $sink:ident $reads:ident $popups:ident;
        @row(shared, reads, $args:ident, $fn_name:ident, { $(arg($kind:ident, $field:ident, $ty:ty))* }, $reply:ty, { $($body:tt)* })
        $($rest:tt)*) => {
        #[tauri::command]
        pub fn $fn_name(
            shared: tauri::State<'_, ProbeShared>
            $(, $field: $ty)*
        ) -> Result<$reply, String> {
            let state = lock(&shared.0);
            let queue_reads = state.queue_reads();
            let $reads = &queue_reads;
            $($body)*
        }
        tauri_wire_wrappers!(@munch $sink $reads $popups; $($rest)*);
    };
    (@munch $sink:ident $reads:ident $popups:ident;
        @row(shared, popups, $args:ident, $fn_name:ident, { $(arg($kind:ident, $field:ident, $ty:ty))* }, $reply:ty, { $($body:tt)* })
        $($rest:tt)*) => {
        #[tauri::command]
        pub fn $fn_name(
            shared: tauri::State<'_, ProbeShared>
            $(, $field: $ty)*
        ) -> Result<$reply, String> {
            let mut host_popups = DesktopPopupTarget::new(&shared.0)?;
            let $popups = &mut host_popups;
            $($body)*
        }
        tauri_wire_wrappers!(@munch $sink $reads $popups; $($rest)*);
    };
    (@munch $sink:ident $reads:ident $popups:ident;
        @row(shared, pure, $args:ident, $fn_name:ident, { $(arg($kind:ident, $field:ident, $ty:ty))* }, $reply:ty, { $($body:tt)* })
        $($rest:tt)*) => {
        #[tauri::command]
        pub fn $fn_name(
            _shared: tauri::State<'_, ProbeShared>
            $(, $field: $ty)*
        ) -> Result<$reply, String> {
            $($body)*
        }
        tauri_wire_wrappers!(@munch $sink $reads $popups; $($rest)*);
    };
    (@munch $sink:ident $reads:ident $popups:ident;
        @row($($other:tt)*) $($rest:tt)*) => {
        tauri_wire_wrappers!(@munch $sink $reads $popups; $($rest)*);
    };
}

/// Emit `COMMAND_NAMES` from every registry row, in registration order.
macro_rules! tauri_wire_command_names {
    (@munch [$($names:tt)*]) => {
        /// The registered command set, in the order `generate_handler!` lists it.
        ///
        /// Both this constant and the handler list are generated from
        /// `cad_ui_core::session::registry`; the `registration` test pins the set
        /// against the pre-migration fixture.
        pub const COMMAND_NAMES: &[&str] = &[$($names)*];
    };
    (@munch [$($names:tt)*] @row($kind:ident $($extra:ident)*, $lane:ident, $args:ident, $row_name:ident, { $($fields:tt)* }, $reply:ty, { $($body:tt)* }) $($rest:tt)*) => {
        tauri_wire_command_names!(@munch [$($names)* stringify!($row_name),] $($rest)*);
    };
    ($($rows:tt)*) => {
        tauri_wire_command_names!(@munch [] $($rows)*);
    };
}

/// Emit the one `generate_handler!` list from every registry row.
macro_rules! tauri_wire_register {
    (@munch [$($names:ident,)*]) => {
        /// Build the `invoke_handler` for the desktop hosts.
        ///
        /// This is the only `generate_handler!` invocation; the list and the
        /// typed wrappers are both generated from the shared registry.
        pub fn register_commands<R: tauri::Runtime>(
        ) -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
            tauri::generate_handler![$($names),*]
        }
    };
    (@munch [$($names:ident,)*] @row($kind:ident $($extra:ident)*, $lane:ident, $args:ident, $row_name:ident, { $($fields:tt)* }, $reply:ty, { $($body:tt)* }) $($rest:tt)*) => {
        tauri_wire_register!(@munch [$($names,)* $row_name,] $($rest)*);
    };
    ($($rows:tt)*) => {
        tauri_wire_register!(@munch [] $($rows)*);
    };
}

/// The desktop emitter over the shared registry.
macro_rules! emit_tauri_wire_registry {
    (@context($sink:ident, $reads:ident, $popups:ident, $name:ident, $args_json:ident) $($rows:tt)*) => {
        tauri_wire_wrappers!($sink, $reads, $popups; $($rows)*);
        tauri_wire_command_names!($($rows)*);
        tauri_wire_register!($($rows)*);
    };
}

// ---------------------------------------------------------------------------
// Desktop-only commands: status and probe use host state the registry does not
// name, so their wrappers are handwritten (the bodies live in `impls`).
// ---------------------------------------------------------------------------

/// `probe_status` command: return the current probe status snapshot.
#[tauri::command]
pub fn probe_status(shared: tauri::State<'_, ProbeShared>) -> ProbeStatus {
    probe_status_impl(&shared.0)
}

/// `cad_recent_files` command: the host's real recent-drawings list.
///
/// A host file capability, not CAD document data, so the body is served by the
/// host's [`crate::state::ShellRecentHost`] seam (the session is `!Send` and
/// owned by the owner thread). A host without the seam refuses with the same
/// stable marker the browser adapter uses (`unsupported-runtime:
/// cad_recent_files`); it never answers an empty list that would read as
/// "nothing was ever opened".
#[tauri::command]
pub fn cad_recent_files(shared: tauri::State<'_, ProbeShared>) -> Result<CadRecentFiles, String> {
    cad_recent_files_impl(&shared.0)
}

/// `cad_open_recent` command: start reopening one recorded recent drawing.
///
/// Arguments are exactly `{ opaque, displayName }`. The host revalidates the
/// opaque handle against its own durable list (a crafted handle is refused, not
/// opened) and starts the ordinary platform open; a real failure (missing file,
/// revoked grant) rejects unchanged. Resolving means the platform open was
/// **started**; the document outcome still arrives through `cad_status`.
#[tauri::command]
pub fn cad_open_recent(
    shared: tauri::State<'_, ProbeShared>,
    opaque: String,
    display_name: String,
) -> Result<CadCommandAck, String> {
    cad_open_recent_impl(&shared.0, &opaque, &display_name)
}

/// `cad_open_path` command: start opening one explicit local path.
///
/// The argument is exactly `{ path }` — the Task Pane file explorer's file row
/// (the listed folder joined with the entry name). This is the explicit-path
/// funnel used by an OS "open with", not a recent-row reopen, so no opaque
/// handle is validated. Resolving means the platform open was **started**; the
/// document outcome still arrives through `cad_status`. A blank path, a carrier
/// without the seam (`unsupported-runtime: cad_open_path`), a busy file slot
/// (`open.busy: …`) and a platform/import error all reject with the host's own
/// words.
#[tauri::command]
pub fn cad_open_path(
    shared: tauri::State<'_, ProbeShared>,
    path: String,
) -> Result<CadCommandAck, String> {
    cad_open_path_impl(&shared.0, &path)
}

/// `cad_set_recent_pinned` command: set one recorded recent row's pinned marker.
///
/// Arguments are exactly `{ opaque, displayName, pinned }`. The host revalidates
/// the opaque handle against its own durable list (a crafted or blank handle is
/// refused without a write), persists `recentFiles` and rolls the marker back
/// when the write fails. The answer is the updated real list (order, timestamps
/// and cap unchanged; the UI sorts pinned rows first).
#[tauri::command]
pub fn cad_set_recent_pinned(
    shared: tauri::State<'_, ProbeShared>,
    opaque: String,
    display_name: String,
    pinned: bool,
) -> Result<CadRecentFiles, String> {
    cad_set_recent_pinned_impl(&shared.0, &opaque, &display_name, pinned)
}

/// `cad_recovery_files` command: the recovery snapshots this carrier can open.
///
/// A host file capability like the recent list, served by the host's
/// [`crate::state::ShellRecoveryHost`] seam because the store lives on the
/// `!Send` owner-thread session. A host without the seam refuses with the stable
/// marker (`unsupported-runtime: cad_recovery_files`); it never answers an empty
/// list that would read as "nothing to recover".
#[tauri::command]
pub fn cad_recovery_files(
    shared: tauri::State<'_, ProbeShared>,
) -> Result<CadRecoveryFiles, String> {
    cad_recovery_files_impl(&shared.0)
}

/// `cad_open_recovery` command: start opening one listed recovery snapshot.
///
/// The argument is exactly `{ key }` — the store's hex key, never a path. The
/// host validates it and resolves the location from its own store, so a crafted
/// key is refused rather than opened; a real failure (missing archive) rejects
/// unchanged. Resolving means the platform open was **started**; the document
/// outcome still arrives through `cad_status`.
#[tauri::command]
pub fn cad_open_recovery(
    shared: tauri::State<'_, ProbeShared>,
    key: String,
) -> Result<CadCommandAck, String> {
    cad_open_recovery_impl(&shared.0, &key)
}

/// `cad_ymodel_resource_preview` command: what a `.ymodel` save would embed.
///
/// Read-only (ADR-0040 D17): it lists the resources the open document references
/// with their size and whether the host can read them, plus the document's
/// current self-containment flag. Nothing is written, so a cancelled save dialog
/// leaves no trace. The session is `!Send` and owned by the owner thread, so the
/// read is marshalled through the host's [`crate::state::ShellYmodelHost`] seam.
///
/// A carrier that installs no `.ymodel` archive has no seam: the answer is the
/// stable `unsupported-runtime: ymodel`, never an empty preview that would read as
/// "nothing to embed".
#[tauri::command]
pub fn cad_ymodel_resource_preview(
    shared: tauri::State<'_, ProbeShared>,
) -> Result<CadYmodelResources, String> {
    cad_ymodel_resource_preview_impl(&shared.0)
}

/// `cad_set_embed_resources` command: store the save dialog's choice on the
/// document (ADR-0040 D3).
///
/// Admission only: `{accepted:true}` means **queued**, exactly like every other
/// typed write on this transport. The owner tick drains it into
/// `CadSession::set_embed_resources`, so a refusal (a document write that cannot
/// land) surfaces through `cad_status.error` rather than a fabricated success.
///
/// A carrier with no `.ymodel` archive has no seam and refuses here, before the
/// queue: accepting the choice would store a flag no file on that carrier can
/// carry.
#[tauri::command]
pub fn cad_set_embed_resources(
    shared: tauri::State<'_, ProbeShared>,
    embed: bool,
) -> Result<CadCommandAck, String> {
    cad_set_embed_resources_impl(&shared.0, embed)
}

/// `cad_pick_directory` command: open the carrier's folder chooser.
///
/// The Options > Files page asks for one local absolute directory. The reply is
/// the chosen path, or `null` when the user closed the dialog without choosing.
///
/// The command does **not** run the chooser on the calling thread: Tauri commands
/// run on the GTK main thread here, and an open portal dialog would freeze the
/// frame loop. [`DirectoryPicker::begin`](crate::directory::DirectoryPicker::begin)
/// admits one pick and starts its worker; the owner tick drains the pending slot
/// (`state::drain_directory_pick`), and this async body waits for that answer on a
/// blocking-pool thread. A chooser failure is the explicit
/// `pick_directory.failed: …` error, never a `null` that reads as a cancellation.
///
/// A carrier that installs no picker (`dom-canvas`, and the native carriers that
/// have not wired one yet) refuses with `unsupported-runtime: pick_directory`.
#[tauri::command]
pub async fn cad_pick_directory(
    shared: tauri::State<'_, ProbeShared>,
) -> Result<Option<String>, String> {
    let pending = cad_pick_directory_impl(&shared.0)?;
    tauri::async_runtime::spawn_blocking(move || match pending.recv() {
        Ok(answer) => answer,
        Err(_) => Err(cad_ui_core::session::PICK_DIRECTORY_LOST.to_string()),
    })
    .await
    .map_err(|error| cad_ui_core::session::pick_directory_failed(&error.to_string()))?
}

/// `cad_pick_file` command: open the carrier's local file chooser.
///
/// The XREF Attach Browse button (and later other file-carrying dialogs) asks
/// for one local absolute file. `title` is the optional window caption and
/// `extensions` is an optional allow-list such as `["dwg", "dxf"]`. The reply is
/// the chosen path, or `null` when the user closed the dialog without choosing.
///
/// The command does **not** run the chooser on the calling thread: Tauri commands
/// run on the GTK main thread here, and an open portal dialog would freeze the
/// frame loop. [`FilePicker::begin`](crate::file_pick::FilePicker::begin) admits
/// one pick and starts its worker; the owner tick drains the pending slot
/// (`state::drain_file_pick`), and this async body waits for that answer on a
/// blocking-pool thread. A chooser failure is the explicit
/// `pick_file.failed: …` error and an invalid filter is
/// `pick_file.invalid_filter: …`; neither is ever a `null` that reads as a
/// cancellation.
///
/// A carrier that installs no picker (`dom-canvas`, and the native carriers that
/// have not wired one yet) refuses with `unsupported-runtime: pick_file`.
#[tauri::command]
pub async fn cad_pick_file(
    shared: tauri::State<'_, ProbeShared>,
    title: Option<String>,
    extensions: Option<Vec<String>>,
) -> Result<Option<String>, String> {
    let pending = cad_pick_file_impl(&shared.0, title, extensions)?;
    tauri::async_runtime::spawn_blocking(move || match pending.recv() {
        Ok(answer) => answer,
        Err(_) => Err(cad_ui_core::session::PICK_FILE_LOST.to_string()),
    })
    .await
    .map_err(|error| cad_ui_core::session::pick_file_failed(&error.to_string()))?
}

/// `cad_status` command: the latest main-thread CAD snapshot, with the host-side
/// (transport) error merged in and the carrier described by one typed
/// `hostProfile` object.
///
/// Before a session exists (or in probe mode) the snapshot is explicit (no
/// fabricated document/count/camera). A host bind/present/tick error is shown
/// even when the CadSession business error is `None`, and the business/open
/// error is preserved when the host error clears.
///
/// The envelope is [`WireStatus`]: the frozen [`cad_ui_core::session::CadStatus`]
/// fields (unchanged, same order) followed by the always-present `hostProfile`.
/// On this carrier the profile is
/// [`cad_ui_core::session::HostProfile::native_below`] (native document
/// owner, palettes served, standard views undeclared) and there is no
/// `canvasSession` key. The old "carrier signalled by the presence/absence of
/// `surfaceMode`" story is dead: every carrier now names itself.
#[tauri::command]
pub fn cad_status(shared: tauri::State<'_, ProbeShared>) -> WireStatus<'static> {
    cad_status_wire_impl(&shared.0)
}

/// `probe_input` command: sequence-gate one frontend input and route it.
///
/// In CAD mode a pointer/wheel input is queued for the main thread only when the
/// CAD session is ready; before that it is refused with an explicit `cad_waiting`
/// reason (never a pretend success), and a full queue is refused explicitly.
/// `resize` is applied by the tick through the CAD rect path.
#[tauri::command]
pub fn probe_input(shared: tauri::State<'_, ProbeShared>, input: ProbeInput) -> ProbeInputAck {
    probe_input_impl(&shared.0, input)
}

// The shared wrappers, `COMMAND_NAMES` and `register_commands` are generated
// from the one registry table. This is the only desktop emitter invocation.
cad_ui_core::cad_wire_registry!(emit_tauri_wire_registry);

#[cfg(test)]
mod tests;
