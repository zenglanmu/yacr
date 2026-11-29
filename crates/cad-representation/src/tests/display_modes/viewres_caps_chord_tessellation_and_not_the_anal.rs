#![allow(unused_imports, unused_macros)]
use super::*;

/// `VIEWRES` caps the chord paths it can reach and demonstrably leaves the
/// analytic conic path alone — the declared partiality.
#[test]
pub(crate) fn viewres_caps_chord_tessellation_and_not_the_analytic_conics() {
    let registry = ProviderRegistry::with_default_provider();
    // A big radius so the tolerance-driven segment count is far above the cap.
    let circle = |radius: f64| SemanticGeometry::Circle {
        center: p(0.0, 0.0),
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        radius,
    };
    let coarse = registry
        .build(
            &entity(1, circle(100_000.0)),
            &display_context().with_curve_segments(Some(12)),
        )
        .unwrap();
    assert_eq!(
        coarse.fragments.len(),
        1,
        "a circle is one analytic primitive"
    );
    assert!(
        matches!(coarse.fragments[0].primitive, DisplayPrimitive::Conic(_)),
        "circles stay analytic, so VIEWRES cannot change them (declared)"
    );

    // A bulge arc really is chord-tessellated: the ceiling changes its point
    // count. A half-circle of radius 100 000 needs far more than 6 chords at the
    // display tolerance, so both ceilings are exercised for real.
    let arc = SemanticGeometry::Polyline {
        points: vec![p(-100_000.0, 0.0), p(100_000.0, 0.0)],
        bulges: vec![1.0],
        closed: false,
        width: 0.0,
    };
    let fine = registry
        .build(
            &entity(2, arc.clone()),
            &display_context().with_curve_segments(Some(1000)),
        )
        .unwrap();
    let coarse = registry
        .build(
            &entity(2, arc),
            &display_context().with_curve_segments(Some(6)),
        )
        .unwrap();
    let fine_points = all_line_points(&fine).len();
    let coarse_points = all_line_points(&coarse).len();
    assert!(
        coarse_points < fine_points,
        "a 6-segment ceiling must coarsen the arc: {coarse_points} vs {fine_points}"
    );
    assert_eq!(coarse_points, 7, "6 segments means 7 samples");
}
/// A `VIEWRES` ceiling below the build's floor lowers the floor instead of
/// panicking in `clamp`, and never collapses a closed curve to nothing.
#[test]
pub(crate) fn viewres_floor_keeps_a_closed_curve_drawable() {
    use crate::viewres_segment_ceiling;
    assert_eq!(viewres_segment_ceiling(1), 3);
    assert_eq!(viewres_segment_ceiling(1000), 1000);

    let registry = ProviderRegistry::with_default_provider();
    // The chord fallback is what a low ceiling reaches; a dashed circle takes it
    // through the expansion path, so assert the tessellator itself here.
    let params = cad_geometry::TessellationParams {
        tolerance: 0.6,
        max_segments: 3,
        min_segments: 3,
    };
    let points = cad_geometry::tessellate_geometry(
        &SemanticGeometry::Circle {
            center: p(0.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 1000.0,
        },
        params,
    );
    assert_eq!(points.len(), 4, "a 3-segment circle is a closed triangle");
    let _ = registry;
}
/// The vector-plot path consumes the same `FILL` flag: `FILL ON` plots a filled
/// hatch area, `FILL OFF` plots its boundary as open stroked outlines.
#[test]
pub(crate) fn fill_off_plots_a_hatch_as_an_unfilled_outline() {
    let page = PlotPage {
        width: 100,
        height: 100,
        dpi: crate::MM_PER_INCH,
        pixels_per_mm: 1.0,
        rotation_degrees: 0.0,
        printable_mm: (100.0, 100.0),
        paper_to_pixel: [1.0, 0.0, 0.0, -1.0, 0.0, 100.0],
    };
    let registry = ProviderRegistry::with_default_provider();
    let geometry = solid_hatch();

    let filled = registry
        .build(&entity(1, geometry.clone()), &display_context())
        .unwrap();
    let filled_document = crate::build_vector_document(&filled, &page).unwrap();
    assert!(
        filled_document.paths.iter().any(|path| path.fill.is_some()),
        "FILL ON plots the hatch area filled"
    );

    let outline = registry
        .build(&entity(1, geometry), &display_context().with_fill(false))
        .unwrap();
    let outline_document = crate::build_vector_document(&outline, &page).unwrap();
    assert!(
        outline_document
            .paths
            .iter()
            .all(|path| path.fill.is_none()),
        "FILL OFF plots no filled path"
    );
    assert!(
        outline_document
            .paths
            .iter()
            .any(|path| path.stroke.is_some() && !path.closed),
        "the boundary is plotted as open stroked segments, not as a filled area"
    );
}
