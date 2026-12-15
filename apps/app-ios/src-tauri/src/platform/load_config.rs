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
/// The sandbox home directory (`NSHomeDirectory()` on iOS, `$HOME` elsewhere).
///
/// `None` when it cannot be resolved: callers refuse persistence rather than
/// inventing a path.
pub fn home_dir() -> Option<PathBuf> {
    #[cfg(target_os = "ios")]
    {
        let home = objc2_foundation::NSHomeDirectory();
        let text = home.to_string();
        if text.is_empty() {
            None
        } else {
            Some(PathBuf::from(text))
        }
    }
    #[cfg(not(target_os = "ios"))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

/// The carrier-private directory for durable host data
/// (`<home>/Library/Application Support/yacr`).
///
/// `None` when the home directory is not resolvable: a caller that needs a
/// durable private place then refuses rather than inventing one.
pub fn config_dir() -> Option<PathBuf> {
    home_dir().map(|home| {
        home.join("Library")
            .join("Application Support")
            .join("yacr")
    })
}

/// The app's Documents directory (created on demand). On iOS this directory is
/// exposed in the Files app through `UIFileSharingEnabled` and is the sandbox
/// destination used by the iOS save funnel.
pub fn app_documents_dir() -> Option<PathBuf> {
    let home = home_dir()?;
    let dir = home.join("Documents");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// Locate the bundled `font-assets` font package (staged by
/// `scripts/build-ios-ui.sh` and copied through Tauri `bundle.resources`).
///
/// On iOS the executable lives at `<App.app>/Yacr`; the generated Xcode project
/// copies the resources folder to `<App.app>/assets`. The candidates cover both
/// the folder-preserving and flattened layouts. Returns `None` when no
/// `fonts.json` is found — the caller keeps `fonts_dir = None` rather than
/// pointing at an invented path.
pub fn bundled_font_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let bundle = exe.parent()?;
    let candidates = [
        bundle.join("assets").join("font-assets"),
        bundle.join("font-assets"),
        bundle.join("assets").join("fonts"),
    ];
    candidates
        .into_iter()
        .find(|dir| dir.join("fonts.json").is_file())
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
/// The real iOS open chooser: a `UIDocumentPickerViewController` in import mode.
///
/// Runs on the single-flight worker; the picker is presented on the main thread
/// through `AppHandle::run_on_main_thread` and the worker waits for the delegate
/// callback on a bounded channel. Import mode gives a local copy of the chosen
/// file, so the worker reads it without security-scoped bookmarks. A cancelled
/// picker is `Cancelled`, every failure (no root controller, present failure,
/// timeout) is an explicit `Failed`, never a fabricated path.
#[cfg(target_os = "ios")]
pub(crate) fn native_choose(
    app: &tauri::AppHandle,
    labels: &IosOpenDialogLabels,
    _initial: Option<&Path>,
) -> FileChooserOutcome {
    use std::time::Duration;

    let (outcome_tx, outcome_rx) = std::sync::mpsc::sync_channel::<FileChooserOutcome>(1);
    let main_labels = labels.clone();
    let dispatched = app.run_on_main_thread(move || {
        picker::present(&main_labels, outcome_tx);
    });
    if let Err(error) = dispatched {
        return FileChooserOutcome::Failed(labels.picker_failed(&error.to_string()));
    }
    match outcome_rx.recv_timeout(Duration::from_secs(600)) {
        Ok(outcome) => outcome,
        Err(error) => FileChooserOutcome::Failed(labels.picker_failed(&error.to_string())),
    }
}

#[cfg(target_os = "ios")]
mod picker {
    #![allow(deprecated)]
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::sync::mpsc::SyncSender;
    use std::sync::Mutex;

    use objc2::rc::Retained;
    use objc2::runtime::ProtocolObject;
    use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
    use objc2_foundation::{NSArray, NSObject, NSObjectProtocol, NSString, NSURL};
    use objc2_ui_kit::{
        UIApplication, UIDocumentPickerDelegate, UIDocumentPickerMode,
        UIDocumentPickerViewController,
    };

    use super::{FileChooserOutcome, IosOpenDialogLabels};

    pub(super) struct PickerIvars {
        tx: Mutex<Option<SyncSender<FileChooserOutcome>>>,
    }

    define_class!(
        // SAFETY: NSObject has no subclassing requirements; the delegate does
        // not implement Drop.
        #[unsafe(super = NSObject)]
        #[thread_kind = MainThreadOnly]
        #[ivars = PickerIvars]
        struct PickerDelegate;

        // SAFETY: NSObjectProtocol has no safety requirements.
        unsafe impl NSObjectProtocol for PickerDelegate {}

        // SAFETY: UIDocumentPickerDelegate has no safety requirements.
        unsafe impl UIDocumentPickerDelegate for PickerDelegate {
            #[unsafe(method(documentPicker:didPickDocumentsAtURLs:))]
            fn did_pick(
                &self,
                _controller: &UIDocumentPickerViewController,
                urls: &NSArray<NSURL>,
            ) {
                let Some(tx) = self.ivars().tx.lock().unwrap().take() else {
                    return;
                };
                if urls.count() == 0 {
                    let _ = tx.send(FileChooserOutcome::Cancelled);
                    return;
                }
                let url = urls.objectAtIndex(0);
                match url.path() {
                    Some(path) => {
                        let _ = tx.send(FileChooserOutcome::Path(PathBuf::from(path.to_string())));
                    }
                    None => {
                        let _ = tx.send(FileChooserOutcome::Failed(
                            "the picked document URL has no local path".to_string(),
                        ));
                    }
                }
            }

            #[unsafe(method(documentPickerWasCancelled:))]
            fn cancelled(&self, _controller: &UIDocumentPickerViewController) {
                let Some(tx) = self.ivars().tx.lock().unwrap().take() else {
                    return;
                };
                let _ = tx.send(FileChooserOutcome::Cancelled);
            }
        }
    );

    impl PickerDelegate {
        fn new(mtm: MainThreadMarker, tx: SyncSender<FileChooserOutcome>) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(PickerIvars {
                tx: Mutex::new(Some(tx)),
            });
            // SAFETY: NSObject's init signature is correct.
            unsafe { msg_send![super(this), init] }
        }
    }

    thread_local! {
        static ACTIVE_DELEGATE: RefCell<Option<Retained<PickerDelegate>>> =
            const { RefCell::new(None) };
    }

    #[allow(deprecated)]
    pub(super) fn present(labels: &IosOpenDialogLabels, tx: SyncSender<FileChooserOutcome>) {
        let Some(mtm) = MainThreadMarker::new() else {
            let _ = tx.send(FileChooserOutcome::Failed(
                labels.picker_failed("the document picker requires the main thread"),
            ));
            return;
        };
        let types = NSArray::from_retained_slice(&[
            NSString::from_str("public.data"),
            NSString::from_str("public.item"),
        ]);
        let picker = UIDocumentPickerViewController::initWithDocumentTypes_inMode(
            UIDocumentPickerViewController::alloc(mtm),
            &types,
            UIDocumentPickerMode::Import,
        );
        let delegate = PickerDelegate::new(mtm, tx.clone());
        picker.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        ACTIVE_DELEGATE.with(|slot| *slot.borrow_mut() = Some(delegate));

        let app = UIApplication::sharedApplication(mtm);
        let root = app
            .keyWindow()
            .and_then(|window| window.rootViewController());
        let Some(root) = root else {
            let _ = tx.send(FileChooserOutcome::Failed(labels.picker_failed(
                "no root view controller is available to present the picker",
            )));
            return;
        };
        // Present from the topmost controller when one is already presented.
        let mut presenter = root;
        if let Some(presented) = presenter.presentedViewController() {
            presenter = presented;
        }
        presenter.presentViewController_animated_completion(&picker, true, None);
    }
}
