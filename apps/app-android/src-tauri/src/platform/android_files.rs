#![allow(unused_imports, unused_macros)]
use super::*;

/// File selection/read/write over the Android Storage Access Framework.
///
/// The interaction is event-based, exactly like the desktop host: `begin_*`
/// arms one purpose and starts the Kotlin picker/reader, and `poll()` drains the
/// outcome into a [`FileEvent`]. The purpose is owned **here**, not in Kotlin, so
/// an open-chosen URI can never be handed back as a save target.
///
/// Off the Android target every entry point refuses explicitly (the SAF bridge
/// is only compiled for Android) and `poll()` is empty; the refusal tests run on
/// the development host.
pub struct AndroidFiles {
    /// Events queued by this platform (never fabricated; `poll` only drains this).
    events: RefCell<Vec<FileEvent>>,
    /// The last successfully opened/reopened target, used only as the SAF open
    /// picker's `EXTRA_INITIAL_URI` hint (never as document state).
    recent: RefCell<Option<FileTarget>>,
    /// The one SAF interaction in flight (Android only).
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    armed: Cell<Option<FilePurpose>>,
}
impl Default for AndroidFiles {
    fn default() -> Self {
        Self::new()
    }
}
impl AndroidFiles {
    /// Files for the Android host (SAF on the Android target).
    pub fn new() -> Self {
        Self {
            events: RefCell::new(Vec::new()),
            recent: RefCell::new(None),
            armed: Cell::new(None),
        }
    }

    /// Refuse a second concurrent interaction: the single armed purpose would be
    /// overwritten and the results cross-wired.
    #[cfg(target_os = "android")]
    fn arm(&self, purpose: FilePurpose) -> CadResult<()> {
        if self.armed.get().is_some() {
            return Err(CadError::Unsupported(
                "a file interaction is already in progress".into(),
            ));
        }
        self.armed.set(Some(purpose));
        Ok(())
    }
}
impl PlatformFiles for AndroidFiles {
    fn begin_open(&self) -> CadResult<()> {
        #[cfg(target_os = "android")]
        {
            self.arm(FilePurpose::Open)?;
            // The remembered document URI is the picker's starting hint; Android
            // derives the containing folder from it. A first open has none.
            let initial = self
                .recent
                .borrow()
                .as_ref()
                .map(|target| target.opaque.clone());
            if let Err(error) = crate::saf::launch_open(initial.as_deref()) {
                self.armed.set(None);
                return Err(CadError::Unsupported(format!(
                    "the Android SAF open picker could not be started: {error}"
                )));
            }
            Ok(())
        }
        #[cfg(not(target_os = "android"))]
        {
            Err(CadError::Unsupported(policy::file_refusal("open")))
        }
    }

    fn begin_open_target(&self, target: &FileTarget) -> CadResult<()> {
        #[cfg(target_os = "android")]
        {
            self.arm(FilePurpose::Open)?;
            if let Err(error) = crate::saf::read_uri_async(&target.opaque) {
                self.armed.set(None);
                return Err(CadError::Unsupported(format!(
                    "the Android SAF document read could not be started: {error}"
                )));
            }
            Ok(())
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = target;
            Err(CadError::Unsupported(policy::file_refusal("open target")))
        }
    }

    fn begin_save(&self, purpose: SavePurpose, default_name: &str) -> CadResult<()> {
        // SAF has no per-format save filter: the connector Save As extensions
        // (.stl/.obj/.ply/.off/.ifc/.skp) are reachable only by typing the file
        // name, and those paths are NOT VERIFIED on Android this round.
        #[cfg(target_os = "android")]
        {
            self.arm(FilePurpose::Save(purpose))?;
            if let Err(error) = crate::saf::launch_save(default_name) {
                self.armed.set(None);
                return Err(CadError::Unsupported(format!(
                    "the Android SAF save picker could not be started: {error}"
                )));
            }
            Ok(())
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = (purpose, default_name);
            Err(CadError::Unsupported(policy::file_refusal("save")))
        }
    }

    fn write_atomic(&self, target: &FileTarget, bytes: &[u8]) -> CadResult<()> {
        #[cfg(target_os = "android")]
        {
            // SAF has no atomic replace (see `crate::platform::saf_write`): the
            // Kotlin lane stages the bytes in a cache file, then streams them into
            // the provider. A provider that refuses the sibling `.bak` document
            // is the common case and latches `save.no_backup` for the host status.
            saf_write::write_via_saf(&saf_write::JniSaf, &target.opaque, bytes).map_err(|error| {
                CadError::InvalidInput(format!("writing {} failed: {error}", target.display_name))
            })
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = (target, bytes);
            Err(CadError::Unsupported(policy::file_refusal("atomic write")))
        }
    }

    fn read_target(&self, target: &FileTarget) -> Result<Vec<u8>, String> {
        #[cfg(target_os = "android")]
        {
            // Synchronous because the shared save funnel's conflict check is
            // synchronous: the Kotlin lane reads the document on the caller's
            // (tick) thread. An absent/unreadable target is an error, never empty
            // bytes, so an in-place save it cannot verify refuses.
            saf_write::read_via_saf(&saf_write::JniSaf, &target.opaque)
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = target;
            Err("unsupported-runtime: read_target".to_string())
        }
    }

    fn set_source(&self, _target: Option<&FileTarget>) {
        // Bookkeeping only: overwriting the opened document is an explicit user
        // choice (ADR-0041 D4); this carrier keeps no identity to refuse.
    }

    fn set_recent_target(&self, target: Option<&FileTarget>) {
        *self.recent.borrow_mut() = target.cloned();
    }

    fn poll(&self) -> Vec<FileEvent> {
        #[cfg(target_os = "android")]
        {
            // Read the platform result and translate it here; the core only ever
            // sees this queue (no event is fabricated).
            let result = crate::saf::poll();
            match self.armed.get() {
                Some(purpose) => {
                    // Pending keeps the purpose armed; a terminal clears it.
                    if let Some(event) = saf_event(purpose, result) {
                        self.armed.set(None);
                        // A delivered document supersedes any previous save
                        // notice: it describes a document that is no longer open.
                        if matches!(event, FileEvent::Opened { .. }) {
                            clear_save_without_backup_notice();
                        }
                        self.events.borrow_mut().push(event);
                    }
                }
                None => {
                    // Nothing armed: only an external/cold-start open is accepted.
                    if let Some(event) = cold_event(result) {
                        if matches!(event, FileEvent::Opened { .. }) {
                            clear_save_without_backup_notice();
                        }
                        self.events.borrow_mut().push(event);
                    }
                }
            }
        }
        std::mem::take(&mut *self.events.borrow_mut())
    }
}
/// The React-reported CAD content rectangle + scale ([`SurfaceSource`]).
///
/// The tick writes it from the accepted `probe_input` `resize` metrics
/// ([`Self::set_metrics`]); it is never derived from the platform surface, because
/// the session's canvas metrics are DOM/world geometry, not swapchain pixels.
#[derive(Clone, Default)]
pub struct AndroidSurface {
    metrics: Rc<Cell<Option<SurfaceMetrics>>>,
}
impl AndroidSurface {
    /// A surface source with no metrics yet (the session defers creation).
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the current CAD content rectangle (logical) and scale.
    pub fn set_metrics(&self, metrics: SurfaceMetrics) {
        self.metrics.set(Some(metrics));
    }

    /// Clear the metrics (no live WebView layout yet).
    pub fn clear(&self) {
        self.metrics.set(None);
    }
}
impl SurfaceSource for AndroidSurface {
    fn surface(&self) -> Option<SurfaceMetrics> {
        self.metrics.get()
    }
}
/// The asset directories announced by the Kotlin asset handshake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetDirs {
    /// Extracted CAD font package (`fonts/` + `fonts.json`).
    pub fonts: PathBuf,
    /// Extracted raster-image directory (empty when the APK ships none).
    pub images: PathBuf,
}
pub(crate) static ASSET_DIRS: Mutex<Option<AssetDirs>> = Mutex::new(None);
/// Record the directories the Kotlin lane extracted from the APK.
///
/// Both paths are real filesystem paths (the Kotlin lane extracts APK assets
/// first); an empty `fonts` path is refused instead of stored, because a blank
/// path would look like a valid but empty font package.
pub fn set_asset_dirs(fonts: PathBuf, images: PathBuf) -> CadResult<()> {
    if fonts.as_os_str().is_empty() {
        return Err(CadError::InvalidInput(
            "nativeAssetsReady: font directory is empty; no asset package was extracted".into(),
        ));
    }
    let dirs = AssetDirs { fonts, images };
    *ASSET_DIRS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(dirs);
    Ok(())
}
/// The announced asset directories, if the handshake has run.
pub fn asset_dirs() -> Option<AssetDirs> {
    ASSET_DIRS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()
}
/// Durable config file name inside the app's private `filesDir`.
///
/// Same name the desktop hosts use, so the documented `ViewerConfig` document and
/// the `preference.json` user-preference patch mean the same thing on every host.
pub const CONFIG_FILE: &str = "config.json";
/// Durable user-preference file name inside the app's private `filesDir`.
pub const PREFERENCE_FILE: &str = "preference.json";
/// Where this host keeps its durable files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Location {
    /// An explicit directory (unit tests and an explicit composition).
    Files(PathBuf),
    /// Resolve lazily from the `nativeAssetsReady` announcement. Lazy on purpose:
    /// the handshake is posted from the Android UI thread and may land after Tauri
    /// `setup`, while this store is built during `setup`.
    Handshake,
    /// No durable location: the explicit non-persistent behaviour.
    None,
}
/// Logged once when durability is requested before the handshake has run.
pub(crate) static HANDSHAKE_NOTICE: AtomicBool = AtomicBool::new(false);
/// The app's private `filesDir`, derived from the announced font directory.
///
/// The frozen Kotlin contract announces `fontsDir = File(filesDir, "fonts")`, so
/// `filesDir` is exactly its parent. It is **never** guessed: no announcement (or
/// an unusable one) answers `None` and the store stays non-persistent.
pub(crate) fn handshake_files_dir() -> Option<PathBuf> {
    files_dir_from(asset_dirs().as_ref())
}
/// The pure derivation behind [`handshake_files_dir`].
pub(crate) fn files_dir_from(dirs: Option<&AssetDirs>) -> Option<PathBuf> {
    let dirs = dirs?;
    let parent = dirs.fonts.parent()?;
    // A bare `fonts` relative path has an empty parent; that is not a location.
    (!parent.as_os_str().is_empty()).then(|| parent.to_path_buf())
}
/// The durable config/preference store of this carrier.
///
/// Reads distinguish absent from unreadable exactly like the desktop
/// `ReactConfigStore` (an absent file is a normal first run, an unreadable one is
/// a diagnostic), and a preference write creates the directory and replaces the
/// file atomically. When no durable location is known — the `nativeAssetsReady`
/// handshake has not run, or the store was explicitly built without one — the
/// behaviour is the shared [`cad_platform::NonPersistentConfigStore`] one: reads
/// answer `Absent` and persistence refuses with `Unsupported`. No path is ever
/// invented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AndroidConfigStore {
    location: Location,
}
impl Default for AndroidConfigStore {
    fn default() -> Self {
        Self::from_handshake()
    }
}
impl AndroidConfigStore {
    /// A store over an explicit files directory (the app's private `filesDir`).
    pub fn with_files_dir(files_dir: impl Into<PathBuf>) -> Self {
        Self {
            location: Location::Files(files_dir.into()),
        }
    }

    /// A store that resolves its directory from the `nativeAssetsReady` handshake
    /// on every call, so an announcement that lands after `setup` still applies.
    pub fn from_handshake() -> Self {
        Self {
            location: Location::Handshake,
        }
    }

    /// A store with no durable location: reads `Absent`, persistence `Unsupported`.
    pub fn non_persistent() -> Self {
        Self {
            location: Location::None,
        }
    }

    /// The resolved `filesDir`, or `None` while no durable location is known.
    fn files_dir(&self) -> Option<PathBuf> {
        match &self.location {
            Location::Files(dir) => Some(dir.clone()),
            Location::Handshake => {
                let resolved = handshake_files_dir();
                if resolved.is_none() && !HANDSHAKE_NOTICE.swap(true, Ordering::Relaxed) {
                    log::info!(
                        "[probe] android config: no filesDir announced yet (nativeAssetsReady); \
                         preference persistence is unavailable (reads answer Absent, writes are \
                         refused) until the handshake lands"
                    );
                }
                resolved
            }
            Location::None => None,
        }
    }

    /// The durable `config.json` path, if a location is known.
    fn config_path(&self) -> Option<PathBuf> {
        self.files_dir().map(|dir| dir.join(CONFIG_FILE))
    }

    /// The durable `preference.json` path, if a location is known.
    fn preference_path(&self) -> Option<PathBuf> {
        self.files_dir().map(|dir| dir.join(PREFERENCE_FILE))
    }
}
impl ConfigStore for AndroidConfigStore {
    fn load_config(&self) -> ConfigLoad {
        load_file(self.config_path().as_deref())
    }

    fn load_preference(&self) -> ConfigLoad {
        load_file(self.preference_path().as_deref())
    }

    fn persist_preference(&self, text: &str) -> CadResult<()> {
        let Some(path) = self.preference_path() else {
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
        atomic_replace(&path, text.as_bytes())
    }
}
/// The `ConfigStore` this host uses, as the trait object the session takes.
///
/// Resolves `filesDir` from the asset handshake; a later announcement still
/// applies because the resolution is per call, and the same store instance serves
/// both the startup load and every preference write.
pub fn boxed_config_store() -> Rc<dyn ConfigStore> {
    Rc::new(AndroidConfigStore::from_handshake())
}
