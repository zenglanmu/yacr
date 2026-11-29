#![allow(unused_imports, unused_macros)]
use super::*;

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
/// `sync_all`, a `.bak` of the previous file, rename over the target, then a
/// best-effort parent-directory fsync.
///
/// The backup is taken **before** the rename (`link`, falling back to a copy),
/// never by renaming the target away: renaming first would leave a window in
/// which the document does not exist at all. A hard link costs no extra bytes,
/// so the save peak stays at roughly 2x the file (temp + target) instead of 3x.
///
/// A failure at any step is an explicit [`CadError`] naming the path, and the
/// temp file is removed; a partial file is never left in the target's place.
///
/// A backup that cannot be created does **not** fail the save: the rename is
/// still atomic and the user's edit is the thing at risk. It is reported on
/// stderr instead of being swallowed, because "saved with no backup" and "saved"
/// are different contracts.
///
/// `pub(crate)` so the recovery store ([`crate::recovery_store`]) uses this one
/// implementation instead of a second, subtly different one: a carrier-private
/// snapshot needs the same temp → sync → rename sequence as a document save, and
/// two copies could disagree about durability.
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
    // before the rename and skipped for a first save (nothing to back up).
    // Config/preference writes ask for no backup: no recovery flow consumes one
    // and it would leave a `.bak` next to the settings file on every change.
    if keep_backup && path.exists() {
        if let Err(reason) = backup_previous(path) {
            eprintln!(
                "yacr: warning: saved {} without a .bak ({reason})",
                path.display()
            );
        }
    }
    if let Err(error) = write_then_rename(&tmp, path, bytes) {
        // Never leave a partial temp file behind, whichever step failed.
        let _ = std::fs::remove_file(&tmp);
        return Err(error);
    }
    // Best effort: the rename already published the bytes, so a directory fsync
    // failure is not a write failure (it only weakens crash durability).
    if let Ok(directory) = std::fs::File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}
/// Refresh `path.bak` from the current `path`.
///
/// A hard link is preferred: it is atomic, costs no extra bytes and shares the
/// inode, so the backup is byte-identical by construction. Filesystems without
/// hard links (FAT, some FUSE/SMB mounts) fall back to a copy.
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
/// then rename it over the target. Every error names the path it failed on.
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
/// A localized reason for a failed drawing read.
pub(crate) fn read_failure(path: &Path, error: std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::NotFound {
        format!("drawing path does not exist: {}", path.display())
    } else {
        error.to_string()
    }
}
/// The extensions the open chooser accepts, in display order.
///
/// `.rfa`/`.rft` are here **on purpose**: a family file cannot produce geometry,
/// but the RVT adapter refuses it with a precise `import.rvt.family_no_geometry`
/// diagnostic, which is far more useful than the file being unselectable and the
/// user only seeing a generic "not a drawing". They are deliberately *not* in any
/// "supported formats" copy (see `README.md` / the i18n filter labels).
/// `.skp` is the SketchUp preview lane (triangles only, never a measurement
/// source; an edge-only model is refused by name, not by the picker).
pub(crate) const OPEN_EXTENSIONS: &[&str] = &[
    // `ymodel` is the native document: it is routed to the archive decoder
    // before the importer sees it (`cad-host`), and a build without an archive
    // adapter refuses it by name instead of trying to import it.
    "ymodel", "dwg", "dxf", "obj", "stl", "ply", "off", "coff", "gltf", "glb", "step", "stp", "ifc",
    "rvt", "rte", "rfa", "rft", "skp", "dgn",
];
/// `"obj"` → `"*.[oO][bB][jJ]"`.
///
/// The XDG portal glob has no case-fold flag, so every character is bracketed —
/// the same style the DWG/DXF globs already used.
pub(crate) fn case_insensitive_glob(extension: &str) -> String {
    let mut glob = String::with_capacity(2 + extension.len() * 4);
    glob.push_str("*.");
    for character in extension.chars() {
        glob.push('[');
        glob.push(character.to_ascii_lowercase());
        glob.push(character.to_ascii_uppercase());
        glob.push(']');
    }
    glob
}
/// The parent directory of a successfully-opened target, when it is a real
/// directory.
///
/// This is the desktop's `recent_location`/chooser-hint derivation: the opaque
/// handle is a filesystem path here. A scheme handle (`content://…`) or a path
/// whose parent is absent/not a directory yields `None`, never a bogus folder.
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
/// The real native open chooser (XDG desktop portal via `ashpd`).
pub(crate) fn portal_choose(
    labels: &UseOpenDialogLabels,
    initial: Option<&Path>,
) -> FileChooserOutcome {
    use ashpd::desktop::file_chooser::{FileFilter, SelectedFiles};
    use ashpd::desktop::ResponseError;

    let result = pollster::block_on(async {
        let mut filter = FileFilter::new(&labels.picker_filter);
        for extension in OPEN_EXTENSIONS {
            filter = filter.glob(&case_insensitive_glob(extension));
        }
        let mut request = SelectedFiles::open_file()
            .title(labels.picker_title.as_str())
            .modal(true)
            .multiple(false)
            .filter(filter);
        // Start in the last opened drawing's directory when the platform has
        // one. `current_folder` is part of the same portal request; a portal
        // that rejects the hint fails this chooser explicitly rather than
        // silently opening somewhere else.
        if let Some(directory) = initial {
            request = request.current_folder(directory)?;
        }
        request.send().await?.response()
    });
    match result {
        Ok(files) => match files.uris().first() {
            Some(uri) => match uri.to_file_path() {
                Ok(path) => FileChooserOutcome::Path(path),
                Err(_) => FileChooserOutcome::Failed(labels.picker_local.clone()),
            },
            None => FileChooserOutcome::Failed(labels.picker_empty.clone()),
        },
        Err(ashpd::Error::Response(ResponseError::Cancelled)) => FileChooserOutcome::Cancelled,
        Err(error) => FileChooserOutcome::Failed(labels.picker_failed(&error.to_string())),
    }
}
/// Return free glibc heap pages to the OS after a large release.
///
/// The scene representation and its import scratch are many small allocations;
/// `free` alone leaves them in the arena, so the RSS high-water mark would not
/// reflect the engine's explicit CPU-payload release. Called only at an upload
/// start and after a committed payload release, never per frame. Non-glibc
/// targets are a no-op; their allocator policy is not claimed here.
pub(crate) fn trim_free_heap() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        // SAFETY: `malloc_trim` is a process-wide glibc call with no
        // preconditions; it only returns already-free pages to the OS.
        unsafe {
            libc::malloc_trim(0);
        }
    }
}
