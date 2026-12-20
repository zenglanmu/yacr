//! A bounded, read-only listing of one **user-named** host folder.
//!
//! The DesignCenter Folders view browses local folders one at a time: the
//! command/session layer stays filesystem-free (it is also compiled to wasm), so
//! the listing lives here, next to [`crate::named_file`], and the host strategy
//! (`cad_host::HostResources::list_directory`) decides whether its runtime can
//! serve it at all.
//!
//! The policy matches the user-named-file bridge: the user names this exact
//! folder, so it is read as given (no root containment). Three bounds remain:
//!
//! * only a **folder** is listed (a file, missing path or unreadable folder is a
//!   stable error, never an empty list that would read as "no files");
//! * at most [`DIRECTORY_MAX_ENTRIES`] entries are returned, and a folder with
//!   more reports `truncated: true` instead of being silently cut;
//! * nothing is read recursively and no file content is touched: each entry
//!   carries only its name, whether it is a folder, and the size when the host
//!   can report it without following symbolic links.

use std::path::{Path, PathBuf};

/// Largest number of entries one listing returns.
///
/// A real folder listing that hits this ceiling keeps the first
/// [`DIRECTORY_MAX_ENTRIES`] entries in the documented order and reports
/// `truncated: true`, so the UI can say that only part of the folder is shown.
pub const DIRECTORY_MAX_ENTRIES: usize = 4096;

/// One entry of a listed folder.
///
/// `size` is the entry's byte length when the host could report it without
/// following a symbolic link; it is `None` for folders, symbolic links and any
/// entry whose metadata could not be read. Nothing here is fabricated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryEntry {
    /// The entry's name within the folder (never a full path).
    pub name: String,
    /// Whether the entry itself is a folder (a symbolic link is not followed).
    pub is_directory: bool,
    /// Byte length when the host can report it, otherwise `None`.
    pub size: Option<u64>,
}

/// A bounded listing of one folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryListing {
    /// The resolved folder path the entries belong to.
    pub path: PathBuf,
    /// The entries in display order: folders first, then by name.
    pub entries: Vec<DirectoryEntry>,
    /// `true` when the folder had more entries than the requested limit.
    pub truncated: bool,
}

/// Why a user-named folder could not be listed.
///
/// The variants are distinct so a refusal can never claim "missing" for a
/// permission error, or a browser without a filesystem for an empty folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirectoryError {
    /// This runtime has no filesystem for user-named folders (a browser/wasm
    /// carrier without a host bridge).
    Unavailable,
    /// The path does not exist.
    Missing(String),
    /// The path exists but is not a folder (a regular file, device, …).
    NotDirectory(String),
    /// The folder exists but the host is not allowed to read it.
    PermissionDenied(String),
    /// Any other read failure (I/O, an entry that vanished mid-listing, …).
    Unreadable(String),
}

impl DirectoryError {
    /// The stable detail text (no localized prose; the caller owns the code).
    pub fn reason(&self) -> &str {
        match self {
            Self::Unavailable => "this host has no filesystem for a user-named folder",
            Self::Missing(reason)
            | Self::NotDirectory(reason)
            | Self::PermissionDenied(reason)
            | Self::Unreadable(reason) => reason,
        }
    }
}

impl std::fmt::Display for DirectoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.reason())
    }
}

impl std::error::Error for DirectoryError {}

/// List one user-named folder on a native host, bounded and read-only.
///
/// `limit` is clamped to at least one entry. The listing never recurses and
/// never reads file content; a folder with more entries than `limit` returns
/// the first `limit` entries and `truncated: true`.
///
/// `Err(DirectoryError::Unavailable)` on a runtime without a filesystem — never
/// an empty successful listing, so the caller can name the missing capability
/// instead of reporting an empty folder.
#[cfg(not(target_arch = "wasm32"))]
pub fn list_directory(path: &Path, limit: usize) -> Result<DirectoryListing, DirectoryError> {
    use std::io::ErrorKind;

    fn classify(error: &std::io::Error, path: &Path, action: &str) -> DirectoryError {
        match error.kind() {
            ErrorKind::NotFound => {
                DirectoryError::Missing(format!("no such folder: {}", path.display()))
            }
            ErrorKind::PermissionDenied => DirectoryError::PermissionDenied(format!(
                "permission denied for {}: {error}",
                path.display()
            )),
            _ => DirectoryError::Unreadable(format!(
                "{action} failed for {}: {error}",
                path.display()
            )),
        }
    }

    let metadata = std::fs::metadata(path).map_err(|error| classify(&error, path, "metadata"))?;
    if !metadata.is_dir() {
        return Err(DirectoryError::NotDirectory(format!(
            "not a folder: {}",
            path.display()
        )));
    }
    let cap = limit.max(1);
    let reader = std::fs::read_dir(path).map_err(|error| classify(&error, path, "read_dir"))?;
    let mut entries = Vec::new();
    let mut truncated = false;
    for item in reader {
        let entry = item.map_err(|error| classify(&error, path, "read_dir"))?;
        if entries.len() >= cap {
            truncated = true;
            break;
        }
        // `DirEntry::file_type` does not follow a symbolic link, and
        // `DirEntry::metadata` does not traverse one either, so a link to a
        // folder is reported as a non-folder entry without its target's size.
        let file_type = entry
            .file_type()
            .map_err(|error| classify(&error, path, "file_type"))?;
        let is_directory = file_type.is_dir();
        let size = if file_type.is_file() {
            entry.metadata().ok().map(|meta| meta.len())
        } else {
            None
        };
        entries.push(DirectoryEntry {
            name: entry.file_name().to_string_lossy().into_owned(),
            is_directory,
            size,
        });
    }
    sort_entries(&mut entries);
    // Resolve the folder name so the UI's `up`/`join` steps follow the real
    // location; a canonicalization failure keeps the absolute form instead.
    let resolved = std::fs::canonicalize(path)
        .or_else(|_| std::path::absolute(path))
        .unwrap_or_else(|_| path.to_path_buf());
    Ok(DirectoryListing {
        path: resolved,
        entries,
        truncated,
    })
}

/// Folders first, then case-insensitive by name, with the raw name as the
/// tie-break so the order is deterministic across platforms.
#[cfg(not(target_arch = "wasm32"))]
fn sort_entries(entries: &mut [DirectoryEntry]) {
    entries.sort_by(|a, b| {
        b.is_directory
            .cmp(&a.is_directory)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
}

/// A wasm/browser carrier has no filesystem for a user-named folder.
#[cfg(target_arch = "wasm32")]
pub fn list_directory(_path: &Path, _limit: usize) -> Result<DirectoryListing, DirectoryError> {
    Err(DirectoryError::Unavailable)
}

#[cfg(test)]
mod tests;
