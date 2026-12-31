#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `TABLESTYLE` (report) / `TABLESTYLE <name> [<field> …]` (write).
    pub(crate) fn table_style(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let selection = select_table(self, session, command, "tablestyle")?;
        let requested = match &command.payload {
            CommandPayload::None => None,
            CommandPayload::Table(payload) => match payload.as_ref() {
                TablePayload::Style(style) => Some(style.as_ref()),
                other => {
                    return Err(table_refusal(
                        "tablestyle.payload",
                        format!(
                            "TABLESTYLE does not accept the {} form",
                            payload_name(other)
                        ),
                    ))
                }
            },
            _ => {
                return Err(table_refusal(
                    "tablestyle.payload",
                    "TABLESTYLE needs no payload (report) or a table style payload",
                ))
            }
        };
        let Some(requested) = requested else {
            let style = selection.table.style();
            return Ok(CommandOutcome {
                objects: vec![ObjectId(selection.before.id.0)],
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: Some(ObjectId(selection.before.id.0)),
                    code: "tablestyle.report".into(),
                    message: format!(
                        "TABLESTYLE: table {} uses style `{}` ({}, margins {} x {}; direction {}; \
                         {}; title row {}, header row {}){}",
                        selection.before.id.0,
                        style.name,
                        if style.description.is_empty() {
                            "no description"
                        } else {
                            &style.description
                        },
                        style.horizontal_margin,
                        style.vertical_margin,
                        style.direction.label(),
                        row_sets_label(style),
                        suppression_label(style.title_suppressed),
                        suppression_label(style.header_suppressed),
                        STYLE_GAPS,
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        };
        if requested.is_empty() {
            return Err(table_refusal(
                "tablestyle.empty",
                "TABLESTYLE needs at least one field to write (or no argument at all for the \
                 read-only report)",
            ));
        }
        let current = selection.table.style();
        let name = requested
            .name
            .clone()
            .unwrap_or_else(|| current.name.clone());
        let mut style = if name.eq_ignore_ascii_case(&current.name) {
            current.clone()
        } else {
            TableStyleValues::named(&name)
        };
        style.name = name;
        apply_style_command(&mut style, requested)?;
        style
            .validate()
            .map_err(|error| table_refusal("tablestyle.invalid", cad_error_detail(&error)))?;
        if style == *current {
            return Err(table_refusal(
                "tablestyle.unchanged",
                format!(
                    "table {} already uses exactly this `{}` style; nothing was written",
                    selection.before.id.0, style.name
                ),
            ));
        }
        // Resolve every text style name the new snapshot can stamp **before** the
        // commit takes `&mut self`: the domain writer needs the id/font pair and
        // the commit needs the workspace mutably. The three row value sets can
        // name three different styles, and the old sets' names are resolved too so
        // a cell that stops inheriting keeps a real id/font pair.
        let mut names: Vec<String> = Vec::new();
        for kind in [
            TableRowKind::Data,
            TableRowKind::Title,
            TableRowKind::Header,
        ] {
            names.push(style.row_style(kind).text_style_name);
            names.push(current.row_style(kind).text_style_name);
        }
        let mut resolved: Vec<(String, StyleId, Option<String>)> = Vec::new();
        for name in names {
            if name.is_empty() || resolved.iter().any(|(seen, _, _)| *seen == name) {
                continue;
            }
            let (id, font) = resolve_text_style(self, command.document, &name);
            resolved.push((name, id, font));
        }
        let snapshot = resolved.clone();
        let updated = selection.table.with_style_resolved(style.clone(), |name| {
            snapshot
                .iter()
                .find(|(seen, _, _)| seen == name)
                .map(|(_, id, font)| (*id, font.clone()))
                .unwrap_or((StyleId(0), None))
        })?;
        let re_resolved = re_resolved_cells(&selection.table, &updated);
        commit_table_geometry(
            self,
            command.document,
            &selection,
            updated,
            "edit table style",
            "tablestyle.applied",
            format!(
                "TABLESTYLE: table {} now uses `{}` ({}); {re_resolved} inheriting cell(s) \
                 re-resolved to the new values, explicitly formatted cells kept theirs; one \
                 transaction / one undo step{}",
                selection.before.id.0,
                style.name,
                row_sets_label(&style),
                STYLE_GAPS
            ),
        )
    }
}
/// Apply the present fields of a `TABLESTYLE` write onto `style`.
///
/// The row-scoped groups apply in typed order, so `ROW TITLE HEIGHT 6 ROW DATA
/// ALIGN MC` writes exactly what it reads. A group with no explicit `ROW` scope
/// reaches all three value sets (the pre-row-style behaviour: one height, one
/// text style and one border set for every row).
pub(crate) fn apply_style_command(
    style: &mut TableStyleValues,
    command: &TableStyleCommand,
) -> CadResult<()> {
    if let Some(description) = &command.description {
        style.description = description.clone();
    }
    if let Some(horizontal) = command.horizontal_margin {
        style.horizontal_margin = horizontal;
    }
    if let Some(vertical) = command.vertical_margin {
        style.vertical_margin = vertical;
    }
    if let Some(suppressed) = command.title_suppressed {
        style.title_suppressed = suppressed;
    }
    if let Some(suppressed) = command.header_suppressed {
        style.header_suppressed = suppressed;
    }
    if let Some(direction) = command.direction {
        style.direction = direction;
    }
    for group in &command.rows {
        apply_row_style_command(style, group)?;
    }
    Ok(())
}
/// Apply one row-scoped `TABLESTYLE` group.
pub(crate) fn apply_row_style_command(
    style: &mut TableStyleValues,
    group: &TableRowStyleCommand,
) -> CadResult<()> {
    let kinds: &[TableRowKind] = group.scope.unwrap_or(TableStyleRowScope::All).kinds();
    // Each targeted row starts from its **current effective** values, so a group
    // that only sets a height keeps that row's text style, alignment and borders.
    let mut rows: Vec<(TableRowKind, TableRowStyle)> = kinds
        .iter()
        .map(|kind| (*kind, style.row_style(*kind)))
        .collect();
    for (kind, row) in &mut rows {
        if let Some(height) = group.text_height {
            if !height.is_finite() || height <= 0.0 {
                return Err(table_refusal(
                    "tablestyle.invalid",
                    format!(
                        "the {} row text height must be finite and positive, got {height}",
                        kind.label()
                    ),
                ));
            }
            row.text_height = height;
        }
        if let Some(name) = &group.text_style_name {
            row.text_style_name = name.clone();
        }
        if let Some(alignment) = group.alignment {
            row.alignment = alignment;
        }
        if let Some(choice) = group.text_color {
            row.text_color = resolve_color_choice(choice)?;
        }
        if let Some(choice) = group.fill_color {
            row.fill_color = resolve_color_choice(choice)?;
        }
        if let Some(format) = &group.format {
            format.resolve_kinds().map_err(|error| {
                table_refusal(
                    "tablestyle.invalid",
                    format!(
                        "the {} row format `{}`/`{}` is not a valid data-type/unit pair: {}",
                        kind.label(),
                        format.data_type,
                        format.unit_type,
                        error.detail
                    ),
                )
            })?;
            row.format = format.clone();
        }
        if group.border_color.is_some() || group.border_lineweight.is_some() {
            let color = match group.border_color {
                Some(choice) => Some(resolve_color_choice(choice)?),
                None => None,
            };
            let lineweight = match group.border_lineweight {
                Some(choice) => Some(resolve_lineweight_choice(choice)?),
                None => None,
            };
            for edge in [
                &mut row.borders.top,
                &mut row.borders.right,
                &mut row.borders.bottom,
                &mut row.borders.left,
            ] {
                if let Some(color) = color {
                    edge.color = color;
                }
                if let Some(lineweight) = lineweight {
                    edge.lineweight_hundredths = lineweight;
                }
            }
        }
        for (edge, visible, spacing) in &group.borders {
            let spacing = *spacing;
            if let Some(bad) = spacing.filter(|value| !value.is_finite() || *value < 0.0) {
                return Err(table_refusal(
                    "tablestyle.invalid",
                    format!("the double-line spacing must be finite and non-negative, got {bad}"),
                ));
            }
            // A visibility/spacing assignment keeps the edge's stored colour and
            // lineweight: the geometry command does not clear an appearance.
            // `ON`/`OFF` (and `DOUBLE` without an explicit spacing) keep the
            // edge's own double-line spacing; only `SINGLE` clears it, and each
            // edge of `ALL` keeps its own colour, lineweight and spacing rather
            // than copying the top edge.
            let with_state = |template: &cad_domain::TableBorder| cad_domain::TableBorder {
                visible: *visible,
                double_spacing: spacing.unwrap_or(template.double_spacing),
                color: template.color,
                lineweight_hundredths: template.lineweight_hundredths,
                linetype: template.linetype.clone(),
            };
            match edge {
                TableStyleEdge::Top => row.borders.top = with_state(&row.borders.top),
                TableStyleEdge::Right => row.borders.right = with_state(&row.borders.right),
                TableStyleEdge::Bottom => row.borders.bottom = with_state(&row.borders.bottom),
                TableStyleEdge::Left => row.borders.left = with_state(&row.borders.left),
                TableStyleEdge::All => {
                    let top = with_state(&row.borders.top);
                    let right = with_state(&row.borders.right);
                    let bottom = with_state(&row.borders.bottom);
                    let left = with_state(&row.borders.left);
                    row.borders = cad_domain::TableCellBorders {
                        top,
                        right,
                        bottom,
                        left,
                    };
                }
            }
        }
    }
    for (kind, row) in rows {
        style.set_row_style(kind, row);
    }
    Ok(())
}
/// The drawing's STYLE-table lookup for a cell text-style name.
///
/// The domain cannot resolve a name (it has no database), so the command supplies
/// the id and the first font resource key — exactly what the importer stamped for
/// the same name. An unknown name resolves to [`StyleId(0)`] with no font, which
/// is the value the importer stores for an unresolved name.
pub(crate) fn resolve_text_style(
    app: &Application,
    document: DocumentId,
    name: &str,
) -> (StyleId, Option<String>) {
    let Some(document) = app.workspace.documents.get(&document) else {
        return (StyleId(0), None);
    };
    match document.drawing.style_by_name(name) {
        Some(style) => (style.id, style.resource_keys.first().cloned()),
        None => (StyleId(0), None),
    }
}
/// How many covered cells of the range anchor `(row, column)` still store text.
pub(crate) fn covered_text_count(
    table: &TableGeometry,
    row: usize,
    column: usize,
    height: u32,
    width: u32,
) -> usize {
    let mut count = 0;
    for dr in 0..height as usize {
        for dc in 0..width as usize {
            if dr == 0 && dc == 0 {
                continue;
            }
            if table
                .cell(row + dr, column + dc)
                .is_some_and(|cell| !cell.text.is_empty())
            {
                count += 1;
            }
        }
    }
    count
}
/// How many cells changed by a style assignment (the inheriting ones).
pub(crate) fn re_resolved_cells(before: &TableGeometry, after: &TableGeometry) -> usize {
    let mut changed = 0;
    for (row_index, row) in before.rows().iter().enumerate() {
        for (column_index, cell) in row.cells.iter().enumerate() {
            if after.cell(row_index, column_index).is_some_and(|updated| {
                updated.text_height != cell.text_height
                    || updated.style_name != cell.style_name
                    || updated.borders != cell.borders
                    || updated.alignment != cell.alignment
                    || updated.text_color != cell.text_color
                    || updated.fill_color != cell.fill_color
                    || updated.format != cell.format
            }) {
                changed += 1;
            }
        }
    }
    changed
}
/// One 1-based payload address resolved against the selected table.
pub(crate) fn resolve_cell(
    address: TableCellAddress,
    selection: &TableSelection,
    prefix: &str,
) -> CadResult<(usize, usize)> {
    let Some((row, column)) = address.zero_based() else {
        return Err(table_refusal(
            format!("{prefix}.out_of_range"),
            format!(
                "cell ({}, {}) is outside the 1-based address space of table {}",
                address.row, address.col, selection.before.id.0
            ),
        ));
    };
    if selection.table.cell(row, column).is_none() {
        return Err(table_refusal(
            format!("{prefix}.out_of_range"),
            format!(
                "cell ({}, {}) is outside table {}'s {} rows x {} columns (row and column are \
                 1-based)",
                address.row,
                address.col,
                selection.before.id.0,
                selection.table.rows().len(),
                selection.table.columns().len()
            ),
        ));
    }
    Ok((row, column))
}
pub(crate) fn payload_name(payload: &TablePayload) -> &'static str {
    match payload {
        TablePayload::Merge { .. } => "MERGE",
        TablePayload::Unmerge { .. } => "UNMERGE",
        TablePayload::Format { .. } => "FORMAT",
        TablePayload::Lock { .. } => "LOCK/UNLOCK",
        TablePayload::MatchCell { .. } => "MATCHCELL",
        TablePayload::Style(_) => "STYLE",
        TablePayload::Grid(operation) => operation.label(),
    }
}
pub(crate) fn address_label(address: TableCellAddress) -> String {
    format!("({}, {})", address.row, address.col)
}
/// The detail text of a domain refusal for a diagnostic.
pub(crate) fn cad_error_detail(error: &CadError) -> String {
    match error {
        CadError::InvalidInput(detail)
        | CadError::Unsupported(detail)
        | CadError::Invariant(detail)
        | CadError::ResourceMissing(detail)
        | CadError::CorruptData(detail)
        | CadError::GpuFailure(detail) => detail.clone(),
        CadError::NotImplemented(feature) => format!("not implemented: {feature}"),
        other => format!("{other:?}"),
    }
}
