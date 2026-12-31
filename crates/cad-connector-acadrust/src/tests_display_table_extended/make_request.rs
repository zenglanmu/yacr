#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn make_request() -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(Vec::<u8>::new().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}
/// A 1x1 table at the origin with a 4 x 3 cell, no content.
pub(crate) fn one_cell_table() -> acadrust::entities::Table {
    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 1, 1);
    table.set_column_width(0, 4.0);
    table.set_row_height(0, 3.0);
    table
}
pub(crate) fn collect_lines(geometry: &SemanticGeometry, out: &mut Vec<(Point3, Point3)>) {
    match geometry {
        SemanticGeometry::Line { start, end } => out.push((*start, *end)),
        SemanticGeometry::Compound(children) => {
            for child in children {
                collect_lines(child, out);
            }
        }
        // A TABLE is a first-class entity whose display is the same grid it
        // used to emit as a `Compound`; recurse so the line contract is
        // unchanged.
        SemanticGeometry::Table(table) => {
            for child in table.display() {
                collect_lines(child, out);
            }
        }
        _ => {}
    }
}
pub(crate) fn lines(geometry: &SemanticGeometry) -> Vec<(Point3, Point3)> {
    let mut out = Vec::new();
    collect_lines(geometry, &mut out);
    out
}
pub(crate) fn has_parallel_at_y(segments: &[(Point3, Point3)], y: f64) -> bool {
    segments
        .iter()
        .any(|(a, b)| (a.y - y).abs() < 1e-9 && (b.y - y).abs() < 1e-9 && (a.x - b.x).abs() > 1e-9)
}
pub(crate) fn has_horizontal_spanning_y(segments: &[(Point3, Point3)], y: f64) -> bool {
    has_parallel_at_y(segments, y)
}
pub(crate) fn partial_reasons(completeness: &Completeness) -> Vec<String> {
    match completeness {
        Completeness::Partial(reasons) => reasons.clone(),
        other => panic!("expected Partial, got {other:?}"),
    }
}

// ---- PART 1: TABLE borders / background ----
#[test]
pub(crate) fn table_cell_style_hides_invisible_edge_and_doubles_bottom() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = one_cell_table();
    let mut style = acadrust::entities::CellStyle::new();
    style.top_border.invisible = true;
    style.bottom_border.double_spacing = 0.5;
    table.rows[0].cells[0].style = Some(style);

    let (geometry, completeness) = builder.table_semantics(&table);
    let segments = lines(&geometry);
    // top dropped; right, left and bottom single + bottom double remain.
    assert_eq!(segments.len(), 4, "segments: {segments:?}");
    assert!(
        !has_horizontal_spanning_y(&segments, 3.0),
        "the invisible top edge must not be drawn: {segments:?}"
    );
    assert!(
        has_parallel_at_y(&segments, 0.5),
        "the bottom double line must be offset by its spacing: {segments:?}"
    );
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("table borders drawn from cell styles")),
        "{reasons:?}"
    );
    // The appearance and the `GRIDFORMAT` fields are modelled now, so the named
    // gap is what the model and the renderer genuinely cannot carry — the border
    // line type and the one-pixel stroke — not the colours or the margins.
    assert!(
        reasons.iter().any(|r| r.contains(
            "per-cell text colour, background fill, border colour/lineweight, border type \
             (double-line spacing) and CELLMARGIN margins are stored and drawn"
        )),
        "{reasons:?}"
    );
}
#[test]
pub(crate) fn table_styled_reason_enumerates_unhonoured_border_fields() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    // Any styled cell makes the border-fidelity reason the reported one.
    let mut table = one_cell_table();
    table.rows[0].cells[0].style = Some(acadrust::entities::CellStyle::new());

    let (_geometry, completeness) = builder.table_semantics(&table);
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("border_type/override_flags")),
        "{reasons:?}"
    );
    assert!(
        reasons.iter().any(|r| r.contains("highest-priority style")),
        "{reasons:?}"
    );
}
#[test]
pub(crate) fn table_row_style_is_used_when_the_cell_has_none() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = one_cell_table();
    let mut style = acadrust::entities::CellStyle::new();
    style.top_border.invisible = true;
    table.rows[0].style = Some(style);

    let (geometry, _) = builder.table_semantics(&table);
    let segments = lines(&geometry);
    assert!(!has_horizontal_spanning_y(&segments, 3.0), "{segments:?}");
    assert_eq!(segments.len(), 3, "{segments:?}");
}
#[test]
pub(crate) fn table_base_style_is_used_when_the_cell_and_row_are_absent() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = one_cell_table();
    let mut style = acadrust::entities::CellStyle::new();
    style.left_border.invisible = true;
    table.base_style = Some(style);

    let (geometry, _) = builder.table_semantics(&table);
    let segments = lines(&geometry);
    assert!(
        !segments
            .iter()
            .any(|(a, b)| { (a.x).abs() < 1e-9 && (b.x).abs() < 1e-9 && (a.y - b.y).abs() > 1e-9 }),
        "the base-style invisible left edge must not be drawn: {segments:?}"
    );
}
#[test]
pub(crate) fn table_style_object_is_resolved_from_objects_by_handle() {
    let mut acad = acadrust::CadDocument::new();
    let handle = acad.allocate_handle();
    let mut style = acadrust::objects::TableStyle::new("S");
    style.handle = handle;
    // A one-row table's row 0 is the **title** row (both row types are shown by
    // default), so the title value set is the one that reaches it.
    style.title_row_style.top_border.is_invisible = true;
    acad.objects.insert(
        handle,
        acadrust::objects::ObjectType::TableStyle(Box::new(style)),
    );

    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = one_cell_table();
    table.table_style_handle = Some(handle);

    let (geometry, completeness) = builder.table_semantics(&table);
    let segments = lines(&geometry);
    assert!(
        !has_horizontal_spanning_y(&segments, 3.0),
        "the table-style object's invisible top edge must be honoured: {segments:?}"
    );
    assert_eq!(segments.len(), 3, "{segments:?}");
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("applied per row type") && r.contains("suppression flags")),
        "the per-row resolution must be named: {reasons:?}"
    );
    assert!(
        !reasons
            .iter()
            .any(|r| r.contains("approximated by the data-row style")),
        "the data-row approximation is gone: {reasons:?}"
    );
}
#[test]
pub(crate) fn table_merged_interior_edge_is_suppressed() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 1, 2);
    table.set_column_width(0, 2.0);
    table.set_column_width(1, 2.0);
    table.set_row_height(0, 1.0);
    table.rows[0].cells[0].merge_width = 2;

    let (geometry, completeness) = builder.table_semantics(&table);
    let segments = lines(&geometry);
    // The anchor draws only its outer rectangle; the covered cell is skipped,
    // so the interior separator at x == 2 must not appear.
    assert!(
        !segments
            .iter()
            .any(|(a, b)| (a.x - 2.0).abs() < 1e-9 && (b.x - 2.0).abs() < 1e-9),
        "merged interior edge must be suppressed: {segments:?}"
    );
    assert_eq!(segments.len(), 4, "{segments:?}");
    // No style was present, so the plain-grid reason is kept.
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("table grid and cell text drawn")),
        "{reasons:?}"
    );
}

// ---- PART 1b: first-class Table variant ----
#[test]
pub(crate) fn table_semantics_is_a_first_class_table_variant_with_text_and_borders() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 2, 2);
    table.set_column_width(0, 4.0);
    table.set_column_width(1, 6.0);
    table.set_row_height(0, 3.0);
    table.set_row_height(1, 2.0);
    table.set_cell_text(0, 0, "Total");
    table.rows[0].cells[0].merge_width = 2;
    let mut style = acadrust::entities::CellStyle::new();
    style.top_border.invisible = true;
    table.rows[1].cells[1].style = Some(style);

    let (geometry, completeness) = builder.table_semantics(&table);
    let SemanticGeometry::Table(table_geometry) = &geometry else {
        panic!("expected a first-class Table, got {geometry:?}");
    };
    assert_eq!(table_geometry.rows().len(), 2);
    assert_eq!(table_geometry.columns().len(), 2);
    assert_eq!(table_geometry.cell(0, 0).unwrap().text, "Total");
    assert_eq!(table_geometry.cell(0, 0).unwrap().merge_width, 2);
    assert!(
        !table_geometry.cell(1, 1).unwrap().borders.top.visible,
        "the style's invisible top edge is preserved"
    );
    assert!(
        table_geometry.cell(0, 1).unwrap().borders.top.visible,
        "an unstyled cell keeps the visible default"
    );
    // The display is the same grid the old Compound emitted: the merged anchor
    // (4 edges), the two unmerged cells (4 + 3 visible edges), plus one text.
    assert_eq!(lines(&geometry).len(), 11, "{:?}", table_geometry.display());
    assert_eq!(table_geometry.texts(), vec!["Total".to_string()]);
    assert!(matches!(completeness, Completeness::Partial(_)));
    assert_eq!(
        entity_class_name(&EntityType::Table(Box::new(table.clone()))),
        "AcDbTable"
    );
}

// ---- PART 1c: cell text style/height and malformed data ----
#[test]
pub(crate) fn table_cell_style_height_and_name_are_read_from_the_cell_style() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = one_cell_table();
    table.set_cell_text(0, 0, "x");
    // The DXF reader stores group 140/7 on `cell.style`; the content keeps its
    // own defaults (0.18 / ""), so reading the content first loses both values.
    let mut style = acadrust::entities::CellStyle::new();
    style.text_height = 5.0;
    style.text_style_name = "MyStyle".into();
    table.rows[0].cells[0].style = Some(style);

    let (geometry, completeness) = builder.table_semantics(&table);
    let SemanticGeometry::Table(table_geometry) = &geometry else {
        panic!("expected a first-class Table, got {geometry:?}");
    };
    let cell = table_geometry.cell(0, 0).unwrap();
    assert!((cell.text_height - 5.0).abs() < 1e-9, "{cell:?}");
    assert_eq!(cell.style_name, "MyStyle");
    assert_eq!(cell.font, None);
    let reasons = partial_reasons(&completeness);
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("STYLE table") && reason.contains("kept by name only")),
        "{reasons:?}"
    );
}
#[test]
pub(crate) fn a_zero_size_row_or_column_imports_and_stays_writable() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 2, 2);
    table.set_column_width(0, 0.0);
    table.set_column_width(1, 4.0);
    table.set_row_height(0, 0.0);
    table.set_row_height(1, 3.0);
    table.set_cell_text(1, 1, "x");

    let (geometry, _) = builder.table_semantics(&table);
    let SemanticGeometry::Table(table_geometry) = &geometry else {
        panic!("expected a first-class Table, got {geometry:?}");
    };
    assert_eq!(table_geometry.texts(), vec!["x".to_string()]);
    cad_db::validate_geometry(&geometry).expect("a zero-size row/column is writable");
}
#[test]
pub(crate) fn a_huge_merge_span_is_clamped_before_iteration() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 1, 2);
    table.set_column_width(0, 2.0);
    table.set_column_width(1, 3.0);
    table.set_row_height(0, 1.0);
    table.set_cell_text(0, 0, "x");
    table.rows[0].cells[0].merge_width = 1_000_000;

    let (geometry, _) = builder.table_semantics(&table);
    let SemanticGeometry::Table(table_geometry) = &geometry else {
        panic!("expected a first-class Table, got {geometry:?}");
    };
    assert_eq!(table_geometry.cell(0, 0).unwrap().merge_width, 2);
    cad_db::validate_geometry(&geometry).expect("the clamped span is writable");
}
#[test]
pub(crate) fn an_all_borders_hidden_table_still_displays_its_text() {
    let acad = acadrust::CadDocument::new();
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));

    let mut table = one_cell_table();
    table.set_cell_text(0, 0, "x");
    let mut style = acadrust::entities::CellStyle::new();
    style.top_border.invisible = true;
    style.right_border.invisible = true;
    style.bottom_border.invisible = true;
    style.left_border.invisible = true;
    table.rows[0].cells[0].style = Some(style);

    let (geometry, _) = builder.table_semantics(&table);
    let SemanticGeometry::Table(table_geometry) = &geometry else {
        panic!("expected a first-class Table, got {geometry:?}");
    };
    assert!(
        table_geometry
            .display()
            .iter()
            .all(|child| matches!(child, SemanticGeometry::Text { .. })),
        "{:?}",
        table_geometry.display()
    );
    assert_eq!(table_geometry.texts(), vec!["x".to_string()]);
    cad_db::validate_geometry(&geometry).expect("text-only display is writable");
}
