#![allow(unused_imports, unused_macros)]
use super::*;

use crate::plot_vector::render_pdf_pages;
use crate::{VectorDocument, VectorPage, VectorPath};

fn stroked_document(page: &VectorPage, from: [f64; 2], to: [f64; 2]) -> VectorDocument {
    let mut document = VectorDocument::empty(page);
    document.paths.push(VectorPath::polyline(
        vec![from, to],
        [0.0, 0.0, 0.0],
        0.25,
        1.0,
    ));
    document
}

fn rotated_a4_page() -> VectorPage {
    let page = crate::plan_plot(
        &a4(PlotRotation::Degrees90),
        PlotScale::ONE_TO_ONE,
        PlotTarget::Dpi(254.0),
    )
    .unwrap();
    VectorPage::from_plot_page(&page).unwrap()
}

#[test]
pub(crate) fn render_pdf_pages_refuses_an_empty_document_list() {
    let error = render_pdf_pages(&[]).unwrap_err();
    assert!(
        error.to_string().contains("at least one page"),
        "an empty page list is an explicit refusal: {error}"
    );
}

#[test]
pub(crate) fn a_multi_page_pdf_has_one_page_object_per_document_in_order() {
    let first = VectorPage::from_plot_page(&simple_page()).unwrap();
    let second = rotated_a4_page();
    let documents = vec![
        stroked_document(&first, [1.0, 2.0], [11.0, 2.0]),
        stroked_document(&second, [3.0, 4.0], [13.0, 4.0]),
    ];
    let bytes = render_pdf_pages(&documents).unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"), "{text}");
    // Objects: 1 catalog, 2 page tree, 3/4 first page + content, 5/6 second.
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R 5 0 R] /Count 2"),
        "{text}"
    );
    assert_eq!(
        text.matches("/Type /Page /Parent 2 0 R").count(),
        2,
        "exactly two page objects: {text}"
    );
    assert!(text.contains("/Contents 4 0 R"), "{text}");
    assert!(text.contains("/Contents 6 0 R"), "{text}");
    // Page 1 is the 100 x 100 mm fixture; page 2 is A4 rotated 90 degrees
    // (297 x 210 mm) from its own plot settings.
    assert!(
        text.contains("/MediaBox [0 0 283.464567 283.464567]"),
        "{text}"
    );
    assert!(
        text.contains("/MediaBox [0 0 841.889764 595.275591]"),
        "{text}"
    );
    // Each page carries its own content stream, in input order.
    let first_marker = text.find("1 2 m\n").expect("first page path");
    let second_marker = text.find("3 4 m\n").expect("second page path");
    assert!(first_marker < second_marker, "{text}");
    assert!(
        text.contains("xref\n0 7\n"),
        "6 objects + free entry: {text}"
    );
    assert!(text.trim_end().ends_with("%%EOF"), "{text}");
}

#[test]
pub(crate) fn multi_page_pdf_keeps_an_empty_page_as_a_valid_blank_page() {
    let page = VectorPage::from_plot_page(&simple_page()).unwrap();
    let empty = VectorDocument::empty(&page);
    let with_line = stroked_document(&page, [0.0, 0.0], [10.0, 0.0]);
    let text =
        String::from_utf8_lossy(&render_pdf_pages(&[empty, with_line]).unwrap()).into_owned();
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R 5 0 R] /Count 2"),
        "{text}"
    );
    assert_eq!(
        text.matches("/MediaBox [0 0 283.464567 283.464567]")
            .count(),
        2,
        "{text}"
    );
    assert!(text.contains("0 0 m\n"), "{text}");
    assert!(text.contains("10 0 l\n"), "{text}");
}

#[test]
pub(crate) fn multi_page_pdf_keeps_layers_and_alpha_resources_per_page() {
    let page = VectorPage::from_plot_page(&simple_page()).unwrap();
    let mut first = VectorDocument::empty(&page);
    first.paths.push(
        VectorPath::polyline(vec![[0.0, 0.0], [10.0, 0.0]], [0.0, 0.0, 0.0], 0.25, 0.5)
            .with_layer("WALLS"),
    );
    let mut second = VectorDocument::empty(&page);
    second.paths.push(
        VectorPath::polyline(vec![[0.0, 5.0], [10.0, 5.0]], [0.0, 0.0, 0.0], 0.25, 0.5)
            .with_layer("GRID"),
    );
    let text = String::from_utf8_lossy(&render_pdf_pages(&[first, second]).unwrap()).into_owned();
    assert!(text.starts_with("%PDF-1.5\n"), "{text}");
    // Page 1: 3 page, 4 content, 5 alpha, 6 opaque, 7 OCG.
    // Page 2: 8 page, 9 content, 10 alpha, 11 opaque, 12 OCG.
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R 8 0 R] /Count 2"),
        "{text}"
    );
    assert_eq!(
        text.matches("/Type /ExtGState /ca 0.5 /CA 0.5").count(),
        2,
        "each page owns its alpha resource: {text}"
    );
    assert_eq!(text.matches("/Type /OCG /Name").count(), 2, "{text}");
    assert!(text.contains("/Type /OCG /Name (WALLS)"), "{text}");
    assert!(text.contains("/Type /OCG /Name (GRID)"), "{text}");
    assert!(text.contains("/Properties << /L0 7 0 R >>"), "{text}");
    assert!(text.contains("/Properties << /L0 12 0 R >>"), "{text}");
    assert!(text.contains("/OCGs [7 0 R 12 0 R]"), "{text}");
    assert_eq!(text.matches("/OC /L0 BDC\n").count(), 2, "{text}");
    assert_eq!(text.matches("\nEMC\n").count(), 2, "{text}");
    assert_eq!(text.matches("/GS0 gs\n").count(), 2, "{text}");
}

#[test]
pub(crate) fn multi_page_pdf_writes_180_and_270_pages_with_their_own_size_and_direction() {
    let page_180 = crate::plan_plot(
        &a4(PlotRotation::Degrees180),
        PlotScale::ONE_TO_ONE,
        PlotTarget::Dpi(254.0),
    )
    .unwrap();
    let page_270 = crate::plan_plot(
        &a4(PlotRotation::Degrees270),
        PlotScale::ONE_TO_ONE,
        PlotTarget::Dpi(254.0),
    )
    .unwrap();
    let line = || representation(vec![lines(vec![paper(10.0, 20.0), paper(30.0, 20.0)])]);
    let documents = vec![
        build_vector_document(&line(), &page_180).unwrap(),
        build_vector_document(&line(), &page_270).unwrap(),
    ];
    let bytes = render_pdf_pages(&documents).unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"), "{text}");
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R 5 0 R] /Count 2"),
        "{text}"
    );
    assert_eq!(
        text.matches("/Type /Page /Parent 2 0 R").count(),
        2,
        "exactly two page objects: {text}"
    );
    // 180° keeps portrait A4 (210 x 297 mm); 270° is the landscape sheet
    // (297 x 210 mm), each derived from its own stored rotation.
    assert!(
        text.contains("/MediaBox [0 0 595.275591 841.889764]"),
        "180° page box: {text}"
    );
    assert!(
        text.contains("/MediaBox [0 0 841.889764 595.275591]"),
        "270° page box: {text}"
    );
    // Content directions differ: 180° sends (10,20)/(30,20) to
    // (200,277)/(180,277); 270° sends them to (20,200)/(20,180).
    let first_marker = text.find("200 277 m\n180 277 l\n").expect("180° path");
    let second_marker = text.find("20 200 m\n20 180 l\n").expect("270° path");
    assert!(first_marker < second_marker, "{text}");
    assert!(text.contains("/Contents 4 0 R"), "{text}");
    assert!(text.contains("/Contents 6 0 R"), "{text}");
    assert!(
        text.contains("xref\n0 7\n"),
        "6 objects + free entry: {text}"
    );
    assert!(text.trim_end().ends_with("%%EOF"), "{text}");
}

#[test]
pub(crate) fn single_page_render_pdf_matches_the_one_element_writer_byte_for_byte() {
    let page = VectorPage::from_plot_page(&simple_page()).unwrap();
    let document = stroked_document(&page, [2.0, 3.0], [12.0, 3.0]);
    let single = render_pdf(&document).unwrap();
    let one_page = render_pdf_pages(std::slice::from_ref(&document)).unwrap();
    assert_eq!(single, one_page);
    let text = String::from_utf8_lossy(&single).into_owned();
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R] /Count 1"),
        "{text}"
    );
    assert!(text.contains("4 0 obj\n<< /Length "), "{text}");
    assert!(text.contains("xref\n0 5\n"), "{text}");
}
