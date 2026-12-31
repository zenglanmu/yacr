impl TableGeometry {
    /// Replace the table's style snapshot and re-resolve every cell that still
    /// inherited from the old one.
    ///
    /// `resolve` maps a text style **name** to the drawing's `(StyleId, font)`
    /// pair; it is supplied by the command layer, which is the only layer that
    /// owns the drawing's STYLE table (the domain has no database). An empty name
    /// resolves to [`StyleId(0)`](StyleId) with no font, which is exactly what
    /// the importer stores for a cell whose style name is not in the table.
    ///
    /// A cell is "inheriting" when its borders (visibility, spacing, colour and
    /// lineweight), text height, text style name, alignment, text colour and
    /// background fill still equal **its row's** old values (value-identity, see
    /// [`TableStyleValues`]). Such a cell takes the new value for each of those
    /// fields, so an explicit override on the cell survives the style edit. The
    /// row's value set is classified by the style itself, so a `TITLE OFF` that
    /// removes the title row moves the old title row into the header/data set it
    /// now belongs to.
    pub fn with_style_resolved(
        &self,
        style: TableStyleValues,
        resolve: impl Fn(&str) -> (StyleId, Option<String>),
    ) -> CadResult<Self> {
        style.validate()?;
        let old = self.style().clone();
        let row_count = self.rows().len();
        let mut geometry = self.clone();
        for (row_index, row) in geometry.rows.iter_mut().enumerate() {
            let old_row = old.row_style(old.row_kind(row_index, row_count));
            let new_row = style.row_style(style.row_kind(row_index, row_count));
            for cell in &mut row.cells {
                let inherited = old.supplies_row(cell, &old_row);
                if inherited.borders {
                    cell.borders = new_row.borders.clone();
                }
                if inherited.text_height {
                    cell.text_height = new_row.text_height;
                }
                if inherited.alignment {
                    cell.alignment = new_row.alignment;
                }
                if inherited.text_color {
                    cell.text_color = new_row.text_color;
                }
                if inherited.fill_color {
                    cell.fill_color = new_row.fill_color;
                }
                if inherited.format {
                    cell.format = new_row.format.clone();
                }
                if inherited.text_style {
                    cell.style_name = new_row.text_style_name.clone();
                    let (id, font) = if new_row.text_style_name.is_empty() {
                        (StyleId(0), None)
                    } else {
                        resolve(&new_row.text_style_name)
                    };
                    cell.style = id;
                    cell.font = font;
                }
            }
        }
        geometry.style = style;
        geometry.rebuild_display();
        Ok(geometry)
    }

    /// Rename the style without touching any cell (`TABLE` creation keeps the
    /// `Standard` cells; the cells keep inheriting the new name's defaults).
    pub fn with_style_name(&self, name: &str) -> CadResult<Self> {
        let mut style: TableStyleValues = self.style().clone();
        style.name = name.trim().to_string();
        self.with_style_resolved(style, |_| (StyleId(0), None))
    }
}
