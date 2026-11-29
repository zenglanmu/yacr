#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn display_context() -> RepresentationContext {
    context()
}
/// One filled square HATCH in the world XY plane, with no pattern rows.
pub(crate) fn solid_hatch() -> SemanticGeometry {
    use cad_domain::{
        HatchFill, HatchGeometry, HatchLoop, HatchLoopFlags, HatchPatternType, HatchPlane,
        HatchStyle,
    };
    let loop_ = HatchLoop::new(
        vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]],
        Vec::new(),
        HatchLoopFlags(1),
    );
    let hatch = HatchGeometry::new(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .expect("the square hatch is a valid creation-path boundary");
    SemanticGeometry::Hatch(Box::new(hatch))
}
pub(crate) fn primitives(representation: &DisplayRepresentation) -> Vec<&DisplayPrimitive> {
    representation
        .fragments
        .iter()
        .map(|fragment| &fragment.primitive)
        .collect()
}
pub(crate) fn mesh_count(representation: &DisplayRepresentation) -> usize {
    primitives(representation)
        .iter()
        .filter(|primitive| matches!(primitive, DisplayPrimitive::Mesh(_)))
        .count()
}
pub(crate) fn all_line_points(representation: &DisplayRepresentation) -> Vec<Point3> {
    let mut points = Vec::new();
    for primitive in primitives(representation) {
        match primitive {
            DisplayPrimitive::Lines(line) | DisplayPrimitive::LineSegments(line) => {
                points.extend(line.iter().copied());
            }
            _ => {}
        }
    }
    points
}
/// `FILL OFF` drops the fill and keeps the hatch's own boundary vertices.
#[test]
pub(crate) fn fill_off_draws_a_hatch_as_its_boundary_loops_only() {
    let registry = ProviderRegistry::with_default_provider();
    let geometry = solid_hatch();

    let filled = registry
        .build(&entity(1, geometry.clone()), &display_context())
        .unwrap();
    assert_eq!(
        mesh_count(&filled),
        1,
        "FILL ON draws the solid hatch's fill mesh"
    );

    let outline = registry
        .build(&entity(1, geometry), &display_context().with_fill(false))
        .unwrap();
    assert_eq!(
        outline.fragments.len(),
        1,
        "one boundary loop, one fragment"
    );
    assert_eq!(
        mesh_count(&outline),
        0,
        "FILL OFF draws no fill mesh at all"
    );
    // The boundary is a closed polyline through the hatch's own corners, so the
    // outline keeps every snap point of the filled draw.
    let points = all_line_points(&outline);
    assert_eq!(points.len(), 5, "four corners plus the closing vertex");
    for corner in [p(0.0, 0.0), p(4.0, 0.0), p(4.0, 4.0), p(0.0, 4.0)] {
        assert!(
            points
                .iter()
                .any(|point| (point.x - corner.x).abs() < 1e-9
                    && (point.y - corner.y).abs() < 1e-9),
            "the FILL OFF outline keeps corner {corner:?}"
        );
    }
    assert_eq!(
        outline.completeness,
        Completeness::Complete,
        "an outline-only draw is not a degraded draw"
    );
}
/// A wide polyline under `FILL OFF` draws its band's closed outline, not the
/// centreline and not the filled band.
#[test]
pub(crate) fn fill_off_draws_a_wide_polyline_as_its_stroke_outline() {
    let geometry = SemanticGeometry::Polyline {
        points: vec![p(0.0, 0.0), p(4.0, 0.0)],
        bulges: vec![0.0],
        closed: false,
        width: 2.0,
    };
    let registry = ProviderRegistry::with_default_provider();
    let representation = registry
        .build(&entity(1, geometry), &display_context().with_fill(false))
        .unwrap();
    assert_eq!(
        mesh_count(&representation),
        0,
        "FILL OFF draws the band as an outline, not as triangles"
    );
    assert_eq!(representation.fragments.len(), 1);
    let points = all_line_points(&representation);
    // Two band corners per end, walked forward on one side and back on the
    // other, then closed: 2 + 2 + 1.
    assert_eq!(points.len(), 5, "the outline is one closed loop");
    let has = |x: f64, y: f64| {
        points
            .iter()
            .any(|point| (point.x - x).abs() < 1e-9 && (point.y - y).abs() < 1e-9)
    };
    assert!(
        has(0.0, -1.0) && has(0.0, 1.0),
        "the start cap is the ±half-width pair"
    );
    assert!(
        has(4.0, -1.0) && has(4.0, 1.0),
        "the end cap is the ±half-width pair"
    );
    assert!(
        !points.iter().any(|point| (point.y).abs() < 1e-9),
        "the centreline is not part of the outline"
    );
}
/// A 2D SOLID (`AcDbSolid`) under `FILL OFF` draws its boundary edges, and the
/// shared internal diagonal of the two-triangle mesh is not one of them.
#[test]
pub(crate) fn fill_off_draws_a_2d_solid_as_its_boundary_edges() {
    use cad_domain::Mesh;
    // Two triangles sharing the (0,0)-(4,4) diagonal.
    let mut solid = entity(
        1,
        SemanticGeometry::Mesh(Mesh {
            uvs: Vec::new(),
            texture: None,
            pbr: None,
            vertices: vec![p(0.0, 0.0), p(4.0, 0.0), p(4.0, 4.0), p(0.0, 4.0)],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            normals: Vec::new(),
            face_sources: Vec::new(),
            colors: Vec::new(),
        }),
    );
    solid.object.type_key = "AcDbSolid".into();
    let registry = ProviderRegistry::with_default_provider();

    let filled = registry.build(&solid, &display_context()).unwrap();
    assert_eq!(mesh_count(&filled), 1, "FILL ON draws the SOLID's faces");

    let outline = registry
        .build(&solid, &display_context().with_fill(false))
        .unwrap();
    assert_eq!(mesh_count(&outline), 0);
    let points = all_line_points(&outline);
    assert_eq!(
        points.len(),
        8,
        "four boundary edges, as four endpoint pairs"
    );
    // The diagonal is used by both triangles, so it is not a boundary edge.
    let diagonal = points
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|pair| {
            (pair[0].x - 0.0).abs() < 1e-9
                && (pair[0].y - 0.0).abs() < 1e-9
                && (pair[1].x - 4.0).abs() < 1e-9
                && (pair[1].y - 4.0).abs() < 1e-9
        })
        .count();
    assert_eq!(diagonal, 0, "the internal diagonal must not be drawn");
}
/// A bare mesh (a kernel display mesh, a dimension arrowhead) is **not** a 2D
/// SOLID, so `FILL OFF` leaves it filled: the declared boundary of the rule.
#[test]
pub(crate) fn fill_off_keeps_a_non_solid_mesh_filled() {
    use cad_domain::Mesh;
    let geometry = SemanticGeometry::Mesh(Mesh {
        uvs: Vec::new(),
        texture: None,
        pbr: None,
        vertices: vec![p(0.0, 0.0), p(1.0, 0.0), p(0.0, 1.0)],
        triangles: vec![[0, 1, 2]],
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
    });
    let registry = ProviderRegistry::with_default_provider();
    let representation = registry
        .build(&entity(1, geometry), &display_context().with_fill(false))
        .unwrap();
    assert_eq!(
        mesh_count(&representation),
        1,
        "only AcDbSolid is switched by FILL; a bare mesh stays filled (declared)"
    );
}
pub(crate) fn osifont_context() -> RepresentationContext {
    let mut engine = FontEngine::new();
    engine
        .register(
            "osifont.ttf",
            Arc::from(include_bytes!("../../../../../fonts/osifont.ttf").as_slice()),
        )
        .unwrap();
    engine.set_fallback(vec!["osifont.ttf".into()]);
    display_context().with_fonts(Arc::new(engine))
}
pub(crate) fn text_entity() -> DbEntity {
    let mut text = entity(
        1,
        SemanticGeometry::Text {
            text: "OH".into(),
            position: p(0.0, 0.0),
            style: StyleId(0),
            height: 10.0,
            rotation: 0.0,
            font: Some("osifont.ttf".into()),
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
    );
    text.object.type_key = "AcDbText".into();
    text
}
/// `QTEXT ON` replaces the shaped glyph fragments with exactly one rectangle
/// that covers the same extent.
#[test]
pub(crate) fn qtext_replaces_glyphs_with_one_placeholder_rectangle() {
    let registry = ProviderRegistry::with_default_provider();
    let context = osifont_context();
    let entity = text_entity();

    let glyphs = registry.build(&entity, &context).unwrap();
    assert!(
        glyphs.fragments.len() > 1,
        "the glyph draw has more than one fragment"
    );
    assert!(
        glyphs
            .fragments
            .iter()
            .all(|fragment| !matches!(fragment.primitive, DisplayPrimitive::Lines(_))),
        "SFNT glyphs are filled faces, so the QTEXT box cannot be mistaken for them"
    );
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for fragment in &glyphs.fragments {
        // SFNT glyph faces reach the display as `MeshWithoutEdgeOverlay` (the
        // text-glyph display class), so both mesh variants are sampled here.
        let mesh = match &fragment.primitive {
            DisplayPrimitive::Mesh(mesh) | DisplayPrimitive::MeshWithoutEdgeOverlay(mesh) => mesh,
            _ => continue,
        };
        for vertex in &mesh.vertices {
            min[0] = min[0].min(vertex.x);
            min[1] = min[1].min(vertex.y);
            max[0] = max[0].max(vertex.x);
            max[1] = max[1].max(vertex.y);
        }
    }
    assert!(
        min[0].is_finite() && max[0] > min[0],
        "the glyphs have an extent"
    );

    let quick = registry
        .build(&entity, &context.clone().with_qtext(true))
        .unwrap();
    assert_eq!(
        quick.fragments.len(),
        1,
        "one placeholder for the whole text"
    );
    assert_eq!(mesh_count(&quick), 0, "no glyph faces survive QTEXT");
    let points = all_line_points(&quick);
    assert_eq!(points.len(), 5, "a closed rectangle");
    let xs: Vec<f64> = points.iter().map(|point| point.x).collect();
    let ys: Vec<f64> = points.iter().map(|point| point.y).collect();
    let (box_min_x, box_max_x) = (
        xs.iter().copied().fold(f64::INFINITY, f64::min),
        xs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    );
    let (box_min_y, box_max_y) = (
        ys.iter().copied().fold(f64::INFINITY, f64::min),
        ys.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    );
    assert!(
        (box_min_x - min[0]).abs() < 1e-9,
        "the box starts where the glyphs start"
    );
    assert!(
        (box_max_x - max[0]).abs() < 1e-9,
        "the box ends where the glyphs end"
    );
    assert!(
        (box_min_y - min[1]).abs() < 1e-9,
        "the box baseline matches"
    );
    assert!(
        (box_max_y - max[1]).abs() < 1e-9,
        "the box cap height matches"
    );
}
/// Without a font engine the text has no derivable extent, so `QTEXT` keeps the
/// text primitive and names the gap instead of inventing a width.
#[test]
pub(crate) fn qtext_without_shaping_reports_the_missing_extent_and_draws_nothing_new() {
    let registry = ProviderRegistry::with_default_provider();
    let representation = registry
        .build(&text_entity(), &display_context().with_qtext(true))
        .unwrap();
    assert_eq!(
        representation.fragments.len(),
        1,
        "the unshaped text primitive is kept"
    );
    assert!(matches!(
        representation.fragments[0].primitive,
        DisplayPrimitive::Text { .. }
    ));
    assert_eq!(
        representation.diagnostics.len(),
        1,
        "the missing extent is reported, not silent"
    );
    assert_eq!(representation.diagnostics[0].code, "qtext.extent_unknown");
}
