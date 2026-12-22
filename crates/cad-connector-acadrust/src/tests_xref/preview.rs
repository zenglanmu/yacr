//! The XREF Attach dialog's real-geometry linework preview.
//!
//! Every fixture is written by acadrust itself: the preview is derived from
//! the same bounded importer the attach command uses and carries the source's
//! real model-space geometry, normalized to its own bounds. Text/points and
//! zero-length rows are ignored, caps truncate honestly, and a source with no
//! drawable linework answers `preview: None` instead of an invented sketch.

use super::*;
use crate::xref_attach_info::{
    inspect_xref_attach_source, XrefAttachSourceError, XrefAttachSourceInfo,
    XREF_PREVIEW_CIRCLE_SEGMENTS, XREF_PREVIEW_MAX_PATHS, XREF_PREVIEW_MAX_POINTS,
};
use acadrust::entities::{
    Arc as AcadArc, Circle, EntityType, Line, LwPolyline, LwVertex, Point, Text,
};
use acadrust::types::Vector3;
use cad_db::XrefPathType;

fn base_document() -> acadrust::CadDocument {
    let mut document = acadrust::CadDocument::new();
    document.header.insertion_units = 4;
    document
}

fn add_line(document: &mut acadrust::CadDocument, x0: f64, y0: f64, x1: f64, y1: f64) {
    document
        .add_entity(EntityType::Line(Line::from_coords(
            x0, y0, 0.0, x1, y1, 0.0,
        )))
        .expect("add line");
}

fn add_circle(document: &mut acadrust::CadDocument, x: f64, y: f64, radius: f64) {
    let mut circle = Circle::new();
    circle.center = Vector3::new(x, y, 0.0);
    circle.radius = radius;
    document
        .add_entity(EntityType::Circle(circle))
        .expect("add circle");
}

fn geometry_document() -> acadrust::CadDocument {
    let mut document = base_document();
    // A 22 x 10 linework set: line, closed rectangle, circle and quarter arc.
    add_line(&mut document, 0.0, 0.0, 10.0, 0.0);
    let mut rectangle = LwPolyline::new();
    rectangle.is_closed = true;
    rectangle.vertices = vec![
        LwVertex::from_coords(10.0, 0.0),
        LwVertex::from_coords(10.0, 10.0),
        LwVertex::from_coords(0.0, 10.0),
        LwVertex::from_coords(0.0, 0.0),
    ];
    document
        .add_entity(EntityType::LwPolyline(rectangle))
        .expect("add rectangle");
    add_circle(&mut document, 5.0, 5.0, 1.0);
    let mut arc = AcadArc::new();
    arc.center = Vector3::new(20.0, 5.0, 0.0);
    arc.radius = 2.0;
    arc.start_angle = 0.0;
    arc.end_angle = std::f64::consts::FRAC_PI_2;
    document.add_entity(EntityType::Arc(arc)).expect("add arc");
    // Ignored rows: a zero-length line and a point never become preview paths.
    add_line(&mut document, 5.0, 5.0, 5.0, 5.0);
    document
        .add_entity(EntityType::Point(Point {
            location: Vector3::new(3.0, 3.0, 0.0),
            ..Point::new()
        }))
        .expect("add point");
    document
}

fn inspect_bytes(name: &str, bytes: Arc<[u8]>) -> XrefAttachSourceInfo {
    let source = Arc::new(MemorySource::new(&[(name, bytes)]));
    let options = Arc::new(options(Arc::clone(&source)));
    inspect_xref_attach_source(XrefPathType::Full, name, Some(&options), None)
        .expect("source inspection succeeds")
}

#[test]
fn a_real_dxf_preview_carries_the_source_linework_normalized_to_its_bounds() {
    let info = inspect_bytes("plan.dxf", dxf_bytes(&geometry_document()));
    let preview = info.preview.expect("real linework preview");
    assert_eq!(preview.entity_count, 4, "line + rectangle + circle + arc");
    assert_eq!(preview.paths.len(), 4);
    assert!(!preview.truncated);
    assert_eq!(
        preview.segment_count,
        1 + 4 + XREF_PREVIEW_CIRCLE_SEGMENTS + 16,
        "closed rectangle: 4; quarter arc: 64/4 = 16 sampled segments"
    );
    assert_eq!(preview.bounds, [0.0, 0.0, 22.0, 10.0]);

    // LINE (0,0)-(10,0): X left→right, Y bottom→top (CAD Y up).
    let line = &preview.paths[0];
    assert!(!line.closed);
    assert_eq!(line.points.len(), 2);
    assert!((line.points[0][0] - 0.0).abs() < 1e-6);
    assert!((line.points[0][1] - 0.0).abs() < 1e-6);
    assert!((line.points[1][0] - 10.0 / 22.0).abs() < 1e-5);
    assert!((line.points[1][1] - 0.0).abs() < 1e-6);

    // Closed rectangle keeps its closing flag and maps top-left to (0, 1).
    let rectangle = &preview.paths[1];
    assert!(rectangle.closed);
    assert_eq!(rectangle.points.len(), 4);
    assert!((rectangle.points[1][1] - 1.0).abs() < 1e-6);
    assert!((rectangle.points[2][0] - 0.0).abs() < 1e-6);
    assert!((rectangle.points[2][1] - 1.0).abs() < 1e-6);

    // Circle: one closed sampled ring.
    let circle = &preview.paths[2];
    assert!(circle.closed);
    assert_eq!(circle.points.len(), XREF_PREVIEW_CIRCLE_SEGMENTS);

    // Quarter arc: open, starts at (22, 5) -> normalized (1, 0.5).
    let arc = &preview.paths[3];
    assert!(!arc.closed);
    assert_eq!(arc.points.len(), 17);
    assert!((arc.points[0][0] - 1.0).abs() < 1e-6);
    assert!((arc.points[0][1] - 0.5).abs() < 1e-6);

    for path in &preview.paths {
        for point in &path.points {
            assert!(point[0].is_finite() && point[1].is_finite());
            assert!((0.0..=1.0).contains(&point[0]), "x out of range: {point:?}");
            assert!((0.0..=1.0).contains(&point[1]), "y out of range: {point:?}");
        }
    }
}

#[test]
fn a_real_dwg_source_delivers_the_same_preview_shape() {
    // Synthetic DWG written by acadrust (like the existing DesignCenter DWG
    // fixture); a real vendor DWG remains NOT VERIFIED.
    let mut document = base_document();
    add_line(&mut document, 0.0, 0.0, 10.0, 0.0);
    add_line(&mut document, 10.0, 0.0, 10.0, 5.0);
    let bytes = acadrust::DwgWriter::write_to_vec(&document).expect("synthetic DWG");
    let info = inspect_bytes("plan.dwg", Arc::from(bytes.into_boxed_slice()));
    assert_eq!(info.format, "dwg");
    let preview = info.preview.expect("DWG linework preview");
    assert_eq!(preview.entity_count, 2);
    assert_eq!(preview.paths.len(), 2);
    assert_eq!(preview.segment_count, 2);
    assert_eq!(preview.bounds, [0.0, 0.0, 10.0, 5.0]);
}

#[test]
fn a_bulged_polyline_segment_is_sampled_as_its_real_arc_not_flattened() {
    let mut document = base_document();
    let mut polyline = LwPolyline::new();
    polyline.vertices = vec![
        LwVertex::with_bulge(acadrust::types::Vector2::new(0.0, 0.0), 1.0),
        LwVertex::from_coords(10.0, 0.0),
    ];
    document
        .add_entity(EntityType::LwPolyline(polyline))
        .expect("add bulged polyline");
    let info = inspect_bytes("bulge.dxf", dxf_bytes(&document));
    let preview = info.preview.expect("bulged preview");
    assert_eq!(preview.entity_count, 1);
    assert_eq!(preview.paths.len(), 1);
    let path = &preview.paths[0];
    assert!(!path.closed);
    assert!(
        path.points.len() > 2,
        "the bulge is sampled, not a straight chord"
    );
    // A positive semicircle from (0,0) to (10,0) reaches (5,-5): the real
    // bounds keep the arc depth instead of collapsing to y = 0..0.
    assert!((preview.bounds[0] - 0.0).abs() < 1e-6);
    assert!((preview.bounds[1] - -5.0).abs() < 1e-3);
    assert!((preview.bounds[2] - 10.0).abs() < 1e-6);
    assert!((preview.bounds[3] - 0.0).abs() < 1e-6);
}

#[test]
fn a_text_point_or_empty_source_answers_no_preview() {
    let mut text_only = base_document();
    text_only
        .add_entity(EntityType::Text(Text::with_value(
            "ONLY TEXT",
            Vector3::new(1.0, 1.0, 0.0),
        )))
        .expect("add text");
    text_only
        .add_entity(EntityType::Point(Point {
            location: Vector3::new(2.0, 2.0, 0.0),
            ..Point::new()
        }))
        .expect("add point");
    let info = inspect_bytes("text.dxf", dxf_bytes(&text_only));
    assert_eq!(info.preview, None, "text and points are not linework");
    assert_eq!(info.format, "dxf");
    assert_eq!(info.units.source, cad_domain::Unit::Millimeter);

    let empty = base_document();
    let info = inspect_bytes("empty.dxf", dxf_bytes(&empty));
    assert_eq!(info.preview, None, "an empty model has no preview");
}

#[test]
fn the_path_cap_truncates_and_reports_the_real_drawn_count() {
    let mut document = base_document();
    for index in 0..300 {
        let x = index as f64;
        add_line(&mut document, x, 0.0, x + 0.5, 1.0);
    }
    let info = inspect_bytes("many-lines.dxf", dxf_bytes(&document));
    let preview = info.preview.expect("capped preview");
    assert!(
        preview.truncated,
        "300 drawable lines exceed the 256-path cap"
    );
    assert_eq!(preview.paths.len(), XREF_PREVIEW_MAX_PATHS);
    assert_eq!(preview.entity_count, XREF_PREVIEW_MAX_PATHS);
    assert_eq!(preview.segment_count, XREF_PREVIEW_MAX_PATHS);
    assert_eq!(preview.paths.len(), 256);
}

#[test]
fn the_point_cap_truncates_and_never_exports_fabricated_points() {
    let mut document = base_document();
    for index in 0..70 {
        add_circle(&mut document, index as f64 * 3.0, 0.0, 1.0);
    }
    let info = inspect_bytes("many-circles.dxf", dxf_bytes(&document));
    let preview = info.preview.expect("capped preview");
    assert!(
        preview.truncated,
        "70 x 64 sampled points exceed the point cap"
    );
    let total_points: usize = preview.paths.iter().map(|path| path.points.len()).sum();
    assert_eq!(total_points, XREF_PREVIEW_MAX_POINTS);
    assert_eq!(
        preview.paths.len(),
        XREF_PREVIEW_MAX_POINTS / XREF_PREVIEW_CIRCLE_SEGMENTS
    );
    assert_eq!(preview.entity_count, preview.paths.len());
    assert_eq!(
        preview.segment_count,
        preview.paths.len() * XREF_PREVIEW_CIRCLE_SEGMENTS
    );
}

#[test]
fn budget_missing_and_bad_format_refusals_never_produce_a_preview() {
    // Budget: one byte under the source refuses before parsing/previewing.
    let source = Arc::new(MemorySource::new(&[(
        "plan.dxf",
        dxf_bytes(&geometry_document()),
    )]));
    let mut tight = XrefOptions::new(Arc::clone(&source) as Arc<dyn XrefFileSource>, DIR);
    tight.roots = vec![PathBuf::from(DIR)];
    tight.total_bytes_budget = 4;
    let error =
        inspect_xref_attach_source(XrefPathType::Full, "plan.dxf", Some(&Arc::new(tight)), None)
            .expect_err("over budget");
    assert!(
        matches!(error, XrefAttachSourceError::TooLarge { .. }),
        "{error:?}"
    );

    // Missing source keeps the existing refusal.
    let missing_options = Arc::new(options(Arc::clone(&source)));
    let error = inspect_xref_attach_source(
        XrefPathType::Full,
        "missing.dxf",
        Some(&missing_options),
        None,
    )
    .expect_err("missing source");
    assert!(
        matches!(error, XrefAttachSourceError::Missing(_)),
        "{error:?}"
    );

    // Bad bytes keep the existing format refusal.
    let junk = Arc::new(MemorySource::new(&[(
        "junk.dxf",
        Arc::from(b"not a drawing at all".as_slice()),
    )]));
    let junk_options = Arc::new(options(Arc::clone(&junk)));
    let error =
        inspect_xref_attach_source(XrefPathType::Full, "junk.dxf", Some(&junk_options), None)
            .expect_err("junk bytes");
    assert!(
        matches!(error, XrefAttachSourceError::UnsupportedFormat(_)),
        "{error:?}"
    );

    // Path type No path never reads and has no preview (the connector refuses it).
    let read_before = source.read_count();
    let error =
        inspect_xref_attach_source(XrefPathType::None, "plan.dxf", Some(&missing_options), None)
            .expect_err("No path never reads");
    assert!(
        matches!(error, XrefAttachSourceError::InvalidPath(_)),
        "{error:?}"
    );
    assert_eq!(source.read_count(), read_before);
}
