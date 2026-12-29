
impl Application {
    /// `WELDCUTLIST <x> <y>`: one static paper cut-list table.
    pub(crate) fn weld_cut_list(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::PaperTable(PaperTablePayload::WeldCutList(input)) => *input,
            _ => {
                return Err(invalid(
                    "drawing.tables_payload",
                    "WELDCUTLIST takes a PaperTableInput { x, y } payload",
                ))
            }
        };
        let drawing = self.drawing(command.document)?.clone();
        let rows = crate::weldment_cut_rows(&session.weldment_members, &drawing)
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                vec![
                    (index + 1).to_string(),
                    row.section,
                    format!("{:.3}", row.length),
                    row.quantity.to_string(),
                ]
            })
            .collect::<Vec<_>>();
        write_table(
            self,
            session,
            command,
            "WELDCUTLIST",
            WELD_CUTLIST_ORDER,
            &[12.0, 45.0, 25.0, 15.0],
            &["ITEM", "SECTION", "LENGTH", "QTY"],
            &rows,
            input,
            "drawing.tables.no_weldment",
            "the document has no weldment member to list",
            MAX_ROWS,
        )
    }

    /// `SHEETLIST <x> <y>`: one static paper sheet index.
    pub(crate) fn sheet_list(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::PaperTable(PaperTablePayload::SheetList(input)) => *input,
            _ => {
                return Err(invalid(
                    "drawing.tables_payload",
                    "SHEETLIST takes a PaperTableInput { x, y } payload",
                ))
            }
        };
        let drawing = self.drawing(command.document)?.clone();
        let rows = sheet_list_rows(&drawing)
            .into_iter()
            .map(|row| row.to_vec())
            .collect::<Vec<_>>();
        write_table(
            self,
            session,
            command,
            "SHEETLIST",
            SHEET_LIST_ORDER,
            &[15.0, 60.0, 20.0, 15.0],
            &["SHEET", "NAME", "ENTITIES", "FORMAT"],
            &rows,
            input,
            "drawing.tables.no_sheets",
            "the document has no paper layout to list",
            MAX_ROWS,
        )
    }

    /// `MATLIST <x> <y>`: one static paper material list.
    ///
    /// Columns are `MATERIAL`, `COLOR`, `TRANSPARENCY` and `TEXTURE`. The
    /// `TEXTURE` cell is the material's document texture key, or one empty TEXT
    /// cell when the row has no texture. The `TEXTURE` column width is derived
    /// from the longest key so the whole key stays inside the table border.
    pub(crate) fn material_list(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::PaperTable(PaperTablePayload::MatList(input)) => *input,
            _ => {
                return Err(invalid(
                    "drawing.tables_payload",
                    "MATLIST takes a PaperTableInput { x, y } payload",
                ))
            }
        };
        let drawing = self.drawing(command.document)?.clone();
        let materials = drawing.materials();
        let rows = material_list_rows(&drawing)
            .into_iter()
            .map(|row| row.to_vec())
            .collect::<Vec<_>>();
        let texture_width = material_texture_column_width(
            materials
                .iter()
                .filter_map(|material| material.texture.as_deref())
                .map(cell_text_width),
        );
        write_table(
            self,
            session,
            command,
            "MATLIST",
            MAT_LIST_ORDER,
            &[
                MATERIAL_WIDTHS[0],
                MATERIAL_WIDTHS[1],
                MATERIAL_WIDTHS[2],
                texture_width,
            ],
            MATERIAL_HEADERS,
            &rows,
            input,
            "drawing.tables.no_materials",
            "the document has no material row to list",
            MAX_ROWS,
        )
    }

    /// `BIMTABLE <x> <y>`: one static paper BIM component schedule.
    ///
    /// The rows are the full `cad_bim_query` projection over this document
    /// ([`cad_query::bim::BimIndex::rows`] with the empty filter), so the table
    /// lists every BIM component and is never cut off at a page limit. The
    /// query is read-only: the BIM rows and definitions stay byte-for-byte
    /// untouched, and only ordinary paper LINE/TEXT cells are written on the
    /// active sheet.
    pub(crate) fn bim_table(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::PaperTable(PaperTablePayload::BimTable(input)) => *input,
            _ => {
                return Err(invalid(
                    "drawing.tables_payload",
                    "BIMTABLE takes a PaperTableInput { x, y } payload",
                ))
            }
        };
        let drawing = self.drawing(command.document)?.clone();
        let rows = cad_query::bim::BimIndex::build(&drawing)
            .rows(&cad_query::bim::BimFilter::new())?
            .into_iter()
            .map(|row| {
                vec![
                    row.category.unwrap_or_default(),
                    row.name.unwrap_or_default(),
                    row.level_name.unwrap_or_default(),
                    row.type_name.unwrap_or_default(),
                    row.material_name.unwrap_or_default(),
                ]
            })
            .collect::<Vec<_>>();
        write_table(
            self,
            session,
            command,
            "BIMTABLE",
            BIM_TABLE_ORDER,
            &[30.0, 80.0, 40.0, 80.0, 40.0],
            &["CATEGORY", "NAME", "LEVEL", "TYPE", "MATERIAL"],
            &rows,
            input,
            "drawing.tables.no_bim",
            "the document has no BIM component to list",
            MAX_ROWS,
        )
    }

    /// `REVISIONTABLE <x> <y>`: one static paper revision table.
    ///
    /// The table is a snapshot of the document's revision rows (label +
    /// description, plus the `DATE`/`APPROVED` columns when any row carries a
    /// non-empty detail) and is never updated by a later `REVISION` edit,
    /// exactly like the other static paper tables. A missing date/approver is
    /// written as an empty TEXT cell. A re-run replaces only this command's own
    /// `REVISION_TABLE_ORDER` band on the active sheet.
    pub(crate) fn revision_table(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::PaperTable(PaperTablePayload::RevisionTable(input)) => *input,
            _ => {
                return Err(invalid(
                    "drawing.tables_payload",
                    "REVISIONTABLE takes a PaperTableInput { x, y } payload",
                ))
            }
        };
        let (headers, rows) = revision_table_rows(&session.revisions);
        let has_details = headers.len() == REVISION_DETAIL_HEADERS.len();
        let widths: Vec<f64> = if has_details {
            let date_width = revision_detail_column_width(
                "DATE",
                session
                    .revisions
                    .iter()
                    .map(|row| cell_text_width(&row.date)),
            );
            let approved_width = revision_detail_column_width(
                "APPROVED",
                session
                    .revisions
                    .iter()
                    .map(|row| cell_text_width(&row.approved)),
            );
            vec![
                REVISION_DETAIL_WIDTHS[0],
                REVISION_DETAIL_WIDTHS[1],
                date_width,
                approved_width,
            ]
        } else {
            REVISION_WIDTHS.to_vec()
        };
        write_table(
            self,
            session,
            command,
            "REVISIONTABLE",
            REVISION_TABLE_ORDER,
            &widths,
            headers,
            &rows,
            input,
            "drawing.revisions_empty",
            "the document has no revision row to list",
            crate::REVISION_ROW_CAP,
        )
    }
}
