//! Import of the drawing's header variables that already have a model and
//! consumers in this build:
//!
//! * the session-owned "current property" header values, stored in the
//!   document header seed (`DocumentFileSettings`): `$CECOLOR` (`current_color`),
//!   `$CELTYPE` (`current_linetype`), `$CELWEIGHT` (`current_lineweight`),
//!   `$TEXTSTYLE` (`current_text_style`), `$TEXTSIZE` (`text_size`) and
//!   `$VISRETAIN` (`visretain`);
//! * the three vector header values the database stores natively: `$INSBASE`
//!   (`insertion_base`), `$LIMMIN` (`limits_min`) and `$LIMMAX` (`limits_max`).
//!
//! `$LTSCALE` and `$INSUNITS` are read by their existing paths
//! (`read_linetypes`/`read_units`).
//!
//! # Rules
//!
//! acadrust materialises a value for every header variable (its default when
//! the source omitted it), so the importer maps that materialised value; a
//! default source imports as the documented defaults and writes no archive
//! key. A source value the model cannot represent is **reported by name** and
//! the documented default is kept — nothing is clamped, guessed or silently
//! substituted:
//!
//! * a true-colour / `None` `$CECOLOR`;
//! * a `$CELTYPE` that is neither `ByLayer`/`ByBlock` nor a row of the source
//!   LTYPE table;
//! * a `$CELWEIGHT` outside the DXF weight table;
//! * a `$TEXTSTYLE` other than the default `Standard` that is not a row of the
//!   source STYLE table;
//! * a non-finite or non-positive `$TEXTSIZE`;
//! * a non-finite `$INSBASE` coordinate or `$LIMMIN`/`$LIMMAX` corner.
//!
//! `$CLAYER` and `$DIMSTYLE` are session-owned current tokens with no `.ymodel`
//! persistence in this build. The header-level `$DIMSCALE`/`$DIMTXT`,
//! `$MEASUREMENT`, `$PLIMMIN`/`$PLIMMAX` and `$EXTMIN`/`$EXTMAX` have no header
//! model in `cad-db` (dimension sizes live on DIMSTYLE table rows, not as a
//! separate current-style patch; paper limits and extents are not stored). None
//! of them are read here and an export leaves them at the writer defaults.

use super::*;

use cad_db::{
    DocumentFileSettings, DEFAULT_CURRENT_LINETYPE, DEFAULT_CURRENT_TEXT_STYLE, DEFAULT_TEXT_SIZE,
};

use crate::header_variables::{
    header_color_aci, header_lineweight_token, valid_current_token, SYMBOLIC_LINETYPES,
};

impl ImporterBuilder<'_> {
    /// Carry the source drawing's file-level header values into the database's
    /// `DocumentFileSettings` seed.
    ///
    /// The database stores the seed; the host restores the live session from it
    /// after publication (`publish_imported`), so the imported values are what
    /// `SYSVDLG`/the create funnel read and what the `.ymodel` header writes.
    pub(crate) fn read_file_settings(&mut self) {
        let acad = self.acad;
        let header = &acad.header;
        let mut settings = DocumentFileSettings::default();
        settings.visretain = header.retain_xref_visibility;

        match header_color_aci(&header.current_entity_color) {
            Some(aci) => settings.current_color = aci,
            None => self.report_header_loss(
                "import.cecolor_unrepresentable",
                format!(
                    "source $CECOLOR {:?} is not an ACI colour this build stores (0 ByBlock, \
                     1..=255, 256 ByLayer); the session current colour keeps the default ByLayer",
                    header.current_entity_color
                ),
            ),
        }

        match resolve_header_linetype(acad, &header.current_linetype_name) {
            Ok(name) => settings.current_linetype = name,
            Err(reason) => self.report_header_loss("import.celtype_unknown", reason),
        }

        match header_lineweight_token(header.current_line_weight) {
            Some(token) => settings.current_lineweight = token,
            None => self.report_header_loss(
                "import.celweight_unsupported",
                format!(
                    "source $CELWEIGHT {} is not a DXF lineweight code (-3..=-1 presets or a \
                     weight in the DXF table); the session current lineweight keeps the default \
                     ByLayer",
                    header.current_line_weight
                ),
            ),
        }

        match resolve_header_text_style(acad, &header.current_text_style_name) {
            Ok(name) => settings.current_text_style = name,
            Err(reason) => self.report_header_loss("import.textstyle_unknown", reason),
        }

        if header.text_height.is_finite() && header.text_height > 0.0 {
            settings.text_size = header.text_height;
        } else {
            self.report_header_loss(
                "import.textsize_invalid",
                format!(
                    "source $TEXTSIZE {} is not a positive finite text height; the session \
                     current text height keeps the default {}",
                    header.text_height, DEFAULT_TEXT_SIZE
                ),
            );
        }

        if let Err(error) = self.builder.set_file_settings(settings) {
            self.report_header_loss(
                "import.file_settings_invalid",
                format!("the source file-level header settings were not stored: {error}"),
            );
        }
    }

    /// Carry the source drawing's `$INSBASE` / `$LIMMIN` / `$LIMMAX` into the
    /// database.
    ///
    /// Each variable is stored raw when finite; a non-finite value is reported
    /// by name and only that variable is left unstored (the other corner of a
    /// limits pair still imports). This mirrors the exporter, which writes a
    /// stored value verbatim and declares a half-stored pair.
    pub(crate) fn read_header_points(&mut self) {
        let acad = self.acad;
        let header = &acad.header;

        let base = header.model_space_insertion_base;
        let base_point = Point3 {
            x: base.x,
            y: base.y,
            z: base.z,
        };
        if let Err(error) = self.builder.set_insertion_base(base_point) {
            self.report_header_loss(
                "import.insbase_invalid",
                format!(
                    "source $INSBASE ({}, {}, {}) was not stored: {error}",
                    base.x, base.y, base.z
                ),
            );
        }

        let min = header.model_space_limits_min;
        let max = header.model_space_limits_max;
        let min_valid = min.x.is_finite() && min.y.is_finite();
        let max_valid = max.x.is_finite() && max.y.is_finite();
        if !min_valid {
            self.report_header_loss(
                "import.limmin_invalid",
                format!(
                    "source $LIMMIN ({}, {}) has a non-finite coordinate and was not stored; \
                     the drawing keeps no $LIMMIN value",
                    min.x, min.y
                ),
            );
        }
        if !max_valid {
            self.report_header_loss(
                "import.limmax_invalid",
                format!(
                    "source $LIMMAX ({}, {}) has a non-finite coordinate and was not stored; \
                     the drawing keeps no $LIMMAX value",
                    max.x, max.y
                ),
            );
        }
        let min = min_valid.then_some([min.x, min.y]);
        let max = max_valid.then_some([max.x, max.y]);
        if min.is_some() || max.is_some() {
            if let Err(error) = self.builder.set_model_limits(min, max) {
                self.report_header_loss(
                    "import.limits_invalid",
                    format!("the source model limits were not stored: {error}"),
                );
            }
        }
    }

    fn report_header_loss(&mut self, code: &'static str, message: String) {
        self.diagnostics.push(Diagnostic {
            object: None,
            code: code.into(),
            message,
        });
    }
}

/// Resolve `$CELTYPE` against the source LTYPE table.
///
/// `ByLayer`/`ByBlock` are always representable symbols (the session model's
/// canonical tokens); any other name must be a row of the source linetype table
/// and is stored under that row's exact spelling, matching the `SETVAR CELTYPE`
/// writer. An unknown name is a named refusal.
fn resolve_header_linetype(acad: &acadrust::CadDocument, raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if let Some(symbol) = SYMBOLIC_LINETYPES
        .iter()
        .find(|symbol| name.eq_ignore_ascii_case(*symbol))
    {
        return Ok((*symbol).to_string());
    }
    if valid_current_token(name) {
        if let Some(row) = acad
            .line_types
            .iter()
            .find(|row| row.name.eq_ignore_ascii_case(name))
        {
            if valid_current_token(&row.name) {
                return Ok(row.name.clone());
            }
        }
    }
    Err(format!(
        "source $CELTYPE '{raw}' is neither ByLayer/ByBlock nor a linetype in the drawing's \
         LTYPE table; the session current linetype keeps the default {DEFAULT_CURRENT_LINETYPE}"
    ))
}

/// Resolve `$TEXTSTYLE` against the source STYLE table.
///
/// The default `Standard` is always accepted (it is the documented default even
/// when a minimal source carries no STYLE row); any other name must be a row of
/// the source STYLE table and is stored under that row's exact spelling,
/// matching the `SETVAR TEXTSTYLE` writer.
fn resolve_header_text_style(acad: &acadrust::CadDocument, raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.eq_ignore_ascii_case(DEFAULT_CURRENT_TEXT_STYLE) {
        return Ok(DEFAULT_CURRENT_TEXT_STYLE.to_string());
    }
    if valid_current_token(name) {
        if let Some(row) = acad
            .text_styles
            .iter()
            .find(|row| !row.name.trim().is_empty() && row.name.eq_ignore_ascii_case(name))
        {
            if valid_current_token(&row.name) {
                return Ok(row.name.clone());
            }
        }
    }
    Err(format!(
        "source $TEXTSTYLE '{raw}' is not a text style in the drawing's STYLE table; the \
         session current text style keeps the default {DEFAULT_CURRENT_TEXT_STYLE}"
    ))
}
