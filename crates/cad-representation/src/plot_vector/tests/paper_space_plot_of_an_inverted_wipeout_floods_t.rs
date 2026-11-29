#![allow(unused_imports, unused_macros)]
use super::*;

/// The real plot chain, **inverted** mask (DXF clip mode Inside): the page is
/// flooded and the boundary interior stays clear — the complement, not the frame
/// alone.
#[test]
pub(crate) fn paper_space_plot_of_an_inverted_wipeout_floods_the_page_minus_the_boundary() {
    let (representation, page, document) = paper_plot_with_mask(true);
    let svg = String::from_utf8(render_svg(&document).unwrap()).unwrap();

    // One multi-ring path, not a single polygon and not a bare frame.
    let path_at = svg
        .find("<path ")
        .expect("the inverted flood is a multi-subpath path");
    let tag = &svg[path_at..path_at + svg[path_at..].find("/>").unwrap()];
    assert!(tag.contains("fill=\"#FFFFFF\""), "{tag}");
    assert!(tag.contains("fill-rule=\"evenodd\""), "{tag}");
    assert_eq!(tag.matches('M').count(), 2, "boundary + page ring: {tag}");

    let pdf = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
    assert!(pdf.contains("f*\n"), "one even-odd fill in the PDF:\n{pdf}");

    let flooded = document
        .paths
        .iter()
        .find(|path| path.fill == Some(PAPER_BACKGROUND))
        .expect("the inverted mask fill path");
    assert_eq!(
        flooded.extra_rings.len(),
        1,
        "the covering page ring is a second ring"
    );
    let rings = filled_rings(flooded);
    // The page corners (far outside the boundary) are hidden...
    assert!(
        even_odd_contains(&rings, page.map_paper_point(paper(1.0, 1.0))),
        "the page outside the boundary is flooded"
    );
    assert!(
        even_odd_contains(&rings, page.map_paper_point(paper(200.0, 290.0))),
        "every page region outside the mask boundary is flooded"
    );
    // ...while the boundary interior stays visible (covered twice).
    assert!(
        !even_odd_contains(&rings, page.map_paper_point(paper(20.0, 20.0))),
        "the boundary interior must stay clear"
    );
    // The line's covered end (paper x = 20, inside the boundary) sits in the
    // clear part and its far end (x = 35) in the flooded part: the complement.
    assert!(!even_odd_contains(
        &rings,
        page.map_paper_point(paper(20.0, 20.0))
    ));
    assert!(even_odd_contains(
        &rings,
        page.map_paper_point(paper(35.0, 20.0))
    ));

    assert_unclipped_mask_is_named(&representation);
}
