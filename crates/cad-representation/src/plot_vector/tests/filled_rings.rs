#![allow(unused_imports, unused_macros)]
use super::*;

/// The rings one filled path paints with (its own ring first).
pub(crate) fn filled_rings(path: &VectorPath) -> Vec<Vec<[f64; 2]>> {
    std::iter::once(path.points.clone())
        .chain(path.extra_rings.iter().cloned())
        .collect()
}
#[test]
pub(crate) fn inverted_mask_floods_the_page_and_leaves_its_boundary_clear() {
    // `inverted` (clip mode Inside) is the complement: the raster renderer paints
    // it as one even-odd fill over [covering ring, boundary], so the path document
    // must do the same — the page rectangle minus the boundary — not just the
    // frame.
    let boundary = vec![
        paper(20.0, 20.0),
        paper(40.0, 20.0),
        paper(40.0, 40.0),
        paper(20.0, 40.0),
    ];
    let mut fragment = lines(vec![]);
    fragment.primitive = DisplayPrimitive::Mask {
        boundary: Arc::from(boundary.into_boxed_slice()),
        inverted: true,
        frame: true,
    };
    let mut under = lines(vec![paper(0.0, 5.0), paper(90.0, 5.0)]);
    under.draw_order = 0;
    let document =
        build_vector_document(&representation(vec![under, fragment]), &simple_page()).unwrap();
    assert_eq!(
        document.paths.len(),
        3,
        "the hidden line, then one fill and one frame"
    );
    let fill = &document.paths[1];
    assert_eq!(fill.fill, Some(PAPER_BACKGROUND));
    assert_eq!(
        fill.extra_rings.len(),
        1,
        "the covering page ring is a second ring of the same path"
    );
    let rings = filled_rings(fill);
    // Outside the boundary but on the page: flooded.
    assert!(
        even_odd_contains(&rings, [5.0, 5.0]),
        "the page outside the boundary must be flooded"
    );
    assert!(even_odd_contains(&rings, [95.0, 95.0]));
    // Inside the boundary: covered twice, so it stays clear (the mask shows).
    assert!(
        !even_odd_contains(&rings, [30.0, 30.0]),
        "the boundary interior must stay unflooded"
    );
    assert!(
        document.diagnostics.is_empty(),
        "an inverted mask is fully represented: {:?}",
        document.diagnostics
    );

    // SVG: one `<path>` with both subpaths and the even-odd rule.
    let svg = String::from_utf8(render_svg(&document).unwrap()).unwrap();
    let start = svg.find("<path").expect("a multi-ring path");
    let tag = &svg[start..start + svg[start..].find("/>").unwrap()];
    assert!(tag.contains("fill=\"#FFFFFF\""), "{tag}");
    assert!(tag.contains("fill-rule=\"evenodd\""), "{tag}");
    assert!(tag.contains("stroke=\"none\""), "{tag}");
    assert_eq!(tag.matches('M').count(), 2, "two subpaths: {tag}");
    assert_eq!(tag.matches('Z').count(), 2, "both subpaths close: {tag}");
    // PDF: one fill with two subpaths, painted by the even-odd operator.
    let pdf = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
    let fill_block = &pdf[..pdf.find("f*\n").expect("an even-odd fill")];
    assert!(
        fill_block.contains("20 20 m\n"),
        "the boundary subpath: {pdf}"
    );
    assert!(
        fill_block.contains("0 0 m\n"),
        "the page-ring subpath: {pdf}"
    );
    assert!(
        fill_block.rfind("100 100 l\n").is_some(),
        "the page ring is closed over the page size: {pdf}"
    );
}
#[test]
pub(crate) fn degenerate_mask_boundary_is_reported_not_dropped() {
    let mut fragment = lines(vec![]);
    fragment.primitive = DisplayPrimitive::Mask {
        boundary: Arc::from(vec![paper(0.0, 0.0), paper(1.0, 0.0)].into_boxed_slice()),
        inverted: false,
        frame: true,
    };
    let document = build_vector_document(&representation(vec![fragment]), &simple_page()).unwrap();
    assert!(document.paths.is_empty());
    assert_eq!(
        document.diagnostics[0].code,
        vector_diagnostic::MASK_BOUNDARY_DEGENERATE
    );
}
#[test]
pub(crate) fn unexpanded_instance_is_reported_not_dropped() {
    let representation = representation(vec![fragment(DisplayPrimitive::Instance {
        block: cad_domain::BlockId(1),
        transform: cad_domain::Transform3::identity(),
    })]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    assert!(document.paths.is_empty());
    assert_eq!(
        document.diagnostics[0].code,
        vector_diagnostic::UNEXPANDED_INSTANCE
    );
}
#[test]
pub(crate) fn mesh_without_triangles_is_reported() {
    let representation = representation(vec![fragment(DisplayPrimitive::Mesh(Arc::new(
        Mesh::default(),
    )))]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    assert!(document.paths.is_empty());
    assert_eq!(
        document.diagnostics[0].code,
        vector_diagnostic::MESH_WITHOUT_TRIANGLES
    );
}
#[test]
pub(crate) fn mesh_triangles_become_filled_polygons() {
    let mesh = Mesh {
        uvs: Vec::new(),
        texture: None,
        vertices: vec![paper(0.0, 0.0), paper(10.0, 0.0), paper(0.0, 10.0)],
        triangles: vec![[0, 1, 2]],
        ..Mesh::default()
    };
    let representation = representation(vec![fragment(DisplayPrimitive::Mesh(Arc::new(mesh)))]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    assert_eq!(document.paths.len(), 1);
    assert!(document.paths[0].closed);
    assert_eq!(document.paths[0].fill, Some([0.0, 0.0, 0.0]));
    assert_eq!(document.paths[0].points.len(), 3);
}

// ---- degenerate / non-finite ------------------------------------------
#[test]
pub(crate) fn degenerate_polyline_is_reported() {
    let representation = representation(vec![lines(vec![paper(1.0, 1.0)])]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    assert!(document.paths.is_empty());
    assert_eq!(
        document.diagnostics[0].code,
        vector_diagnostic::DEGENERATE_POLYLINE
    );
}
#[test]
pub(crate) fn non_finite_polyline_is_reported() {
    let representation = representation(vec![lines(vec![paper(0.0, 0.0), paper(f64::NAN, 1.0)])]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    assert!(document.paths.is_empty());
    assert_eq!(document.diagnostics[0].code, vector_diagnostic::NON_FINITE);
}
#[test]
pub(crate) fn opacity_below_one_is_carried_to_svg() {
    let mut f = lines(vec![paper(0.0, 0.0), paper(10.0, 0.0)]);
    f.alpha = 0.5;
    let representation = representation(vec![f]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    let text = String::from_utf8(render_svg(&document).unwrap()).unwrap();
    assert!(text.contains("stroke-opacity=\"0.5\""), "{text}");
}
#[test]
pub(crate) fn pdf_opacity_becomes_an_extgstate_resource() {
    let mut f = lines(vec![paper(0.0, 0.0), paper(10.0, 0.0)]);
    f.alpha = 0.25;
    let representation = representation(vec![f]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    let text = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
    // A real ExtGState resource, referenced from the page and selected with
    // `gs`, not an ignored content operator.
    assert!(
        text.contains("/ExtGState << /GS0 5 0 R /GS_opaque 6 0 R >>"),
        "{text}"
    );
    assert!(
        text.contains("/Type /ExtGState /ca 0.25 /CA 0.25"),
        "{text}"
    );
    assert!(text.contains("/GS0 gs"), "{text}");
    assert!(text.contains("/GS_opaque gs"), "{text}");
    assert!(text.contains("xref\n0 7\n"), "{text}");
}
#[test]
pub(crate) fn fully_opaque_pdf_has_no_transparency_objects() {
    let representation = representation(vec![lines(vec![paper(0.0, 0.0), paper(10.0, 0.0)])]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    let text = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
    assert!(!text.contains("/ExtGState"), "{text}");
    assert!(!text.contains(" gs\n"), "{text}");
}

// ---- paper-space plot of a real WIPEOUT --------------------------------
/// A 1:1 paper layout over model space: paper (0,0)-(40,40) shows model
/// (0,0)-(40,40), so a paper millimetre is a model unit.
pub(crate) fn one_to_one_layout() -> cad_db::Layout {
    use cad_domain::Transform3;
    cad_db::Layout {
        id: LayoutId(1),
        name: "Layout1".into(),
        viewports: vec![cad_db::PaperViewport {
            clip: vec![
                paper(0.0, 0.0),
                paper(40.0, 0.0),
                paper(40.0, 40.0),
                paper(0.0, 40.0),
            ],
            model_to_paper: Transform3::identity(),
            completeness: Completeness::Complete,
            layer_overrides: std::collections::BTreeMap::new(),
            frame: None,
            source_handle: None,
            locked: false,
            hide_plot: false,
            off: false,
        }],
    }
}
/// Build the real paper-space plot of one model-space mask over a hidden line.
///
/// The chain is exactly what `cad-cli-tools plot` and the desktop `SAVE`/`PLOT`
/// run (they differ only in who calls it): `DrawingDatabase → build_paper_space`
/// (viewport transform applied) `→ plan_plot_for_record → build_vector_document`.
/// `inverted` selects the two mask modes the importer can produce.
pub(crate) fn paper_plot_with_mask(
    inverted: bool,
) -> (crate::DisplayRepresentation, VectorPage, VectorDocument) {
    use cad_db::{DbEntity, DbObject};
    use cad_domain::{LayerId, ObjectId, Revision, SpaceId};

    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let mut entity = |id: u128, geometry: cad_domain::SemanticGeometry, order: i64| {
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(id),
                    type_key: "AcDbEntity".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(id),
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry,
                draw_order: order,
            })
            .unwrap();
    };
    // A line runs through the mask region; the mask must hide it.
    entity(
        1,
        cad_domain::SemanticGeometry::Line {
            start: paper(5.0, 20.0),
            end: paper(35.0, 20.0),
        },
        0,
    );
    entity(
        2,
        cad_domain::SemanticGeometry::Mask {
            boundary: vec![
                paper(10.0, 10.0),
                paper(30.0, 10.0),
                paper(30.0, 30.0),
                paper(10.0, 30.0),
            ],
            inverted,
        },
        1,
    );
    builder.insert_layout(one_to_one_layout()).unwrap();
    let database = builder.finish().unwrap();

    let registry = crate::ProviderRegistry::with_default_provider();
    let context = crate::RepresentationContext::new(
        DocumentId(1),
        cad_domain::TolerancePolicy::default(),
        cad_domain::TaskStamp::new(DocumentId(1), 0),
    )
    .with_wipeout_frames(true);
    let representation =
        crate::build_paper_space(&registry, &database, LayoutId(1), &context, &|_| true).unwrap();

    let record = a4(PlotRotation::None);
    let planned = crate::plan_plot_for_record(&record, PlotTarget::Dpi(96.0)).unwrap();
    let page = VectorPage::from_plot_page(&planned).unwrap();
    let document = build_vector_document(&representation, &planned).unwrap();
    (representation, page, document)
}
/// The unclipped-mask limit stays named (pinned by both paper tests).
pub(crate) fn assert_unclipped_mask_is_named(representation: &crate::DisplayRepresentation) {
    assert!(
        representation
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("cannot be clipped")),
        "the unclipped-mask limit must stay named: {:?}",
        representation.diagnostics
    );
}
/// The real plot chain, normal mask: the flood covers the mask and nothing else.
#[test]
pub(crate) fn paper_space_plot_floods_a_model_wipeout_after_the_geometry_it_hides() {
    let (representation, page, document) = paper_plot_with_mask(false);
    let svg = String::from_utf8(render_svg(&document).unwrap()).unwrap();

    // The line is plotted, then the mask floods over it with the page colour.
    let line_at = svg.find("points=").expect("the line path");
    let fill_at = svg
        .find("fill=\"#FFFFFF\"")
        .expect("the mask fill must be in the SVG");
    assert!(
        fill_at > line_at,
        "the mask fill must be painted after the geometry it hides:\n{svg}"
    );
    assert!(
        svg[fill_at..].contains("fill-rule=\"evenodd\""),
        "the flood uses the even-odd fill rule:\n{svg}"
    );
    let pdf = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
    assert!(
        pdf.contains("f*\n"),
        "the PDF fills the mask even-odd:\n{pdf}"
    );

    // The mask's own paper rectangle is what is flooded (page coordinates).
    let flooded = document
        .paths
        .iter()
        .find(|path| path.fill == Some(PAPER_BACKGROUND))
        .expect("the mask fill path");
    assert_eq!(flooded.points.len(), 4);
    assert!(flooded.extra_rings.is_empty(), "a normal mask is one ring");
    let rings = filled_rings(flooded);
    // The mask rectangle in *document* millimetres (paper 10..30 both axes).
    assert!(
        even_odd_contains(&rings, page.map_paper_point(paper(20.0, 20.0))),
        "the mask floods"
    );
    assert!(
        !even_odd_contains(&rings, page.map_paper_point(paper(35.0, 20.0))),
        "outside stays clear"
    );

    assert_unclipped_mask_is_named(&representation);
}
