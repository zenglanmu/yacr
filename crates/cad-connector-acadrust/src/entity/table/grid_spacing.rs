#![allow(unused_imports, unused_macros)]
use super::*;
use std::collections::HashMap;

/// The four edges' double-line spacing from a `GRIDFORMAT` cell style, in
/// `[top, right, bottom, left]` order, or `None` when no edge carries one.
///
/// Only an edge the style marks as applied has a `GRIDFORMAT` block; a spacing
/// above zero is the DXF `Double` border type, and a `Double` type with no
/// spacing draws a single line, so a zero spacing stores nothing.
pub(crate) fn grid_spacing(style: &acadrust::entities::CellStyle) -> Option<[f64; 4]> {
    use acadrust::entities::CellEdgeFlags;
    let spacing = |border: &acadrust::entities::CellBorder, flag: CellEdgeFlags| {
        (style.applied_border_edges.contains(flag)
            && border.double_spacing.is_finite()
            && border.double_spacing > 0.0)
            .then_some(border.double_spacing)
    };
    let edges = [
        spacing(&style.top_border, CellEdgeFlags::TOP),
        spacing(&style.right_border, CellEdgeFlags::RIGHT),
        spacing(&style.bottom_border, CellEdgeFlags::BOTTOM),
        spacing(&style.left_border, CellEdgeFlags::LEFT),
    ];
    if edges.iter().all(Option::is_none) {
        return None;
    }
    Some(edges.map(|value| value.unwrap_or(0.0)))
}
/// One cell's `CELLMARGIN` override, and whether a stored value had to be
/// dropped.
///
/// Only a margin the style's `margin_override_flags` marks as overridden is
/// stored (the block carries a value for all four edges, including the ones the
/// source never set). A negative or non-finite value cannot be drawn, so it is
/// dropped and reported rather than clamped.
pub(crate) fn cell_margins_from_style(
    style: &acadrust::entities::CellStyle,
) -> (Option<TableCellMargins>, bool) {
    use acadrust::entities::CellStylePropertyFlags as Flags;
    let flags = style.margin_override_flags;
    let overrides = |flag: Flags| flags & (flag.bits() as i16) != 0;
    let mut malformed = false;
    let mut pick = |overridden: bool, value: f64| -> Option<f64> {
        if !overridden {
            return None;
        }
        if value.is_finite() && value >= 0.0 {
            Some(value)
        } else {
            malformed = true;
            None
        }
    };
    let margins = TableCellMargins {
        left: pick(overrides(Flags::MARGIN_LEFT), style.margin_left),
        top: pick(overrides(Flags::MARGIN_TOP), style.margin_top),
        right: pick(overrides(Flags::MARGIN_RIGHT), style.margin_right),
        bottom: pick(overrides(Flags::MARGIN_BOTTOM), style.margin_bottom),
    };
    ((!margins.is_inherit()).then_some(margins), malformed)
}
/// The resolved border for one edge view (visibility, spacing, colour,
/// lineweight and line-type name). A non-null line-type handle that the
/// drawing's line-type table does not name is kept as `None` (no fabricated
/// name); the caller reports that gap.
pub(crate) fn border_view(border: BorderView, linetypes: &HashMap<u64, String>) -> TableBorder {
    TableBorder {
        visible: !border.invisible,
        double_spacing: border.double_spacing,
        color: border.color,
        lineweight_hundredths: border.lineweight_hundredths,
        linetype: border
            .linetype_handle
            .and_then(|handle| linetypes.get(&handle).cloned()),
    }
}
/// Whether this edge's non-null line-type handle has no name in the drawing's
/// line-type table (so it is stored as `None` and reported, not invented).
pub(crate) fn border_linetype_unresolved(
    border: &BorderView,
    linetypes: &HashMap<u64, String>,
) -> bool {
    border
        .linetype_handle
        .is_some_and(|handle| !linetypes.contains_key(&handle))
}
/// Whether any of one `TABLESTYLE` row record's four outer borders carries a
/// line-type handle the drawing's line-type table cannot name.
pub(crate) fn table_row_linetype_unresolved(
    row: &acadrust::objects::RowCellStyle,
    linetypes: &HashMap<u64, String>,
) -> bool {
    [
        &row.top_border,
        &row.right_border,
        &row.bottom_border,
        &row.left_border,
    ]
    .into_iter()
    .any(|border| !border.line_type.is_null() && !linetypes.contains_key(&border.line_type.value()))
}
/// The cell/row text colour: the first level that carries a **concrete** colour
/// (an ACI index or a true colour). A symbolic `ByBlock`/`ByLayer`/`None` means
/// "inherit", exactly like the DXF default, so it is skipped rather than stored
/// as black.
pub(crate) fn resolve_text_color(
    cell_style: Option<&acadrust::entities::CellStyle>,
    row_style: Option<&acadrust::entities::CellStyle>,
    base_style: Option<&acadrust::entities::CellStyle>,
    table_row_style: Option<&acadrust::objects::RowCellStyle>,
) -> Option<[u8; 3]> {
    [
        cell_style.map(|style| style.content_color),
        row_style.map(|style| style.content_color),
        base_style.map(|style| style.content_color),
        table_row_style.map(|row| row.text_color),
    ]
    .into_iter()
    .flatten()
    .find_map(crate::style::concrete_rgb)
}
/// The cell/row background fill: the first level that **enables** a fill and
/// carries a concrete colour.
///
/// A level with the fill switched off is "no override" (every source that never
/// wrote the group reads exactly that way), so it is skipped; the lowest level is
/// the `TABLESTYLE` row set, whose fill is the table style's own default.
pub(crate) fn resolve_fill(
    cell_style: Option<&acadrust::entities::CellStyle>,
    row_style: Option<&acadrust::entities::CellStyle>,
    base_style: Option<&acadrust::entities::CellStyle>,
    table_row_style: Option<&acadrust::objects::RowCellStyle>,
) -> Option<[u8; 3]> {
    [
        cell_style.map(|style| (style.fill_enabled, style.background_color)),
        row_style.map(|style| (style.fill_enabled, style.background_color)),
        base_style.map(|style| (style.fill_enabled, style.background_color)),
        table_row_style.map(|row| (row.fill_enabled, row.fill_color)),
    ]
    .into_iter()
    .flatten()
    .find_map(|(enabled, color)| enabled.then(|| crate::style::concrete_rgb(color)).flatten())
}
/// The table's `TABLESTYLE` snapshot: the resolved object, or the named default.
///
/// The style is stored on the entity (there is no drawing-level table-style
/// table in this build; the `MLEADERSTYLE` decision of ADR 0019 C/D). Every
/// field written here is also written back by the exporter, so the snapshot is a
/// real round-trip and not a display-only copy — including the object's three
/// row value sets, one per row type.
pub(crate) fn table_style_snapshot(
    resolved: Option<&acadrust::objects::TableStyle>,
    linetypes: &HashMap<u64, String>,
) -> TableStyleValues {
    let name = resolved
        .map(|style| style.name.clone())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_TABLE_STYLE_NAME.to_string());
    let mut snapshot = TableStyleValues::named(&name);
    let Some(style) = resolved else {
        return snapshot;
    };
    snapshot.description = style.description.clone();
    snapshot.direction = match style.flow_direction {
        acadrust::objects::TableFlowDirection::Up => TableDirection::Up,
        acadrust::objects::TableFlowDirection::Down => TableDirection::Down,
    };
    snapshot.horizontal_margin = style.horizontal_margin;
    snapshot.vertical_margin = style.vertical_margin;
    snapshot.title_suppressed = style.title_suppressed;
    snapshot.header_suppressed = style.header_suppressed;
    // The data row keeps its own fields so the long-standing accessors and the
    // "inherit from the data row" default stay one value set.
    let data_row = row_style_snapshot(&style.data_row_style, linetypes);
    snapshot.text_height = data_row.text_height;
    snapshot.text_style_name = data_row.text_style_name;
    snapshot.borders = data_row.borders;
    snapshot.data_row_alignment = data_row.alignment;
    snapshot.text_color = data_row.text_color;
    snapshot.fill_color = data_row.fill_color;
    snapshot.data_row_format = data_row.format;
    snapshot.data_row_rotation = data_row.rotation;
    // The other two rows are stored only when the source distinguishes them;
    // `set_row_style` canonicalises "same as the data row" to `None` so value
    // identity decides the linkage (no flag to disagree with the values).
    snapshot.set_row_style(
        TableRowKind::Title,
        row_style_snapshot(&style.title_row_style, linetypes),
    );
    snapshot.set_row_style(
        TableRowKind::Header,
        row_style_snapshot(&style.header_row_style, linetypes),
    );
    snapshot
}
/// One `TABLESTYLE` row record as the neutral row value set.
pub(crate) fn row_style_snapshot(
    row: &acadrust::objects::RowCellStyle,
    linetypes: &HashMap<u64, String>,
) -> TableRowStyle {
    let mut out = TableRowStyle::default();
    if row.text_height.is_finite() && row.text_height > 0.0 {
        out.text_height = row.text_height;
    }
    if !row.text_style_name.is_empty() {
        out.text_style_name = row.text_style_name.clone();
    }
    out.rotation = if row.rotation.is_finite() {
        row.rotation
    } else {
        0.0
    };
    out.alignment = TableCellAlignment::from_dxf_code(i32::from(row.alignment as i16));
    out.borders = TableCellBorders {
        top: border_view(BorderView::from_table_border(&row.top_border), linetypes),
        right: border_view(BorderView::from_table_border(&row.right_border), linetypes),
        bottom: border_view(BorderView::from_table_border(&row.bottom_border), linetypes),
        left: border_view(BorderView::from_table_border(&row.left_border), linetypes),
    };
    out.text_color = crate::style::concrete_rgb(row.text_color);
    // A row record always carries a fill colour; only the enable flag says
    // whether the row paints one, so an index without the flag is not a fill.
    out.fill_color = row
        .fill_enabled
        .then(|| crate::style::concrete_rgb(row.fill_color))
        .flatten();
    out.format = row_style_format(row);
    out
}
/// The row record's data format (groups 90/91/1), through the same cell-format
/// DXF table the cells use. A row record that names no format (`General`/
/// `Unitless`/empty) is the default triple.
fn row_style_format(row: &acadrust::objects::RowCellStyle) -> TableCellFormat {
    let (format, _) = crate::table_cell_format_dxf::cell_format_from_dxf(
        row.data_type,
        row.unit_type,
        &row.format_string,
    );
    format
}
/// The `TABLESTYLE` row record a row of `kind` resolves from.
pub(crate) fn row_style_for(
    style: &acadrust::objects::TableStyle,
    kind: TableRowKind,
) -> &acadrust::objects::RowCellStyle {
    match kind {
        TableRowKind::Title => &style.title_row_style,
        TableRowKind::Header => &style.header_row_style,
        TableRowKind::Data => &style.data_row_style,
    }
}
/// Resolve a cell's effective text alignment from the source levels.
///
/// Unlike the height/style name, an alignment level only wins when it actually
/// overrides the property: a cell style that exists only to hide a border stores
/// the neutral `0` alignment code, which must not shadow the table style row's
/// real alignment. The DXF reader sets the property bit from the group's
/// presence, so `sets` is exactly "the source wrote group 170 here".
pub(crate) fn resolve_alignment(
    cell_style: Option<&acadrust::entities::CellStyle>,
    row_style: Option<&acadrust::entities::CellStyle>,
    base_style: Option<&acadrust::entities::CellStyle>,
    table_row_style: Option<&acadrust::objects::RowCellStyle>,
) -> TableCellAlignment {
    for style in [cell_style, row_style, base_style].into_iter().flatten() {
        if style.sets(acadrust::entities::CellStylePropertyFlags::ALIGNMENT) {
            return TableCellAlignment::from_dxf_code(style.alignment);
        }
    }
    table_row_style
        .map(|row| TableCellAlignment::from_dxf_code(i32::from(row.alignment as i16)))
        .unwrap_or(TableCellAlignment::DEFAULT)
}
/// Resolve a cell's effective text height from source levels, in precedence
/// order. A level only wins when it stores a finite positive height; otherwise
/// the next level is tried, and the caller supplies the importer default.
pub(crate) fn resolve_text_height(
    cell_style: Option<&acadrust::entities::CellStyle>,
    row_style: Option<&acadrust::entities::CellStyle>,
    base_style: Option<&acadrust::entities::CellStyle>,
    table_row_style: Option<&acadrust::objects::RowCellStyle>,
    content: Option<&acadrust::entities::CellContent>,
) -> Option<f64> {
    [
        cell_style.map(|style| style.text_height),
        row_style.map(|style| style.text_height),
        base_style.map(|style| style.text_height),
        table_row_style.map(|style| style.text_height),
        content.map(|content| content.text_height),
    ]
    .into_iter()
    .flatten()
    .find(|height| height.is_finite() && *height > 0.0)
}
/// Resolve a cell's effective text style name from the same precedence order.
pub(crate) fn resolve_text_style_name(
    cell_style: Option<&acadrust::entities::CellStyle>,
    row_style: Option<&acadrust::entities::CellStyle>,
    base_style: Option<&acadrust::entities::CellStyle>,
    table_row_style: Option<&acadrust::objects::RowCellStyle>,
    content: Option<&acadrust::entities::CellContent>,
) -> Option<String> {
    [
        cell_style.map(|style| style.text_style_name.as_str()),
        row_style.map(|style| style.text_style_name.as_str()),
        base_style.map(|style| style.text_style_name.as_str()),
        table_row_style.map(|style| style.text_style_name.as_str()),
        content.map(|content| content.text_style_name.as_str()),
    ]
    .into_iter()
    .flatten()
    .find(|name| !name.is_empty())
    .map(str::to_string)
}
/// Clamp an untrusted source merge span to the grid cells remaining from the
/// anchor. The result is at least one and never extends past `extent`.
pub(crate) fn clamp_source_span(span: i32, extent: usize, anchor: usize) -> u32 {
    let max = extent.saturating_sub(anchor).max(1) as u32;
    (span.max(1) as u32).min(max)
}
/// Visibility/spacing of one table cell edge, as needed to draw it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BorderView {
    invisible: bool,
    double_spacing: f64,
    /// The edge's own colour, when the source carries a concrete one.
    color: Option<[u8; 3]>,
    /// The edge's lineweight in 1/100 mm, when the source carries a real weight
    /// (a symbolic `ByLayer`/`ByBlock`/`Default` is not a value).
    lineweight_hundredths: Option<u16>,
    /// The source border's line-type handle, when it names one (the null handle
    /// is the source's ByBlock default).
    linetype_handle: Option<u64>,
}
impl BorderView {
    /// A visible single border with no double-line spacing and no
    /// colour/lineweight override.
    const VISIBLE: BorderView = BorderView {
        invisible: false,
        double_spacing: 0.0,
        color: None,
        lineweight_hundredths: None,
        linetype_handle: None,
    };

    fn from_cell_border(border: &acadrust::entities::CellBorder) -> Self {
        BorderView {
            invisible: border.invisible,
            double_spacing: border.double_spacing,
            color: crate::style::concrete_rgb(border.color),
            lineweight_hundredths: lineweight_hundredths(border.line_weight),
            linetype_handle: border
                .line_type_handle
                .filter(|handle| !handle.is_null())
                .map(|handle| handle.value()),
        }
    }

    fn from_table_border(border: &acadrust::objects::TableCellBorder) -> Self {
        BorderView {
            invisible: border.is_invisible,
            double_spacing: border.double_line_spacing,
            color: crate::style::concrete_rgb(border.color),
            lineweight_hundredths: lineweight_hundredths(border.line_weight),
            linetype_handle: (!border.line_type.is_null()).then(|| border.line_type.value()),
        }
    }
}
/// The concrete 1/100 mm weight a DXF border carries, or `None` for a symbolic
/// one (`ByLayer`/`ByBlock`/`Default`, which are not weights).
pub(crate) fn lineweight_hundredths(weight: acadrust::LineWeight) -> Option<u16> {
    match weight {
        acadrust::LineWeight::Value(hundredths) if hundredths >= 0 => Some(hundredths as u16),
        _ => None,
    }
}
/// The four resolved edges of one table cell's effective style.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CellBorderSet {
    pub(crate) top: BorderView,
    pub(crate) right: BorderView,
    pub(crate) bottom: BorderView,
    pub(crate) left: BorderView,
}
impl Default for CellBorderSet {
    fn default() -> Self {
        CellBorderSet {
            top: BorderView::VISIBLE,
            right: BorderView::VISIBLE,
            bottom: BorderView::VISIBLE,
            left: BorderView::VISIBLE,
        }
    }
}
impl CellBorderSet {
    /// The four edges in `[top, right, bottom, left]` order.
    fn edges(&self) -> [BorderView; 4] {
        [self.top, self.right, self.bottom, self.left]
    }

    /// This set's visibility/spacing with every edge's colour and lineweight
    /// taken from the first level (in precedence order) that carries a concrete
    /// value for that edge.
    pub(crate) fn with_resolved_appearance(self, levels: &[Option<CellBorderSet>; 4]) -> Self {
        let resolved = |edge: usize, pick: fn(&BorderView) -> Option<[u8; 3]>| {
            levels
                .iter()
                .flatten()
                .find_map(|level| pick(&level.edges()[edge]))
        };
        let resolved_weight = |edge: usize| {
            levels
                .iter()
                .flatten()
                .find_map(|level| level.edges()[edge].lineweight_hundredths)
        };
        let resolved_linetype = |edge: usize| {
            levels
                .iter()
                .flatten()
                .find_map(|level| level.edges()[edge].linetype_handle)
        };
        let mut edges = self.edges();
        for (index, edge) in edges.iter_mut().enumerate() {
            edge.color = resolved(index, |view| view.color);
            edge.lineweight_hundredths = resolved_weight(index);
            edge.linetype_handle = resolved_linetype(index);
        }
        CellBorderSet {
            top: edges[0],
            right: edges[1],
            bottom: edges[2],
            left: edges[3],
        }
    }

    pub(crate) fn from_cell_style(style: &acadrust::entities::CellStyle) -> Self {
        CellBorderSet {
            top: BorderView::from_cell_border(&style.top_border),
            right: BorderView::from_cell_border(&style.right_border),
            bottom: BorderView::from_cell_border(&style.bottom_border),
            left: BorderView::from_cell_border(&style.left_border),
        }
    }

    pub(crate) fn from_row_style(style: &acadrust::objects::RowCellStyle) -> Self {
        CellBorderSet {
            top: BorderView::from_table_border(&style.top_border),
            right: BorderView::from_table_border(&style.right_border),
            bottom: BorderView::from_table_border(&style.bottom_border),
            left: BorderView::from_table_border(&style.left_border),
        }
    }
}
/// Push a non-degenerate line segment between two points.
pub(crate) fn push_edge(children: &mut Vec<SemanticGeometry>, start: Point3, end: Point3) {
    if let Some(line) = line_between(start, end) {
        children.push(line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acadrust::objects::TableStyle;
    use acadrust::Handle;

    #[test]
    fn a_row_snapshot_keeps_its_rotation_and_resolves_the_border_line_type_name() {
        let mut row = acadrust::objects::RowCellStyle::new();
        row.rotation = 0.5;
        row.top_border.line_type = Handle::new(0x2A);
        row.right_border.line_type = Handle::NULL;
        let mut linetypes = HashMap::new();
        linetypes.insert(0x2A, "DASHED".to_string());
        let snapshot = row_style_snapshot(&row, &linetypes);
        assert_eq!(snapshot.rotation, 0.5);
        assert_eq!(snapshot.borders.top.linetype.as_deref(), Some("DASHED"));
        assert_eq!(snapshot.borders.right.linetype, None);
        assert!(!table_row_linetype_unresolved(&row, &linetypes));
        let empty = HashMap::new();
        assert!(table_row_linetype_unresolved(&row, &empty));
        assert_eq!(
            row_style_snapshot(&row, &empty).borders.top.linetype,
            None,
            "an unknown handle is not invented into a name"
        );
    }

    #[test]
    fn a_table_style_snapshot_keeps_the_data_row_rotation_and_border_line_type() {
        let mut style = TableStyle::new("Report");
        style.data_row_style.rotation = 0.25;
        style.data_row_style.bottom_border.line_type = Handle::new(0x2B);
        style.title_row_style.rotation = 0.75;
        let mut linetypes = HashMap::new();
        linetypes.insert(0x2B, "CENTER".to_string());
        let snapshot = table_style_snapshot(Some(&style), &linetypes);
        assert_eq!(snapshot.data_row_rotation, 0.25);
        assert_eq!(snapshot.borders.bottom.linetype.as_deref(), Some("CENTER"));
        assert_eq!(snapshot.row_style(TableRowKind::Title).rotation, 0.75);
    }

    #[test]
    fn a_non_finite_row_rotation_is_neutralised() {
        let mut row = acadrust::objects::RowCellStyle::new();
        row.rotation = f64::NAN;
        let snapshot = row_style_snapshot(&row, &HashMap::new());
        assert_eq!(snapshot.rotation, 0.0);
    }
}
