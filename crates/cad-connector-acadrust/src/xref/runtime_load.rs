//! Runtime re-read of one referenced drawing for `-XREF RELOAD` / `-XREF PATH` /
//! `-XREF ATTACH`.
//!
//! The bytes still come only from the carrier's [`XrefFileSource`]; this module
//! applies the **same** lexical path policy, byte budget, cycle stack and
//! nesting-depth rule as the open-time importer, then parses the referenced
//! drawing through [`AcadrustImporter`]. Nested references inside the reloaded
//! drawing resolve with their own file's directory as the base, exactly like an
//! open-time nested import.
//!
//! # Bounded synchronous carve-out
//!
//! Reading, parsing and merging one referenced drawing happens synchronously on
//! the command's thread, bounded by hard limits instead of an unbounded parse:
//!
//! * one referenced file may be at most [`RUNTIME_XREF_MAX_FILE_BYTES`] (64 MiB);
//! * a reload tree may consume at most 128 MiB of referenced bytes total;
//! * the importer may materialize at most [`RUNTIME_XREF_MAX_ENTITIES`]
//!   (200,000) entities; exceeding it is a refusal (`xref.<op>_budget`), never
//!   a silently partial merge.
//!
//! These are explicit refusals, not truncated results. A file or tree over a
//! limit leaves the drawing untouched. Moving this to a host background task is
//! a follow-up; this carve-out is deliberately bounded and documented.

use super::*;

/// Largest referenced file a runtime reload/change-path may read synchronously.
pub const RUNTIME_XREF_MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Largest total byte budget one runtime reload/change-path tree may consume.
pub(crate) const RUNTIME_XREF_MAX_TOTAL_BYTES: u64 = 128 * 1024 * 1024;
/// Largest number of entities one runtime reload/change-path may materialize.
pub const RUNTIME_XREF_MAX_ENTITIES: usize = 200_000;

/// One referenced drawing loaded for a runtime replacement.
pub struct LoadedRuntimeXref {
    /// The lexically normalized path the carrier approved and read.
    pub normalized_path: String,
    /// The parsed referenced drawing (not yet merged into the host).
    pub drawing: ImportedDrawing,
}

/// Why one runtime re-read did not produce a referenced drawing.
///
/// Every variant maps to a distinct `xref.<operation>_*` refusal in the
/// application layer; the drawing is never mutated on any of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeXrefLoadError {
    BrowserUnavailable,
    Missing(String),
    RefusedPath(String),
    /// A `Relative` path type was requested but the open drawing has no local
    /// directory to resolve against.
    RelativeNoHost,
    Cycle,
    DepthExceeded,
    Budget(String),
    Unreadable(String),
    Unsupported(String),
}

pub(super) fn same_file(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    matches!(
        (left.canonicalize(), right.canonicalize()),
        (Ok(a), Ok(b)) if a == b
    )
}

/// The path resolution of one runtime xref read: the spelling to store and the
/// lexically normalized path the carrier reads, plus the base directory the
/// path was resolved against.
pub(crate) struct ResolvedRuntimeXrefPath {
    pub(crate) saved_path: String,
    pub(crate) normalized_path: PathBuf,
    pub(crate) base_dir: PathBuf,
}

/// Resolve one referenced path with the same policy and stored-path rules as
/// [`load_runtime_xref_with_path_type`], without reading any file.
///
/// `Full` keeps the typed spelling and resolves against the host policy's
/// drawing directory. `Relative` resolves against the open drawing's own
/// directory and stores the relative spelling (an absolute path under that
/// directory becomes its relative form). `None` never resolves here.
pub(crate) fn resolve_runtime_xref_path(
    path_type: cad_db::XrefPathType,
    raw_path: &str,
    options: &Arc<XrefOptions>,
    host_path: Option<&Path>,
) -> Result<ResolvedRuntimeXrefPath, RuntimeXrefLoadError> {
    match path_type {
        cad_db::XrefPathType::Full => {
            if raw_path.trim().is_empty() {
                return Err(RuntimeXrefLoadError::Missing(
                    "the reference declares no file path".into(),
                ));
            }
            let normalized =
                match check_xref_path(raw_path, &options.drawing_dir, &options.roots) {
                    XrefPathVerdict::Allowed { normalized } => normalized,
                    XrefPathVerdict::Refused { reason } => {
                        return Err(RuntimeXrefLoadError::RefusedPath(reason.to_string()))
                    }
                };
            Ok(ResolvedRuntimeXrefPath {
                saved_path: raw_path.to_string(),
                normalized_path: normalized,
                base_dir: options.drawing_dir.clone(),
            })
        }
        cad_db::XrefPathType::Relative => {
            let host_dir = host_path
                .and_then(Path::parent)
                .filter(|dir| !dir.as_os_str().is_empty())
                .ok_or(RuntimeXrefLoadError::RelativeNoHost)?;
            let raw = raw_path.trim();
            let normalized = match check_xref_path(raw, host_dir, &options.roots) {
                XrefPathVerdict::Allowed { normalized } => normalized,
                XrefPathVerdict::Refused { reason } => {
                    return Err(RuntimeXrefLoadError::RefusedPath(reason.to_string()))
                }
            };
            let saved_path = if Path::new(raw).is_absolute() {
                let relative = normalized.strip_prefix(host_dir).map_err(|_| {
                    RuntimeXrefLoadError::RefusedPath("xref.path.absolute_outside".to_string())
                })?;
                if relative.as_os_str().is_empty() {
                    return Err(RuntimeXrefLoadError::RefusedPath(
                        "xref.path.absolute_outside".to_string(),
                    ));
                }
                relative.to_string_lossy().replace('\\', "/")
            } else {
                raw.to_string()
            };
            Ok(ResolvedRuntimeXrefPath {
                saved_path,
                normalized_path: normalized,
                base_dir: host_dir.to_path_buf(),
            })
        }
        cad_db::XrefPathType::None => Err(RuntimeXrefLoadError::RefusedPath(
            "xref.path_type.none".to_string(),
        )),
    }
}

/// Re-read and parse the referenced drawing named by `raw_path`.
///
/// `options` is the host's open-time-compatible external-reference policy (the
/// drawing directory, roots and carrier source); `None` means this runtime has
/// no external-reference filesystem and is refused as
/// `BrowserUnavailable`. `host_path` is the local path of the currently open
/// host drawing (when it has one): a nested reference that resolves back to it
/// is a cycle, and the host path never counts as a nesting level.
pub fn load_runtime_xref(
    raw_path: &str,
    options: Option<&Arc<XrefOptions>>,
    host_path: Option<&Path>,
) -> Result<LoadedRuntimeXref, RuntimeXrefLoadError> {
    let options = options.ok_or(RuntimeXrefLoadError::BrowserUnavailable)?;
    load_runtime_xref_in(raw_path, &options.drawing_dir, options, host_path)
}

/// Re-read and parse one referenced drawing according to a path type.
///
/// Returns the path spelling that should be stored on the row (`raw_path`) and
/// the loaded drawing. `Full` keeps the typed spelling and resolves it against
/// the host policy's drawing directory exactly like [`load_runtime_xref`].
/// `Relative` resolves the typed path against the host drawing's own directory
/// (`host_path.parent()`), stores the relative spelling (an absolute path under
/// that directory is stored as its relative form), and refuses with
/// [`RuntimeXrefLoadError::RelativeNoHost`] when the open drawing has no local
/// directory. `None` never loads here; the caller stores the reference without
/// resolving it.
pub fn load_runtime_xref_with_path_type(
    path_type: cad_db::XrefPathType,
    raw_path: &str,
    options: Option<&Arc<XrefOptions>>,
    host_path: Option<&Path>,
) -> Result<(String, LoadedRuntimeXref), RuntimeXrefLoadError> {
    let options = options.ok_or(RuntimeXrefLoadError::BrowserUnavailable)?;
    let resolved = resolve_runtime_xref_path(path_type, raw_path, options, host_path)?;
    let loaded = load_runtime_xref_in(
        &resolved.saved_path,
        &resolved.base_dir,
        options,
        host_path,
    )?;
    Ok((resolved.saved_path, loaded))
}

fn load_runtime_xref_in(
    raw_path: &str,
    base_dir: &Path,
    options: &Arc<XrefOptions>,
    host_path: Option<&Path>,
) -> Result<LoadedRuntimeXref, RuntimeXrefLoadError> {
    if raw_path.trim().is_empty() {
        return Err(RuntimeXrefLoadError::Missing(
            "the reference declares no file path".into(),
        ));
    }
    let normalized = match check_xref_path(raw_path, base_dir, &options.roots) {
        XrefPathVerdict::Allowed { normalized } => normalized,
        XrefPathVerdict::Refused { reason } => {
            return Err(RuntimeXrefLoadError::RefusedPath(reason.to_string()))
        }
    };
    if host_path.is_some_and(|host| same_file(&normalized, host)) {
        return Err(RuntimeXrefLoadError::Cycle);
    }
    let limits = ResourceLimits {
        max_xref_depth: options.max_depth,
        ..ResourceLimits::default()
    };
    if limits.check_xref_depth(Some("<runtime-xref>"), 0).is_err() {
        return Err(RuntimeXrefLoadError::DepthExceeded);
    }
    let bytes = match options.source.read(&normalized) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Err(RuntimeXrefLoadError::BrowserUnavailable),
        Err(error) => {
            return Err(match error {
                XrefSourceError::Missing(reason) => RuntimeXrefLoadError::Missing(reason),
                XrefSourceError::Refused(reason) => RuntimeXrefLoadError::RefusedPath(reason),
                XrefSourceError::Unreadable(reason) => RuntimeXrefLoadError::Unreadable(reason),
            })
        }
    };
    let length = bytes.len() as u64;
    let budget = options.total_bytes_budget.min(RUNTIME_XREF_MAX_TOTAL_BYTES);
    if length > RUNTIME_XREF_MAX_FILE_BYTES || length > budget {
        return Err(RuntimeXrefLoadError::Budget(format!(
            "referenced file is {length} bytes, over the runtime xref limit ({} bytes per file, \
             {budget} bytes per reload tree)",
            RUNTIME_XREF_MAX_FILE_BYTES
        )));
    }
    // Start the session with the host path as a non-counting cycle root, then
    // push the referenced file itself: nested rows inside it get depth 1 and a
    // direct or indirect reference back to this file is a cycle.
    let _session = session_start_rooted(host_path.map(Path::to_path_buf), budget);
    if !session_try_charge(length) {
        return Err(RuntimeXrefLoadError::Budget(format!(
            "referenced file is {length} bytes, over the remaining xref byte budget"
        )));
    }
    session_push(normalized.clone());
    let nested_options = options.nested(&normalized, session_remaining());
    let request = ImportRequest {
        document: DocumentId(0),
        database: DatabaseId(0),
        bytes: Arc::clone(&bytes),
        limits: ImportLimits {
            max_file_bytes: RUNTIME_XREF_MAX_FILE_BYTES as usize,
            max_entities: RUNTIME_XREF_MAX_ENTITIES,
            ..ImportLimits::default()
        },
        generation: 0,
        xref: Some(Arc::new(nested_options)),
    };
    let drawing = match AcadrustImporter::default().import(&request, &|| false) {
        Ok(drawing) => drawing,
        Err(CadError::Cancelled) => {
            return Err(RuntimeXrefLoadError::Unreadable(
                "import was cancelled".into(),
            ))
        }
        Err(CadError::InvalidInput(reason))
            if reason.contains("import limit") || reason.contains("over the") =>
        {
            return Err(RuntimeXrefLoadError::Budget(reason))
        }
        Err(error) => return Err(RuntimeXrefLoadError::Unsupported(error.to_string())),
    };
    if drawing
        .report
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.entity_limit")
    {
        return Err(RuntimeXrefLoadError::Budget(format!(
            "referenced drawing exceeded the {RUNTIME_XREF_MAX_ENTITIES}-entity runtime xref \
             budget"
        )));
    }
    if drawing
        .database
        .external_references()
        .any(|reference| reference.status == ExternalReferenceStatus::Cycle)
    {
        return Err(RuntimeXrefLoadError::Cycle);
    }
    if drawing
        .database
        .external_references()
        .any(|reference| reference.status == ExternalReferenceStatus::DepthExceeded)
    {
        return Err(RuntimeXrefLoadError::DepthExceeded);
    }
    Ok(LoadedRuntimeXref {
        normalized_path: normalized.display().to_string(),
        drawing,
    })
}
