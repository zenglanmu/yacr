#![allow(unused_imports, unused_macros)]
use super::*;

/// `TABLE <rows> <cols> <col_width> <row_height> <x> <y>`.
pub const TABLE_SELECTOR: &str = "TABLE";
/// `-TABLE <rows> <cols> <col_width> <row_height> <x> <y>`.
pub const DASH_TABLE_SELECTOR: &str = "-TABLE";
/// `TABLEDIT <row> <col> [text...]` / `TABLEDIT MERGE|UNMERGE …`.
pub const TABLEDIT_SELECTOR: &str = "TABLEDIT";
/// `MATCHCELL <src_row> <src_col> <dst_row> <dst_col> …`.
pub const MATCHCELL_SELECTOR: &str = "MATCHCELL";
/// `TABLESTYLE [<name>] [<field> <value> …]`.
pub const TABLESTYLE_SELECTOR: &str = "TABLESTYLE";
/// `TABLEEXPORT <path.csv>`.
pub const TABLEEXPORT_SELECTOR: &str = "TABLEEXPORT";
/// Parse the `TABLE` / `-TABLE` argument: six whitespace-separated tokens.
///
/// The row/column counts are positive `u32` integers (zero, a sign, a fraction
/// and a value beyond `u32` are refused here); the column width and row height
/// are positive decimals; the origin `x`/`y` are signed finite decimals and `z`
/// is fixed at `0` (the world XY work plane). Nothing is clamped: the command
/// owns the `1000 × 1000` / `100 000`-cell caps.
pub fn parse_table_create_argument(argument: &str) -> Option<TableCreateCommand> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.len() != 6 {
        return None;
    }
    Some(TableCreateCommand {
        rows: parse_positive_integer(tokens[0])?,
        cols: parse_positive_integer(tokens[1])?,
        col_width: parse_positive_decimal(tokens[2])?,
        row_height: parse_positive_decimal(tokens[3])?,
        origin: Point3 {
            x: parse_signed_decimal(tokens[4])?,
            y: parse_signed_decimal(tokens[5])?,
            z: 0.0,
        },
    })
}
/// Parse the `TABLEDIT` argument: a 1-based cell address plus the text
/// remainder.
///
/// The first two tokens are positive integers (1-based, so `0` is refused here
/// as out of the address space). The remainder is the rest of the line after
/// those two tokens: internal and trailing spaces are preserved and only the
/// leading whitespace between the column and the text is dropped. No remainder
/// is an explicit empty string (clear the cell), never a default.
pub fn parse_tabledit_argument(argument: &str) -> Option<TableEditCommand> {
    let text = argument.trim_start();
    let (row, rest) = split_first_token(text)?;
    let (col, rest) = split_first_token(rest)?;
    Some(TableEditCommand {
        row: parse_positive_integer(row)?,
        col: parse_positive_integer(col)?,
        text: rest.trim_start().to_string(),
    })
}
/// Split off the first whitespace-delimited token (the remainder is returned
/// untrimmed).
pub(crate) fn split_first_token(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    let token = &text[..end];
    if token.is_empty() {
        return None;
    }
    Some((token, &text[end..]))
}
/// One positive `u32` written with ASCII digits only.
pub(crate) fn parse_positive_integer(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok().filter(|value| *value > 0)
}
/// Parse the `TABLEDIT MERGE <row> <col> <height> <width>` /
/// `TABLEDIT UNMERGE <row> <col>` / `TABLEDIT FORMAT <row> <col> …` forms and
/// the current-cell row/column edits (`INSERTROW ABOVE|BELOW`, `DELETEROW`,
/// `INSERTCOL LEFT|RIGHT`, `DELETECOL`).
///
/// `None` when the first token is not one of those words (or `STYLE`), so the
/// caller can fall through to the cell-text grammar. A recognised word with a
/// malformed remainder is also `None` (the caller then refuses the whole line by
/// name): nothing is repaired or defaulted.
///
/// `TABLEDIT FORMAT` takes a 1-based cell address followed by at least one of
/// `ALIGN <code>` (one of the nine DXF cell-alignment codes) and
/// `ROTATION <degrees>`; the rotation is converted to the model's radians here.
/// A recognised but unrepresentable field word (`COLOR`, `FILL`, `LINEWEIGHT`) is
/// not handled here — [`tabledit_format_refusal`] names it instead, so it can
/// never be silently dropped.
pub fn parse_tabledit_option_argument(argument: &str) -> Option<TablePayload> {
    let text = argument.trim_start();
    let (word, rest) = split_first_token(text)?;
    if word.eq_ignore_ascii_case("INSERTROW") {
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.len() != 1 {
            return None;
        }
        let operation = if tokens[0].eq_ignore_ascii_case("ABOVE") {
            TableGridOperation::InsertRowAbove
        } else if tokens[0].eq_ignore_ascii_case("BELOW") {
            TableGridOperation::InsertRowBelow
        } else {
            return None;
        };
        return Some(TablePayload::Grid(operation));
    }
    if word.eq_ignore_ascii_case("DELETEROW") {
        if !rest.trim().is_empty() {
            return None;
        }
        return Some(TablePayload::Grid(TableGridOperation::DeleteRow));
    }
    if word.eq_ignore_ascii_case("INSERTCOL") {
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.len() != 1 {
            return None;
        }
        let operation = if tokens[0].eq_ignore_ascii_case("LEFT") {
            TableGridOperation::InsertColumnLeft
        } else if tokens[0].eq_ignore_ascii_case("RIGHT") {
            TableGridOperation::InsertColumnRight
        } else {
            return None;
        };
        return Some(TablePayload::Grid(operation));
    }
    if word.eq_ignore_ascii_case("DELETECOL") {
        if !rest.trim().is_empty() {
            return None;
        }
        return Some(TablePayload::Grid(TableGridOperation::DeleteColumn));
    }
    if word.eq_ignore_ascii_case("MERGE") {
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.len() != 4 {
            return None;
        }
        return Some(TablePayload::Merge {
            anchor: TableCellAddress {
                row: parse_positive_integer(tokens[0])?,
                col: parse_positive_integer(tokens[1])?,
            },
            height: parse_positive_integer(tokens[2])?,
            width: parse_positive_integer(tokens[3])?,
        });
    }
    if word.eq_ignore_ascii_case("LOCK") || word.eq_ignore_ascii_case("UNLOCK") {
        let lock = word.eq_ignore_ascii_case("LOCK");
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.len() < 2 || tokens.len() > 3 {
            return None;
        }
        let cell = TableCellAddress {
            row: parse_positive_integer(tokens[0])?,
            col: parse_positive_integer(tokens[1])?,
        };
        let scope = if tokens.len() == 3 {
            TableCellLockScope::parse(tokens[2])?
        } else {
            TableCellLockScope::All
        };
        return Some(TablePayload::Lock { cell, lock, scope });
    }
    if word.eq_ignore_ascii_case("FORMAT") {
        return parse_tabledit_format(rest);
    }
    if word.eq_ignore_ascii_case("STYLE") {
        // `TABLEDIT STYLE <name>`: assign the table's style by name, the same
        // write `TABLESTYLE <name>` performs (one snapshot, one transaction).
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.len() != 1 {
            return None;
        }
        return Some(TablePayload::Style(Box::new(TableStyleCommand {
            name: Some(tokens[0].to_string()),
            ..TableStyleCommand::default()
        })));
    }
    if word.eq_ignore_ascii_case("UNMERGE") {
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.len() != 2 {
            return None;
        }
        return Some(TablePayload::Unmerge {
            cell: TableCellAddress {
                row: parse_positive_integer(tokens[0])?,
                col: parse_positive_integer(tokens[1])?,
            },
        });
    }
    None
}
/// Split the field text at the first standalone `FMT` word: everything before it
/// is parsed as field tokens and everything after it (leading whitespace
/// dropped, internal and trailing spaces kept) is the format string to EOL.
fn split_fmt_remainder(rest: &str) -> (&str, Option<&str>) {
    let mut cursor = 0usize;
    while cursor < rest.len() {
        let slice = &rest[cursor..];
        let trimmed = slice.trim_start();
        if trimmed.is_empty() {
            break;
        }
        let offset = slice.len() - trimmed.len();
        let start = cursor + offset;
        let end_rel = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let end = start + end_rel;
        if rest[start..end].eq_ignore_ascii_case("FMT") {
            return (&rest[..start], Some(rest[end..].trim_start()));
        }
        cursor = end;
    }
    (rest, None)
}
/// Parse the `DATATYPE <type>` value: a two-token canonical name
/// (`Decimal Number`, `Whole Number`) is matched first so the second word is
/// not mistaken for the next field; otherwise one token is parsed.
pub(crate) fn parse_data_type_token(
    tokens: &[&str],
) -> Option<(cad_domain::TableCellDataType, usize)> {
    let first = *tokens.first()?;
    if let Some(second) = tokens.get(1) {
        if let Some(kind) = cad_domain::TableCellDataType::parse(&format!("{first} {second}")) {
            return Some((kind, 2));
        }
    }
    Some((cad_domain::TableCellDataType::parse(first)?, 1))
}
/// Parse the `UNIT <unit>` value with the same two-token rule (`No Units`), and
/// never consuming the next keyword as a unit word.
pub(crate) fn parse_unit_token(tokens: &[&str]) -> Option<(cad_domain::TableUnitType, usize)> {
    let first = *tokens.first()?;
    if let Some(second) = tokens.get(1) {
        if !is_format_field(second)
            && !second.eq_ignore_ascii_case("DATATYPE")
            && !second.eq_ignore_ascii_case("UNIT")
        {
            if let Some(kind) = cad_domain::TableUnitType::parse(&format!("{first} {second}")) {
                return Some((kind, 2));
            }
        }
    }
    Some((cad_domain::TableUnitType::parse(first)?, 1))
}
/// Parse `FORMAT <row> <col> [ALIGN <code>] [ROTATION <degrees>]
/// [COLOR <aci|BYLAYER>] [FILL <aci|NONE>] [LINEWEIGHT <mm|BYLAYER>]
/// [BORDERCOLOR <aci|BYLAYER>] [BORDER <ON|OFF|SINGLE|DOUBLE> [<spacing>]]
/// [MARGIN <l> <t> <r> <b>|INHERIT] [DATATYPE <type> [UNIT <unit>]
/// [FMT <to-EOL>]]`.
///
/// Every field may appear once, in any order; a repeated field, an unknown word
/// or a malformed value is `None` (the caller refuses the whole line by name,
/// never a partially applied write). The rotation is converted to the model's
/// radians here; an ACI index and a canonical lineweight are validated by the
/// command, which owns the drawing-independent value sets. The data-type and
/// unit tokens are canonicalised through the domain enums here, so an unknown
/// token is refused by the parser; `FMT` takes the rest of the line verbatim
/// (including spaces and an empty string, which clears the format string).
pub(crate) fn parse_tabledit_format(rest: &str) -> Option<TablePayload> {
    // Re-tokenise with positions so the `FMT` remainder can keep its spacing.
    let rest = rest.trim_start();
    let (row_token, after_row) = split_first_token(rest)?;
    let (col_token, after_col) = split_first_token(after_row)?;
    let cell = TableCellAddress {
        row: parse_positive_integer(row_token)?,
        col: parse_positive_integer(col_token)?,
    };
    let (field_text, fmt_value) = split_fmt_remainder(after_col);
    let tokens: Vec<&str> = field_text.split_whitespace().collect();
    let mut alignment = None;
    let mut rotation = None;
    let mut color = None;
    let mut fill = None;
    let mut lineweight = None;
    let mut border_color = None;
    let mut border = None;
    let mut margin = None;
    let mut data_type = None;
    let mut unit_type = None;
    let mut index = 0;
    while index < tokens.len() {
        let word = tokens[index];
        index += 1;
        if word.eq_ignore_ascii_case("ALIGN") {
            if alignment.is_some() {
                return None;
            }
            alignment = Some(TableCellAlignment::from_label(tokens.get(index)?)?);
            index += 1;
            continue;
        }
        if word.eq_ignore_ascii_case("ROTATION") {
            if rotation.is_some() {
                return None;
            }
            // Degrees on the wire (what a user types and what the UI shows);
            // the model stores radians like every other rotation.
            rotation = Some(parse_signed_decimal(tokens.get(index)?)?.to_radians());
            index += 1;
            continue;
        }
        if word.eq_ignore_ascii_case("COLOR") || word.eq_ignore_ascii_case("COLOUR") {
            if color.is_some() {
                return None;
            }
            color = Some(parse_cell_color(tokens.get(index)?, "BYLAYER")?);
            index += 1;
            continue;
        }
        if word.eq_ignore_ascii_case("FILL") {
            if fill.is_some() {
                return None;
            }
            fill = Some(parse_cell_color(tokens.get(index)?, "NONE")?);
            index += 1;
            continue;
        }
        if word.eq_ignore_ascii_case("LINEWEIGHT") {
            if lineweight.is_some() {
                return None;
            }
            let token = tokens.get(index)?;
            lineweight = Some(if token.eq_ignore_ascii_case("BYLAYER") {
                TableLineweightValue::ByLayer
            } else {
                TableLineweightValue::Millimetres(parse_non_negative_decimal(token)? as f32)
            });
            index += 1;
            continue;
        }
        if word.eq_ignore_ascii_case("BORDERCOLOR") || word.eq_ignore_ascii_case("BORDERCOLOUR") {
            if border_color.is_some() {
                return None;
            }
            border_color = Some(parse_cell_color(tokens.get(index)?, "BYLAYER")?);
            index += 1;
            continue;
        }
        if word.eq_ignore_ascii_case("BORDER") {
            if border.is_some() {
                return None;
            }
            let (command, consumed) = parse_cell_border(&tokens[index..])?;
            border = Some(command);
            index += consumed;
            continue;
        }
        if word.eq_ignore_ascii_case("MARGIN") {
            if margin.is_some() {
                return None;
            }
            let (value, consumed) = parse_cell_margin(&tokens[index..])?;
            margin = Some(value);
            index += consumed;
            continue;
        }
        if word.eq_ignore_ascii_case("DATATYPE") {
            if data_type.is_some() {
                return None;
            }
            let (kind, consumed) = parse_data_type_token(&tokens[index..])?;
            data_type = Some(kind);
            index += consumed;
            continue;
        }
        if word.eq_ignore_ascii_case("UNIT") {
            if unit_type.is_some() {
                return None;
            }
            let (kind, consumed) = parse_unit_token(&tokens[index..])?;
            unit_type = Some(kind);
            index += consumed;
            continue;
        }
        if word.eq_ignore_ascii_case("FMT") {
            // A second `FMT` after the first is a repeated field; the first one
            // was already split off with the rest of the line.
            return None;
        }
        return None;
    }
    let data_format = if data_type.is_some() || unit_type.is_some() || fmt_value.is_some() {
        Some(TableDataFormatCommand {
            data_type,
            unit_type,
            format_string: fmt_value.map(str::to_string),
        })
    } else {
        None
    };
    if alignment.is_none()
        && rotation.is_none()
        && color.is_none()
        && fill.is_none()
        && lineweight.is_none()
        && border_color.is_none()
        && border.is_none()
        && margin.is_none()
        && data_format.is_none()
    {
        return None;
    }
    Some(TablePayload::Format {
        cell,
        alignment,
        rotation,
        color,
        fill,
        lineweight,
        border_color,
        border,
        margin,
        data_format,
    })
}
/// One `TABLEDIT FORMAT … BORDER [ALL] <ON|OFF|SINGLE|DOUBLE> [<spacing>]`
/// assignment and how many tokens it consumed.
///
/// The four edges are the cell's own resolved border set (the typed grammar has
/// no per-edge selector here — that lives on the row-level `TABLESTYLE BORDER
/// <edge> …` form). `ON`/`OFF` set only the visibility, `SINGLE` also clears the
/// double-line spacing, and `DOUBLE` sets a spacing when one follows (otherwise
/// the edge keeps the spacing it already had).
pub(crate) fn parse_cell_border(tokens: &[&str]) -> Option<(TableCellBorderCommand, usize)> {
    // `BORDER ALL <state>` is the explicit spelling of the only scope this form
    // has; a single-edge word is refused by name (see
    // [`tabledit_format_refusal`]) rather than silently reaching all four edges.
    let (tokens, consumed_all) = match tokens.first() {
        Some(token) if token.eq_ignore_ascii_case("ALL") => (&tokens[1..], 1),
        _ => (tokens, 0),
    };
    let state = *tokens.first()?;
    if state.eq_ignore_ascii_case("ON") {
        return Some((
            TableCellBorderCommand {
                visible: Some(true),
                spacing: None,
            },
            consumed_all + 1,
        ));
    }
    if state.eq_ignore_ascii_case("OFF") {
        return Some((
            TableCellBorderCommand {
                visible: Some(false),
                spacing: None,
            },
            consumed_all + 1,
        ));
    }
    if state.eq_ignore_ascii_case("SINGLE") {
        return Some((
            TableCellBorderCommand {
                visible: Some(true),
                spacing: Some(0.0),
            },
            consumed_all + 1,
        ));
    }
    if state.eq_ignore_ascii_case("DOUBLE") {
        let spacing = match tokens.get(1) {
            Some(token) if !is_format_field(token) => Some(parse_non_negative_decimal(token)?),
            _ => None,
        };
        let consumed = usize::from(spacing.is_some()) + 1;
        return Some((
            TableCellBorderCommand {
                visible: Some(true),
                spacing,
            },
            consumed_all + consumed,
        ));
    }
    None
}
/// One `TABLEDIT FORMAT … MARGIN <left> <top> <right> <bottom> | INHERIT`
/// assignment and how many tokens it consumed.
pub(crate) fn parse_cell_margin(tokens: &[&str]) -> Option<(TableMarginValue, usize)> {
    let first = *tokens.first()?;
    if first.eq_ignore_ascii_case("INHERIT") {
        return Some((TableMarginValue::Inherit, 1));
    }
    let left = parse_non_negative_decimal(first)?;
    let top = parse_non_negative_decimal(tokens.get(1)?)?;
    let right = parse_non_negative_decimal(tokens.get(2)?)?;
    let bottom = parse_non_negative_decimal(tokens.get(3)?)?;
    Some((
        TableMarginValue::Values(TableCellMargins::new(left, top, right, bottom)),
        4,
    ))
}
/// The field words a `TABLEDIT FORMAT` line can carry, so a `DOUBLE` without an
/// explicit spacing does not swallow the next field.
pub(crate) fn is_format_field(token: &str) -> bool {
    const FIELDS: [&str; 13] = [
        "ALIGN",
        "ROTATION",
        "COLOR",
        "COLOUR",
        "FILL",
        "LINEWEIGHT",
        "BORDERCOLOR",
        "BORDERCOLOUR",
        "BORDER",
        "MARGIN",
        "DATATYPE",
        "UNIT",
        "FMT",
    ];
    FIELDS.iter().any(|field| token.eq_ignore_ascii_case(field))
}
/// One table colour token: an ACI index `1..=255`, or the field's own symbolic
/// "no colour" word (`BYLAYER` for a text colour, `NONE` for a fill).
///
/// `0` and `256` are deliberately **not** accepted: they are the symbolic
/// `ByBlock`/`ByLayer` DXF values, not palette entries, and a table cell stores
/// the resolved colour rather than a second symbolic layer.
pub(crate) fn parse_cell_color(token: &str, symbolic: &str) -> Option<TableColorValue> {
    if token.eq_ignore_ascii_case(symbolic) {
        return Some(TableColorValue::None);
    }
    let index = parse_positive_integer(token)?;
    // `u8::try_from` already bounds the index to `1..=255` (the parser rejected
    // `0`), which is exactly the palette range a cell record can carry.
    u8::try_from(index).ok().map(TableColorValue::Aci)
}
