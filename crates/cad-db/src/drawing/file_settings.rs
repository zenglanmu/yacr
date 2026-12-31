//! File-level drawing settings and named UCS rows (`document.json` →
//! `variables.file_settings` / `variables.named_ucs`).
//!
//! AutoCAD 2024 saves these system variables **in the drawing** while this
//! build previously kept them as session-only switches. The values are stored
//! as opt-in header blocks, exactly like `units_display`/`layer_pmode`: a
//! document whose settings are all defaults writes neither key, so an old
//! archive stays byte-identical and decodes to the documented defaults.
//!
//! The blocks are the archive seed only. During a live session the session is
//! the owner (`SnapshotInput::build` overrides the header from it), and
//! `install_snapshot` restores the session from the hydrated database.
//!
//! Stored here (Saved In: Drawing, AutoCAD 2024):
//!
//! | field | sysvar | default |
//! |---|---|---|
//! | `snap_unit` | `SNAPUNIT` | `10.0` |
//! | `grid` | `GRID` | `false` |
//! | `snap` | `SNAP` (grid snap) | `false` |
//! | `ortho` | `ORTHO` | `false` |
//! | `text_size` | `TEXTSIZE` | `2.5` |
//! | `wipeout_frame` | `WIPEOUTFRAME` | `1` |
//! | `cvport` | `CVPORT` markers per paper layout | empty |
//! | `elev` | `ELEV` | `0.0` |
//! | `cecolor` | `CECOLOR` (ACI: 0 ByBlock, 1..=255, 256 ByLayer) | `256` |
//! | `celtype` | `CELTYPE` | `ByLayer` |
//! | `celweight` | `CELWEIGHT` | `ByLayer` |
//! | `cetransparency` | `CETRANSPARENCY` | `ByLayer` |
//! | `textstyle` | `TEXTSTYLE` | `Standard` |
//! | `layereval` | `LAYEREVAL` (0, 1 or 2; stored only) | `0` |
//! | `layernotify` | `LAYERNOTIFY` (6-bit mask 0..=63; stored only) | `0` |
//! | `visretain` | `VISRETAIN` (DXF/DWG `retain_xref_visibility`) | `true` |
//! | `xrefoverride` | `XREFOVERRIDE` (consumed by xref merge) | `false` |
//!
//! The four Layer Settings fields are stored in the drawing header and
//! reported. `VISRETAIN` is consumed by the xref attach/reload merge: `true`
//! keeps overrides on xref-dependent layers, `false` replaces their
//! attributes from the referenced drawing. `XREFOVERRIDE` is consumed when
//! referenced content is merged (open-time splice and runtime attach/reload):
//! `true` treats each imported xref entity's colour, linetype, lineweight and
//! transparency as ByLayer. `LAYEREVAL`/`LAYERNOTIFY` run no new-layer
//! evaluation or notification.
//!
//! Registry-level variables (`OSMODE`/`QPMODE`/`QPLOCATION`) and the
//! not-saved ones (`FSMODE`/`EXPLMODE`/`EXPMODE`) stay session-only and are
//! deliberately absent.

use std::collections::BTreeMap;

use cad_domain::{CadError, CadResult, LayoutId, WorkPlane};

use super::DrawingDatabase;
use crate::DrawingDatabaseBuilder;

/// Default grid-snap spacing (`SNAPUNIT`), matching `cad_app::snap::DEFAULT_SNAP_SPACING`.
pub const DEFAULT_SNAP_UNIT: f64 = 10.0;
/// Default text height (`TEXTSIZE`), matching `cad_app::TEXT_DEFAULT_HEIGHT`.
pub const DEFAULT_TEXT_SIZE: f64 = 2.5;
/// Default `WIPEOUTFRAME` value (`1` = display and plot).
pub const DEFAULT_WIPEOUT_FRAME: u8 = 1;
/// Default current-colour ACI (`256` = ByLayer).
pub const DEFAULT_CURRENT_COLOR: i16 = 256;
/// Default `CELTYPE` token.
pub const DEFAULT_CURRENT_LINETYPE: &str = "ByLayer";
/// Default `CELWEIGHT` token.
pub const DEFAULT_CURRENT_LINEWEIGHT: &str = "ByLayer";
/// Default `CETRANSPARENCY` token.
pub const DEFAULT_CURRENT_TRANSPARENCY: &str = "ByLayer";
/// Default `TEXTSTYLE` name.
pub const DEFAULT_CURRENT_TEXT_STYLE: &str = "Standard";
/// Maximum named-UCS name length in Unicode scalar values, matching
/// `cad_app::session_state::UCS_NAME_MAX_CHARS`.
pub const NAMED_UCS_NAME_MAX_CHARS: usize = 255;
/// Maximum accepted token length for the string-valued current-property tokens.
pub const CURRENT_TOKEN_MAX_CHARS: usize = 255;

/// One named UCS row: the session name and its work plane (`origin`, local X
/// `u` and local Y `v`; local Z is the unit normal `u × v`).
#[derive(Debug, Clone, PartialEq)]
pub struct NamedUcsEntry {
    pub name: String,
    pub plane: WorkPlane,
}

impl NamedUcsEntry {
    /// Validate the stored name shape and the orthonormal right-handed plane.
    pub fn validate(&self) -> CadResult<()> {
        let trimmed = self.name.trim();
        if trimmed.is_empty() {
            return Err(CadError::InvalidInput(
                "ucs.name_empty: a named UCS needs a non-empty name".into(),
            ));
        }
        if self.name.chars().count() > NAMED_UCS_NAME_MAX_CHARS {
            return Err(CadError::InvalidInput(format!(
                "ucs.name_too_long: a UCS name may be at most {NAMED_UCS_NAME_MAX_CHARS} characters"
            )));
        }
        if trimmed != self.name {
            return Err(CadError::InvalidInput(
                "ucs.name_untrimmed: a stored UCS name has surrounding whitespace".into(),
            ));
        }
        self.plane.validate()
    }
}

/// The 17 file-level settings saved in the drawing header.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentFileSettings {
    pub snap_unit: f64,
    pub grid: bool,
    pub snap: bool,
    pub ortho: bool,
    pub text_size: f64,
    pub wipeout_frame: u8,
    /// Per-layout current-viewport marker (zero-based `Layout::viewports`
    /// index), keyed by the persistent layout id. Empty when no layout has a
    /// stored marker — nothing is fabricated for model space or an empty layout.
    pub cvport: BTreeMap<LayoutId, usize>,
    pub elev: f64,
    pub current_color: i16,
    pub current_linetype: String,
    pub current_lineweight: String,
    pub current_transparency: String,
    pub current_text_style: String,
    /// `LAYEREVAL`: `0` off, `1` evaluate new xref layers only, `2` evaluate
    /// all new layers. Stored only; no evaluation runs.
    pub layereval: u8,
    /// `LAYERNOTIFY`: the 6-bit event mask (`1` Plot, `2` Open, `4`
    /// Attach/Reload xrefs, `8` Restore layer state, `16` Save, `32` Insert).
    /// Stored only; no notification is produced.
    pub layernotify: u8,
    /// `VISRETAIN`: whether xref layer property overrides are retained. Mapped
    /// to the DXF/DWG `retain_xref_visibility` header field; consumed by the
    /// xref attach/reload merge.
    pub visretain: bool,
    /// `XREFOVERRIDE`: treat xref object properties as ByLayer. Consumed when
    /// xref content is merged (open-time splice and runtime attach/reload).
    pub xrefoverride: bool,
}

impl Default for DocumentFileSettings {
    fn default() -> Self {
        DocumentFileSettings {
            snap_unit: DEFAULT_SNAP_UNIT,
            grid: false,
            snap: false,
            ortho: false,
            text_size: DEFAULT_TEXT_SIZE,
            wipeout_frame: DEFAULT_WIPEOUT_FRAME,
            cvport: BTreeMap::new(),
            elev: 0.0,
            current_color: DEFAULT_CURRENT_COLOR,
            current_linetype: DEFAULT_CURRENT_LINETYPE.to_string(),
            current_lineweight: DEFAULT_CURRENT_LINEWEIGHT.to_string(),
            current_transparency: DEFAULT_CURRENT_TRANSPARENCY.to_string(),
            current_text_style: DEFAULT_CURRENT_TEXT_STYLE.to_string(),
            layereval: 0,
            layernotify: 0,
            visretain: true,
            xrefoverride: false,
        }
    }
}

impl DocumentFileSettings {
    /// Whether every field equals the documented default (the header block is
    /// omitted from the archive in that case).
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Validate every stored value. Nothing is clamped: an out-of-domain value
    /// is an explicit refusal.
    pub fn validate(&self) -> CadResult<()> {
        if !self.snap_unit.is_finite() || self.snap_unit <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "file_settings.invalid_snap_unit: SNAPUNIT must be finite and positive, got {}",
                self.snap_unit
            )));
        }
        if !self.text_size.is_finite() || self.text_size <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "file_settings.invalid_text_size: TEXTSIZE must be finite and positive, got {}",
                self.text_size
            )));
        }
        if self.wipeout_frame > 2 {
            return Err(CadError::InvalidInput(format!(
                "file_settings.invalid_wipeout_frame: WIPEOUTFRAME must be 0, 1 or 2, got {}",
                self.wipeout_frame
            )));
        }
        if self.layereval > 2 {
            return Err(CadError::InvalidInput(format!(
                "file_settings.invalid_layereval: LAYEREVAL must be 0, 1 or 2, got {}",
                self.layereval
            )));
        }
        if self.layernotify > 63 {
            return Err(CadError::InvalidInput(format!(
                "file_settings.invalid_layernotify: LAYERNOTIFY needs a 6-bit event mask in 0..=63, \
                 got {}",
                self.layernotify
            )));
        }
        if !(0..=256).contains(&self.current_color) {
            return Err(CadError::InvalidInput(format!(
                "file_settings.invalid_cecolor: CECOLOR needs an ACI in 0..=256, got {}",
                self.current_color
            )));
        }
        validate_current_token(&self.current_linetype, "celtype")?;
        validate_current_token(&self.current_lineweight, "celweight")?;
        validate_current_token(&self.current_transparency, "cetransparency")?;
        validate_current_token(&self.current_text_style, "textstyle")?;
        if !self.elev.is_finite() {
            return Err(CadError::InvalidInput(format!(
                "file_settings.invalid_elev: ELEV must be finite, got {}",
                self.elev
            )));
        }
        for layout in self.cvport.keys() {
            if layout.0 == 0 {
                return Err(CadError::InvalidInput(
                    "file_settings.invalid_cvport: CVPORT markers name paper layouts, not the \
                     synthetic model layout 0"
                        .into(),
                ));
            }
        }
        Ok(())
    }
}

fn validate_current_token(value: &str, field: &str) -> CadResult<()> {
    if value.is_empty()
        || value.chars().count() > CURRENT_TOKEN_MAX_CHARS
        || value.chars().any(char::is_control)
    {
        return Err(CadError::InvalidInput(format!(
            "file_settings.invalid_{field}: {field} must be a non-empty token of at most \
             {CURRENT_TOKEN_MAX_CHARS} characters without control characters, got {value:?}"
        )));
    }
    Ok(())
}

/// Validate a named-UCS list: every row valid and names unique
/// case-insensitively (the same rule `UcsState::save` enforces).
pub(crate) fn validate_named_ucs(rows: &[NamedUcsEntry]) -> CadResult<()> {
    let mut seen: Vec<&str> = Vec::with_capacity(rows.len());
    for row in rows {
        row.validate()?;
        if seen.iter().any(|name| name.eq_ignore_ascii_case(&row.name)) {
            return Err(CadError::InvalidInput(format!(
                "ucs.name_duplicate: the named UCS table already contains `{}`",
                row.name
            )));
        }
        seen.push(&row.name);
    }
    Ok(())
}

impl DrawingDatabase {
    /// The file-level settings decoded from the header (defaults for an old
    /// archive or a default document).
    pub fn file_settings(&self) -> &DocumentFileSettings {
        &self.file_settings
    }

    /// A copy of this drawing whose `file_settings` seed is `settings`.
    ///
    /// Used by the host's reverse-mapping export: while a document is open the
    /// live session owns the file-level settings (the drawing keeps only the
    /// archive/import seed), so the host hands the exporter a copy carrying
    /// the session's current values instead of publishing a session write into
    /// the authoritative drawing. The supplied settings are validated first
    /// (nothing is clamped or silently defaulted); a refusal leaves the
    /// original database untouched.
    pub fn with_file_settings(&self, settings: DocumentFileSettings) -> CadResult<Self> {
        settings.validate()?;
        let mut copy = self.clone();
        copy.file_settings = settings;
        Ok(copy)
    }

    /// The named UCS rows decoded from the header, in definition order.
    pub fn named_ucs(&self) -> &[NamedUcsEntry] {
        &self.named_ucs
    }
}

impl DrawingDatabaseBuilder {
    /// Set the file-level settings seed written to the header by the snapshot.
    pub fn set_file_settings(&mut self, settings: DocumentFileSettings) -> CadResult<()> {
        settings.validate()?;
        self.database.file_settings = settings;
        Ok(())
    }

    /// Set only the `VISRETAIN` seed (`retain_xref_visibility`) carried from
    /// an imported drawing, leaving every other file-level setting untouched.
    ///
    /// A boolean cannot leave the documented domain, so this narrow setter is
    /// infallible and never touches another field's seed.
    pub fn set_retain_xref_visibility(&mut self, retain: bool) {
        self.database.file_settings.visretain = retain;
    }

    /// Set the named UCS rows seed written to the header by the snapshot.
    pub fn set_named_ucs(&mut self, rows: Vec<NamedUcsEntry>) -> CadResult<()> {
        validate_named_ucs(&rows)?;
        self.database.named_ucs = rows;
        Ok(())
    }
}
