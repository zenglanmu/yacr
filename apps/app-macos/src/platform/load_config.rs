#![allow(unused_imports, unused_macros)]
use super::*;

impl ConfigStore for ReactConfigStore {
    fn load_config(&self) -> ConfigLoad {
        load_file(self.config_path.as_deref())
    }

    fn load_preference(&self) -> ConfigLoad {
        load_file(self.preference_path.as_deref())
    }

    fn persist_preference(&self, text: &str) -> CadResult<()> {
        let Some(path) = &self.preference_path else {
            return Err(CadError::Unsupported(
                "no durable preference path; preference persistence is disabled".into(),
            ));
        };
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| CadError::InvalidInput(error.to_string()))?;
            }
        }
        atomic_write(path, text.as_bytes())
    }
}
/// Resolve the durable config/preference paths under
/// `$HOME/Library/Application Support/yacr`.
///
/// `None` when `HOME` is not resolvable: the store then refuses persistence
/// explicitly (the host falls back to in-memory defaults).
pub fn config_paths() -> (Option<PathBuf>, Option<PathBuf>) {
    match config_dir() {
        Some(app) => (
            Some(app.join("config.json")),
            Some(app.join("preference.json")),
        ),
        None => (None, None),
    }
}
/// The carrier-private directory for durable host data
/// (`$HOME/Library/Application Support/yacr`).
///
/// `None` when `HOME` is not resolvable: a caller that needs a durable private
/// place must then refuse rather than invent one. This is the one carrier helper
/// both [`config_paths`] and [`recovery_dir`] derive from.
pub fn config_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("yacr")
    })
}
/// The recovery-snapshot directory (ADR-0037 D12), beside the config files:
/// `~/Library/Application Support/yacr/recovery`.
///
/// Carrier-private on purpose: it is **not** the document's directory, so a
/// snapshot can never be mistaken for the document or collide with a Save As.
/// Created lazily by the store on the first write.
pub fn recovery_dir() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("recovery"))
}
/// Durable wire key of the renderer backend preference
/// (`auto`/`vulkan`/`dx12`/`metal`).
///
/// It is a top-level user-preference leaf, i.e. the store path `wgpu_backend` in
/// the same durable `preference.json` every other user preference uses.
pub const WGPU_BACKEND_KEY: &str = "wgpu_backend";
/// Read the persisted `wgpu_backend` preference through the host's own store.
///
/// The probe renderer reads this once per presenter construction (never per
/// frame) through the same [`ConfigStore::load_preference`] every other user
/// preference uses — no second store and no ad-hoc file path. An absent or
/// unreadable file, malformed JSON, or a non-string value yields `None`, which
/// the caller maps to the renderer's `auto` default (Metal on macOS). The value
/// is returned verbatim, so `metal` is the normal explicit choice on this host.
/// `ui.wgpu_backend` is also accepted so a nested projection cannot silently
/// disable the setting; the canonical path stays `wgpu_backend`.
pub fn wgpu_backend_preference(store: &dyn ConfigStore) -> Option<String> {
    let ConfigLoad::Text { text, .. } = store.load_preference() else {
        return None;
    };
    backend_preference_from_json(&text)
}
/// Pure extraction behind [`wgpu_backend_preference`] (unit-testable).
pub(crate) fn backend_preference_from_json(text: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    value
        .get(WGPU_BACKEND_KEY)
        .or_else(|| value.get("ui").and_then(|ui| ui.get(WGPU_BACKEND_KEY)))
        .and_then(|value| value.as_str())
        .map(str::to_string)
}
/// Read a config/preference file, distinguishing absent from unreadable.
pub(crate) fn load_file(path: Option<&Path>) -> ConfigLoad {
    let Some(path) = path else {
        return ConfigLoad::Absent;
    };
    match std::fs::read_to_string(path) {
        Ok(text) => ConfigLoad::Text {
            path: path.display().to_string(),
            text,
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => ConfigLoad::Absent,
        Err(error) => ConfigLoad::Unreadable {
            path: path.display().to_string(),
            reason: error.to_string(),
        },
    }
}
/// Write `bytes` to `path` atomically (temp file in the same directory + rename).
///
/// Config/preference writes ask for no `.bak`; only a document save keeps one.
pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> CadResult<()> {
    atomic_replace(path, bytes, false)
}
/// A localized reason for a failed drawing read.
pub(crate) fn read_failure(path: &Path, error: std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::NotFound {
        format!("drawing path does not exist: {}", path.display())
    } else {
        error.to_string()
    }
}
/// The parent directory of a successfully-opened target, when it is a real
/// directory.
///
/// The macOS opaque handle is an absolute filesystem path, so the parent is the
/// directory the panel should start in. A scheme handle or a missing parent
/// yields `None`, never a bogus folder.
pub(crate) fn recent_directory(target: &FileTarget) -> Option<PathBuf> {
    if target.opaque.is_empty() || target.opaque.contains("://") {
        return None;
    }
    let parent = Path::new(&target.opaque).parent()?;
    if parent.as_os_str().is_empty() || !parent.is_dir() {
        return None;
    }
    Some(parent.to_path_buf())
}
/// The real native open chooser (in-process AppKit `NSOpenPanel`).
///
/// Runs on the single-flight worker; the panel itself is created inside a
/// main-thread hop (`AppHandle::run_on_main_thread`) and the worker blocks on a
/// one-shot channel for the outcome. AppKit requires the panel on the main
/// thread and `runModal` runs its own modal event loop there, so the host stays
/// responsive while the panel is open; the worker is the only thread that waits
/// on the result channel. The panel's modal response is the real user answer —
/// OK with a resolved local path is [`FileChooserOutcome::Path`], any non-OK
/// response is [`FileChooserOutcome::Cancelled`] — and every other failure is a
/// localized [`FileChooserOutcome::Failed`], never a synthetic success.
#[cfg(target_os = "macos")]
pub(crate) fn native_choose(
    app: &tauri::AppHandle,
    labels: &MacosOpenDialogLabels,
    initial: Option<&Path>,
) -> FileChooserOutcome {
    let (outcome_tx, outcome_rx) = std::sync::mpsc::sync_channel::<FileChooserOutcome>(1);
    let main_labels = labels.clone();
    let initial = initial.map(Path::to_path_buf);
    let dispatched = app.run_on_main_thread(move || {
        // Capacity 1 means this send never blocks, even when the worker has
        // already gone away; a dropped receiver is not an error worth reporting.
        let _ = outcome_tx.send(show_open_panel(&main_labels, initial.as_deref()));
    });
    if let Err(error) = dispatched {
        return FileChooserOutcome::Failed(labels.picker_failed(&error.to_string()));
    }
    match outcome_rx.recv() {
        Ok(outcome) => outcome,
        Err(error) => FileChooserOutcome::Failed(labels.picker_failed(&error.to_string())),
    }
}
/// Build, configure and run `NSOpenPanel` on the main thread.
///
/// Never called on the main thread *while blocking*: it is the body of the hop,
/// so it runs to completion inline (its modal loop pumps AppKit events) and its
/// only result crosses back through the channel.
#[cfg(target_os = "macos")]
#[allow(deprecated)] // `setAllowedFileTypes:` is deprecated but still the only
                     // extension filter available without UTType bindings.
pub(crate) fn show_open_panel(
    labels: &MacosOpenDialogLabels,
    initial: Option<&Path>,
) -> FileChooserOutcome {
    use objc2_app_kit::{NSModalResponseOK, NSOpenPanel};
    use objc2_foundation::{NSArray, NSString, NSURL};

    let mtm = match objc2::MainThreadMarker::new() {
        Some(mtm) => mtm,
        None => {
            return FileChooserOutcome::Failed(
                labels.picker_failed("the system open panel requires the main thread"),
            );
        }
    };

    let panel = NSOpenPanel::openPanel(mtm);
    panel.setCanChooseFiles(true);
    panel.setCanChooseDirectories(false);
    panel.setAllowsMultipleSelection(false);

    let title = NSString::from_str(&labels.picker_title);
    panel.setTitle(Some(&title));
    // Start in the remembered drawing's directory when it still exists. The
    // panel API takes a file URL and only navigates to a real directory; a
    // stale hint is ignored (a convenience loss, never a failed open).
    if let Some(directory) = initial.filter(|directory| directory.is_dir()) {
        let path = NSString::from_str(&directory.to_string_lossy());
        let url = NSURL::fileURLWithPath(&path);
        panel.setDirectoryURL(Some(&url));
    }
    let filter = NSString::from_str(&labels.picker_filter);
    panel.setMessage(Some(&filter));

    let types = NSArray::from_retained_slice(
        &OPEN_EXTENSIONS
            .iter()
            .map(|extension| NSString::from_str(extension))
            .collect::<Vec<_>>(),
    );
    panel.setAllowedFileTypes(Some(&types));

    let accepted = panel.runModal() == NSModalResponseOK;
    if !accepted {
        return FileChooserOutcome::Cancelled;
    }

    match panel.URL().and_then(|url| url.path()) {
        Some(path) => FileChooserOutcome::Path(PathBuf::from(path.to_string())),
        None => FileChooserOutcome::Failed(labels.picker_local.clone()),
    }
}
