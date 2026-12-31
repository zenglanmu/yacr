//! Carry the drawing's file-level current-property header variables into the
//! output document: `$CECOLOR`, `$CELTYPE`, `$CELWEIGHT`, `$TEXTSTYLE` and
//! `$TEXTSIZE`.
//!
//! The values come from [`DrawingDatabase::file_settings`] (the host hands the
//! exporter a copy carrying the live session's values while a document is open)
//! and are written straight into the acadrust header, which the upstream DXF
//! writer emits with the documented group codes (62, 6, 370, 7, 40).
//!
//! A drawable value is preserved verbatim: no conversion, no note. The default
//! settings produce exactly the acadrust writer defaults (`ByLayer`, `ByLayer`,
//! `ByLayer` / `-1`, `Standard`, `2.5`), so a default document's output bytes
//! are unchanged. A stored value the output header cannot represent is named
//! in the report and the writer default is kept — nothing is clamped, guessed
//! or written as a dangling table reference:
//!
//! * a `$CECOLOR` outside the ACI range (the archive codec refuses it, so this
//!   guard only fires for an unvalidated caller);
//! * a `$CELTYPE` that is neither `ByLayer`/`ByBlock` nor a linetype row of the
//!   database (the writer would otherwise emit a dangling name);
//! * a `$CELWEIGHT` outside the DXF weight table (the upstream writer silently
//!   falls back to `ByLayer`; this function reports the stored token instead);
//! * a `$TEXTSTYLE` other than `Standard` that is not a text-style row of the
//!   database;
//! * a non-finite or non-positive `$TEXTSIZE`.
//!
//! A non-default `$TEXTSTYLE` also ensures its STYLE table row exists in the
//! output (the exporter otherwise writes text styles lazily, only for entities
//! that name them), so the header's `$TEXTSTYLE` resolves in the written file.

use super::*;

use super::tables::ensure_text_style;
use crate::header_variables::{
    acadrust_color, header_lineweight_code, valid_current_token, DEFAULT_TEXT_STYLE,
    SYMBOLIC_LINETYPES,
};

pub(crate) fn write_header_variables(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) {
    let settings = database.file_settings();
    let mut note = |code: &'static str, message: String| {
        report.notes.push(ExportDiagnostic {
            object: None,
            code: code.into(),
            outcome: super::report::ExportOutcome::Note,
            message,
        });
    };

    match acadrust_color(settings.current_color) {
        Some(color) => doc.header.current_entity_color = color,
        None => note(
            "export.note.cecolor",
            format!(
                "stored CECOLOR {} is outside the ACI range 0..=256, so $CECOLOR is left at \
                 the writer default ByLayer (256)",
                settings.current_color
            ),
        ),
    }

    match header_linetype_name(database, &settings.current_linetype) {
        Some(name) => doc.header.current_linetype_name = name,
        None => note(
            "export.note.celtype",
            format!(
                "stored CELTYPE '{}' is neither ByLayer/ByBlock nor a linetype row in this \
                 drawing, so $CELTYPE is left at the writer default ByLayer",
                settings.current_linetype
            ),
        ),
    }

    match header_lineweight_code(&settings.current_lineweight) {
        Some(code) => doc.header.current_line_weight = code,
        None => note(
            "export.note.celweight",
            format!(
                "stored CELWEIGHT '{}' is outside the DXF lineweight table (ByLayer, ByBlock, \
                 Default or 0.00..=2.11 mm in the canonical list), so $CELWEIGHT is left at \
                 the writer default ByLayer",
                settings.current_lineweight
            ),
        ),
    }

    match header_text_style_name(database, &settings.current_text_style) {
        Some(name) => {
            if name.eq_ignore_ascii_case(DEFAULT_TEXT_STYLE) {
                doc.header.current_text_style_name = DEFAULT_TEXT_STYLE.to_string();
            } else {
                let font = database
                    .style_by_name(&name)
                    .and_then(|style| style.resource_keys.first().map(String::as_str));
                let (written, reasons) = ensure_text_style(doc, &name, font);
                for reason in reasons {
                    note(
                        "export.note.text_style",
                        format!("current $TEXTSTYLE '{name}': {reason}"),
                    );
                }
                doc.header.current_text_style_name = written;
            }
        }
        None => note(
            "export.note.textstyle",
            format!(
                "stored TEXTSTYLE '{}' is not a text-style row in this drawing, so $TEXTSTYLE \
                 is left at the writer default Standard",
                settings.current_text_style
            ),
        ),
    }

    if settings.text_size.is_finite() && settings.text_size > 0.0 {
        doc.header.text_height = settings.text_size;
    } else {
        note(
            "export.note.textsize",
            format!(
                "stored TEXTSIZE {} is not a positive finite text height, so $TEXTSIZE is \
                 left at the writer default {}",
                settings.text_size, doc.header.text_height
            ),
        );
    }
}

/// Resolve `$CELTYPE` to the name written into the header.
///
/// `ByLayer`/`ByBlock` are canonical symbols; any other stored token must name
/// a linetype row of the database and is written under that row's spelling.
fn header_linetype_name(database: &DrawingDatabase, token: &str) -> Option<String> {
    let name = token.trim();
    if let Some(symbol) = SYMBOLIC_LINETYPES
        .iter()
        .find(|symbol| name.eq_ignore_ascii_case(*symbol))
    {
        return Some((*symbol).to_string());
    }
    if !valid_current_token(name) {
        return None;
    }
    database
        .linetypes()
        .find(|row| row.name.eq_ignore_ascii_case(name))
        .map(|row| row.name.clone())
}

/// Resolve `$TEXTSTYLE` to the name written into the header.
fn header_text_style_name(database: &DrawingDatabase, token: &str) -> Option<String> {
    let name = token.trim();
    if name.eq_ignore_ascii_case(DEFAULT_TEXT_STYLE) {
        return Some(DEFAULT_TEXT_STYLE.to_string());
    }
    if !valid_current_token(name) {
        return None;
    }
    database.style_by_name(name).map(|row| row.name.clone())
}
