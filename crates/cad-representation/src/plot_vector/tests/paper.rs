#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn paper(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
pub(crate) fn fragment(primitive: DisplayPrimitive) -> DisplayFragment {
    DisplayFragment {
        source: SelectionRef {
            document: DocumentId(1),
            entity: EntityId(7),
            instance: InstancePath::default(),
            sub_element: None,
        },
        geometry_source: GeometrySource::Analytic,
        precision: Precision::Analytic,
        alpha: 1.0,
        color: [0.0, 0.0, 0.0],
        color_unresolved: false,
        lineweight: 0.25,
        lineweight_unresolved: false,
        linetype: LinetypePattern::continuous(),
        linetype_unresolved: false,
        linetype_scale: 1.0,
        // Synthetic plot fixture with no source entity order.
        draw_order: 0,
        primitive,
    }
}
pub(crate) fn lines(points: Vec<Point3>) -> DisplayFragment {
    fragment(DisplayPrimitive::Lines(Arc::from(
        points.into_boxed_slice(),
    )))
}
pub(crate) fn representation(fragments: Vec<DisplayFragment>) -> DisplayRepresentation {
    DisplayRepresentation {
        fragments,
        completeness: Completeness::Complete,
        diagnostics: Vec::new(),
    }
}
/// A 100 x 100 mm page at 1 px/mm with the planner's y-down pixel map.
pub(crate) fn simple_page() -> PlotPage {
    PlotPage {
        width: 100,
        height: 100,
        dpi: MM_PER_INCH,
        pixels_per_mm: 1.0,
        rotation_degrees: 0.0,
        printable_mm: (100.0, 100.0),
        paper_to_pixel: [1.0, 0.0, 0.0, -1.0, 0.0, 100.0],
    }
}
pub(crate) fn a4(rotation: PlotRotation) -> PlotSettingsRecord {
    PlotSettingsRecord {
        layout: LayoutId(1),
        paper_size_name: "ISO_A4_(210.00_x_297.00_MM)".into(),
        paper_width: 210.0,
        paper_height: 297.0,
        margins: PlotMargins::default(),
        rotation,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: PlotType::Layout,
        paper_units: PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: None,
        provenance: PlotProvenance::Imported,
    }
}

// ---- page transform ----------------------------------------------------
#[test]
pub(crate) fn vector_page_is_y_up_millimetres() {
    let page = VectorPage::from_plot_page(&simple_page()).unwrap();
    assert_eq!(page.width_mm, 100.0);
    assert_eq!(page.height_mm, 100.0);
    // Paper origin (y-up bottom-left) maps to the document origin.
    let origin = page.map_paper_point(paper(0.0, 0.0));
    assert!(origin[0].abs() < 1e-9 && origin[1].abs() < 1e-9);
    // Paper top-right maps to the document top-right.
    let top_right = page.map_paper_point(paper(100.0, 100.0));
    assert!((top_right[0] - 100.0).abs() < 1e-9);
    assert!((top_right[1] - 100.0).abs() < 1e-9);
    let quarter = page.map_paper_point(paper(25.0, 40.0));
    assert!((quarter[0] - 25.0).abs() < 1e-9);
    assert!((quarter[1] - 40.0).abs() < 1e-9);
}
#[test]
pub(crate) fn rotation_90_swaps_the_document_size() {
    // A4 portrait rotated 90° becomes landscape; at 254 dpi (10 px/mm).
    let page = crate::plan_plot(
        &a4(PlotRotation::Degrees90),
        PlotScale::ONE_TO_ONE,
        PlotTarget::Dpi(254.0),
    )
    .unwrap();
    let vector = VectorPage::from_plot_page(&page).unwrap();
    assert!(
        (vector.width_mm - 297.0).abs() < 1e-9,
        "{}",
        vector.width_mm
    );
    assert!(
        (vector.height_mm - 210.0).abs() < 1e-9,
        "{}",
        vector.height_mm
    );
    assert!(vector.width_mm > vector.height_mm);
}
#[test]
pub(crate) fn rotation_quarter_turns_map_svg_and_pdf_content_direction() {
    // One paper-space line at y = 20 mm, from x = 10 to x = 30. At 254 dpi the
    // planner is exactly 10 px/mm, so the vector page is exact (no pixel
    // rounding) and the expected millimetre coordinates are unambiguous.
    let line = || representation(vec![lines(vec![paper(10.0, 20.0), paper(30.0, 20.0)])]);
    let cases = [
        (
            PlotRotation::None,
            (210.0, 297.0),
            "10,277 30,277",
            "10 20 m\n30 20 l\n",
        ),
        (
            PlotRotation::Degrees90,
            (297.0, 210.0),
            "277,200 277,180",
            "277 10 m\n277 30 l\n",
        ),
        (
            PlotRotation::Degrees180,
            (210.0, 297.0),
            "200,20 180,20",
            "200 277 m\n180 277 l\n",
        ),
        (
            PlotRotation::Degrees270,
            (297.0, 210.0),
            "20,10 20,30",
            "20 200 m\n20 180 l\n",
        ),
    ];
    for (rotation, (width_mm, height_mm), svg_points, pdf_path) in cases {
        let page =
            crate::plan_plot(&a4(rotation), PlotScale::ONE_TO_ONE, PlotTarget::Dpi(254.0)).unwrap();
        let document = build_vector_document(&line(), &page).unwrap();
        assert!(
            (document.width_mm - width_mm).abs() < 1e-9
                && (document.height_mm - height_mm).abs() < 1e-9,
            "{rotation:?}: {}x{} mm",
            document.width_mm,
            document.height_mm
        );
        let svg = String::from_utf8(render_svg(&document).unwrap()).unwrap();
        assert!(
            svg.contains(&format!(
                "width=\"{}mm\" height=\"{}mm\"",
                width_mm, height_mm
            )),
            "{rotation:?} SVG page size: {svg}"
        );
        assert!(
            svg.contains(&format!("points=\"{svg_points}\"")),
            "{rotation:?} SVG content direction: {svg}"
        );
        let pdf = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
        assert!(
            pdf.contains(pdf_path),
            "{rotation:?} PDF content direction: {pdf}"
        );
    }
}
#[test]
pub(crate) fn rotation_180_and_270_keep_their_physical_page_size_in_pdf() {
    let cases = [
        (PlotRotation::Degrees180, "595.275591", "841.889764"),
        (PlotRotation::Degrees270, "841.889764", "595.275591"),
    ];
    for (rotation, width_pt, height_pt) in cases {
        let page =
            crate::plan_plot(&a4(rotation), PlotScale::ONE_TO_ONE, PlotTarget::Dpi(254.0)).unwrap();
        let document = build_vector_document(&representation(Vec::new()), &page).unwrap();
        let pdf = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
        assert!(
            pdf.contains(&format!("/MediaBox [0 0 {width_pt} {height_pt}]")),
            "{rotation:?}: {pdf}"
        );
    }
}
#[test]
pub(crate) fn physical_size_is_dpi_independent() {
    let at_100 = VectorPage::from_plot_page(
        &crate::plan_plot(
            &a4(PlotRotation::None),
            PlotScale::ONE_TO_ONE,
            PlotTarget::Dpi(100.0),
        )
        .unwrap(),
    )
    .unwrap();
    let at_600 = VectorPage::from_plot_page(
        &crate::plan_plot(
            &a4(PlotRotation::None),
            PlotScale::ONE_TO_ONE,
            PlotTarget::Dpi(600.0),
        )
        .unwrap(),
    )
    .unwrap();
    // The two differ only by the plan's integer-canvas rounding, which is at
    // most one pixel divided by the DPI: 1/3.937 ≈ 0.254 mm at 100 dpi.
    assert!((at_100.width_mm - at_600.width_mm).abs() < 0.5);
    assert!((at_100.height_mm - at_600.height_mm).abs() < 0.5);
}

// ---- SVG ---------------------------------------------------------------
#[test]
pub(crate) fn svg_document_has_xml_header_and_svg_root() {
    let page = VectorPage::from_plot_page(&simple_page()).unwrap();
    let bytes = render_svg(&VectorDocument::empty(&page)).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(text.contains("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(text.contains("width=\"100mm\" height=\"100mm\" viewBox=\"0 0 100 100\""));
    assert!(text.trim_end().ends_with("</svg>"));
}
#[test]
pub(crate) fn svg_flips_y_and_writes_points_in_millimetres() {
    let representation = representation(vec![lines(vec![paper(0.0, 0.0), paper(10.0, 0.0)])]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    let text = String::from_utf8(render_svg(&document).unwrap()).unwrap();
    // y-up document (0,0) → SVG y-down (0,100).
    assert!(text.contains("points=\"0,100 10,100\""), "{text}");
    assert!(text.contains("stroke-width=\"0.25\""), "{text}");
    assert!(text.contains("fill=\"none\""), "{text}");
}
#[test]
pub(crate) fn packed_segment_export_keeps_gaps_and_reports_unmatched_endpoint() {
    let mut fragment = lines(vec![paper(0.0, 0.0), paper(2.0, 0.0)]);
    fragment.primitive = DisplayPrimitive::LineSegments(Arc::from(vec![
        paper(0.0, 0.0),
        paper(2.0, 0.0),
        paper(5.0, 0.0),
        paper(7.0, 0.0),
    ]));
    let document = build_vector_document(&representation(vec![fragment]), &simple_page()).unwrap();
    let text = String::from_utf8(render_svg(&document).unwrap()).unwrap();
    assert!(text.contains("points=\"0,100 2,100\""), "{text}");
    assert!(text.contains("points=\"5,100 7,100\""), "{text}");
    assert!(!text.contains("2,100 5,100"), "invented connector");
    let mut odd = lines(vec![]);
    odd.primitive = DisplayPrimitive::LineSegments(Arc::from(vec![paper(0.0, 0.0)]));
    let document = build_vector_document(&representation(vec![odd]), &simple_page()).unwrap();
    assert!(matches!(document.completeness, Completeness::Partial(_)));
}
#[test]
pub(crate) fn svg_is_self_contained() {
    let representation = representation(vec![lines(vec![paper(0.0, 0.0), paper(5.0, 5.0)])]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    let text = String::from_utf8(render_svg(&document).unwrap()).unwrap();
    // No external references: the only URLs are the SVG namespace itself.
    assert!(!text.contains("href="), "{text}");
    assert!(!text.contains("<script"), "{text}");
}

// ---- PDF ---------------------------------------------------------------
#[test]
pub(crate) fn pdf_document_has_header_xref_and_eof() {
    let page = VectorPage::from_plot_page(&simple_page()).unwrap();
    let bytes = render_pdf(&VectorDocument::empty(&page)).unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"));
    assert!(text.contains("1 0 obj"), "{text}");
    assert!(text.contains("/Type /Catalog"), "{text}");
    assert!(text.contains("xref"), "{text}");
    assert!(text.contains("startxref"), "{text}");
    assert!(text.trim_end().ends_with("%%EOF"));
    // An opaque empty page has the free entry plus catalog/pages/page/content.
    assert!(text.contains("xref\n0 5\n"), "{text}");
}
#[test]
pub(crate) fn pdf_media_box_matches_the_physical_page() {
    let page = VectorPage::from_plot_page(&simple_page()).unwrap();
    let bytes = render_pdf(&VectorDocument::empty(&page)).unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    // 100 mm = 283.464567 pt.
    assert!(
        text.contains("/MediaBox [0 0 283.464567 283.464567]"),
        "{text}"
    );
}
#[test]
pub(crate) fn pdf_writes_path_operators_and_length() {
    let representation = representation(vec![lines(vec![paper(0.0, 0.0), paper(10.0, 0.0)])]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    let text = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
    assert!(text.contains(" m\n"), "{text}");
    assert!(text.contains(" l\n"), "{text}");
    assert!(text.contains("S\n"), "{text}");
    // The stream length must equal the content byte count (non-zero here).
    assert!(text.contains("/Length "), "{text}");
}

// ---- empty page --------------------------------------------------------
#[test]
pub(crate) fn empty_page_is_a_valid_document_with_no_paths() {
    let representation = representation(Vec::new());
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    assert!(document.paths.is_empty());
    assert_eq!(document.completeness, Completeness::Complete);
    assert!(document.diagnostics.is_empty());
    assert!(!render_svg(&document).unwrap().is_empty());
    assert!(!render_pdf(&document).unwrap().is_empty());
}

// ---- unsupported primitives -------------------------------------------
#[test]
pub(crate) fn unshaped_text_is_reported_not_dropped() {
    let representation = representation(vec![fragment(DisplayPrimitive::Text {
        text: "hello".into(),
        origin: paper(0.0, 0.0),
        font: cad_resources::ResourceKey("style:Standard".into()),
        height: 2.5,
    })]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    assert!(document.paths.is_empty());
    assert_eq!(document.diagnostics.len(), 1);
    assert_eq!(
        document.diagnostics[0].code,
        vector_diagnostic::TEXT_UNSHAPED
    );
    assert_eq!(
        document.completeness,
        Completeness::Partial(vec![document.diagnostics[0].message.clone()])
    );
}
#[test]
pub(crate) fn image_is_reported_not_dropped() {
    let representation = representation(vec![fragment(DisplayPrimitive::Image {
        resource: cad_resources::ResourceKey("img:0".into()),
        transform: cad_domain::Transform3::identity(),
        clip: None,
        adjust: cad_domain::ImageAdjust::default(),
    })]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    assert!(document.paths.is_empty());
    assert_eq!(
        document.diagnostics[0].code,
        vector_diagnostic::IMAGE_UNSUPPORTED
    );
}
#[test]
pub(crate) fn points_are_reported_not_dropped() {
    let representation = representation(vec![fragment(DisplayPrimitive::Points(Arc::from(
        vec![paper(0.0, 0.0), paper(10.0, 10.0)].into_boxed_slice(),
    )))]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    assert!(document.paths.is_empty());
    assert_eq!(
        document.diagnostics[0].code,
        vector_diagnostic::POINTS_UNSUPPORTED
    );
    assert!(matches!(document.completeness, Completeness::Partial(_)));
}
#[test]
pub(crate) fn mask_fill_is_the_page_background_emitted_after_every_other_path() {
    // A `WIPEOUTFRAME 0` mask (no frame) still masks: its fill is a closed
    // page-background polygon, and because the raster mask pass paints last, the
    // path document paints it **after** the geometry it hides.
    let boundary = vec![
        paper(0.0, 0.0),
        paper(10.0, 0.0),
        paper(10.0, 10.0),
        paper(0.0, 10.0),
    ];
    let mut mask = lines(vec![]);
    mask.primitive = DisplayPrimitive::Mask {
        boundary: Arc::from(boundary.into_boxed_slice()),
        inverted: false,
        frame: false,
    };
    mask.draw_order = 1;
    let mut under = lines(vec![paper(-5.0, 5.0), paper(15.0, 5.0)]);
    under.draw_order = 0;
    let document =
        build_vector_document(&representation(vec![mask, under]), &simple_page()).unwrap();
    assert_eq!(document.paths.len(), 2, "the line and the mask fill");
    assert_eq!(
        document.paths[0].fill, None,
        "the ordinary line is painted first"
    );
    let fill = document.paths.last().expect("the mask fill");
    assert!(fill.closed, "the mask fill is a closed polygon");
    assert_eq!(
        fill.fill,
        Some(PAPER_BACKGROUND),
        "the fill is the page background colour, never a transparent hole"
    );
    assert_eq!(fill.stroke, None, "the fill alone paints no outline");
    assert_eq!(fill.points.len(), 4, "the boundary ring is mapped verbatim");
    assert!(
        document.diagnostics.is_empty(),
        "an ordinary mask is fully represented now: {:?}",
        document.diagnostics
    );

    // The SVG really carries the flood: a white polygon with the even-odd rule.
    let text = String::from_utf8(render_svg(&document).unwrap()).unwrap();
    assert!(text.contains("fill=\"#FFFFFF\""), "{text}");
    assert!(text.contains("fill-rule=\"evenodd\""), "{text}");
    // And the PDF uses the even-odd fill operator, not a stroke-only path.
    let pdf = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
    assert!(pdf.contains("f*\n"), "{pdf}");
}
#[test]
pub(crate) fn mask_fill_follows_display_order_and_a_later_mask_still_paints_last() {
    // Two masks: ascending `draw_order`, stable. Both fills land after ordinary
    // geometry, so neither can be overpainted by a line it must hide.
    let mask = |size: f64, draw_order: i64| {
        let mut fragment = lines(vec![]);
        fragment.primitive = DisplayPrimitive::Mask {
            boundary: Arc::from(
                vec![paper(0.0, 0.0), paper(size, 0.0), paper(size, size)].into_boxed_slice(),
            ),
            inverted: false,
            frame: false,
        };
        fragment.draw_order = draw_order;
        fragment
    };
    let first = mask(1.0, 7);
    let second = mask(2.0, 3);
    let line = lines(vec![paper(0.0, 0.0), paper(3.0, 0.0)]);
    let document =
        build_vector_document(&representation(vec![first, line, second]), &simple_page()).unwrap();
    assert_eq!(document.paths.len(), 3);
    let fills: Vec<&VectorPath> = document.paths.iter().filter(|p| p.fill.is_some()).collect();
    assert_eq!(fills.len(), 2, "both masks flood");
    assert_eq!(
        fills[0].points[2],
        [2.0, 2.0],
        "draw_order 3 paints before draw_order 7"
    );
    assert_eq!(fills[1].points[2], [1.0, 1.0]);
    assert!(
        document.paths.last().unwrap().fill.is_some(),
        "masks are the document's final stage"
    );
}
#[test]
pub(crate) fn mask_with_frame_plots_the_fill_then_the_closed_boundary() {
    // `WIPEOUTFRAME 1` (ON): the fill is still the page background, and the
    // boundary frame follows it as a stroked closed polyline whose last point
    // repeats the first — the renderer's per-mask fill-then-frame draw.
    let boundary = vec![paper(0.0, 0.0), paper(10.0, 0.0), paper(10.0, 10.0)];
    let mut fragment = lines(vec![]);
    fragment.primitive = DisplayPrimitive::Mask {
        boundary: Arc::from(boundary.into_boxed_slice()),
        inverted: false,
        frame: true,
    };
    let document = build_vector_document(&representation(vec![fragment]), &simple_page()).unwrap();
    assert_eq!(document.paths.len(), 2, "one fill, one frame");
    assert!(document.paths[0].fill.is_some(), "the fill is first");
    let frame = &document.paths[1];
    assert_eq!(frame.fill, None, "the frame is stroked, not filled");
    assert_eq!(
        frame.points.len(),
        4,
        "the closed ring repeats its first point"
    );
    assert_eq!(frame.points[0], frame.points[3]);
    assert!(
        document.diagnostics.is_empty(),
        "a framed mask is fully represented: {:?}",
        document.diagnostics
    );
}
/// Even-odd point-in-rings, the rule both writers fill with.
pub(crate) fn even_odd_contains(rings: &[Vec<[f64; 2]>], point: [f64; 2]) -> bool {
    let mut inside = false;
    for ring in rings {
        let mut crossed = false;
        for (index, a) in ring.iter().enumerate() {
            let b = ring[(index + 1) % ring.len()];
            if (a[1] > point[1]) != (b[1] > point[1]) {
                let x = a[0] + (point[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                if point[0] < x {
                    crossed = !crossed;
                }
            }
        }
        if crossed {
            inside = !inside;
        }
    }
    inside
}
