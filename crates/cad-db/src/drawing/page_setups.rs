//! The named page-setup library saved in the drawing header
//! (`document.json` → `variables.page_setups`).
//!
//! A named page setup is a **drawing-level library row**: the plot fields of one
//! [`PlotSettingsRecord`] under a user-chosen name. It is not a layout: applying
//! a library entry writes the layout's own `PLOTSETTINGS` row, exactly as the
//! typed `PAGESETUP` form does, so a library entry can be applied to any layout
//! and a layout can be captured into the library under a new name.
//!
//! The block is opt-in like `file_settings`/`named_ucs`/`multiline_styles`/
//! `layer_states`: an **empty** library writes no key, so an old archive stays
//! byte-identical and decodes to an empty library.
//!
//! The block is the archive seed only. During a live session the session store
//! (`cad_app::PageSetupLibrary`) is the owner — `SnapshotInput::build` overrides
//! the header from it — and `install_snapshot` restores the session from the
//! hydrated database.
//!
//! # Shape
//!
//! ```text
//! page_setups  absent | [ {name, paper, width, height, rotation,
//!                          margins?: {left, bottom, right, top},
//!                          scale?: [numerator, denominator],
//!                          plot_type?, paper_units?,
//!                          device_name?, plot_style_sheet?} ]
//! ```
//!
//! `margins`, `scale`, `plot_type` and `paper_units` are written only when they
//! differ from their documented default (zero margins, `1:1`, `layout`,
//! millimetres), so a compact row carries the values a user actually chose.
//!
//! # Validation
//!
//! Names are stored trimmed, non-empty, single-line, at most
//! [`PAGE_SETUP_NAME_MAX_CHARS`] characters and unique case-insensitively; the
//! library keeps at most [`PAGE_SETUP_CAP`] entries; the paper name is trimmed,
//! non-empty, single-line and at most [`PAGE_SETUP_PAPER_NAME_MAX_CHARS`]
//! characters (a printed paper name such as `ISO A4 (210.00 x 297.00 MM)`
//! contains spaces and is therefore **not** restricted to one token);
//! dimensions and scale components are finite and strictly positive; margins are
//! finite and non-negative; rotation is one of the four quarter turns; the
//! optional read-only device/style names are trimmed, non-empty, control-free and
//! at most [`PAGE_SETUP_PLOT_NAME_MAX_CHARS`] characters. Nothing is repaired or
//! clamped: a document outside these rules is refused by the decoder rather than
//! read back as a different setup.

use cad_domain::{CadError, CadResult, LayoutId};

use super::DrawingDatabase;
use crate::tables::{PlotMargins, PlotPaperUnits, PlotRotation, PlotSettingsRecord, PlotType};
use crate::DrawingDatabaseBuilder;

/// How many named page setups the header block carries.
///
/// Matches `cad_app::PAGE_SETUP_CAP` (the session store's own bound).
pub const PAGE_SETUP_CAP: usize = 32;

/// Maximum accepted length of a named page setup's own name.
pub const PAGE_SETUP_NAME_MAX_CHARS: usize = 255;

/// Maximum accepted length of the stored paper name.
pub const PAGE_SETUP_PAPER_NAME_MAX_CHARS: usize = 255;

/// Maximum accepted length of a stored read-only plot device/style name.
pub const PAGE_SETUP_PLOT_NAME_MAX_CHARS: usize = 255;

/// The machine token of a [`PlotType`] row in the header block.
pub fn plot_type_token(plot_type: PlotType) -> &'static str {
    match plot_type {
        PlotType::LastScreenDisplay => "display",
        PlotType::Extents => "extents",
        PlotType::Limits => "limits",
        PlotType::View => "view",
        PlotType::Window => "window",
        PlotType::Layout => "layout",
    }
}

/// Parse one [`PlotType`] token; an unknown token is refused by name.
pub fn plot_type_from_token(token: &str) -> Option<PlotType> {
    match token {
        "display" => Some(PlotType::LastScreenDisplay),
        "extents" => Some(PlotType::Extents),
        "limits" => Some(PlotType::Limits),
        "view" => Some(PlotType::View),
        "window" => Some(PlotType::Window),
        "layout" => Some(PlotType::Layout),
        _ => None,
    }
}

/// The machine token of a [`PlotPaperUnits`] row in the header block.
pub fn paper_units_token(units: PlotPaperUnits) -> &'static str {
    match units {
        PlotPaperUnits::Millimeters => "mm",
        PlotPaperUnits::Inches => "in",
        PlotPaperUnits::Pixels => "px",
    }
}

/// Parse one [`PlotPaperUnits`] token; an unknown token is refused by name.
pub fn paper_units_from_token(token: &str) -> Option<PlotPaperUnits> {
    match token {
        "mm" => Some(PlotPaperUnits::Millimeters),
        "in" => Some(PlotPaperUnits::Inches),
        "px" => Some(PlotPaperUnits::Pixels),
        _ => None,
    }
}

/// One named page setup: the plot fields of a captured page under a name.
#[derive(Debug, Clone, PartialEq)]
pub struct NamedPageSetup {
    /// Stored name, trimmed and unique case-insensitively in the block.
    pub name: String,
    /// Paper-size name exactly as the drawing stores it (may contain spaces).
    pub paper_size_name: String,
    /// Physical paper width in `paper_units`.
    pub paper_width: f64,
    /// Physical paper height in `paper_units`.
    pub paper_height: f64,
    /// Unprintable margins, in the paper's own units.
    pub margins: PlotMargins,
    pub rotation: PlotRotation,
    /// Custom scale numerator (model units per paper unit for a model plot).
    pub scale_numerator: f64,
    /// Custom scale denominator.
    pub scale_denominator: f64,
    pub plot_type: PlotType,
    pub paper_units: PlotPaperUnits,
    /// Stored printer/plotter device name captured from the layout, when it had
    /// one. Read-only provenance: no device or PC3 configuration is applied.
    /// `None` is omitted from the header block; an applied entry writes it as
    /// `None` (the captured snapshot is the whole truth for the layout).
    pub device_name: Option<String>,
    /// Stored plot style sheet name captured from the layout, when it had one.
    /// Read-only provenance: no CTB/STB pen assignments are applied. `None` is
    /// omitted from the header block.
    pub plot_style_sheet: Option<String>,
}

/// Validate one stored page-setup name (`PAGESETUP SAVE|RENAME|DELETE`).
pub fn validate_page_setup_name(name: &str) -> CadResult<()> {
    if name.trim().is_empty() {
        return Err(CadError::InvalidInput(
            "pagesetup.name_empty: a named page setup needs a non-empty name".into(),
        ));
    }
    if name.trim() != name {
        return Err(CadError::InvalidInput(
            "pagesetup.name_untrimmed: a stored page-setup name has surrounding whitespace".into(),
        ));
    }
    if name.contains('\n') || name.contains('\r') || name.contains('\t') {
        return Err(CadError::InvalidInput(
            "pagesetup.name_control: a page-setup name cannot contain a control character".into(),
        ));
    }
    let length = name.chars().count();
    if length > PAGE_SETUP_NAME_MAX_CHARS {
        return Err(CadError::InvalidInput(format!(
            "pagesetup.name_too_long: the name has {length} characters, at most \
             {PAGE_SETUP_NAME_MAX_CHARS} is supported"
        )));
    }
    Ok(())
}

impl NamedPageSetup {
    /// Capture one layout's effective page setup under `name`.
    ///
    /// `record` is what the drawing really stores for that layout (or the
    /// documented default page the reader reports for a layout with no
    /// `PLOTSETTINGS` data); the provenance field is deliberately not copied —
    /// a library entry is authored by the user action that captured it.
    pub fn from_plot_record(record: &PlotSettingsRecord, name: &str) -> CadResult<Self> {
        let setup = NamedPageSetup {
            name: name.trim().to_string(),
            paper_size_name: record.paper_size_name.clone(),
            paper_width: record.paper_width,
            paper_height: record.paper_height,
            margins: record.margins,
            rotation: record.rotation,
            scale_numerator: record.scale_numerator,
            scale_denominator: record.scale_denominator,
            plot_type: record.plot_type,
            paper_units: record.paper_units,
            device_name: record.device_name.clone(),
            plot_style_sheet: record.plot_style_sheet.clone(),
        };
        setup.validate()?;
        Ok(setup)
    }

    /// Validate one stored entry.
    pub fn validate(&self) -> CadResult<()> {
        validate_page_setup_name(&self.name)?;
        let paper = self.paper_size_name.trim();
        if paper.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "pagesetup.paper_name: `{}` needs a non-empty paper name",
                self.name
            )));
        }
        if paper != self.paper_size_name {
            return Err(CadError::InvalidInput(format!(
                "pagesetup.paper_name: `{}` stores a paper name with surrounding whitespace",
                self.name
            )));
        }
        if paper.contains(['\n', '\r', '\t']) {
            return Err(CadError::InvalidInput(format!(
                "pagesetup.paper_name: `{}` stores a paper name with a control character",
                self.name
            )));
        }
        let length = paper.chars().count();
        if length > PAGE_SETUP_PAPER_NAME_MAX_CHARS {
            return Err(CadError::InvalidInput(format!(
                "pagesetup.paper_name: `{}` names {length} paper characters, at most \
                 {PAGE_SETUP_PAPER_NAME_MAX_CHARS} is supported",
                self.name
            )));
        }
        for (field, value) in [
            ("pagesetup.width", self.paper_width),
            ("pagesetup.height", self.paper_height),
            ("pagesetup.scale_num", self.scale_numerator),
            ("pagesetup.scale_den", self.scale_denominator),
        ] {
            if !value.is_finite() || value <= 0.0 {
                return Err(CadError::InvalidInput(format!(
                    "{field}: `{}` stores {value}, which must be finite and > 0",
                    self.name
                )));
            }
        }
        for (margin, value) in [
            ("left", self.margins.left),
            ("bottom", self.margins.bottom),
            ("right", self.margins.right),
            ("top", self.margins.top),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Err(CadError::InvalidInput(format!(
                    "pagesetup.margin_{margin}: `{}` stores {value}, which must be finite and >= 0",
                    self.name
                )));
            }
        }
        for (field, value) in [
            ("pagesetup.device_name", self.device_name.as_deref()),
            (
                "pagesetup.plot_style_sheet",
                self.plot_style_sheet.as_deref(),
            ),
        ] {
            let Some(name) = value else { continue };
            if name.trim().is_empty() {
                return Err(CadError::InvalidInput(format!(
                    "{field}: `{}` stores an empty plot name",
                    self.name
                )));
            }
            if name.trim() != name {
                return Err(CadError::InvalidInput(format!(
                    "{field}: `{}` stores a plot name with surrounding whitespace",
                    self.name
                )));
            }
            if name.contains(['\n', '\r', '\t']) {
                return Err(CadError::InvalidInput(format!(
                    "{field}: `{}` stores a plot name with a control character",
                    self.name
                )));
            }
            let length = name.chars().count();
            if length > PAGE_SETUP_PLOT_NAME_MAX_CHARS {
                return Err(CadError::InvalidInput(format!(
                    "{field}: `{}` names {length} plot characters, at most \
                     {PAGE_SETUP_PLOT_NAME_MAX_CHARS} is supported",
                    self.name
                )));
            }
        }
        Ok(())
    }

    /// The full layout `PLOTSETTINGS` row this library entry describes.
    ///
    /// Applying a named page setup copies **every** field (including the
    /// read-only device/style names and `None` values) and records the binding
    /// `page_setup_name = Some(self.name)`, so the layout becomes a snapshot of
    /// this entry. The row is marked [`PlotProvenance::Authored`].
    pub fn bound_record(&self, layout: LayoutId) -> PlotSettingsRecord {
        PlotSettingsRecord {
            layout,
            paper_size_name: self.paper_size_name.clone(),
            paper_width: self.paper_width,
            paper_height: self.paper_height,
            margins: self.margins,
            rotation: self.rotation,
            scale_numerator: self.scale_numerator,
            scale_denominator: self.scale_denominator,
            plot_type: self.plot_type,
            paper_units: self.paper_units,
            device_name: self.device_name.clone(),
            plot_style_sheet: self.plot_style_sheet.clone(),
            page_setup_name: Some(self.name.clone()),
            provenance: crate::PlotProvenance::Authored,
        }
    }
}

/// The named page-setup library plus the store's own bound.
///
/// Empty is the documented default: a document that never saved a page setup
/// writes no key at all and decodes to [`Self::default`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocumentPageSetups {
    setups: Vec<NamedPageSetup>,
}

impl DocumentPageSetups {
    /// Build the block from rows in save order (oldest first).
    ///
    /// Every value is validated here; an out-of-cap block, a duplicate name
    /// (case-insensitively) or an out-of-range field is a refusal, never a
    /// silent repair.
    pub fn new(setups: Vec<NamedPageSetup>) -> CadResult<Self> {
        let block = DocumentPageSetups { setups };
        block.validate()?;
        Ok(block)
    }

    /// The stored entries, in save order (oldest first).
    pub fn setups(&self) -> &[NamedPageSetup] {
        &self.setups
    }

    /// How many entries the block carries.
    pub fn len(&self) -> usize {
        self.setups.len()
    }

    /// Whether the block carries no entry (the opt-in default).
    pub fn is_empty(&self) -> bool {
        self.setups.is_empty()
    }

    /// Whether the block is the documented default and is therefore not written.
    pub fn is_default(&self) -> bool {
        self.setups.is_empty()
    }

    /// Resolve a name: exact match first, then a unique case-insensitive one.
    pub fn resolve(&self, name: &str) -> Option<&NamedPageSetup> {
        let name = name.trim();
        if let Some(found) = self.setups.iter().find(|setup| setup.name == name) {
            return Some(found);
        }
        let mut matches = self
            .setups
            .iter()
            .filter(|setup| setup.name.eq_ignore_ascii_case(name));
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }

    /// Validate the whole block: cap, per-entry rules and unique names.
    pub fn validate(&self) -> CadResult<()> {
        if self.setups.len() > PAGE_SETUP_CAP {
            return Err(CadError::InvalidInput(format!(
                "pagesetup.capacity: the block holds {} page setups, at most {} is supported",
                self.setups.len(),
                PAGE_SETUP_CAP
            )));
        }
        let mut seen: Vec<&str> = Vec::with_capacity(self.setups.len());
        for setup in &self.setups {
            setup.validate()?;
            if seen
                .iter()
                .any(|name| name.eq_ignore_ascii_case(&setup.name))
            {
                return Err(CadError::InvalidInput(format!(
                    "pagesetup.name_duplicate: the block already contains `{}`",
                    setup.name
                )));
            }
            seen.push(&setup.name);
        }
        Ok(())
    }
}

impl DrawingDatabase {
    /// The named page setups decoded from the header (empty for an old archive
    /// or a document that never saved one).
    pub fn page_setups(&self) -> &DocumentPageSetups {
        &self.page_setups
    }
}

impl DrawingDatabaseBuilder {
    /// Set the named page-setup seed written to the header by the snapshot.
    pub fn set_page_setups(&mut self, setups: DocumentPageSetups) -> CadResult<()> {
        setups.validate()?;
        self.database.page_setups = setups;
        Ok(())
    }
}
