#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const KEY_PICKER_TITLE: &str = "macos.picker_title";
pub(crate) const KEY_PICKER_FILTER: &str = "macos.picker_filter";
pub(crate) const KEY_PICKER_EMPTY: &str = "macos.picker_empty";
pub(crate) const KEY_PICKER_LOCAL: &str = "macos.picker_local";
pub(crate) const KEY_PICKER_FAILED: &str = "macos.picker_failed";
/// The extensions `NSOpenPanel` allows, in display order.
///
/// `.rfa`/`.rft` are listed **on purpose**: the RVT adapter refuses a family file
/// with a precise `import.rvt.family_no_geometry` diagnostic, which is more
/// useful than the file being unselectable. They are deliberately *not* in any
/// "supported formats" copy (see `README.md` / the i18n filter labels).
/// `.skp` is the SketchUp preview lane (triangles only, never a measurement
/// source; an edge-only model is refused by name, not by the picker).
pub(crate) const OPEN_EXTENSIONS: &[&str] = &[
    "ymodel", "dwg", "dxf", "obj", "stl", "ply", "off", "coff", "gltf", "glb", "step", "stp",
    "ifc", "rvt", "rte", "rfa", "rft", "skp", "dgn",
];
/// The localized labels the native open dialog and open funnel use.
///
/// Built from the embedded UI catalogue; [`Self::from_locale`] selects the
/// shipped locale for the request and falls back to English for anything else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosOpenDialogLabels {
    pub picker_title: String,
    pub picker_filter: String,
    pub picker_empty: String,
    pub picker_local: String,
    /// Template containing a `{error}` placeholder.
    pub picker_failed: String,
}
impl MacosOpenDialogLabels {
    /// Labels for `locale`, resolved through the shared catalog. An unknown
    /// locale falls back to English (with a recorded reason) rather than showing
    /// a wrong language.
    pub fn from_locale(locale: &str) -> CadResult<Self> {
        let source = MessageSource::from_request(locale);
        let get = |key: &str| {
            source
                .catalog()
                .get(key)
                .map(str::to_string)
                .ok_or_else(|| CadError::InvalidInput(format!("i18n key missing: {key}")))
        };
        Ok(Self {
            picker_title: get(KEY_PICKER_TITLE)?,
            picker_filter: get(KEY_PICKER_FILTER)?,
            picker_empty: get(KEY_PICKER_EMPTY)?,
            picker_local: get(KEY_PICKER_LOCAL)?,
            picker_failed: get(KEY_PICKER_FAILED)?,
        })
    }

    /// Fill the `{error}` placeholder in the picker-failure template.
    pub fn picker_failed(&self, error: &str) -> String {
        self.picker_failed.replace("{error}", error)
    }
}
/// The outcome of a (possibly injected) file chooser.
///
/// Cancellation is distinct from failure so the funnel can grade them
/// differently; neither is ever a fabricated success.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileChooserOutcome {
    Path(PathBuf),
    Cancelled,
    Failed(String),
}
/// A dependency-injected chooser, `Send + Sync` so it can run on the worker.
pub type FileChooser =
    Arc<dyn Fn(&MacosOpenDialogLabels, Option<&Path>) -> FileChooserOutcome + Send + Sync>;
/// The single-flight file-interaction state (open **and** save share it),
/// guarded by one mutex so admission and the terminal hand-off cannot
/// interleave.
///
/// `busy` covers the whole lifetime of a request: it is set when a request is
/// admitted and cleared **only** by [`ReactFiles::poll`] when it takes the
/// accepted terminal event. A worker publishes the result but never touches
/// `busy`, so a stale worker cannot unlock a newer request.
pub(crate) struct OpenState {
    /// True from admission until the accepted terminal event is consumed.
    busy: bool,
    /// The single accepted terminal event awaiting delivery (capacity 1).
    terminal: Option<FileEvent>,
}
impl OpenState {
    fn new() -> Self {
        Self {
            busy: false,
            terminal: None,
        }
    }
}
/// React host file open/save/read implementation of [`PlatformFiles`].
///
/// Single-flight: at most one open or save worker runs at a time, and a request
/// stays busy until its accepted terminal event has been drained by
/// [`PlatformFiles::poll`] on the main thread. Results are handed over through a
/// single terminal slot (capacity 1) rather than an unbounded queue; the trait
/// itself carries no `Send` requirement.
pub struct ReactFiles {
    labels: Arc<MacosOpenDialogLabels>,
    chooser: FileChooser,
    save_labels: Arc<MacosSaveDialogLabels>,
    save_chooser: Option<SaveChooser>,
    state: Arc<Mutex<OpenState>>,
    /// The directory the next open chooser starts in, derived from the last
    /// successfully opened/reopened target (and the newest durable recent entry
    /// at startup). `None` means no hint.
    recent_dir: Arc<Mutex<Option<PathBuf>>>,
}
impl ReactFiles {
    /// Files with the real in-process `NSOpenPanel`/`NSSavePanel` choosers.
    ///
    /// The Tauri handle is needed only for the main-thread hop: the panels
    /// themselves are created inside the main-thread closure, never on the
    /// worker.
    #[cfg(target_os = "macos")]
    pub fn new(locale: &str, app: tauri::AppHandle) -> CadResult<Self> {
        let open_app = app.clone();
        let save_app = app;
        Self::with_choosers(
            locale,
            Arc::new(
                move |labels: &MacosOpenDialogLabels, initial: Option<&Path>| {
                    native_choose(&open_app, labels, initial)
                },
            ),
            Some(Arc::new(
                move |purpose, labels: &MacosSaveDialogLabels, default_name| {
                    save::native_save(&save_app, purpose, labels, default_name)
                },
            )),
        )
    }

    /// Files with a dependency-injected **open** chooser and no save chooser
    /// (unit tests, no GUI). A save request then fails explicitly, never with a
    /// fabricated path.
    ///
    /// The injected chooser runs on the same worker thread the native chooser
    /// uses, so its threading contract matches production.
    pub fn with_chooser(locale: &str, chooser: FileChooser) -> CadResult<Self> {
        Self::with_choosers(locale, chooser, None)
    }

    /// Files with both choosers injected (unit tests, no GUI).
    pub fn with_choosers(
        locale: &str,
        chooser: FileChooser,
        save_chooser: Option<SaveChooser>,
    ) -> CadResult<Self> {
        let labels = Arc::new(MacosOpenDialogLabels::from_locale(locale)?);
        let save_labels = Arc::new(MacosSaveDialogLabels::from_locale(locale)?);
        Ok(Self {
            labels,
            chooser,
            save_labels,
            save_chooser,
            state: Arc::new(Mutex::new(OpenState::new())),
            recent_dir: Arc::new(Mutex::new(None)),
        })
    }

    /// Admit one request, or reject while another is in flight or while its
    /// accepted terminal event is still queued. Holding the state mutex makes
    /// admission atomic against [`PlatformFiles::poll`].
    fn admit(&self) -> CadResult<()> {
        let mut state = self.state.lock().unwrap();
        if state.busy {
            return Err(CadError::InvalidInput(
                "an open is already in progress".into(),
            ));
        }
        state.busy = true;
        Ok(())
    }

    fn spawn(&self, name: &str, job: impl FnOnce() + Send + 'static) -> CadResult<()> {
        std::thread::Builder::new()
            .name(name.into())
            .spawn(job)
            .map(|_| ())
            .map_err(|error| {
                // The worker never started, so no terminal event can arrive:
                // release the admission this call just took.
                self.state.lock().unwrap().busy = false;
                CadError::InvalidInput(format!("open worker spawn failed: {error}"))
            })
    }
}
impl PlatformFiles for ReactFiles {
    fn begin_open(&self) -> CadResult<()> {
        self.admit()?;
        let chooser = self.chooser.clone();
        let labels = self.labels.clone();
        let state = self.state.clone();
        // Start in the last successfully opened target's parent (a real
        // directory) when one is known.
        let recent_dir = self.recent_dir.lock().unwrap().clone();
        self.spawn("react-open-chooser", move || {
            let event = match chooser(&labels, recent_dir.as_deref()) {
                FileChooserOutcome::Path(path) => match std::fs::read(&path) {
                    Ok(bytes) => FileEvent::Opened {
                        target: FileTarget::from_path(&path.to_string_lossy()),
                        bytes: Arc::from(bytes),
                    },
                    Err(error) => FileEvent::Failed {
                        purpose: FilePurpose::Open,
                        reason: read_failure(&path, error),
                    },
                },
                FileChooserOutcome::Cancelled => FileEvent::Cancelled {
                    purpose: FilePurpose::Open,
                },
                FileChooserOutcome::Failed(reason) => FileEvent::Failed {
                    purpose: FilePurpose::Open,
                    reason,
                },
            };
            // Publish only; `busy` stays set until `poll` takes this terminal.
            state.lock().unwrap().terminal = Some(event);
        })
    }

    fn begin_open_target(&self, target: &FileTarget) -> CadResult<()> {
        // Every target branch goes through the same admission — including the
        // missing-path branch — so a burst of missing targets is rejected by the
        // single-flight guard instead of queuing unbounded error events.
        self.admit()?;
        let path = PathBuf::from(&target.opaque);
        // A missing path is an explicit failure event, never a synthetic demo
        // fallback and never an empty success.
        if !path.exists() {
            self.state.lock().unwrap().terminal = Some(FileEvent::Failed {
                purpose: FilePurpose::Open,
                reason: format!("drawing path does not exist: {}", path.display()),
            });
            return Ok(());
        }
        let state = self.state.clone();
        let target = target.clone();
        self.spawn("react-open-read", move || {
            let event = match std::fs::read(&path) {
                Ok(bytes) => FileEvent::Opened {
                    target,
                    bytes: Arc::from(bytes),
                },
                Err(error) => FileEvent::Failed {
                    purpose: FilePurpose::Open,
                    reason: read_failure(&path, error),
                },
            };
            // Publish only; `busy` stays set until `poll` takes this terminal.
            state.lock().unwrap().terminal = Some(event);
        })
    }

    fn begin_save(&self, purpose: SavePurpose, default_name: &str) -> CadResult<()> {
        // Same admission as open: one file interaction at a time, never a queue.
        self.admit()?;
        let chooser = self.save_chooser.clone();
        let labels = self.save_labels.clone();
        let state = self.state.clone();
        let default_name = default_name.to_string();
        self.spawn("react-save-chooser", move || {
            let event = match chooser {
                Some(chooser) => match chooser(purpose, &labels, &default_name) {
                    FileChooserOutcome::Path(path) => FileEvent::SaveTarget {
                        purpose,
                        target: FileTarget::from_path(&path.to_string_lossy()),
                    },
                    FileChooserOutcome::Cancelled => FileEvent::Cancelled {
                        purpose: FilePurpose::Save(purpose),
                    },
                    FileChooserOutcome::Failed(reason) => FileEvent::Failed {
                        purpose: FilePurpose::Save(purpose),
                        reason,
                    },
                },
                // No chooser wired: an explicit failure, never a fabricated path.
                None => FileEvent::Failed {
                    purpose: FilePurpose::Save(purpose),
                    reason: labels.picker_failed("no save chooser is configured"),
                },
            };
            // Publish only; `busy` stays set until `poll` takes this terminal.
            state.lock().unwrap().terminal = Some(event);
        })
    }

    fn write_atomic(&self, target: &FileTarget, bytes: &[u8]) -> CadResult<()> {
        // The save write always keeps a `.bak` of the bytes it replaces
        // (ADR-0041 D4): overwriting the opened source is an explicit, allowed
        // save, and the backup is what protects the previous document.
        atomic_replace(Path::new(&target.opaque), bytes, true)
    }

    fn read_target(&self, target: &FileTarget) -> Result<Vec<u8>, String> {
        // Used only for the in-place `.ymodel` conflict check: the host compares
        // these bytes with the archive it opened. Never fabricate empty bytes.
        std::fs::read(&target.opaque).map_err(|error| {
            format!(
                "read {} failed: {error}",
                Path::new(&target.opaque).display()
            )
        })
    }

    fn set_source(&self, _target: Option<&FileTarget>) {
        // Bookkeeping only: overwriting the opened source is a legal, explicit
        // export (ADR-0041 D4), so this carrier keeps no identity to refuse.
    }

    fn set_recent_target(&self, target: Option<&FileTarget>) {
        *self.recent_dir.lock().unwrap() = target.and_then(recent_directory);
    }

    fn recent_location(&self, target: &FileTarget) -> Option<String> {
        recent_directory(target).map(|directory| directory.to_string_lossy().into_owned())
    }

    fn poll(&self) -> Vec<FileEvent> {
        // Take the accepted terminal and release the admission under one lock,
        // so a new request can only be admitted after the terminal is taken and
        // an in-flight worker can never be unlocked by this reset.
        let mut state = self.state.lock().unwrap();
        match state.terminal.take() {
            Some(event) => {
                state.busy = false;
                vec![event]
            }
            None => Vec::new(),
        }
    }
}
/// The React host's CAD surface: the frontend-reported content rect + scale.
///
/// `SurfaceSource` reads the shared cell; the DOM resize handler writes it
/// ([`Self::set_metrics`]) and a lost window clears it ([`Self::clear`]).
#[derive(Clone, Default)]
pub struct ReactSurface {
    metrics: Rc<Cell<Option<SurfaceMetrics>>>,
}
impl ReactSurface {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the current CAD content rectangle (logical) and scale.
    pub fn set_metrics(&self, metrics: SurfaceMetrics) {
        self.metrics.set(Some(metrics));
    }

    /// Clear the metrics (no mapped window yet).
    pub fn clear(&self) {
        self.metrics.set(None);
    }
}
impl SurfaceSource for ReactSurface {
    fn surface(&self) -> Option<SurfaceMetrics> {
        self.metrics.get()
    }
}
/// React host durable config/preference store (std-fs, no UI toolkit).
pub struct ReactConfigStore {
    pub(crate) config_path: Option<PathBuf>,
    pub(crate) preference_path: Option<PathBuf>,
}
impl ReactConfigStore {
    /// A store over explicit paths.
    pub fn new(config_path: PathBuf, preference_path: PathBuf) -> Self {
        Self {
            config_path: Some(config_path),
            preference_path: Some(preference_path),
        }
    }

    /// A store with no durable location: reads are `Absent`, persistence is an
    /// explicit `Unsupported` (the host falls back to in-memory defaults).
    pub fn non_persistent() -> Self {
        Self {
            config_path: None,
            preference_path: None,
        }
    }
}
