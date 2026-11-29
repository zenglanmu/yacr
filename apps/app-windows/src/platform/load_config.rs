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
        atomic_replace(path, text.as_bytes(), false)
    }
}
/// Resolve the durable config/preference paths under `%APPDATA%\yacr`.
///
/// `None` when `APPDATA` is not resolvable: the store then refuses persistence
/// explicitly (the host falls back to in-memory defaults).
pub fn config_paths() -> (Option<PathBuf>, Option<PathBuf>) {
    match std::env::var_os("APPDATA") {
        Some(dir) => {
            let app = PathBuf::from(dir).join("yacr");
            (
                Some(app.join("config.json")),
                Some(app.join("preference.json")),
            )
        }
        None => (None, None),
    }
}
/// The recovery-snapshot directory (ADR-0037 D12), beside the config files:
/// `%APPDATA%\yacr\recovery`.
///
/// Carrier-private on purpose: it is **not** the document's directory, so a
/// snapshot can never be mistaken for the document or collide with a Save As.
/// `None` when `APPDATA` is not resolvable — the session then installs no
/// persistence and writes no snapshot, rather than inventing a path. Created
/// lazily by the store on the first write.
pub fn recovery_dir() -> Option<PathBuf> {
    config_paths()
        .0
        .and_then(|config| config.parent().map(|dir| dir.join("recovery")))
}
/// Durable wire key of the renderer backend preference (`auto`/`vulkan`/`dx12`).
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
/// the caller maps to the renderer's `auto` default. `ui.wgpu_backend` is also
/// accepted so a nested projection cannot silently disable the setting; the
/// canonical path stays `wgpu_backend`.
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
/// Monotonic suffix so two concurrent writes never share a temp path.
pub(crate) static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);
/// Write `bytes` to `path` atomically: temp file in the target's directory,
/// `sync_all`, an optional `.bak` of the previous file, replace the target, then
/// a best-effort parent-directory fsync.
///
/// The backup is taken **before** the replace (hard link, falling back to a
/// copy), never by moving the target away: a move would leave a window in which
/// the document does not exist at all. A hard link costs no extra bytes, so the
/// save peak stays at roughly 2x the file (temp + target) instead of 3x.
///
/// On Windows the replace is `ReplaceFileW` (it keeps the target's identity and
/// attributes) with `MoveFileExW(MOVEFILE_REPLACE_EXISTING)` as the fallback for
/// filesystems/directories where `ReplaceFileW` refuses; on other targets it is
/// `std::fs::rename` (which itself maps to `MoveFileExW` on Windows). This is
/// the only target-specific step: the temp/sync/backup/fsync sequence and its
/// failure contract are identical everywhere, which is what the contract tests
/// exercise on the development host.
///
/// A failure at any step is an explicit [`CadError`] naming the path, and the
/// temp file is removed; a half-written file is never left in the target's
/// place, so the previous bytes survive a failed save untouched.
///
/// A backup that cannot be created does **not** fail the save: the replace is
/// still atomic and the user's edit is the thing at risk. It is reported on
/// stderr instead of being swallowed, because "saved with no backup" and "saved"
/// are different contracts.
///
/// `pub(crate)` so the recovery store ([`crate::recovery_store`]) uses this one
/// implementation instead of a second, subtly different one (without a backup:
/// no recovery flow consumes one and it would leave a `.bak` beside every
/// snapshot).
pub(crate) fn atomic_replace(path: &Path, bytes: &[u8], keep_backup: bool) -> CadResult<()> {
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
    // The backup must describe the file we are about to replace, so it is taken
    // before the replace and skipped for a first save (nothing to back up).
    if keep_backup && path.exists() {
        if let Err(reason) = backup_previous(path) {
            eprintln!(
                "yacr: warning: saved {} without a .bak ({reason})",
                path.display()
            );
        }
    }
    if let Err(error) = write_then_replace(&tmp, path, bytes) {
        // Never leave a partial temp file behind, whichever step failed.
        let _ = std::fs::remove_file(&tmp);
        return Err(error);
    }
    // Best effort: the replace already published the bytes, so a directory fsync
    // failure is not a write failure (it only weakens crash durability). Windows
    // cannot open a directory as a file; that failure is ignored on purpose.
    if let Ok(directory) = std::fs::File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}
/// Refresh `path.bak` from the current `path`.
///
/// A hard link is preferred: it is atomic, costs no extra bytes and shares the
/// inode, so the backup is byte-identical by construction. Filesystems without
/// hard links (FAT/exFAT, some SMB mounts) fall back to a copy.
pub(crate) fn backup_previous(path: &Path) -> Result<(), String> {
    let backup = path.with_extension(match path.extension().and_then(|ext| ext.to_str()) {
        Some(extension) => format!("{extension}.bak"),
        None => "bak".to_string(),
    });
    // A stale backup must not block a fresh one: `hard_link` refuses an existing
    // destination, and `copy` would silently keep the older bytes if it did not
    // truncate.
    let _ = std::fs::remove_file(&backup);
    match std::fs::hard_link(path, &backup) {
        Ok(()) => Ok(()),
        Err(link_error) => std::fs::copy(path, &backup)
            .map(|_| ())
            .map_err(|copy_error| format!("link: {link_error}; copy: {copy_error}")),
    }
}
/// The fallible half of [`atomic_replace`]: create, write and sync the temp file,
/// then replace the target with it. Every error names the path it failed on.
pub(crate) fn write_then_replace(tmp: &Path, path: &Path, bytes: &[u8]) -> CadResult<()> {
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
    replace_file(tmp, path)
}
/// Publish `tmp` at `path`, replacing whatever was there.
#[cfg(target_os = "windows")]
pub(crate) fn replace_file(tmp: &Path, path: &Path) -> CadResult<()> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        MoveFileExW, ReplaceFileW, MOVEFILE_REPLACE_EXISTING, REPLACEFILE_IGNORE_MERGE_ERRORS,
    };

    let tmp_wide = wide(&tmp.to_string_lossy());
    let path_wide = wide(&path.to_string_lossy());
    let tmp_pcwstr = PCWSTR::from_raw(tmp_wide.as_ptr());
    let path_pcwstr = PCWSTR::from_raw(path_wide.as_ptr());
    // `ReplaceFileW` keeps the target's ACLs/streams and is the documented
    // atomic replace; `None` for the backup name because `atomic_replace` already
    // took the `.bak` itself (a second backup argument would rotate it twice).
    let replaced = unsafe {
        ReplaceFileW(
            path_pcwstr,
            tmp_pcwstr,
            PCWSTR::null(),
            REPLACEFILE_IGNORE_MERGE_ERRORS,
            None,
            None,
        )
    };
    if replaced.is_ok() {
        return Ok(());
    }
    // A target that does not exist yet (a first save) is refused by
    // `ReplaceFileW`; so are some non-NTFS destinations. `MoveFileExW` with
    // `MOVEFILE_REPLACE_EXISTING` covers both and is still a single atomic
    // directory-entry swap for an existing target.
    match unsafe { MoveFileExW(tmp_pcwstr, path_pcwstr, MOVEFILE_REPLACE_EXISTING) } {
        Ok(()) => Ok(()),
        Err(error) => Err(CadError::InvalidInput(format!(
            "replace {} failed: ReplaceFileW: {replaced:?}; MoveFileExW: {error}",
            path.display()
        ))),
    }
}
/// Publish `tmp` at `path`, replacing whatever was there.
#[cfg(not(target_os = "windows"))]
pub(crate) fn replace_file(tmp: &Path, path: &Path) -> CadResult<()> {
    std::fs::rename(tmp, path).map_err(|error| {
        CadError::InvalidInput(format!(
            "rename {} to {} failed: {error}",
            tmp.display(),
            path.display()
        ))
    })
}
/// A NUL-terminated UTF-16 copy of `value` (kept alive across the Win32 call).
#[cfg(target_os = "windows")]
pub(crate) fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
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
/// Windows' opaque handle is an absolute filesystem path, so the parent is the
/// directory the chooser should start in. A scheme handle or a missing parent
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
