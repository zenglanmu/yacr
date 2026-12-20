#![allow(unused_imports, unused_macros)]
use super::*;

/// Build a top/plan VIEWPORT entity with the given paper rectangle, scale,
/// and model view centre.
///
/// Both the DXF view centre (group 12/22) and the 3D view target (group
/// 17/27/37) are set to the same model point, so the fixture does not depend on
/// which field the importer anchors on.
pub(crate) fn top_viewport(
    center: (f64, f64),
    w: f64,
    h: f64,
    view_height: f64,
    view_target: (f64, f64),
) -> acadrust::entities::Viewport {
    let mut v = acadrust::entities::Viewport::new();
    v.id = 2;
    v.center = acadrust::types::Vector3::new(center.0, center.1, 0.0);
    v.width = w;
    v.height = h;
    v.view_height = view_height;
    v.view_direction = acadrust::types::Vector3::UNIT_Z;
    v.view_center = acadrust::types::Vector3::new(view_target.0, view_target.1, 0.0);
    v.view_target = acadrust::types::Vector3::new(view_target.0, view_target.1, 0.0);
    v
}
pub(crate) fn paper_corner(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
pub(crate) fn rectangle(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Point3> {
    vec![
        paper_corner(x0, y0),
        paper_corner(x1, y0),
        paper_corner(x1, y1),
        paper_corner(x0, y1),
    ]
}
/// A closed LWPOLYLINE clip boundary through the given paper points.
pub(crate) fn closed_polyline(points: &[(f64, f64)]) -> acadrust::entities::LwPolyline {
    let mut polyline = acadrust::entities::LwPolyline::new();
    polyline.is_closed = true;
    polyline.vertices = points
        .iter()
        .map(|(x, y)| acadrust::entities::LwVertex::from_coords(*x, *y))
        .collect();
    polyline
}
/// Attach a clip boundary handle to a viewport and resolve it against a fresh
/// empty document (the handle then dangles).
pub(crate) fn viewport_with_dangling_clip() -> acadrust::entities::Viewport {
    let mut vp = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    vp.clip_boundary_handle = acadrust::types::Handle::new(0x1A);
    vp
}
#[test]
pub(crate) fn one_to_one_hundred_viewport_has_four_corners_and_the_real_transform() {
    // 1:100: a 10000×5000 model region fits the 100×50 paper window, view
    // centre (10, 20).
    let vp = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    let doc = acadrust::CadDocument::new();
    let pv = paper_viewport(&vp, &doc).expect("id 2 is a content viewport");
    assert_eq!(pv.completeness, Completeness::Complete);
    assert_eq!(pv.clip, rectangle(0.0, 0.0, 100.0, 50.0));
    // The stored paper→model transform maps the paper centre to the view
    // target; 100 model units per paper unit.
    let m = &pv.model_to_paper.matrix;
    assert!((m[0][0] - 100.0).abs() < 1e-9, "{m:?}");
    assert!((m[1][1] - 100.0).abs() < 1e-9, "{m:?}");
    let model_centre = pv.model_to_paper.apply_point(Point3 {
        x: 50.0,
        y: 25.0,
        z: 0.0,
    });
    assert!((model_centre.x - 10.0).abs() < 1e-9, "{model_centre:?}");
    assert!((model_centre.y - 20.0).abs() < 1e-9, "{model_centre:?}");
    // One paper unit right of centre is 100 model units.
    let right = pv.model_to_paper.apply_point(Point3 {
        x: 51.0,
        y: 25.0,
        z: 0.0,
    });
    assert!((right.x - 110.0).abs() < 1e-9, "{right:?}");
}
#[test]
pub(crate) fn view_center_is_used_when_view_target_is_zero() {
    // QCAD-style VIEWPORT: the real 2D centre lives in group 12/22 and group
    // 17/27/37 is left at the origin. The importer must anchor on the view
    // centre, not collapse the viewport to "model origin at viewport centre".
    let mut vp = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (0.0, 0.0));
    vp.view_center = acadrust::types::Vector3::new(10.0, 20.0, 0.0);
    let doc = acadrust::CadDocument::new();
    let pv = paper_viewport(&vp, &doc).expect("id 2 is a content viewport");
    assert_eq!(pv.completeness, Completeness::Complete);
    assert_eq!(pv.clip, rectangle(0.0, 0.0, 100.0, 50.0));
    let m = &pv.model_to_paper.matrix;
    assert!((m[0][0] - 100.0).abs() < 1e-9, "{m:?}");
    assert!((m[1][1] - 100.0).abs() < 1e-9, "{m:?}");
    let model_centre = pv.model_to_paper.apply_point(Point3 {
        x: 50.0,
        y: 25.0,
        z: 0.0,
    });
    assert!((model_centre.x - 10.0).abs() < 1e-9, "{model_centre:?}");
    assert!((model_centre.y - 20.0).abs() < 1e-9, "{model_centre:?}");
}
#[test]
pub(crate) fn view_target_is_the_fallback_anchor_when_view_center_is_zero() {
    // Files that populate only group 17/27 must keep working: a zero view
    // centre falls back to the 3D target's x/y as the model anchor.
    let mut vp = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    vp.view_center = acadrust::types::Vector3::ZERO;
    let doc = acadrust::CadDocument::new();
    let pv = paper_viewport(&vp, &doc).expect("id 2 is a content viewport");
    assert_eq!(pv.completeness, Completeness::Complete);
    let model_centre = pv.model_to_paper.apply_point(Point3 {
        x: 50.0,
        y: 25.0,
        z: 0.0,
    });
    assert!((model_centre.x - 10.0).abs() < 1e-9, "{model_centre:?}");
    assert!((model_centre.y - 20.0).abs() < 1e-9, "{model_centre:?}");
}
#[test]
pub(crate) fn sheet_viewport_is_not_a_content_viewport_and_off_state_is_imported() {
    let doc = acadrust::CadDocument::new();
    let mut sheet = top_viewport((0.0, 0.0), 100.0, 100.0, 100.0, (0.0, 0.0));
    sheet.id = 1;
    assert!(paper_viewport(&sheet, &doc).is_none(), "id 1 is the sheet");

    // Legacy on bit clear (DXF group 90 `0x8000` clear): off, but still a real
    // viewport row so its clip/frame survive.
    let mut off = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    off.status.is_on = false;
    let pv = paper_viewport(&off, &doc).expect("an off viewport is a content row");
    assert!(pv.off, "the cleared on bit imports as off");
    assert_eq!(
        pv.frame, None,
        "the frame link is resolved by the later pass"
    );
    assert_eq!(pv.completeness, Completeness::Complete);

    // Explicit off bit (DXF group 90 `0x20000`) while the legacy on bit stays
    // set: the explicit off flag wins.
    let mut explicit = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    explicit.status.is_on = true;
    explicit.status.is_off = true;
    assert!(
        paper_viewport(&explicit, &doc)
            .expect("explicit off is a content row")
            .off,
        "the 0x20000 off bit must not be ignored"
    );

    // DXF group 68 (`dxf_status`): 0 = off, -1 = on but not active, positive =
    // on/active stacking order.
    let mut group_68_off = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    group_68_off.dxf_status = Some(0);
    assert!(
        paper_viewport(&group_68_off, &doc)
            .expect("group-68 off is a content row")
            .off,
        "group 68 = 0 is off"
    );
    let mut group_68_inactive = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    group_68_inactive.dxf_status = Some(-1);
    assert!(
        !paper_viewport(&group_68_inactive, &doc)
            .expect("group-68 -1 is a content row")
            .off,
        "group 68 = -1 is on but not active, not off"
    );
    let mut group_68_active = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    group_68_active.dxf_status = Some(3);
    assert!(
        !paper_viewport(&group_68_active, &doc)
            .expect("group-68 positive is a content row")
            .off,
        "group 68 > 0 is on and active"
    );

    // HIDEPLOT is independent of off: a hidden-plot on viewport keeps off false
    // and stores hide_plot true.
    let mut hidden = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    hidden.status.hide_plot = true;
    let pv = paper_viewport(&hidden, &doc).expect("hide-plot viewport is a content row");
    assert!(pv.hide_plot);
    assert!(!pv.off);
}
#[test]
pub(crate) fn imported_off_viewport_stays_in_the_layout_and_reports_shade_plot() {
    let mut doc = document_with_viewport(
        None,
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    // Mark the only content viewport off through the explicit group-90 bit and
    // give it a shade plot selection that this build must report, not drop.
    for entity in doc.entities_mut() {
        if let EntityType::Viewport(viewport) = entity {
            if viewport.id != 1 {
                viewport.status.is_on = true;
                viewport.status.is_off = true;
                viewport.shade_plot_mode = 1;
            }
        }
    }
    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    assert!(viewport.off, "an off viewport is kept as a row");
    let codes: Vec<&str> = drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(
        codes.contains(&"import.viewport_shade_plot_unsupported"),
        "the shade plot selection is reported: {codes:?}"
    );
}
#[test]
pub(crate) fn imported_maxactvp_is_stored_and_out_of_range_is_reported() {
    let mut doc = document_with_viewport(
        None,
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    doc.header.max_active_viewports = 32;
    let drawing = import_document(&doc);
    assert_eq!(drawing.database.max_act_viewports(), 32);

    let mut bad = document_with_viewport(
        None,
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    bad.header.max_active_viewports = 300;
    let drawing = import_document(&bad);
    assert_eq!(
        drawing.database.max_act_viewports(),
        cad_db::DEFAULT_MAX_ACT_VIEWPORTS,
        "out-of-range source value is not stored"
    );
    let codes: Vec<&str> = drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(
        codes.contains(&"import.maxactvp_out_of_range"),
        "the invalid header value is reported: {codes:?}"
    );
}
#[test]
pub(crate) fn rotated_viewport_is_partial_with_a_twist_reason() {
    let mut vp = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    vp.twist_angle = std::f64::consts::FRAC_PI_4;
    let doc = acadrust::CadDocument::new();
    let pv = paper_viewport(&vp, &doc).expect("still a content viewport");
    match &pv.completeness {
        Completeness::Partial(reasons) => {
            assert!(reasons.iter().any(|r| r.contains("twist")), "{reasons:?}");
        }
        other => panic!("expected Partial, got {other:?}"),
    }
    // The four-corner rectangle is still present (the representation layer
    // will refuse it with `viewport.twisted_transform`, never square it off).
    assert_eq!(pv.clip.len(), 4);
}
#[test]
pub(crate) fn non_perpendicular_view_is_partial_with_an_off_plane_reason() {
    let mut vp = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    vp.view_direction = acadrust::types::Vector3::new(1.0, 0.0, 1.0);
    let doc = acadrust::CadDocument::new();
    let pv = paper_viewport(&vp, &doc).unwrap();
    match &pv.completeness {
        Completeness::Partial(reasons) => {
            assert!(
                reasons.iter().any(|r| r.contains("perpendicular")),
                "{reasons:?}"
            );
        }
        other => panic!("expected Partial, got {other:?}"),
    }
}
// ---- VPCLIP / MVIEW clip boundary: the file's own polygon ----
/// A paper polygon as the point list a viewport clip stores.
pub(crate) fn polygon(points: &[(f64, f64)]) -> Vec<Point3> {
    points.iter().map(|(x, y)| paper_corner(*x, *y)).collect()
}
/// The L-shaped boundary used by the polygon tests: five vertices, one concave
/// corner, counter-clockwise.
pub(crate) fn l_shape() -> Vec<Point3> {
    polygon(&[
        (0.0, 0.0),
        (100.0, 0.0),
        (100.0, 25.0),
        (50.0, 60.0),
        (0.0, 50.0),
    ])
}
/// The stored refusal code of a `Partial` viewport: the reason's code prefix.
pub(crate) fn refusal_code(viewport: &cad_db::PaperViewport) -> &str {
    match &viewport.completeness {
        Completeness::Partial(reasons) => reasons[0]
            .split_once(": ")
            .map(|(code, _)| code)
            .unwrap_or_else(|| panic!("a refusal reason names its code: {reasons:?}")),
        other => panic!("expected Partial, got {other:?}"),
    }
}
/// A document holding the given boundary entity (reached by handle) plus one
/// content viewport on `Layout1`'s paper block.
pub(crate) fn document_with_viewport(
    boundary: Option<acadrust::EntityType>,
    mut viewport: acadrust::entities::Viewport,
) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    if let Some(entity) = boundary {
        let handle = doc
            .add_entity(entity)
            .expect("the boundary entity is accepted");
        viewport.clip_boundary_handle = handle;
    }
    doc.add_entity_to_layout(EntityType::Viewport(Box::new(viewport)), "Layout1")
        .expect("the viewport is added to the paper layout");
    doc
}
/// Import an in-memory acadrust document.
///
/// Bytes are irrelevant here: the contract under test is
/// `read_layouts`/`read_entities`, and a writer/parser round trip would add a
/// second system whose behaviour could mask a clip bug (the same reason the
/// layout-order tests build the document in memory).
pub(crate) fn import_document(doc: &acadrust::CadDocument) -> ImportedDrawing {
    let request = request(Vec::new());
    ImporterBuilder::new(&request, doc, ReadStats::default(), compute_identity(&[]))
        .run()
        .expect("the in-memory document imports")
}
/// The single content viewport of the imported drawing.
pub(crate) fn only_viewport(drawing: &ImportedDrawing) -> &cad_db::PaperViewport {
    let mut viewports = drawing
        .database
        .layouts()
        .flat_map(|layout| layout.viewports.iter());
    let viewport = viewports.next().expect("one content viewport was imported");
    assert!(viewports.next().is_none(), "exactly one content viewport");
    viewport
}

#[test]
pub(crate) fn polygonal_clip_boundary_imports_as_that_polygon_and_is_drawn() {
    // A five-vertex L-shaped VPCLIP boundary: the file's own polygon, not its
    // envelope and not the viewport rectangle.
    let doc = document_with_viewport(
        Some(EntityType::LwPolyline(closed_polyline(&[
            (0.0, 0.0),
            (100.0, 0.0),
            (100.0, 25.0),
            (50.0, 60.0),
            (0.0, 50.0),
        ]))),
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);

    assert_eq!(viewport.completeness, Completeness::Complete);
    assert_eq!(viewport.clip, l_shape());
    // Nothing about the clip is downgraded in the report.
    let codes: Vec<&str> = drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(
        !codes.iter().any(|code| code.contains("viewport")),
        "a stored polygon must not report a viewport loss: {codes:?}"
    );

    // ...and the representation layer reads the stored points as a supported
    // simple polygon, not as a rectangle and not as `viewport.complex_clip`.
    let state = cad_representation::layout::viewport_transform(viewport);
    let cad_representation::layout::ViewportState::Supported(transform) = state else {
        panic!("the polygon clip is drawable, got {state:?}");
    };
    assert_eq!(transform.paper_clip.as_rect(), None, "not squared off");
    assert_eq!(
        transform.paper_clip.boundary(),
        l_shape()
            .iter()
            .map(|point| [point.x, point.y])
            .collect::<Vec<_>>()
            .as_slice()
    );
}
#[test]
pub(crate) fn axis_aligned_clip_boundary_is_byte_identical_to_the_plain_rectangle() {
    // The pre-polygon reader stored the four canonical corners; a rectangular
    // VPCLIP boundary must keep producing exactly those bytes.
    let plain = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    let empty = acadrust::CadDocument::new();
    let expected = paper_viewport(&plain, &empty)
        .expect("a content viewport")
        .clip;
    assert_eq!(expected, rectangle(0.0, 0.0, 100.0, 50.0));

    let doc = document_with_viewport(
        Some(EntityType::LwPolyline(closed_polyline(&[
            (0.0, 0.0),
            (100.0, 0.0),
            (100.0, 50.0),
            (0.0, 50.0),
        ]))),
        plain,
    );
    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    assert_eq!(viewport.completeness, Completeness::Complete);
    assert_eq!(
        viewport.clip, expected,
        "a rectangular boundary stores the same four corners as the viewport rectangle"
    );
    let state = cad_representation::layout::viewport_transform(viewport);
    let cad_representation::layout::ViewportState::Supported(transform) = state else {
        panic!("the rectangle clip is drawable, got {state:?}");
    };
    assert_eq!(
        transform.paper_clip.as_rect(),
        Some(([0.0, 0.0], [100.0, 50.0])),
        "a rectangle keeps the dedicated half-plane clipper path"
    );
}
#[test]
pub(crate) fn clockwise_rectangular_clip_boundary_still_canonicalizes() {
    // Files do not promise a winding order; the stored bytes are the canonical
    // counter-clockwise corners either way.
    let doc = document_with_viewport(
        Some(EntityType::LwPolyline(closed_polyline(&[
            (0.0, 0.0),
            (0.0, 50.0),
            (100.0, 50.0),
            (100.0, 0.0),
        ]))),
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    assert_eq!(viewport.completeness, Completeness::Complete);
    assert_eq!(viewport.clip, rectangle(0.0, 0.0, 100.0, 50.0));
}
#[test]
pub(crate) fn rotated_clip_boundary_imports_as_a_polygon_not_a_rectangle() {
    // A rotated square uses no corner of its envelope that a rectangle check
    // could accept, so it must arrive as four polygon vertices.
    let doc = document_with_viewport(
        Some(EntityType::LwPolyline(closed_polyline(&[
            (50.0, 0.0),
            (100.0, 50.0),
            (50.0, 100.0),
            (0.0, 50.0),
        ]))),
        top_viewport((50.0, 50.0), 100.0, 100.0, 5000.0, (10.0, 20.0)),
    );
    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    assert_eq!(viewport.completeness, Completeness::Complete);
    assert_eq!(
        viewport.clip,
        polygon(&[(50.0, 0.0), (100.0, 50.0), (50.0, 100.0), (0.0, 50.0)])
    );
    let state = cad_representation::layout::viewport_transform(viewport);
    let cad_representation::layout::ViewportState::Supported(transform) = state else {
        panic!("a rotated square is a simple polygon, got {state:?}");
    };
    assert_eq!(transform.paper_clip.as_rect(), None);
}
#[test]
pub(crate) fn dangling_clip_boundary_handle_is_refused_by_name() {
    // The handle references no entity. The viewport keeps its own rectangle as
    // data but is `Partial`, so the representation refuses it instead of
    // drawing a full rectangle over a clipped window.
    let vp = viewport_with_dangling_clip();
    let doc = acadrust::CadDocument::new();
    let pv = paper_viewport(&vp, &doc).expect("still a content viewport");
    assert_eq!(refusal_code(&pv), viewport_clip_reason::UNRESOLVED);
    assert_eq!(pv.clip, rectangle(0.0, 0.0, 100.0, 50.0));
    assert!(matches!(
        cad_representation::layout::viewport_transform(&pv),
        cad_representation::layout::ViewportState::Unsupported(_)
    ));
}
#[test]
pub(crate) fn circle_clip_boundary_is_refused_because_chording_would_invent_geometry() {
    let mut circle = acadrust::entities::Circle::new();
    circle.center = acadrust::types::Vector3::new(50.0, 25.0, 0.0);
    circle.radius = 25.0;
    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    circle.common.handle = acadrust::types::Handle::NULL;
    let mut doc = acadrust::CadDocument::new();
    let handle = doc
        .add_entity(EntityType::Circle(circle))
        .expect("the circle is accepted");
    viewport.clip_boundary_handle = handle;
    let pv = paper_viewport(&viewport, &doc).expect("still a content viewport");
    assert_eq!(refusal_code(&pv), viewport_clip_reason::UNSUPPORTED_ENTITY);
    // The message names the class and says why it is not approximated.
    let Completeness::Partial(reasons) = &pv.completeness else {
        panic!("expected Partial, got {:?}", pv.completeness);
    };
    assert!(reasons[0].contains("AcDbCircle"), "{reasons:?}");
    assert!(reasons[0].contains("chorded"), "{reasons:?}");
    assert_eq!(pv.clip, rectangle(0.0, 0.0, 100.0, 50.0));
}

// ---- DXF 331 VP Freeze import and unmodeled per-viewport state ----

fn layer_with_handle(name: &str, handle: u64) -> acadrust::tables::Layer {
    let mut layer = acadrust::tables::Layer::new(name);
    layer.handle = acadrust::types::Handle::new(handle);
    layer
}

fn layer_id_named(drawing: &ImportedDrawing, name: &str) -> LayerId {
    drawing
        .database
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("imported layer {name:?} exists"))
        .id
}

fn diagnostic_codes(drawing: &ImportedDrawing) -> Vec<&str> {
    drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}

fn imported_viewports(drawing: &ImportedDrawing) -> Vec<&cad_db::PaperViewport> {
    drawing
        .database
        .layouts()
        .flat_map(|layout| layout.viewports.iter())
        .collect()
}

#[test]
pub(crate) fn dxf_331_frozen_layers_import_as_per_viewport_overrides_across_viewports_and_layers() {
    let mut doc = acadrust::CadDocument::new();
    let walls = layer_with_handle("WALLS", 0x50);
    let dims = layer_with_handle("DIMS", 0x51);
    let walls_handle = walls.handle;
    let dims_handle = dims.handle;
    doc.layers.add_or_replace(walls);
    doc.layers.add_or_replace(dims);

    let mut frozen_both = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    frozen_both.id = 2;
    frozen_both.frozen_layers = vec![walls_handle, dims_handle];
    let mut frozen_dims = top_viewport((50.0, 75.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    frozen_dims.id = 3;
    frozen_dims.frozen_layers = vec![dims_handle];
    let mut thawed = top_viewport((50.0, 125.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    thawed.id = 4;
    thawed.frozen_layers = Vec::new();

    doc.add_entity_to_layout(EntityType::Viewport(Box::new(frozen_both)), "Layout1")
        .expect("first content viewport");
    doc.add_entity_to_layout(EntityType::Viewport(Box::new(frozen_dims)), "Layout1")
        .expect("second content viewport");
    doc.add_entity_to_layout(EntityType::Viewport(Box::new(thawed)), "Layout1")
        .expect("third content viewport");

    let drawing = import_document(&doc);
    let viewports = imported_viewports(&drawing);
    assert_eq!(viewports.len(), 3);
    let walls_id = layer_id_named(&drawing, "WALLS");
    let dims_id = layer_id_named(&drawing, "DIMS");

    assert_eq!(
        viewports[0].layer_overrides.get(&walls_id),
        Some(&true),
        "DXF 331 freezes WALLS in viewport 0"
    );
    assert_eq!(viewports[0].layer_overrides.get(&dims_id), Some(&true));
    assert_eq!(viewports[0].layer_overrides.len(), 2);

    assert_eq!(viewports[1].layer_overrides.get(&walls_id), None);
    assert_eq!(
        viewports[1].layer_overrides.get(&dims_id),
        Some(&true),
        "the same layer can be frozen in one viewport only"
    );
    assert!(
        viewports[2].layer_overrides.is_empty(),
        "a layer absent from 331 stays at its default (not overridden)"
    );
    for viewport in &viewports {
        assert_eq!(
            viewport.completeness,
            Completeness::Complete,
            "a fully resolved 331 list is real imported state"
        );
    }
    assert!(
        !diagnostic_codes(&drawing)
            .iter()
            .any(|code| code.contains("viewport_frozen")),
        "resolved 331 handles report no viewport loss: {:?}",
        diagnostic_codes(&drawing)
    );
}

#[test]
pub(crate) fn dangling_dxf_331_frozen_layer_handle_keeps_known_overrides_and_is_reported() {
    let mut doc = acadrust::CadDocument::new();
    let walls = layer_with_handle("WALLS", 0x50);
    let walls_handle = walls.handle;
    doc.layers.add_or_replace(walls);

    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    viewport.id = 2;
    viewport.frozen_layers = vec![walls_handle, acadrust::types::Handle::new(0x999)];
    doc.add_entity_to_layout(EntityType::Viewport(Box::new(viewport)), "Layout1")
        .expect("content viewport");

    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    let walls_id = layer_id_named(&drawing, "WALLS");
    assert_eq!(
        viewport.layer_overrides.get(&walls_id),
        Some(&true),
        "resolved handles are still imported"
    );
    assert_eq!(
        viewport.layer_overrides.len(),
        1,
        "a dangling handle never invents an override"
    );
    let Completeness::Partial(reasons) = &viewport.completeness else {
        panic!("expected Partial, got {:?}", viewport.completeness);
    };
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains(viewport_reason::FROZEN_LAYER_UNRESOLVED)),
        "{reasons:?}"
    );
    let codes = diagnostic_codes(&drawing);
    assert!(
        codes.contains(&viewport_reason::FROZEN_LAYER_UNRESOLVED),
        "the dangling layer handle is a stable diagnostic: {codes:?}"
    );
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
pub(crate) fn xrecord_layer_property_overrides_are_reported_and_keep_the_vp_freeze() {
    use acadrust::objects::{KnownXRecordKind, XRecordValue};

    let mut doc = acadrust::CadDocument::new();
    let walls = layer_with_handle("WALLS", 0x50);
    let walls_handle = walls.handle;
    doc.layers.add_or_replace(walls);

    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    viewport.id = 2;
    viewport.frozen_layers = vec![walls_handle];
    let viewport_handle = doc
        .add_entity_to_layout(EntityType::Viewport(Box::new(viewport)), "Layout1")
        .expect("content viewport");

    assert!(doc.set_layer_viewport_override(
        walls_handle,
        KnownXRecordKind::LayerViewportColorOverride,
        viewport_handle,
        XRecordValue::Int32(0x00FF0000),
    ));
    assert!(doc.set_layer_viewport_override(
        walls_handle,
        KnownXRecordKind::LayerViewportLinetypeOverride,
        viewport_handle,
        XRecordValue::Handle(acadrust::types::Handle::new(0x60)),
    ));
    assert!(doc.set_layer_viewport_override(
        walls_handle,
        KnownXRecordKind::LayerViewportLineweightOverride,
        viewport_handle,
        XRecordValue::Int32(35),
    ));
    assert!(doc.set_layer_viewport_override(
        walls_handle,
        KnownXRecordKind::LayerViewportAlphaOverride,
        viewport_handle,
        XRecordValue::Int32(0x33),
    ));

    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    let walls_id = layer_id_named(&drawing, "WALLS");
    assert_eq!(
        viewport.layer_overrides.get(&walls_id),
        Some(&true),
        "the real 331 freeze is not discarded by the unsupported property overrides"
    );
    let codes = diagnostic_codes(&drawing);
    for expected in [
        viewport_reason::LAYER_COLOR_OVERRIDE_UNSUPPORTED,
        viewport_reason::LAYER_LINETYPE_OVERRIDE_UNSUPPORTED,
        viewport_reason::LAYER_LINEWEIGHT_OVERRIDE_UNSUPPORTED,
        viewport_reason::LAYER_TRANSPARENCY_OVERRIDE_UNSUPPORTED,
    ] {
        assert!(
            codes.contains(&expected),
            "missing {expected} in {codes:?}"
        );
    }
    assert!(
        matches!(viewport.completeness, Completeness::Partial(_)),
        "unmodeled overrides make the viewport Partial"
    );
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
pub(crate) fn viewport_style_sheet_is_reported_not_applied() {
    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    viewport.id = 2;
    viewport.style_sheet = "monochrome.ctb".into();
    let doc = document_with_viewport(None, viewport);
    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    assert_eq!(
        refusal_code(viewport),
        viewport_reason::STYLE_SHEET_UNSUPPORTED,
        "the plot style sheet is named explicitly"
    );
    let codes = diagnostic_codes(&drawing);
    assert!(codes.contains(&viewport_reason::STYLE_SHEET_UNSUPPORTED), "{codes:?}");
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
pub(crate) fn every_viewport_loss_reason_becomes_a_diagnostic() {
    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    viewport.id = 2;
    viewport.twist_angle = std::f64::consts::FRAC_PI_4;
    viewport.style_sheet = "acad.ctb".into();
    viewport.frozen_layers = vec![acadrust::types::Handle::new(0x777)];
    let doc = document_with_viewport(None, viewport);
    let drawing = import_document(&doc);
    let codes = diagnostic_codes(&drawing);
    for expected in [
        "import.viewport_unsupported",
        viewport_reason::STYLE_SHEET_UNSUPPORTED,
        viewport_reason::FROZEN_LAYER_UNRESOLVED,
    ] {
        assert!(
            codes.contains(&expected),
            "missing {expected} in {codes:?}"
        );
    }
}

#[test]
pub(crate) fn dwg_round_trip_reports_the_same_unmodeled_viewport_overrides() {
    use acadrust::objects::{KnownXRecordKind, XRecordValue};

    let mut doc = acadrust::CadDocument::new();
    let walls = layer_with_handle("WALLS", 0x50);
    let walls_handle = walls.handle;
    doc.layers.add_or_replace(walls);

    // DWG keeps no viewport IDs; acadrust numbers the overall paper-space
    // viewport as 1 and the authored viewports after it. A synthetic file needs
    // that overall sheet viewport too, otherwise the lone content viewport is
    // renumbered to 1 on read and the importer rightly treats it as the sheet
    // rather than a model window (leaving its override with no target content
    // viewport, reported as `import.viewport_layer_override_unresolved`).
    let mut sheet = top_viewport((0.0, 0.0), 100.0, 100.0, 100.0, (0.0, 0.0));
    sheet.id = 1;
    doc.add_entity_to_layout(EntityType::Viewport(Box::new(sheet)), "Layout1")
        .expect("overall paper-space viewport");
    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    viewport.id = 2;
    let viewport_handle = doc
        .add_entity_to_layout(EntityType::Viewport(Box::new(viewport)), "Layout1")
        .expect("content viewport");
    assert!(doc.set_layer_viewport_override(
        walls_handle,
        KnownXRecordKind::LayerViewportColorOverride,
        viewport_handle,
        XRecordValue::Int32(0x0000FF00),
    ));

    let bytes = acadrust::DwgWriter::write_to_vec(&doc).expect("write synthetic DWG");
    let drawing = AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("the synthetic DWG imports");
    let codes: Vec<&str> = drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(
        codes.contains(&viewport_reason::LAYER_COLOR_OVERRIDE_UNSUPPORTED),
        "a DWG carries the same unmodeled override report: {codes:?}"
    );
}
