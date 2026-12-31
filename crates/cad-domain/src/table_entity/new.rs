#![allow(unused_imports, unused_macros)]
use super::*;

impl TableGeometry {
    /// Build a table on the creation path, rejecting a definition whose display
    /// cannot be derived.
    ///
    /// The frame directions are stored normalised. The import path uses
    /// [`Self::from_import`] instead, which keeps the importer's honest
    /// degradation and never rejects. `new` refuses only **structural** defects:
    /// a non-finite or degenerate frame, no column or row, a non-finite or
    /// negative column width/row height, a total extent that is not positive, a
    /// merge span outside the grid or overlapping another merge, a non-finite or
    /// non-positive cell text height, and an empty derived display.
    pub fn new(parts: TableParts) -> CadResult<Self> {
        validate_parts(&parts)?;
        let geometry = Self::from_import(parts);
        if geometry.display.geometry().is_empty() {
            return Err(CadError::InvalidInput(
                "table.structure: the definition yields an empty display".into(),
            ));
        }
        Ok(geometry)
    }

    /// Build a table from imported data, degrading honestly and never rejecting.
    ///
    /// The frame directions are stored normalised, and any merge span is clamped
    /// to the remaining grid so malformed source spans cannot allocate or
    /// iterate over billions of covered cells. The returned geometry carries
    /// exactly the display the pre-table-entity importer produced.
    ///
    /// The importer owns the degradation reasons because only it knows whether
    /// any cell/row/table style supplied the resolved borders.
    pub fn from_import(parts: TableParts) -> Self {
        let style = TableStyleValues::named(&parts.style_name);
        Self::from_import_with_style(parts, style)
    }

    /// Build a table from imported data with the source's resolved table style.
    ///
    /// The style name is taken from `style.name`, not from
    /// [`TableParts::style_name`] — the snapshot is the authority once the
    /// importer resolved the `TABLESTYLE` object. The cells keep their resolved
    /// values, so a cell that took its borders/height/style from that object
    /// still equals it and therefore still counts as inheriting.
    pub fn from_import_with_style(parts: TableParts, style: TableStyleValues) -> Self {
        let mut geometry = TableGeometry {
            frame: normalize_frame(parts.frame),
            columns: parts.columns,
            rows: parts.rows,
            style,
            margins: CellMarginTable::new(),
            name: parts.name,
            description: parts.description,
            display: display::TableDisplay::default(),
        };
        geometry.clamp_merge_spans();
        geometry.rebuild_display();
        geometry
    }

    /// Clamp every stored merge span to the remaining grid.
    ///
    /// A source can carry `merge_width`/`merge_height` values near `i32::MAX`;
    /// iterating those literally would hang the import. A span is clipped to the
    /// columns/rows that remain from the anchor, and never below one.
    fn clamp_merge_spans(&mut self) {
        let row_count = self.rows.len();
        let column_count = self.columns.len();
        for (row_index, row) in self.rows.iter_mut().enumerate() {
            for (column_index, cell) in row.cells.iter_mut().enumerate() {
                let max_width = column_count.saturating_sub(column_index).max(1) as u32;
                let max_height = row_count.saturating_sub(row_index).max(1) as u32;
                cell.merge_width = cell.merge_width.clamp(1, max_width);
                cell.merge_height = cell.merge_height.clamp(1, max_height);
            }
        }
    }

    /// Transform by a **positive-determinant similarity** (translation +
    /// rotation + uniform scale) and rebuild the display.
    ///
    /// `origin` moves as a point, `horizontal`/`normal` map through the linear
    /// part and stay normalised, and every stored length (column width, row
    /// height, cell text height, double-border spacing) scales by the uniform
    /// factor. A non-uniform scale/shear or a mirror cannot be represented by
    /// this grid + flat-text arrangement and is refused for the whole entity
    /// with a named `Unsupported`, never silently dropped. A transform that tilts
    /// the plane normal away from +Z is refused for the same reason: a cell text
    /// child can rotate in world XY but cannot represent a tilted plane.
    pub fn transformed(&self, transform: &Transform3) -> CadResult<Self> {
        if !transform.is_uniform_scale(SIMILARITY_TOLERANCE) {
            return Err(CadError::Unsupported(
                "table transform requires a rotation + uniform scale; a non-uniform scale or \
                 shear cannot be represented exactly by the table grid"
                    .into(),
            ));
        }
        if transform.determinant() < 0.0 {
            return Err(CadError::Unsupported(
                "table transform would mirror it; a reflected table is not represented by this \
                 build and is refused rather than dropped"
                    .into(),
            ));
        }
        let s = uniform_scale(transform);
        if !s.is_finite() || s <= 0.0 {
            return Err(CadError::InvalidInput(
                "table transform has a non-finite or non-positive uniform scale".into(),
            ));
        }
        let horizontal = normalize(transform.apply_vector(self.frame.horizontal));
        let normal = normalize(transform.apply_vector(self.frame.normal));
        if length(horizontal) < 1e-9 || length(normal) < 1e-9 {
            return Err(CadError::InvalidInput(
                "table transform collapses the plane frame".into(),
            ));
        }
        // Cell text is a flat `Text` child: it can carry a rotation in the world
        // XY plane but not a tilted plane. A transform that tilts the normal away
        // from +Z is refused for the whole entity instead of silently drawing
        // text in the wrong orientation (the import path reports the same limit
        // when a source table already has a non-+Z normal).
        if (normal.z - 1.0).abs() > SIMILARITY_TOLERANCE {
            return Err(CadError::Unsupported(
                "table transform tilts the plane away from +Z; cell text cannot represent a \
                 tilted plane and the entity is refused rather than drawn with unrotated text"
                    .into(),
            ));
        }
        let frame = TableFrame {
            origin: transform.apply_point(self.frame.origin),
            horizontal,
            normal,
        };
        let columns = self
            .columns
            .iter()
            .map(|column| TableColumnGeometry {
                width: column.width * s,
                name: column.name.clone(),
            })
            .collect();
        let rows = self
            .rows
            .iter()
            .map(|row| TableRowGeometry {
                height: row.height * s,
                cells: row
                    .cells
                    .iter()
                    .map(|cell| TableCellGeometry {
                        text: cell.text.clone(),
                        text_height: cell.text_height * s,
                        style_name: cell.style_name.clone(),
                        style: cell.style,
                        font: cell.font.clone(),
                        // An alignment and a frame-relative rotation are both
                        // invariant under a rotation + uniform scale.
                        alignment: cell.alignment,
                        rotation: cell.rotation,
                        merge_width: cell.merge_width,
                        merge_height: cell.merge_height,
                        borders: TableCellBorders {
                            top: scale_border(&cell.borders.top, s),
                            right: scale_border(&cell.borders.right, s),
                            bottom: scale_border(&cell.borders.bottom, s),
                            left: scale_border(&cell.borders.left, s),
                        },
                        // Colours are invariant under a similarity.
                        text_color: cell.text_color,
                        fill_color: cell.fill_color,
                        // The format triple and the state byte are not geometric.
                        format: cell.format.clone(),
                        state: cell.state,
                    })
                    .collect(),
            })
            .collect();
        let mut geometry = TableGeometry {
            frame,
            columns,
            rows,
            style: self.style.scaled(s),
            margins: self
                .margins
                .iter()
                .map(|(address, margins)| (*address, margins.scaled(s)))
                .collect(),
            name: self.name.clone(),
            description: self.description.clone(),
            display: display::TableDisplay::default(),
        };
        geometry.rebuild_display();
        Ok(geometry)
    }

    /// Replace one cell's text and rebuild the derived display.
    ///
    /// Refuses a row/column outside the grid (`table.cell_out_of_range`). Empty
    /// text is legal: the cell then draws no `Text`.
    pub fn with_cell_text(&self, row: usize, column: usize, text: &str) -> CadResult<Self> {
        self.with_cell_texts(vec![(row, column, text.to_string())])
    }

    /// Replace several cells' texts and rebuild the derived display **once**.
    ///
    /// The importer's FIND path uses this so replacing the same needle in N
    /// cells is one rebuild and one undo step, not N rebuilds. Every
    /// `(row, column)` must be inside the grid (`table.cell_out_of_range`);
    /// on a refusal the receiver is unchanged.
    pub fn with_cell_texts(&self, changes: Vec<(usize, usize, String)>) -> CadResult<Self> {
        let mut geometry = self.clone();
        for (row, column, text) in changes {
            let row_count = geometry.rows.len();
            let row_geometry = geometry.rows.get_mut(row).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "table.cell_out_of_range: row {row} is outside the table's {row_count} rows"
                ))
            })?;
            let cell_count = row_geometry.cells.len();
            let cell = row_geometry.cells.get_mut(column).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "table.cell_out_of_range: column {column} is outside row {row}'s {cell_count} cells"
                ))
            })?;
            if cell.state.blocks_content_edit() {
                return Err(CadError::InvalidInput(format!(
                    "table.cell_content_locked: cell ({row}, {column}) has a locked or read-only \
                     content state ({})",
                    cell.state.label()
                )));
            }
            cell.text = text;
        }
        geometry.rebuild_display();
        Ok(geometry)
    }

    pub fn frame(&self) -> TableFrame {
        self.frame
    }

    pub fn columns(&self) -> &[TableColumnGeometry] {
        &self.columns
    }

    pub fn rows(&self) -> &[TableRowGeometry] {
        &self.rows
    }

    pub fn cell(&self, row: usize, column: usize) -> Option<&TableCellGeometry> {
        self.rows.get(row).and_then(|row| row.cells.get(column))
    }

    /// One cell's `GRIDFORMAT` margin override (DXF `CELLMARGIN`), or
    /// [`TableCellMargins::INHERIT`] when the cell sets none.
    ///
    /// `None` for an address outside the grid, so a caller can tell "no
    /// override" from "no such cell".
    pub fn cell_margins(&self, row: usize, column: usize) -> Option<TableCellMargins> {
        self.cell(row, column)?;
        Some(
            self.margins
                .get(&(row, column))
                .copied()
                .unwrap_or(TableCellMargins::INHERIT),
        )
    }

    /// Every cell that stores a margin override, in row-major order.
    ///
    /// The exporter writes exactly these cells' `CELLMARGIN` blocks, so the file
    /// carries no block for a cell that inherits — that is what keeps an
    /// unset-margin table's file byte-identical to the pre-margin export.
    pub fn margin_overrides(
        &self,
    ) -> impl Iterator<Item = ((usize, usize), TableCellMargins)> + '_ {
        self.margins
            .iter()
            .map(|(address, margins)| (*address, *margins))
    }

    /// The style snapshot the cells inherit from (`TABLESTYLE`).
    pub fn style(&self) -> &TableStyleValues {
        &self.style
    }

    /// The table style name (the `TABLESTYLE` object's name).
    pub fn style_name(&self) -> &str {
        &self.style.name
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    /// Every non-empty cell text, in row-major order.
    ///
    /// Covers both merged anchors and covered cells: the stored content is what
    /// FIND and the properties panel report, never a display-derived subset.
    pub fn texts(&self) -> Vec<String> {
        self.rows
            .iter()
            .flat_map(|row| row.cells.iter())
            .filter(|cell| !cell.text.is_empty())
            .map(|cell| cell.text.clone())
            .collect()
    }

    /// The derived display: grid lines, background fills and cell text.
    ///
    /// The appearance each primitive carries is a **parallel** list
    /// ([`Self::display_appearances`]); `display()` alone is the geometry
    /// projection every non-rendering consumer (bounds, picking, export) uses.
    pub fn display(&self) -> &[SemanticGeometry] {
        self.display.geometry()
    }

    /// The appearance of every primitive of [`Self::display`], in the same
    /// order (always the same length).
    ///
    /// [`TableDisplayAppearance::NONE`] means "no per-primitive override": the
    /// primitive is drawn in the entity's resolved colour/lineweight, so a table
    /// that never sets a colour derives the pre-appearance draw exactly.
    pub fn display_appearances(&self) -> &[TableDisplayAppearance] {
        self.display.appearance()
    }

    /// Rebuild the derived display after a definition edit.
    ///
    /// Private to the crate's table modules: the public writers call it
    /// themselves, so no caller can leave a display that disagrees with the
    /// definition.
    pub(crate) fn rebuild_display(&mut self) {
        self.display = display::build(
            &self.frame,
            &self.columns,
            &self.rows,
            &self.margins,
            &self.style,
        );
    }
}

// ---------------------------------------------------------------------------
// Helpers.
// ---------------------------------------------------------------------------
pub(crate) fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}
/// Store the frame with unit horizontal/normal directions.
pub(crate) fn normalize_frame(frame: TableFrame) -> TableFrame {
    TableFrame {
        origin: frame.origin,
        horizontal: if length(frame.horizontal) >= 1e-9 {
            normalize(frame.horizontal)
        } else {
            frame.horizontal
        },
        normal: if length(frame.normal) >= 1e-9 {
            normalize(frame.normal)
        } else {
            frame.normal
        },
    }
}
/// Scale a border's geometric part by the entity transform. The colour and the
/// lineweight are **not** geometric: a print width and a colour are invariant
/// under a scale, exactly like a DXF border override.
pub(crate) fn scale_border(border: &TableBorder, factor: f64) -> TableBorder {
    TableBorder {
        visible: border.visible,
        double_spacing: border.double_spacing * factor,
        color: border.color,
        lineweight_hundredths: border.lineweight_hundredths,
        linetype: border.linetype.clone(),
    }
}
pub(crate) fn uniform_scale(transform: &Transform3) -> f64 {
    let m = &transform.matrix;
    let sx = (m[0][0] * m[0][0] + m[1][0] * m[1][0] + m[2][0] * m[2][0]).sqrt();
    let sy = (m[0][1] * m[0][1] + m[1][1] * m[1][1] + m[2][1] * m[2][1]).sqrt();
    let sz = (m[0][2] * m[0][2] + m[1][2] * m[1][2] + m[2][2] * m[2][2]).sqrt();
    ((sx + sy + sz) / 3.0).max(1e-12)
}
/// The structural rule one border must satisfy: its double-line spacing is a
/// finite non-negative length and its lineweight fits the DXF group range.
pub(crate) fn validate_border(border: &TableBorder) -> CadResult<()> {
    if !border.double_spacing.is_finite() || border.double_spacing < 0.0 {
        return Err(CadError::InvalidInput(
            "table.structure: border double-line spacing must be finite and non-negative".into(),
        ));
    }
    if border
        .lineweight_hundredths
        .is_some_and(|hundredths| hundredths > MAX_BORDER_LINEWEIGHT_HUNDREDTHS)
    {
        return Err(CadError::InvalidInput(format!(
            "table.structure: border lineweights must be 0..={MAX_BORDER_LINEWEIGHT_HUNDREDTHS} \
             hundredths of a millimetre (the DXF group 275-279 range)"
        )));
    }
    Ok(())
}
