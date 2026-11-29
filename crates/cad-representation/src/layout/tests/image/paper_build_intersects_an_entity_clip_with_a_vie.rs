#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn paper_build_intersects_an_entity_clip_with_a_viewport_cut() {
    // Entity clip: the bottom strip of the image, model y in [20, 2020]
    // (texture v in [0, 0.1]) across the full width. In paper space it is
    // [50,250]x[25,45]; the viewport cuts it to [50,100]x[25,45], so the
    // surviving v stays at most 0.1. Dropping the entity clip (the old
    // behaviour) would have stretched to the full quad's v = 0.125.
    let clip: std::sync::Arc<[ImageVertex]> = std::sync::Arc::from(
        vec![
            ImageVertex {
                position: p(10.0, 20.0),
                uv: [0.0, 0.0],
            },
            ImageVertex {
                position: p(20010.0, 20.0),
                uv: [1.0, 0.0],
            },
            ImageVertex {
                position: p(20010.0, 2020.0),
                uv: [1.0, 0.1],
            },
            ImageVertex {
                position: p(10.0, 2020.0),
                uv: [0.0, 0.1],
            },
        ]
        .into_boxed_slice(),
    );
    let db = clipped_image_layout();
    let mut registry = ProviderRegistry::with_default_provider();
    registry
        .register(Box::new(ClippedImageProvider { clip }))
        .unwrap();
    let rep = build_paper_space(&registry, &db, LayoutId(1), &context(), &|_| true).unwrap();
    // The intersection of two convex polygons is exact, not a degradation.
    assert_eq!(rep.completeness, Completeness::Complete);
    let polygon = rep
        .fragments
        .iter()
        .find_map(|f| match &f.primitive {
            DisplayPrimitive::Image { clip, .. } => clip.clone(),
            _ => None,
        })
        .expect("the intersected image carries its polygon");
    assert_eq!(polygon.len(), 4);
    let max_v = polygon.iter().map(|v| v.uv[1]).fold(f64::MIN, f64::max);
    assert!(
        (max_v - 0.1).abs() < 1e-9,
        "the entity clip's v=0.1 edge must survive, not the full quad's 0.125: {max_v}"
    );
    // The viewport cut still applies: no vertex escapes the window.
    for v in polygon.iter() {
        assert!(v.position.x <= 100.0 + 1e-9, "{:?}", v.position);
        assert!(v.position.y <= 50.0 + 1e-9, "{:?}", v.position);
    }
}
#[test]
pub(crate) fn paper_build_keeps_a_non_convex_entity_clip_and_reports_it() {
    // A concave "chevron" in model space; a provider contract violation, but
    // the paper build must not silently widen or drop it.
    let clip: std::sync::Arc<[ImageVertex]> = std::sync::Arc::from(
        vec![
            ImageVertex {
                position: p(10.0, 20.0),
                uv: [0.0, 0.0],
            },
            ImageVertex {
                position: p(20010.0, 20.0),
                uv: [1.0, 0.0],
            },
            ImageVertex {
                position: p(10010.0, 10020.0),
                uv: [0.5, 0.5],
            },
            ImageVertex {
                position: p(20010.0, 20020.0),
                uv: [1.0, 1.0],
            },
            ImageVertex {
                position: p(10.0, 20020.0),
                uv: [0.0, 1.0],
            },
        ]
        .into_boxed_slice(),
    );
    let db = clipped_image_layout();
    let mut registry = ProviderRegistry::with_default_provider();
    registry
        .register(Box::new(ClippedImageProvider { clip }))
        .unwrap();
    let rep = build_paper_space(&registry, &db, LayoutId(1), &context(), &|_| true).unwrap();
    assert!(matches!(rep.completeness, Completeness::Partial(_)));
    assert!(rep.diagnostics.iter().any(|d| {
        d.code == "representation.viewport_clip_partial"
            && d.message
                .contains(clip_reason::IMAGE_INTERSECTION_UNSUPPORTED)
    }));
    // The entity clip is preserved unchanged (never widened to the window).
    let polygon = rep
        .fragments
        .iter()
        .find_map(|f| match &f.primitive {
            DisplayPrimitive::Image { clip, .. } => clip.clone(),
            _ => None,
        })
        .expect("the entity clip is kept");
    assert_eq!(polygon.len(), 5);
}
