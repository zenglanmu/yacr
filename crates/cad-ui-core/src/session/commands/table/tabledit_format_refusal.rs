#![allow(unused_imports, unused_macros)]
use super::*;
use super::table_selector::{parse_data_type_token, parse_unit_token};

/// The named refusal for a `TABLEDIT FORMAT` field this build cannot store.
///
/// The one recognised word is the DXF per-cell **border line type** (the border
/// record's line-type handle, `GRIDFORMAT` group `340`). It stays refused because
/// none of the three links can carry it:
///
/// * the value is an `LTYPE` **handle**, and the domain has no drawing-level
///   linetype table, so a stored name could not be turned into a dash pattern;
/// * the DXF writer emits no per-cell border line type on an `ACAD_TABLE`
///   entity (only on a `TABLECONTENT` object, whose `GRIDFORMAT` block still
///   carries a handle, not a name); and
/// * this build's fragment expansion replaces a fragment's own linetype with the
///   entity-resolved one, so a per-border dash source could not reach the
///   renderer even if it were stored.
///
/// It is refused with a stable code and that reason, never parsed and dropped.
/// Every other `TABLEDIT FORMAT` field (`COLOR`, `FILL`, `LINEWEIGHT`,
/// `BORDERCOLOR`, `BORDER`, `MARGIN`) is supported and therefore not refused here.
/// `None` when the line carries no unsupported field.
pub fn tabledit_format_refusal(argument: &str) -> Option<String> {
    let text = argument.trim_start();
    let (word, rest) = split_first_token(text)?;
    if !word.eq_ignore_ascii_case("FORMAT") {
        return None;
    }
    // A single-edge word after `BORDER` is a recognised spelling this form does
    // not have: its border fields reach all four edges by design, so accepting
    // it would silently widen the write. It is refused by name, with the shapes
    // that do work.
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    for (index, token) in tokens.iter().enumerate() {
        if !token.eq_ignore_ascii_case("BORDER") {
            continue;
        }
        let Some(edge) = tokens.get(index + 1) else {
            continue;
        };
        let single_edge = ["TOP", "RIGHT", "BOTTOM", "LEFT"]
            .iter()
            .any(|name| edge.eq_ignore_ascii_case(name));
        if single_edge {
            return Some(format!(
                "tabledit.format_edge_unsupported: TABLEDIT FORMAT cannot set one border edge: \
                 its border fields reach all four edges of the cell. Use BORDER ALL \
                 <ON|OFF|SINGLE|DOUBLE> [<spacing>] here, or TABLESTYLE ROW <DATA|TITLE|HEADER> \
                 BORDER <TOP|RIGHT|BOTTOM|LEFT|ALL> ... for a single edge of a row's value set; \
                 nothing was changed (edge `{}` was not applied)",
                edge.to_uppercase()
            ));
        }
    }
    for token in rest.split_whitespace() {
        let (field, reason) = if token.eq_ignore_ascii_case("LINETYPE")
            || token.eq_ignore_ascii_case("BORDERLINETYPE")
        {
            (
                "LINETYPE",
                "the DXF group is an LTYPE handle (this build has no drawing-level linetype table \
                 to resolve a name into a dash pattern), this writer emits no per-cell border line \
                 type on the entity record, and the fragment expansion has no per-primitive dash \
                 source, so a stored value could neither be drawn nor round-trip",
            )
        } else {
            continue;
        };
        return Some(format!(
            "tabledit.format_unsupported: TABLEDIT FORMAT cannot set {field}: {reason}; use ALIGN \
             <TL|TC|TR|ML|MC|MR|BL|BC|BR>, ROTATION <degrees>, COLOR <aci|BYLAYER>, FILL <aci|NONE>, \
             LINEWEIGHT <mm|BYLAYER>, BORDERCOLOR <aci|BYLAYER>, \
             BORDER <ON|OFF|SINGLE|DOUBLE> [<spacing>] or MARGIN <l> <t> <r> <b>|INHERIT instead; \
             nothing was changed"
        ));
    }
    None
}
/// Parse `MATCHCELL <src_row> <src_col> <dst_row> <dst_col> …`.
///
/// At least one destination pair (four tokens) and an **even** token count: the
/// list is `source (row, col)` followed by one or more `(row, col)` pairs. Every
/// number is a positive integer; the command validates each address against the
/// selected table.
pub fn parse_matchcell_argument(argument: &str) -> Option<TablePayload> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.len() < 4 || !tokens.len().is_multiple_of(2) {
        return None;
    }
    let numbers: Vec<u32> = tokens
        .iter()
        .map(|token| parse_positive_integer(token))
        .collect::<Option<_>>()?;
    let source = TableCellAddress {
        row: numbers[0],
        col: numbers[1],
    };
    let targets = numbers[2..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| TableCellAddress {
            row: pair[0],
            col: pair[1],
        })
        .collect();
    Some(TablePayload::MatchCell { source, targets })
}
/// Parse `TABLESTYLE [<name>] [<field> <value> …]`.
///
/// `None` is the bare selector (the read-only report is a separate path). A line
/// that starts with a known **field word** begins the field list immediately (so
/// `TABLESTYLE HEIGHT 3` keeps the table's current style name); any other first
/// token is the style name. Fields:
///
/// * `DESC <text>` — the description; it takes the rest of the line, so it must
///   be the last field;
/// * `MARGIN <h> <v>` — the horizontal/vertical cell margins;
/// * `ROW <DATA|TITLE|HEADER>` — scope the **following** row-scoped fields to one
///   row value set. Without it they reach all three (the pre-row-style
///   behaviour). A second `ROW` starts a new group, so the typed order is kept;
/// * `HEIGHT <h>` — the row's text height;
/// * `TEXTSTYLE <name>` — the row's text style name;
/// * `ALIGN <TL|TC|TR|ML|MC|MR|BL|BC|BR>` — the row's cell alignment;
/// * `COLOR <aci|BYLAYER>` — the row's cell text colour; `FILL <aci|NONE>` — the
///   row's background fill; `LINEWEIGHT <mm|BYLAYER>` — the four border edges'
///   lineweight; `BORDERCOLOR <aci|BYLAYER>` — the four border edges' colour;
/// * `BORDER <TOP|RIGHT|BOTTOM|LEFT|ALL> <ON|OFF|SINGLE|DOUBLE> [<spacing>]` —
///   one edge (or all), visible/off, explicitly single (clears a stored
///   double-line spacing) or doubled with an optional spacing;
/// * `TITLE <ON|OFF>`, `HEADER <ON|OFF>` — the row suppression flags.
///
/// A sign, a fraction where an integer belongs, an unknown field word, an
/// unknown alignment code or a missing value is `None`: the whole line is
/// refused, never partially applied.
pub fn parse_tablestyle_argument(argument: &str) -> Option<TableStyleCommand> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    let mut command = TableStyleCommand::default();
    let mut index = 0;
    if let Some(first) = tokens.first() {
        if !is_tablestyle_field(first)
            && !first.starts_with(['-', '+', '.'])
            && !is_numberish(first)
        {
            command.name = Some((*first).to_string());
            index = 1;
        }
    }
    while index < tokens.len() {
        let word = tokens[index];
        index += 1;
        if word.eq_ignore_ascii_case("DESC") {
            let description = tokens[index..].join(" ");
            index = tokens.len();
            if description.is_empty() {
                return None;
            }
            command.description = Some(description);
            continue;
        }
        if word.eq_ignore_ascii_case("MARGIN") {
            let horizontal = parse_non_negative_decimal(tokens.get(index)?)?;
            let vertical = parse_non_negative_decimal(tokens.get(index + 1)?)?;
            index += 2;
            command.horizontal_margin = Some(horizontal);
            command.vertical_margin = Some(vertical);
            continue;
        }
        if word.eq_ignore_ascii_case("ROW") {
            let kind = TableRowKind::from_label(tokens.get(index)?)?;
            index += 1;
            command.rows.push(TableRowStyleCommand {
                scope: Some(TableStyleRowScope::One(kind)),
                ..TableRowStyleCommand::default()
            });
            continue;
        }
        if word.eq_ignore_ascii_case("DIRECTION") {
            if command.direction.is_some() {
                return None;
            }
            let token = *tokens.get(index)?;
            index += 1;
            command.direction = Some(TableDirection::from_label(token)?);
            continue;
        }
        if word.eq_ignore_ascii_case("FORMAT") {
            // `FORMAT DATATYPE <type> [UNIT <unit>] [FMT <format>]`: one
            // complete row triple. `DATATYPE` is required; an omitted `UNIT`
            // is `Unitless` and an omitted `FMT` is the empty format string.
            // The data-type/unit tokens reuse the `TABLEDIT FORMAT` parsers.
            if current_row_group(&mut command).format.is_some() {
                return None;
            }
            let mut data_type = None;
            let mut unit_type = None;
            let mut format_string = None;
            loop {
                match tokens.get(index) {
                    Some(token) if token.eq_ignore_ascii_case("DATATYPE") => {
                        if data_type.is_some() {
                            return None;
                        }
                        let (kind, consumed) = parse_data_type_token(&tokens[index + 1..])?;
                        data_type = Some(kind);
                        index += 1 + consumed;
                    }
                    Some(token) if token.eq_ignore_ascii_case("UNIT") => {
                        if unit_type.is_some() {
                            return None;
                        }
                        let (kind, consumed) = parse_unit_token(&tokens[index + 1..])?;
                        unit_type = Some(kind);
                        index += 1 + consumed;
                    }
                    Some(token) if token.eq_ignore_ascii_case("FMT") => {
                        if format_string.is_some() {
                            return None;
                        }
                        // A trailing bare `FMT` (or one followed by the next
                        // outer field word) is the empty format string, the same
                        // convention `TABLEDIT FORMAT … FMT` uses at end of line.
                        match tokens.get(index + 1) {
                            None => {
                                format_string = Some(String::new());
                                index += 1;
                            }
                            Some(value) if is_tablestyle_field(value) => {
                                format_string = Some(String::new());
                                index += 1;
                            }
                            Some(value) => {
                                format_string = Some((*value).to_string());
                                index += 2;
                            }
                        }
                    }
                    _ => break,
                }
            }
            let data_type = data_type?;
            let unit_type = unit_type.unwrap_or(TableUnitType::Unitless);
            current_row_group(&mut command).format = Some(TableCellFormat::new(
                data_type.canonical_name(),
                unit_type.canonical_name(),
                format_string.unwrap_or_default(),
            ));
            continue;
        }
        if word.eq_ignore_ascii_case("TITLE") || word.eq_ignore_ascii_case("HEADER") {
            let suppressed = !parse_on_off(tokens.get(index)?)?;
            index += 1;
            if word.eq_ignore_ascii_case("TITLE") {
                command.title_suppressed = Some(suppressed);
            } else {
                command.header_suppressed = Some(suppressed);
            }
            continue;
        }
        // Everything below is row-scoped: it lands in the group the last `ROW`
        // opened, or in one implicit "all rows" group.
        if word.eq_ignore_ascii_case("HEIGHT") {
            let height = parse_positive_decimal(tokens.get(index)?)?;
            index += 1;
            current_row_group(&mut command).text_height = Some(height);
            continue;
        }
        if word.eq_ignore_ascii_case("TEXTSTYLE") {
            let name = *tokens.get(index)?;
            index += 1;
            current_row_group(&mut command).text_style_name = Some(name.to_string());
            continue;
        }
        if word.eq_ignore_ascii_case("ALIGN") {
            let alignment = TableCellAlignment::from_label(tokens.get(index)?)?;
            index += 1;
            current_row_group(&mut command).alignment = Some(alignment);
            continue;
        }
        if word.eq_ignore_ascii_case("COLOR") || word.eq_ignore_ascii_case("COLOUR") {
            let choice = parse_cell_color(tokens.get(index)?, "BYLAYER")?;
            index += 1;
            current_row_group(&mut command).text_color = Some(choice);
            continue;
        }
        if word.eq_ignore_ascii_case("BORDERCOLOR") || word.eq_ignore_ascii_case("BORDERCOLOUR") {
            let choice = parse_cell_color(tokens.get(index)?, "BYLAYER")?;
            index += 1;
            current_row_group(&mut command).border_color = Some(choice);
            continue;
        }
        if word.eq_ignore_ascii_case("FILL") {
            let choice = parse_cell_color(tokens.get(index)?, "NONE")?;
            index += 1;
            current_row_group(&mut command).fill_color = Some(choice);
            continue;
        }
        if word.eq_ignore_ascii_case("LINEWEIGHT") {
            let token = tokens.get(index)?;
            index += 1;
            let choice = if token.eq_ignore_ascii_case("BYLAYER") {
                TableLineweightValue::ByLayer
            } else {
                TableLineweightValue::Millimetres(parse_non_negative_decimal(token)? as f32)
            };
            current_row_group(&mut command).border_lineweight = Some(choice);
            continue;
        }
        if word.eq_ignore_ascii_case("BORDER") {
            let edge_word = *tokens.get(index)?;
            index += 1;
            let edge = parse_style_edge(edge_word)?;
            let state = *tokens.get(index)?;
            index += 1;
            // `SINGLE` is the explicit "one line, no double-line spacing" state:
            // it is the only way to clear a spacing a `DOUBLE` write stored, which
            // is why the border type needs its own word rather than `ON`.
            let (visible, mut spacing) = if state.eq_ignore_ascii_case("ON") {
                (true, None)
            } else if state.eq_ignore_ascii_case("OFF") {
                (false, None)
            } else if state.eq_ignore_ascii_case("SINGLE") {
                (true, Some(0.0))
            } else if state.eq_ignore_ascii_case("DOUBLE") {
                (true, None)
            } else {
                return None;
            };
            if state.eq_ignore_ascii_case("DOUBLE") {
                // An explicit spacing may follow; without one the domain keeps
                // the spacing it already had for that edge.
                if let Some(token) = tokens.get(index) {
                    if !is_tablestyle_field(token) {
                        spacing = Some(parse_non_negative_decimal(token)?);
                        index += 1;
                    }
                }
            }
            // A `SINGLE` write stores "single line" for that edge; a spacing on
            // the same line would contradict it.
            if state.eq_ignore_ascii_case("SINGLE") {
                if let Some(token) = tokens.get(index) {
                    if !is_tablestyle_field(token) {
                        return None;
                    }
                }
            }
            current_row_group(&mut command)
                .borders
                .push((edge, visible, spacing));
            continue;
        }
        return None;
    }
    Some(command)
}
/// The row group a row-scoped `TABLESTYLE` field belongs to.
///
/// Only a `ROW` token opens a new group; every row-scoped field then extends the
/// last one, so `ROW TITLE HEIGHT 6 ALIGN TC` is one group. A line with no `ROW`
/// token at all gets one implicit group with no scope, which the command applies
/// to all three value sets.
pub(crate) fn current_row_group(command: &mut TableStyleCommand) -> &mut TableRowStyleCommand {
    if command.rows.is_empty() {
        command.rows.push(TableRowStyleCommand::default());
    }
    command.rows.last_mut().expect("the group is present")
}
/// The `TABLESTYLE` field words (so a style name never swallows one).
pub(crate) fn is_tablestyle_field(token: &str) -> bool {
    const FIELDS: [&str; 20] = [
        "DESC",
        "MARGIN",
        "ROW",
        "HEIGHT",
        "TEXTSTYLE",
        "ALIGN",
        "COLOR",
        "COLOUR",
        "FILL",
        "LINEWEIGHT",
        "BORDERCOLOR",
        "BORDERCOLOUR",
        "BORDER",
        "TITLE",
        "HEADER",
        "DIRECTION",
        "FORMAT",
        "DATATYPE",
        "UNIT",
        "FMT",
    ];
    FIELDS.iter().any(|field| token.eq_ignore_ascii_case(field))
}
/// Whether a token looks like a number or a signed/point value (never a style
/// name), so `TABLESTYLE -foo` is refused as a field list rather than accepted as
/// a style name.
pub(crate) fn is_numberish(token: &str) -> bool {
    token
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_digit())
}
pub(crate) fn parse_on_off(token: &str) -> Option<bool> {
    if token.eq_ignore_ascii_case("ON") || token == "1" {
        Some(true)
    } else if token.eq_ignore_ascii_case("OFF") || token == "0" {
        Some(false)
    } else {
        None
    }
}
pub(crate) fn parse_style_edge(token: &str) -> Option<TableStyleEdge> {
    if token.eq_ignore_ascii_case("TOP") {
        Some(TableStyleEdge::Top)
    } else if token.eq_ignore_ascii_case("RIGHT") {
        Some(TableStyleEdge::Right)
    } else if token.eq_ignore_ascii_case("BOTTOM") {
        Some(TableStyleEdge::Bottom)
    } else if token.eq_ignore_ascii_case("LEFT") {
        Some(TableStyleEdge::Left)
    } else if token.eq_ignore_ascii_case("ALL") {
        Some(TableStyleEdge::All)
    } else {
        None
    }
}
/// One finite non-negative plain decimal (a margin or a border spacing).
pub(crate) fn parse_non_negative_decimal(text: &str) -> Option<f64> {
    parse_signed_decimal(text).filter(|value| *value >= 0.0)
}
/// The stable refusal for a `MATCHCELL` argument outside the grammar.
pub fn invalid_matchcell_argument_reason(text: &str) -> String {
    format!(
        "matchcell.argument: `{}` is not `MATCHCELL <src_row> <src_col> <dst_row> <dst_col> \
         [<dst_row> <dst_col> ...]` (1-based positive integers, at least one destination cell); \
         nothing was changed",
        text.trim()
    )
}
/// The stable refusal for a `TABLESTYLE` argument outside the grammar.
pub fn invalid_tablestyle_argument_reason(text: &str) -> String {
    format!(
        "tablestyle.argument: `{}` is not `TABLESTYLE [<name>] [DIRECTION DOWN|UP] \
         [DESC <text>] [MARGIN <h> <v>] [ROW <DATA|TITLE|HEADER>] [HEIGHT <h>] \
         [TEXTSTYLE <name>] [ALIGN <TL|TC|TR|ML|MC|MR|BL|BC|BR>] [COLOR <aci|BYLAYER>] \
         [FILL <aci|NONE>] [LINEWEIGHT <mm|BYLAYER>] [BORDERCOLOR <aci|BYLAYER>] [BORDER \
         <TOP|RIGHT|BOTTOM|LEFT|ALL> <ON|OFF|DOUBLE> [<spacing>]] [FORMAT DATATYPE <type> \
         [UNIT <unit>] [FMT <format>]] [TITLE <ON|OFF>] [HEADER <ON|OFF>]`; nothing was changed",
        text.trim()
    )
}
