
impl Application {
    /// `BOMINSERT <part> [<qty>]`: append one row with the next free item.
    ///
    /// The part is one token (the typed line quotes it when it contains
    /// spaces), non-empty, at most 128 bytes and free of control characters; the
    /// quantity defaults to 1. The new item is `max(existing) + 1`. Everything is
    /// re-validated by [`crate::DrawingBomTable::validate`] through
    /// [`rebuild_table`], so the cap, item uniqueness and part/quantity budgets
    /// keep their existing `drawing.bom_*` refusals. As with the other row
    /// editors, only the paper geometry is an undo patch: the session row is not
    /// reverted by undo.
    pub(crate) fn bom_insert(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BomInsert(input) => input,
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMINSERT takes a BomInsert { part, quantity } payload",
                ))
            }
        };
        let part = input.part.trim();
        if part.is_empty() || part.len() > 128 || part.chars().any(char::is_control) {
            return Err(invalid(
                "drawing.bom_part",
                "PART needs a non-empty name of at most 128 bytes of printable text",
            ));
        }
        let mut table = editable_table(session, "BOMINSERT")?;
        let item = next_item(&table)?;
        table.rows.push(crate::BomRow {
            item,
            part: part.to_string(),
            quantity: input.quantity,
            values: Default::default(),
        });
        rebuild_table(self, session, command, table, "BOMINSERT")
    }

    /// `BOMCOPY <item> [<qty>]`: duplicate one existing row as a new item.
    ///
    /// The copy keeps the source part, quantity and extra-column values; an
    /// explicit quantity overrides the copy, and the new item is
    /// `max(existing) + 1`. An unknown item is `drawing.bom_item`. Only the paper
    /// geometry is an undo patch; the session row is not reverted by undo.
    pub(crate) fn bom_copy(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BomCopy(input) => input,
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMCOPY takes a BomCopy { item, quantity } payload",
                ))
            }
        };
        let mut table = editable_table(session, "BOMCOPY")?;
        let mut copy = table
            .rows
            .iter()
            .find(|row| row.item == input.item)
            .cloned()
            .ok_or_else(|| {
                invalid(
                    "drawing.bom_item",
                    format!("item {} is not in this BOM", input.item),
                )
            })?;
        copy.item = next_item(&table)?;
        if let Some(quantity) = input.quantity {
            copy.quantity = quantity;
        }
        table.rows.push(copy);
        rebuild_table(self, session, command, table, "BOMCOPY")
    }

    /// `BOMMOVEUP` / `BOMMOVEDOWN`: swap one row with its adjacent row and
    /// renumber in row order.
    ///
    /// An unknown item is `drawing.bom_item`. Moving the first row up or the last
    /// row down reports `unchanged` with no revision bump and no undo entry.
    /// Only the paper geometry is an undo patch; the session row is not reverted
    /// by undo.
    pub(crate) fn bom_move(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        up: bool,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BomMove(input) => input,
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMMOVEUP/BOMMOVEDOWN take a BomMove { item } payload",
                ))
            }
        };
        let label = if up { "BOMMOVEUP" } else { "BOMMOVEDOWN" };
        let mut table = editable_table(session, label)?;
        let Some(index) = table.rows.iter().position(|row| row.item == input.item) else {
            return Err(invalid(
                "drawing.bom_item",
                format!("item {} is not in this BOM", input.item),
            ));
        };
        if up && index == 0 {
            return Ok(unchanged_outcome(
                label,
                format!("{label}: item {} is already first", input.item),
            ));
        }
        if !up && index + 1 == table.rows.len() {
            return Ok(unchanged_outcome(
                label,
                format!("{label}: item {} is already last", input.item),
            ));
        }
        if up {
            table.rows.swap(index, index - 1);
        } else {
            table.rows.swap(index, index + 1);
        }
        table.renumber();
        rebuild_table(self, session, command, table, label)
    }

    /// `BOMSORT PART|QTY`: stable reorder of the active sheet's BOM rows.
    ///
    /// `PART` is case-insensitive ascending and `QTY` descending; equal keys keep
    /// their original row order (the original index is the explicit tiebreak).
    /// The items are renumbered in the resulting order. An already ordered table
    /// reports `unchanged` with no revision bump and no undo entry. Only the
    /// paper geometry is an undo patch; the session row is not reverted by undo.
    pub(crate) fn bom_sort(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BomSort(input) => *input,
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMSORT takes a BomSort { field } payload",
                ))
            }
        };
        let (field_name, label) = match input.field {
            crate::BomSortField::Part => ("PART", "BOMSORT PART"),
            crate::BomSortField::Quantity => ("QTY", "BOMSORT QTY"),
        };
        let mut table = editable_table(session, label)?;
        let before: Vec<u32> = table.rows.iter().map(|row| row.item).collect();
        let mut rows: Vec<(usize, crate::BomRow)> = std::mem::take(&mut table.rows)
            .into_iter()
            .enumerate()
            .collect();
        rows.sort_by(|(left_index, left), (right_index, right)| {
            let order = match input.field {
                crate::BomSortField::Part => {
                    left.part.to_lowercase().cmp(&right.part.to_lowercase())
                }
                crate::BomSortField::Quantity => right.quantity.cmp(&left.quantity),
            };
            order.then_with(|| left_index.cmp(right_index))
        });
        table.rows = rows.into_iter().map(|(_, row)| row).collect();
        let after: Vec<u32> = table.rows.iter().map(|row| row.item).collect();
        if before == after {
            return Ok(unchanged_outcome(
                "BOMSORT",
                format!("BOMSORT {field_name}: rows are already in order"),
            ));
        }
        table.renumber();
        rebuild_table(self, session, command, table, label)
    }
}

impl Application {
    /// `BOMTEMPLATE HEADER|WIDTH|HEIGHT|RESET`: reformat the inserted table.
    pub(crate) fn bom_template(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BomTemplate(input) => input,
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMTEMPLATE takes a BomTemplate { field, slot, value } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "BOMTEMPLATE reformats the active paper sheet's BOM",
            ));
        };
        let mut table = session
            .drawing_bom
            .iter()
            .find(|table| table.sheet == layout)
            .cloned()
            .ok_or_else(|| {
                invalid(
                    "drawing.bom_missing",
                    "this sheet has no editable BOM; run DRAWBOM first",
                )
            })?;
        let mut template = table.template.clone();
        let field = input.field.to_ascii_uppercase();
        match field.as_str() {
            "RESET" => template = crate::BomTemplate::default(),
            "HEIGHT" => {
                let height = input.value.trim().parse::<f64>().map_err(|_| {
                    invalid(
                        "drawing.bom_text_height",
                        "HEIGHT needs a finite millimetre value",
                    )
                })?;
                if !height.is_finite() {
                    return Err(invalid(
                        "drawing.bom_text_height",
                        "HEIGHT needs a finite millimetre value",
                    ));
                }
                template.text_height = height;
            }
            "HEADER" | "WIDTH" => {
                let slot = input
                    .slot
                    .as_deref()
                    .map(str::to_ascii_uppercase)
                    .ok_or_else(|| {
                        invalid(
                            "drawing.bom_slot",
                            format!("{field} needs a column slot, got {:?}", input.slot),
                        )
                    })?;
                let extra = session.bom_columns.iter().any(|column| column.key == slot);
                let builtin = crate::DrawingBomTable::slot_index(&slot);
                if field == "HEADER" {
                    let Some(index) = builtin else {
                        return Err(invalid(
                            "drawing.bom_slot",
                            format!(
                                "HEADER edits the built-in ITEM/PART/QTY labels; extra column {} \
                                 keeps the header from BOMCOLUMN",
                                input.slot.as_deref().unwrap_or_default()
                            ),
                        ));
                    };
                    template.headers[index] = input.value.trim().to_string();
                } else {
                    let width = input.value.trim().parse::<f64>().map_err(|_| {
                        invalid("drawing.bom_width", "WIDTH needs a finite millimetre value")
                    })?;
                    if !width.is_finite() {
                        return Err(invalid(
                            "drawing.bom_width",
                            "WIDTH needs a finite millimetre value",
                        ));
                    }
                    match builtin {
                        Some(index) => template.widths[index] = width,
                        None if extra => {
                            template.extra_widths.insert(slot, width);
                        }
                        None => {
                            return Err(invalid(
                                "drawing.bom_slot",
                                format!(
                                    "WIDTH needs ITEM, PART, QTY or a defined extra column; \
                                     got {:?}",
                                    input.slot
                                ),
                            ))
                        }
                    }
                }
            }
            other => {
                return Err(invalid(
                    "drawing.bom_template_field",
                    format!(
                    "unknown BOMTEMPLATE field {other:?} (expected HEADER, WIDTH, HEIGHT or RESET)"
                ),
                ))
            }
        }
        table = table
            .with_template(template)
            .map_err(CadError::Unsupported)?;
        let label = format!("BOMTEMPLATE {field}");
        rebuild_table(self, session, command, table, &label)
    }
}
