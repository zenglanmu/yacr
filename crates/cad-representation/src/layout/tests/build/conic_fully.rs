#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn conic_fully_inside_the_window_is_returned_unchanged() {
    let conic = unit_circle(std::f64::consts::TAU);
    let pieces = clip_conic_to_rect(&conic, [0.0, 0.0], [20.0, 20.0]).expect("finite conic");
    assert_eq!(pieces, vec![conic]);
}
#[test]
pub(crate) fn conic_arc_span_is_preserved_when_fully_inside() {
    let mut arc = unit_circle(std::f64::consts::FRAC_PI_2);
    arc.start = std::f64::consts::FRAC_PI_4;
    arc.full = false;
    let pieces = clip_conic_to_rect(&arc, [0.0, 0.0], [20.0, 20.0]).expect("finite conic");
    assert_eq!(
        pieces,
        vec![arc],
        "a visible arc is not widened to a full circle"
    );
}
#[test]
pub(crate) fn non_finite_conic_is_refused_with_the_stable_code() {
    let mut conic = unit_circle(std::f64::consts::TAU);
    conic.major.x = f64::INFINITY;
    let refusal = clip_conic_to_rect(&conic, [0.0, 0.0], [4.0, 3.0])
        .expect_err("non-finite conic cannot be clipped");
    assert_eq!(refusal.reason, clip_reason::CONIC_UNCLIPPABLE);
}
#[test]
pub(crate) fn conic_fully_outside_the_window_is_dropped() {
    let mut conic = unit_circle(std::f64::consts::TAU);
    conic.center = p(100.0, 100.0);
    let pieces = clip_conic_to_rect(&conic, [0.0, 0.0], [2.0, 2.0]).expect("finite conic");
    assert!(pieces.is_empty());
}
#[test]
pub(crate) fn paper_build_clips_circle_geometry_to_the_viewport() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // A large model circle: at 1:100 its paper radius is 55 around paper
    // centre (50,25). That is wider than the 100×50 window's half-width and
    // half-height but smaller than its half-diagonal (55.9), so it crosses all
    // four edges instead of enclosing the window.
    b.insert_entity(model_entity(
        1,
        SemanticGeometry::Circle {
            center: p(10.0, 20.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 5500.0,
        },
        0,
    ))
    .unwrap();
    b.insert_layout(cad_db::Layout {
        id: LayoutId(1),
        name: "L1".into(),
        viewports: vec![four_corner_viewport()],
    })
    .unwrap();
    let db = b.finish().unwrap();

    let registry = ProviderRegistry::with_default_provider();
    let rep = build_paper_space(&registry, &db, LayoutId(1), &context(), &|_| true).unwrap();

    // Exact clipping is not a degradation.
    assert_eq!(rep.completeness, Completeness::Complete);
    let conics: Vec<_> = rep
        .fragments
        .iter()
        .filter_map(|f| match &f.primitive {
            DisplayPrimitive::Conic(conic) => Some(conic),
            _ => None,
        })
        .collect();
    assert!(!conics.is_empty(), "the visible arcs survive");
    for conic in conics {
        assert!(!conic.full, "no whole circle may leak out of the window");
        for step in 0..=64 {
            let t = conic.start + conic.sweep * (step as f64 / 64.0);
            let (x, y) = conic_point(conic, t);
            assert!((-1e-9..=100.0 + 1e-9).contains(&x), "x {x} leaked out");
            assert!((-1e-9..=50.0 + 1e-9).contains(&y), "y {y} leaked out");
        }
    }
}
