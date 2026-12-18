//! Multiline style table saved in the drawing header (`document.json` →
//! `variables.multiline_styles`).
//!
//! AutoCAD 2024 saves the `MLSTYLE` table **in the drawing**: a named style
//! plus its line spacing, with one style being current (`CMLSTYLE`). This build
//! used to keep that table as session-only state; it is now an opt-in header
//! block exactly like `file_settings`/`named_ucs`: a document whose table is
//! only the default `STANDARD` style at [`DEFAULT_MULTILINE_SPACING`] writes no
//! key, so an old archive stays byte-identical and decodes to that default.
//!
//! The block is the archive seed only. During a live session the session store
//! is the owner (`SnapshotInput::build` overrides the header from it), and
//! `install_snapshot` restores the session from the hydrated database.
//!
//! Element tables, caps/joins, fill and the style-library load/save are **not**
//! modelled, so none of them is fabricated here: a style is exactly its name
//! and spacing.

use cad_domain::{CadError, CadResult};

use super::DrawingDatabase;
use crate::DrawingDatabaseBuilder;

/// The largest number of named multiline styles the table keeps, matching
/// `cad_app::MULTILINE_STYLE_CAP` (the `mlstyle.capacity` refusal).
pub const MULTILINE_STYLE_CAP: usize = 16;

/// The longest accepted style name in characters, matching
/// `cad_app::session_state`'s `MLSTYLE` name rule.
pub const MULTILINE_STYLE_NAME_MAX_CHARS: usize = 64;

/// The name of the style every document starts with.
pub const DEFAULT_MULTILINE_STYLE_NAME: &str = "STANDARD";

/// The spacing of the default style, in drawing units, matching
/// `cad_app::DEFAULT_MULTILINE_SPACING`.
pub const DEFAULT_MULTILINE_SPACING: f64 = 1.0;

/// One named multiline style: the stored name and its line spacing.
#[derive(Debug, Clone, PartialEq)]
pub struct MultilineStyleEntry {
    pub name: String,
    pub spacing: f64,
}

impl MultilineStyleEntry {
    /// Validate the stored name shape and the spacing domain.
    ///
    /// The rules are the ones the session store enforces in `MLSTYLE SET`
    /// (`cad_app::MultilineStyleStore::set`): a non-empty, single-line name of
    /// at most [`MULTILINE_STYLE_NAME_MAX_CHARS`] characters with no
    /// surrounding whitespace, and a finite spacing greater than zero. Nothing
    /// is clamped: an out-of-domain value is an explicit refusal.
    pub fn validate(&self) -> CadResult<()> {
        let trimmed = self.name.trim();
        if trimmed.is_empty() {
            return Err(CadError::InvalidInput(
                "multiline_styles.name_empty: a multiline style needs a non-empty name".into(),
            ));
        }
        if self.name.chars().count() > MULTILINE_STYLE_NAME_MAX_CHARS {
            return Err(CadError::InvalidInput(format!(
                "multiline_styles.name_too_long: a multiline style name may be at most \
                 {MULTILINE_STYLE_NAME_MAX_CHARS} characters"
            )));
        }
        if trimmed != self.name {
            return Err(CadError::InvalidInput(
                "multiline_styles.name_untrimmed: a stored multiline style name has surrounding \
                 whitespace"
                    .into(),
            ));
        }
        if self.name.contains('\n') || self.name.contains('\r') {
            return Err(CadError::InvalidInput(
                "multiline_styles.name_control: a multiline style name cannot contain a line \
                 break"
                    .into(),
            ));
        }
        if !self.spacing.is_finite() || self.spacing <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "multiline_styles.invalid_spacing: spacing must be finite and > 0, got {}",
                self.spacing
            )));
        }
        Ok(())
    }
}

/// The `MLSTYLE` table plus the current style's index (`CMLSTYLE`).
///
/// The table is never empty: every document has at least the default
/// `STANDARD` style, so a reader never has to invent one.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentMultilineStyles {
    styles: Vec<MultilineStyleEntry>,
    current: usize,
}

impl Default for DocumentMultilineStyles {
    fn default() -> Self {
        DocumentMultilineStyles {
            styles: vec![MultilineStyleEntry {
                name: DEFAULT_MULTILINE_STYLE_NAME.to_string(),
                spacing: DEFAULT_MULTILINE_SPACING,
            }],
            current: 0,
        }
    }
}

impl DocumentMultilineStyles {
    /// Build a table from rows in definition order plus the current index.
    ///
    /// Every value is validated here; an empty table, an out-of-range current
    /// index or a duplicate name is a refusal, never a silent repair.
    pub fn new(styles: Vec<MultilineStyleEntry>, current: usize) -> CadResult<Self> {
        let table = DocumentMultilineStyles { styles, current };
        table.validate()?;
        Ok(table)
    }

    /// The stored rows, in definition order.
    pub fn styles(&self) -> &[MultilineStyleEntry] {
        &self.styles
    }

    /// The current style's index into [`Self::styles`].
    pub fn current_index(&self) -> usize {
        self.current
    }

    /// The current style.
    pub fn current(&self) -> &MultilineStyleEntry {
        // `current` is always a valid index: `new` validates it and every
        // mutation goes through `new`/`Default`.
        &self.styles[self.current]
    }

    /// Whether the table is exactly the documented default (the header block is
    /// omitted from the archive in that case).
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Validate the whole table: rows valid, names unique
    /// case-insensitively and the current index in range.
    pub fn validate(&self) -> CadResult<()> {
        if self.styles.is_empty() {
            return Err(CadError::InvalidInput(
                "multiline_styles.empty: the multiline style table needs at least one style".into(),
            ));
        }
        if self.styles.len() > MULTILINE_STYLE_CAP {
            return Err(CadError::InvalidInput(format!(
                "multiline_styles.capacity: the table holds {} styles, at most \
                 {MULTILINE_STYLE_CAP} is supported",
                self.styles.len()
            )));
        }
        let mut seen: Vec<&str> = Vec::with_capacity(self.styles.len());
        for style in &self.styles {
            style.validate()?;
            if seen
                .iter()
                .any(|name| name.eq_ignore_ascii_case(&style.name))
            {
                return Err(CadError::InvalidInput(format!(
                    "multiline_styles.name_duplicate: the table already contains `{}`",
                    style.name
                )));
            }
            seen.push(&style.name);
        }
        if self.current >= self.styles.len() {
            return Err(CadError::InvalidInput(format!(
                "multiline_styles.invalid_current: index {} does not name one of the {} stored \
                 styles",
                self.current,
                self.styles.len()
            )));
        }
        Ok(())
    }

    /// The index of the row named `name` (case-insensitive), if any.
    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.styles
            .iter()
            .position(|style| style.name.eq_ignore_ascii_case(name))
    }
}

impl DrawingDatabase {
    /// The multiline style table decoded from the header (the default
    /// `STANDARD` row for an old archive or a default document).
    pub fn multiline_styles(&self) -> &DocumentMultilineStyles {
        &self.multiline_styles
    }
}

impl DrawingDatabaseBuilder {
    /// Set the multiline style table seed written to the header by the snapshot.
    pub fn set_multiline_styles(&mut self, styles: DocumentMultilineStyles) -> CadResult<()> {
        styles.validate()?;
        self.database.multiline_styles = styles;
        Ok(())
    }
}
