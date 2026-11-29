#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn self_intersecting_clip_boundary_is_refused_by_name() {
    // A bow tie that uses the four corners of its envelope: it must not be
    // squared off into a rectangle and must not be stored as a polygon.
    let doc = document_with_viewport(
        Some(EntityType::LwPolyline(closed_polyline(&[
            (0.0, 0.0),
            (100.0, 50.0),
            (100.0, 0.0),
            (0.0, 50.0),
        ]))),
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    let pv = paper_viewport(
        match doc
            .entities()
            .find(|e| matches!(e, EntityType::Viewport(_)))
        {
            Some(EntityType::Viewport(viewport)) => viewport,
            other => panic!("the document holds one viewport, got {other:?}"),
        },
        &doc,
    )
    .expect("still a content viewport");
    assert_eq!(refusal_code(&pv), viewport_clip_reason::SELF_INTERSECTING);
    assert_eq!(
        pv.clip,
        rectangle(0.0, 0.0, 100.0, 50.0),
        "the refused viewport keeps its own rectangle as data, never a guess"
    );
    assert!(
        matches!(
            cad_representation::layout::viewport_transform(&pv),
            cad_representation::layout::ViewportState::Unsupported(_)
        ),
        "a refused boundary is never drawn as a rectangle"
    );
}
#[test]
pub(crate) fn arc_clip_boundary_is_refused_by_name() {
    let mut polyline = closed_polyline(&[(0.0, 0.0), (100.0, 0.0), (100.0, 50.0), (0.0, 50.0)]);
    polyline.vertices[0].bulge = 0.5;
    let doc = document_with_viewport(
        Some(EntityType::LwPolyline(polyline)),
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    assert_eq!(refusal_code(viewport), viewport_clip_reason::CURVED);
    assert_eq!(viewport.clip, rectangle(0.0, 0.0, 100.0, 50.0));
}
#[test]
pub(crate) fn curve_fitted_clip_boundary_polyline_is_refused_by_name() {
    // A 2D POLYLINE flagged curve-fit draws a fitted curve; its vertices are
    // control points, so they are not the boundary.
    let mut polyline = acadrust::entities::Polyline2D::new();
    polyline.vertices.extend(
        [(0.0, 0.0), (100.0, 0.0), (100.0, 50.0), (0.0, 50.0)].map(|(x, y)| {
            acadrust::entities::Vertex2D::new(acadrust::types::Vector3::new(x, y, 0.0))
        }),
    );
    polyline.flags =
        acadrust::entities::PolylineFlags::CLOSED | acadrust::entities::PolylineFlags::CURVE_FIT;
    let doc = document_with_viewport(
        Some(EntityType::Polyline2D(polyline)),
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    let drawing = import_document(&doc);
    assert_eq!(
        refusal_code(only_viewport(&drawing)),
        viewport_clip_reason::CURVED
    );
}
#[test]
pub(crate) fn heavy_polyline_clip_boundary_imports_as_a_polygon() {
    // R2000-era writers store the boundary as a 2D POLYLINE (OCS vertices, no
    // bulges); it carries the same polygon as the LWPOLYLINE form.
    let mut polyline = acadrust::entities::Polyline2D::new();
    polyline.vertices.extend(
        [
            (0.0, 0.0),
            (100.0, 0.0),
            (100.0, 25.0),
            (50.0, 60.0),
            (0.0, 50.0),
        ]
        .map(|(x, y)| acadrust::entities::Vertex2D::new(acadrust::types::Vector3::new(x, y, 0.0))),
    );
    polyline.flags = acadrust::entities::PolylineFlags::CLOSED;
    let doc = document_with_viewport(
        Some(EntityType::Polyline2D(polyline)),
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    assert_eq!(viewport.completeness, Completeness::Complete);
    assert_eq!(viewport.clip, l_shape());
}
#[test]
pub(crate) fn open_clip_boundary_polyline_is_refused_by_name() {
    // A viewport clip must be a closed region; an open polyline is not one.
    let mut polyline = closed_polyline(&[(0.0, 0.0), (100.0, 0.0), (100.0, 50.0), (0.0, 50.0)]);
    polyline.is_closed = false;
    let doc = document_with_viewport(
        Some(EntityType::LwPolyline(polyline)),
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    let drawing = import_document(&doc);
    assert_eq!(
        refusal_code(only_viewport(&drawing)),
        viewport_clip_reason::NOT_CLOSED
    );
}
#[test]
pub(crate) fn degenerate_clip_boundary_is_refused_by_name() {
    // Two distinct vertices and a repeated close: no polygon exists.
    let doc = document_with_viewport(
        Some(EntityType::LwPolyline(closed_polyline(&[
            (0.0, 0.0),
            (100.0, 0.0),
            (0.0, 0.0),
        ]))),
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    let drawing = import_document(&doc);
    assert_eq!(
        refusal_code(only_viewport(&drawing)),
        viewport_clip_reason::DEGENERATE
    );
}
#[test]
pub(crate) fn tilted_clip_boundary_plane_is_refused_by_name() {
    // A tilted OCS is not the paper plane; its projection is not the stored
    // polygon, so it must not be accepted as one.
    let mut polyline = closed_polyline(&[(0.0, 0.0), (100.0, 0.0), (100.0, 50.0), (0.0, 50.0)]);
    polyline.normal = acadrust::types::Vector3::new(0.0, 0.5, 0.866_025_403_784_438_6);
    let doc = document_with_viewport(
        Some(EntityType::LwPolyline(polyline)),
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    let drawing = import_document(&doc);
    assert_eq!(
        refusal_code(only_viewport(&drawing)),
        viewport_clip_reason::NON_PLANAR
    );
}
#[test]
pub(crate) fn the_import_report_names_the_clip_refusal_and_the_drawing_is_partial() {
    // A refusal must be visible in the report with its own code, and the drawing
    // must not claim `Complete`.
    let mut polyline = closed_polyline(&[(0.0, 0.0), (100.0, 0.0), (100.0, 50.0), (0.0, 50.0)]);
    polyline.vertices[0].bulge = 0.5;
    let doc = document_with_viewport(
        Some(EntityType::LwPolyline(polyline)),
        top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0)),
    );
    let drawing = import_document(&doc);
    let diagnostic = drawing
        .report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == viewport_clip_reason::CURVED)
        .unwrap_or_else(|| {
            panic!(
                "the report names the refusal: {:?}",
                drawing
                    .report
                    .diagnostics
                    .iter()
                    .map(|diagnostic| diagnostic.code.as_str())
                    .collect::<Vec<_>>()
            )
        });
    assert!(diagnostic.message.contains("viewport 2"), "{diagnostic:?}");
    assert!(
        !matches!(drawing.report.completeness, Completeness::Complete),
        "a refused boundary is a declared loss"
    );
    // The AcDbViewport capability row is Partial too: its frame is not the
    // file's clipped frame.
    let capability = drawing
        .report
        .capabilities
        .iter()
        .find(|capability| capability.type_key == "AcDbViewport")
        .expect("the viewport capability row exists");
    assert_ne!(
        capability.semantic,
        SupportStatus::Verified,
        "{capability:?}"
    );
}
#[test]
pub(crate) fn the_boundary_handle_survives_a_real_dxf_write_and_reimport() {
    // acadrust writes the boundary handle as DXF group 340 and reads it back;
    // this pins that the polygon reaches the database through real bytes, not
    // only through an in-memory document.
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
    let bytes = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("the source document writes as DXF text");
    assert!(
        String::from_utf8_lossy(&bytes).contains("VIEWPORT"),
        "the source bytes carry the viewport"
    );
    let drawing = AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("the written bytes import");
    let viewport = only_viewport(&drawing);
    assert_eq!(viewport.clip, l_shape());
    assert_eq!(viewport.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn the_exporter_writes_no_viewport_so_a_polygon_clip_does_not_survive_save_as() {
    // `export` is a v1 lossy Save As of **model space only**: it writes no
    // LAYOUT and no VIEWPORT record, so a paper-space clip boundary cannot
    // round-trip through it (and this test documents that instead of pretending
    // otherwise). The imported polygon itself is checked above.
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
    let imported = import_document(&doc);
    assert_eq!(only_viewport(&imported).clip, l_shape());

    let (bytes, _report) = crate::export::export(&crate::export::ExportRequest {
        database: &imported.database,
        document_id: DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format: crate::export::ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: crate::export::ExportLimits::default(),
        units: None,
    })
    .expect("the imported database exports");
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        !text.contains("VIEWPORT"),
        "v1 exports model space only, so a paper viewport is not written"
    );

    let reimported = AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("the exported bytes import");
    assert!(
        reimported
            .database
            .layouts()
            .all(|layout| layout.viewports.is_empty()),
        "no viewport (and therefore no clip) survives a Save As"
    );
}
