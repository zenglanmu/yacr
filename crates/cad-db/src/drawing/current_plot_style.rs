//! The drawing's current plot style (`$CEPSNTYPE` / `$CEPSNID` / CPSNID) and
//! `$PSTYLEMODE`, saved in the header (`document.json` → `variables.plot_style`).
//!
//! A DXF/DWG header carries two related document-level settings:
//!
//! * `$PSTYLEMODE` — color-dependent plot styles (CTB, the AutoCAD default) or
//!   named plot styles (STB);
//! * `$CEPSNTYPE` / `$CEPSNID` — the current entity plot style: `0` ByLayer,
//!   `1` ByBlock, `2` the `ACAD_PLOTSTYLENAME` dictionary default, or `3` the
//!   named plot style identified by the handle in `$CEPSNID` (a placeholder in
//!   the `ACAD_PLOTSTYLENAME` dictionary; its dictionary key is the style name).
//!
//! The importer resolves the handle to the dictionary key and stores the
//! **name** plus the mode (a handle is file-local and is re-created on
//! export). The exporter writes the same header fields back and ensures the
//! output document's `ACAD_PLOTSTYLENAME` dictionary carries a placeholder
//! under that name. No CTB/STB pen table is loaded or applied here: only the
//! header selection is preserved.
//!
//! The block is opt-in: an ordinary color-dependent document whose current
//! plot style is ByLayer writes no key, so older archives stay byte-identical
//! and decode to the documented default. A stored non-default value raises the
//! archive to the `variables.plot_style` minor tier (minor 118, owned by the
//! store and the format-minor ladder).

use cad_domain::{CadError, CadResult};

use super::DrawingDatabase;
use crate::DrawingDatabaseBuilder;

/// Maximum accepted length of a stored named plot style (dictionary key).
pub const PLOT_STYLE_NAME_MAX_CHARS: usize = 255;

/// `$PSTYLEMODE`: whether plot styles are color-dependent (CTB) or named (STB).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlotStyleMode {
    /// Color-dependent plot styles (CTB), `$PSTYLEMODE` = 1. The AutoCAD default.
    #[default]
    ColorDependent,
    /// Named plot styles (STB), `$PSTYLEMODE` = 0.
    Named,
}

/// `$CEPSNTYPE` / `$CEPSNID`: the drawing's current entity plot style.
///
/// `DictionaryDefault` and `Named` carry the resolved
/// `ACAD_PLOTSTYLENAME` dictionary key. The named forms are never invented: an
/// import that cannot resolve the dictionary entry falls back to `ByLayer` and
/// reports a diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CurrentPlotStyle {
    /// `$CEPSNTYPE` 0 — ByLayer. The default.
    #[default]
    ByLayer,
    /// `$CEPSNTYPE` 1 — ByBlock.
    ByBlock,
    /// `$CEPSNTYPE` 2 — the `ACAD_PLOTSTYLENAME` dictionary default, by name.
    DictionaryDefault { name: String },
    /// `$CEPSNTYPE` 3 — the named plot style whose placeholder handle was in
    /// `$CEPSNID`; `name` is the dictionary key the handle resolved to.
    Named { name: String },
}

/// The document-level plot style selection stored in the header.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocumentPlotStyle {
    pub mode: PlotStyleMode,
    pub current: CurrentPlotStyle,
}

impl DocumentPlotStyle {
    /// Whether both fields are at their documented default (color-dependent,
    /// ByLayer): the header key is omitted in that case.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Validate the stored values; nothing is clamped or repaired.
    pub fn validate(&self) -> CadResult<()> {
        match &self.current {
            CurrentPlotStyle::ByLayer | CurrentPlotStyle::ByBlock => Ok(()),
            CurrentPlotStyle::DictionaryDefault { name } | CurrentPlotStyle::Named { name } => {
                if name.is_empty() {
                    return Err(CadError::InvalidInput(
                        "plot_style.invalid_name: a named plot style needs a non-empty name".into(),
                    ));
                }
                let length = name.chars().count();
                if length > PLOT_STYLE_NAME_MAX_CHARS {
                    return Err(CadError::InvalidInput(format!(
                        "plot_style.invalid_name: the plot style name has {length} characters, \
                         at most {PLOT_STYLE_NAME_MAX_CHARS} is supported"
                    )));
                }
                if name.chars().any(char::is_control) {
                    return Err(CadError::InvalidInput(
                        "plot_style.invalid_name: a plot style name cannot contain a control \
                         character"
                            .into(),
                    ));
                }
                Ok(())
            }
        }
    }
}

impl DrawingDatabase {
    /// The document-level current plot style selection decoded from the header
    /// (the documented default for an old archive or default document).
    pub fn plot_style(&self) -> &DocumentPlotStyle {
        &self.plot_style
    }
}

impl DrawingDatabaseBuilder {
    /// Set the document-level current plot style seed written to the header by
    /// the snapshot.
    pub fn set_plot_style(&mut self, style: DocumentPlotStyle) -> CadResult<()> {
        style.validate()?;
        self.database.plot_style = style;
        Ok(())
    }
}
