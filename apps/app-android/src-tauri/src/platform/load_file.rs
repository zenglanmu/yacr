#![allow(unused_imports, unused_macros)]
use super::*;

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
/// Monotonic suffix so two concurrent writes never share a temp path.
pub(crate) static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);
/// Write `bytes` to `path` atomically: temp file in the target's directory,
/// `sync_all`, rename over the target, then a best-effort parent-directory fsync.
///
/// Same shape as the desktop store: a failure at any step is an explicit
/// [`CadError`] naming the path, the temp file is removed, and a partial file is
/// never left in the target's place.
///
/// Unlike the desktop stores this has **no `.bak`**: the file it is used for is
/// the app-private config/preference file and the recovery snapshot pair, never a
/// user document. A user document is written through SAF ([`AndroidFiles`]), which
/// has no atomic replace at all (see [`saf_write`]).
pub(crate) fn atomic_replace(path: &Path, bytes: &[u8]) -> CadResult<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let stem = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("yacr");
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{stem}.{}.{sequence}.tmp", std::process::id()));
    if let Err(error) = write_then_rename(&tmp, path, bytes) {
        let _ = std::fs::remove_file(&tmp);
        return Err(error);
    }
    // Best effort: the rename already published the bytes, so a directory fsync
    // failure only weakens crash durability.
    if let Ok(directory) = std::fs::File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}
/// The fallible half of [`atomic_replace`]: create, write and sync the temp file,
/// then rename it over the target.
pub(crate) fn write_then_rename(tmp: &Path, path: &Path, bytes: &[u8]) -> CadResult<()> {
    let mut file = std::fs::File::create(tmp).map_err(|error| {
        CadError::InvalidInput(format!(
            "create temp file {} failed: {error}",
            tmp.display()
        ))
    })?;
    file.write_all(bytes).map_err(|error| {
        CadError::InvalidInput(format!("write {} failed: {error}", tmp.display()))
    })?;
    file.sync_all().map_err(|error| {
        CadError::InvalidInput(format!("sync {} failed: {error}", tmp.display()))
    })?;
    drop(file);
    std::fs::rename(tmp, path).map_err(|error| {
        CadError::InvalidInput(format!(
            "rename {} to {} failed: {error}",
            tmp.display(),
            path.display()
        ))
    })
}
/// Build the `HostOptions.fonts_dir`/`images_dir` pair from the announced assets.
///
/// `None` means the handshake has not run yet: no font package is installed and the
/// session reports the resulting locale/resource gap explicitly (never a fabricated
/// face). The tick re-reads this every pass while no session exists, so a handshake
/// that lands after `setup` still applies to the session it builds.
pub fn option_dirs() -> (Option<PathBuf>, Option<PathBuf>) {
    match asset_dirs() {
        Some(dirs) => (Some(dirs.fonts), Some(dirs.images)),
        None => (None, None),
    }
}
/// The recovery-snapshot directory (`filesDir/recovery`), if it is known.
///
/// Derived from the same `nativeAssetsReady` announcement as the config store
/// (`filesDir` is the parent of the announced `fontsDir`) and **never guessed**.
/// `None` before that handshake means no durable private place, so no snapshot is
/// installed: the host then reports recovery as unavailable instead of inventing
/// a path (`ADR-0037` D12).
pub fn recovery_dir() -> Option<PathBuf> {
    handshake_files_dir().map(|dir| dir.join("recovery"))
}
/// Android-only: the Kotlin asset handshake (`nativeAssetsReady`).
///
/// `fontsDir`/`imagesDir` are real filesystem paths; the Kotlin lane already
/// extracted the APK assets and only calls this when the font package is present.
/// The directories are stored host-side and applied to the session's
/// `HostOptions`; a malformed string is an explicit `logcat` error, never a silent
/// empty package.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_io_github_zenglanmu_yacr_MainActivity_nativeAssetsReady<'local>(
    mut env: jni::JNIEnv<'local>,
    this: jni::objects::JObject<'local>,
    fonts_dir: jni::objects::JString<'local>,
    images_dir: jni::objects::JString<'local>,
) {
    // The Activity object is only available as the implicit `this` of a frozen
    // callback; capturing it here as well as in `nativeSurfaceCreated` keeps the
    // SAF bridge available regardless of which handshake runs first.
    crate::saf::capture(&mut env, &this);
    let fonts = env.get_string(&fonts_dir).map(String::from);
    let images = env.get_string(&images_dir).map(String::from);
    match (fonts, images) {
        (Ok(fonts), Ok(images)) => {
            let fonts = PathBuf::from(fonts);
            let images = PathBuf::from(images);
            match set_asset_dirs(fonts.clone(), images.clone()) {
                Ok(()) => {
                    // Stored host-side only: this call runs on the Android UI
                    // thread and the CAD session lives on the Tauri loop thread, so
                    // the announced directories are read by the tick when it builds
                    // (or re-reads) the session's `HostOptions`. No cross-thread
                    // session access happens here.
                    log::info!(
                        "nativeAssetsReady fonts={} images={}",
                        fonts.display(),
                        images.display()
                    );
                }
                Err(error) => log::error!("nativeAssetsReady refused: {error:?}"),
            }
        }
        (fonts, images) => log::error!(
            "nativeAssetsReady: unusable asset paths (fonts={:?} images={:?}); no asset package installed",
            fonts.err(),
            images.err()
        ),
    }
}
