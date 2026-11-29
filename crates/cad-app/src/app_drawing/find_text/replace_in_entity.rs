#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn replace_in_entity(
    entity: &DbEntity,
    needle: &str,
    replacement: &str,
    case_sensitive: bool,
) -> CadResult<DbEntity> {
    let mut after = entity.clone();
    match &entity.geometry {
        SemanticGeometry::Text {
            text,
            position,
            style,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            width_factor,
            line_spacing,
            mirrored,
        } => {
            // A single-line TEXT still refuses a stored line break
            // (`text_policy`), but the drawn text is the same projection either
            // way: the viewport parses `%%d`, `\~`, `\{` and `\P` for every
            // `Text` geometry, so the replacement is spliced and escaped the
            // same way it is for MTEXT.
            if !stores_mtext_markup(entity) && has_line_break(replacement) {
                return Err(text_policy::single_line_newline_error("FIND"));
            }
            after.geometry = SemanticGeometry::Text {
                text: replace_mtext_markup(text, needle, replacement, case_sensitive)?,
                position: *position,
                style: *style,
                height: *height,
                rotation: *rotation,
                font: font.clone(),
                h_align: *h_align,
                v_align: *v_align,
                wrap_width: *wrap_width,
                width_factor: *width_factor,
                // A text replacement never touches the stored spacing or the
                // glyph-mirror bit.
                line_spacing: *line_spacing,
                mirrored: *mirrored,
            };
        }
        SemanticGeometry::MultiLeader(leader) => {
            // A text-bearing multileader stores the same MTEXT markup.
            let replaced =
                replace_mtext_markup(&leader.text().string, needle, replacement, case_sensitive)?;
            after.geometry = SemanticGeometry::MultiLeader(Box::new(leader.with_text(&replaced)?));
        }
        SemanticGeometry::Table(table) => {
            // A table's cell text is drawn through the same `Text` pipeline
            // (`TableGeometry::display` pushes a `SemanticGeometry::Text` per
            // non-empty cell), so it is matched, spliced and escaped like every
            // other text channel. A cell is single-line: a multi-line
            // replacement is refused by the same policy the TEXT channel uses,
            // before any transaction.
            if has_line_break(replacement) {
                return Err(text_policy::single_line_newline_error("FIND"));
            }
            let mut changes: Vec<(usize, usize, String)> = Vec::new();
            for (row_index, row) in table.rows().iter().enumerate() {
                for (column_index, cell) in row.cells.iter().enumerate() {
                    if cell.text.is_empty()
                        || !contains(&mtext_preview_text(&cell.text), needle, case_sensitive)
                    {
                        continue;
                    }
                    changes.push((
                        row_index,
                        column_index,
                        replace_mtext_markup(&cell.text, needle, replacement, case_sensitive)?,
                    ));
                }
            }
            if !changes.is_empty() {
                // One bulk rebuild for every matched cell (and one undo step).
                after.geometry = SemanticGeometry::Table(Box::new(table.with_cell_texts(changes)?));
            }
        }
        other => {
            return Err(CadError::Unsupported(format!(
                "find.target_not_text: {} is not a text-bearing entity",
                geometry_kind(other)
            )))
        }
    }
    Ok(after)
}
pub(crate) fn preview(text: &str, needle: &str, case_sensitive: bool) -> String {
    let start = if case_sensitive {
        text.find(needle).unwrap_or(0)
    } else {
        text.to_ascii_lowercase()
            .find(&needle.to_ascii_lowercase())
            .unwrap_or(0)
    };
    let slice: String = text[start..].chars().take(PREVIEW_CHARS).collect();
    slice.replace(['\r', '\n'], " ")
}
