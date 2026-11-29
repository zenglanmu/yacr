#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_one_read_answers_the_page_and_the_summary_of_the_same_set() {
    let core = bim_core();
    let answer = core
        .bim_query(&BimFilter::new(), 0, 2)
        .expect("the host answers");
    assert_eq!(answer.database, Some(DatabaseId(7)));
    // The page is still a page…
    assert_eq!(answer.page.total, 4, "four components in the fixture");
    assert_eq!(answer.page.rows.len(), 2);
    // …and the same answer carries the whole filtered set's counts.
    let BimSummary {
        total,
        by_category,
        by_level,
        by_type,
        by_material,
    } = answer.summary;
    assert_eq!(total, answer.page.total, "summary.total == total");
    assert_eq!(facet(&by_category, "IfcWall"), Some(3));
    assert_eq!(facet(&by_category, "IfcSlab"), Some(1));
    assert_eq!(facet(&by_level, "Level 1"), Some(2));
    assert_eq!(facet(&by_level, "Level 2"), Some(1));
    assert_eq!(facet(&by_type, "Basic Wall:Generic 200mm"), Some(3));
    assert_eq!(facet(&by_material, "Concrete"), Some(3));
}
#[test]
pub(crate) fn a_zero_window_still_answers_the_counts() {
    let core = bim_core();
    let answer = core
        .bim_query(&BimFilter::new(), 0, 0)
        .expect("the host answers");
    assert!(
        answer.page.rows.is_empty(),
        "limit = 0 answers the total only"
    );
    assert_eq!(answer.page.total, 4);
    assert_eq!(
        answer.summary.total, 4,
        "the summary is one aggregate, so limit = 0 still counts"
    );
    assert_eq!(facet(&answer.summary.by_category, "IfcWall"), Some(3));
}
#[test]
pub(crate) fn the_summary_counts_the_filtered_set() {
    let core = bim_core();
    let walls = core
        .bim_query(&categories(&["IfcWall"]), 0, 100)
        .expect("the host answers");
    assert_eq!(walls.page.total, 3);
    assert_eq!(walls.summary.total, 3);
    assert_eq!(
        walls.summary.by_category.len(),
        1,
        "the filtered set declares one category"
    );
    assert_eq!(facet(&walls.summary.by_category, "IfcWall"), Some(3));
    assert_eq!(
        facet(&walls.summary.by_level, "Level 1"),
        Some(1),
        "wall-1 is one component on Level 1; the entity-keyed wall declares none"
    );

    let slabs = core
        .bim_query(&categories(&["IfcSlab"]), 0, 100)
        .expect("the host answers");
    assert_eq!(slabs.page.total, 1);
    assert_eq!(slabs.summary.total, 1);
    assert_eq!(facet(&slabs.summary.by_category, "IfcSlab"), Some(1));
    assert_eq!(
        facet(&slabs.summary.by_level, "Level 1"),
        Some(1),
        "the filtered summary is the slab's own facet, not the document's"
    );

    let none = core
        .bim_query(&categories(&["IfcDoor"]), 0, 100)
        .expect("an unmatched category is an empty page, not an error");
    assert_eq!(none.page.total, 0);
    assert_eq!(none.summary.total, 0);
    assert!(none.summary.by_category.is_empty());
}
#[test]
pub(crate) fn an_over_budget_filter_is_the_backends_own_error() {
    let core = bim_core();
    let filter = BimFilter {
        categories: (0..=cad_app::cad_query::bim::BIM_MAX_FILTER_TERMS)
            .map(|index| format!("Ifc{index}"))
            .collect(),
        ..BimFilter::new()
    };
    let error = core
        .bim_query(&filter, 0, 1)
        .expect_err("a filter over the term budget is refused");
    assert!(
        error
            .to_string()
            .contains(cad_app::cad_query::bim::BIM_FILTER_TOO_MANY_TERMS),
        "the backend's own marker travels out: {error}"
    );
}
/// A production-shaped core with no document at startup.
pub(crate) fn no_document_core() -> HostCore {
    let platform = HostPlatform {
        files: Rc::new(FakeFiles::default()),
        config_store: Rc::new(FakeConfig),
        surface: Rc::new(FakeSurface),
        resources: Rc::new(UnsupportedResources),
        capabilities: capabilities(false),
    };
    let mut options = options();
    options.document_at_start = StartDocument::Empty;
    HostCore::new(options, platform, RenderSessionHandle::default()).expect("empty host core")
}
#[test]
pub(crate) fn no_document_answers_an_empty_page() {
    let core = no_document_core();
    assert!(
        core.controller.borrow().drawing().is_none(),
        "the fixture really starts with no document"
    );
    let answer = core
        .bim_query(&BimFilter::new(), 0, 10)
        .expect("no document is not an error");
    assert_eq!(answer.database, None);
    assert_eq!(answer.page.total, 0);
    assert!(answer.page.rows.is_empty());
    assert_eq!(answer.summary.total, 0, "no document answers no counts");
    assert!(answer.summary.by_category.is_empty());
    assert!(answer.summary.by_level.is_empty());
}
