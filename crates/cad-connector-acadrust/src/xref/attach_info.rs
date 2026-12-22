//! Read-only source-drawing inspection for the XREF Attach dialog.
//!
//! The dialog needs three facts before the command runs: the source drawing's
//! unit, the path the host will actually read (so "Found in" is the real
//! folder), and the saved-path spelling for the chosen path type. This module
//! answers those from the same external-reference policy and source the
//! `-XREF ATTACH` command uses, so the dialog never shows a factor the command
//! would not apply.
//!
//! The read is read-only and bounded: the path goes through the same lexical
//! policy (`check_xref_path`) and carrier source as a runtime attach, only the
//! one named source file is read, its byte size is checked against the runtime
//! xref bound, the header's `$INSUNITS` value is projected, and a bounded
//! linework preview is derived from the temporary import database (see
//! [`super::preview`]). No database, document, revision, undo entry or
//! selection is touched.

pub use super::preview::{
    XrefAttachPreview, XrefAttachPreviewPath, XREF_PREVIEW_CIRCLE_SEGMENTS, XREF_PREVIEW_MAX_PATHS,
    XREF_PREVIEW_MAX_POINTS,
};
use super::runtime_load::{resolve_runtime_xref_path, same_file, RUNTIME_XREF_MAX_TOTAL_BYTES};
pub use super::unit_factor::xref_unit_factor;
use super::*;

/// Largest source drawing the dialog's unit read will load into memory.
///
/// Matches the per-file runtime xref bound (`-XREF ATTACH`/`RELOAD`).
pub const XREF_ATTACH_INFO_MAX_BYTES: u64 = RUNTIME_XREF_MAX_FILE_BYTES;

/// The real source information the XREF Attach dialog displays.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefAttachSourceInfo {
    /// Detected drawing format (`"dxf"` or `"dwg"`).
    pub format: String,
    /// The path spelling the attach command stores for this path type.
    pub saved_path: String,
    /// The lexically normalized local path the carrier read.
    pub resolved_path: String,
    /// The containing folder of `resolved_path`, or `None` at a root.
    pub found_in: Option<String>,
    /// The source drawing's `$INSUNITS` unit context.
    pub units: UnitContext,
    /// Bounded real-geometry linework preview of the source's model space, or
    /// `None` when the source has no drawable linework.
    pub preview: Option<XrefAttachPreview>,
}

/// Why the dialog could not read the source drawing's unit/path information.
///
/// Each variant maps to one stable `xref.attach_info_*` refusal in the session;
/// none of them is ever an empty success.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XrefAttachSourceError {
    /// This runtime has no external-reference file source.
    UnsupportedRuntime,
    /// The typed path is not a usable local drawing path.
    InvalidPath(String),
    /// The path is a URL/UNC/outside-root or cannot be resolved.
    UnsupportedPath(String),
    /// The path is not a `.dxf`/`.dwg` name or its bytes are not a drawing.
    UnsupportedFormat(String),
    /// The source file does not exist.
    Missing(String),
    /// The source file exists but could not be read.
    Unreadable(String),
    /// The source file is larger than the bounded read limit.
    TooLarge { size: u64, limit: u64 },
    /// The referenced path resolves to the open host drawing itself.
    Cycle,
    /// The drawing-signature bytes are corrupt or truncated.
    InvalidDrawing(String),
}

enum SourceFormat {
    Dwg,
    Dxf,
}

impl SourceFormat {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Dwg => "dwg",
            Self::Dxf => "dxf",
        }
    }
}

fn looks_like_dwg(bytes: &[u8]) -> bool {
    bytes.len() >= 6 && &bytes[0..2] == b"AC" && bytes[2..6].iter().all(u8::is_ascii_digit)
}

fn looks_like_dxf(bytes: &[u8]) -> bool {
    if bytes.starts_with(b"AutoCAD Binary DXF\r\n\x1a\0") {
        return true;
    }
    let prefix = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]);
    let mut lines = prefix.lines().map(str::trim);
    matches!((lines.next(), lines.next()), (Some("0"), Some("SECTION")))
}

fn detect_format(name: &str, bytes: &[u8]) -> Result<SourceFormat, XrefAttachSourceError> {
    if looks_like_dwg(bytes) {
        return Ok(SourceFormat::Dwg);
    }
    if looks_like_dxf(bytes) {
        return Ok(SourceFormat::Dxf);
    }
    Err(XrefAttachSourceError::UnsupportedFormat(format!(
        "`{name}` is neither a DWG signature nor a DXF section stream"
    )))
}

fn read_units(
    name: &str,
    bytes: &[u8],
    format: SourceFormat,
) -> Result<UnitContext, XrefAttachSourceError> {
    let outcome = match format {
        SourceFormat::Dwg => {
            let mut reader = DwgReader::from_stream(Cursor::new(bytes.to_vec()));
            reader.options = crate::dwg_read_options(&ImportLimits::default());
            reader.read_with_stats()
        }
        SourceFormat::Dxf => DxfReader::from_reader(Cursor::new(bytes.to_vec()))
            .and_then(|reader| reader.read_with_stats()),
    }
    .map_err(|error| {
        XrefAttachSourceError::InvalidDrawing(format!("`{name}`: drawing read failed: {error}"))
    })?;
    if !outcome.stats.stream_completed {
        return Err(XrefAttachSourceError::InvalidDrawing(format!(
            "`{name}`: drawing stream did not complete; file is truncated or corrupt"
        )));
    }
    Ok(crate::builder::new::unit_context_from_insertion_units(
        outcome.document.header.insertion_units,
    ))
}

/// Inspect one referenced drawing's format, source unit and path information.
///
/// `path_type` selects the same stored-path rules as
/// [`load_runtime_xref_with_path_type`]; `None` never reads and is refused here
/// (the session answers it without touching the source). `options` is the
/// host's external-reference policy and carrier source; `None` answers
/// [`XrefAttachSourceError::UnsupportedRuntime`].
pub fn inspect_xref_attach_source(
    path_type: cad_db::XrefPathType,
    raw_path: &str,
    options: Option<&Arc<XrefOptions>>,
    host_path: Option<&Path>,
) -> Result<XrefAttachSourceInfo, XrefAttachSourceError> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err(XrefAttachSourceError::InvalidPath(
            "no referenced drawing path was given".into(),
        ));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(XrefAttachSourceError::InvalidPath(
            "the referenced drawing path contains a control character".into(),
        ));
    }
    if trimmed.contains("://") {
        return Err(XrefAttachSourceError::UnsupportedPath(format!(
            "`{trimmed}` is a URL; only local drawing files are inspected"
        )));
    }
    if trimmed.starts_with("\\\\") || trimmed.starts_with("//") {
        return Err(XrefAttachSourceError::UnsupportedPath(format!(
            "`{trimmed}` is a network path; UNC paths are not supported"
        )));
    }
    let name = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
    let lower = name.to_ascii_lowercase();
    if !lower.ends_with(".dxf") && !lower.ends_with(".dwg") {
        return Err(XrefAttachSourceError::UnsupportedFormat(format!(
            "`{trimmed}` is not a .dxf or .dwg drawing path"
        )));
    }
    if path_type == cad_db::XrefPathType::None {
        return Err(XrefAttachSourceError::InvalidPath(
            "path type No path does not read the referenced drawing".into(),
        ));
    }
    let options = options.ok_or(XrefAttachSourceError::UnsupportedRuntime)?;
    let resolved =
        resolve_runtime_xref_path(path_type, trimmed, options, host_path).map_err(|error| {
            match error {
                RuntimeXrefLoadError::BrowserUnavailable => {
                    XrefAttachSourceError::UnsupportedRuntime
                }
                RuntimeXrefLoadError::Missing(reason) => XrefAttachSourceError::Missing(reason),
                RuntimeXrefLoadError::RefusedPath(reason) => {
                    XrefAttachSourceError::UnsupportedPath(reason)
                }
                RuntimeXrefLoadError::RelativeNoHost => XrefAttachSourceError::UnsupportedPath(
                    "a Relative path needs an open drawing with a local folder".into(),
                ),
                RuntimeXrefLoadError::Cycle => XrefAttachSourceError::Cycle,
                RuntimeXrefLoadError::DepthExceeded => XrefAttachSourceError::UnsupportedPath(
                    "the referenced drawing exceeds the nesting depth limit".into(),
                ),
                RuntimeXrefLoadError::Budget(reason) => {
                    XrefAttachSourceError::UnsupportedPath(reason)
                }
                RuntimeXrefLoadError::Unreadable(reason) => {
                    XrefAttachSourceError::Unreadable(reason)
                }
                RuntimeXrefLoadError::Unsupported(reason) => {
                    XrefAttachSourceError::InvalidDrawing(reason)
                }
            }
        })?;
    if host_path.is_some_and(|host| same_file(&resolved.normalized_path, host)) {
        return Err(XrefAttachSourceError::Cycle);
    }
    let bytes = match options.source.read(&resolved.normalized_path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Err(XrefAttachSourceError::UnsupportedRuntime),
        Err(XrefSourceError::Missing(reason)) => {
            return Err(XrefAttachSourceError::Missing(reason))
        }
        Err(XrefSourceError::Refused(reason)) => {
            return Err(XrefAttachSourceError::UnsupportedPath(reason))
        }
        Err(XrefSourceError::Unreadable(reason)) => {
            return Err(XrefAttachSourceError::Unreadable(reason))
        }
    };
    let size = bytes.len() as u64;
    let limit = runtime_limit(options);
    if size > limit {
        return Err(XrefAttachSourceError::TooLarge { size, limit });
    }
    let format = detect_format(trimmed, &bytes)?;
    let format_name = format.as_str().to_string();
    let units = read_units(trimmed, &bytes, format)?;
    // Read-only linework preview from the same source bytes through the same
    // bounded importer the attach command uses. A source with no drawable
    // geometry (or a preview-side import refusal) answers `None`; it never
    // fails the unit/path read that already succeeded.
    let preview = super::preview::preview_source_drawing(&bytes);
    let found_in = resolved
        .normalized_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(|parent| parent.to_string_lossy().into_owned());
    Ok(XrefAttachSourceInfo {
        format: format_name,
        saved_path: resolved.saved_path,
        resolved_path: resolved.normalized_path.to_string_lossy().into_owned(),
        found_in,
        units,
        preview,
    })
}

fn runtime_limit(options: &Arc<XrefOptions>) -> u64 {
    XREF_ATTACH_INFO_MAX_BYTES.min(options.total_bytes_budget.min(RUNTIME_XREF_MAX_TOTAL_BYTES))
}
