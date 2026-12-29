
#[test]
fn exact_rings_intersect_classifies_line_pairs() {
    // Proper crossing.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 10.0)),
            line_edge((0.0, 10.0), (10.0, 0.0))
        ),
        Some(true),
        "two crossing diagonals"
    );
    // Endpoint touch.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 0.0)),
            line_edge((10.0, 0.0), (10.0, 10.0))
        ),
        Some(true),
        "shared endpoint"
    );
    // T-junction: an endpoint of the second segment on the first.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 0.0)),
            line_edge((5.0, 0.0), (5.0, 5.0))
        ),
        Some(true),
        "T-junction"
    );
    // Parallel and separated.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 0.0)),
            line_edge((0.0, 1.0), (10.0, 1.0))
        ),
        Some(false),
        "parallel lines 1 apart"
    );
    // Collinear overlap.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 0.0)),
            line_edge((5.0, 0.0), (15.0, 0.0))
        ),
        Some(true),
        "collinear overlapping segments"
    );
    // Collinear but disjoint.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 0.0)),
            line_edge((11.0, 0.0), (15.0, 0.0))
        ),
        Some(false),
        "collinear disjoint segments"
    );
    // Reversed orientation does not change the answer.
    assert_eq!(
        crossed(
            line_edge((10.0, 0.0), (0.0, 0.0)),
            line_edge((5.0, 0.0), (5.0, 5.0))
        ),
        Some(true),
        "reversed first segment at the T-junction"
    );
}

#[test]
fn exact_rings_intersect_classifies_line_circle_and_arc_pairs() {
    // Line–circle: secant, tangent, disjoint, crossing outside the segment.
    assert_eq!(
        crossed(
            line_edge((0.0, -5.0), (0.0, 5.0)),
            circle_edge((0.0, 0.0), 3.0)
        ),
        Some(true),
        "secant line"
    );
    assert_eq!(
        crossed(
            line_edge((-5.0, 3.0), (5.0, 3.0)),
            circle_edge((0.0, 0.0), 3.0)
        ),
        Some(true),
        "tangent line y = 3"
    );
    assert_eq!(
        crossed(
            line_edge((-5.0, 4.0), (5.0, 4.0)),
            circle_edge((0.0, 0.0), 3.0)
        ),
        Some(false),
        "line 4 units from the centre"
    );
    assert_eq!(
        crossed(
            line_edge((10.0, -5.0), (10.0, 5.0)),
            circle_edge((0.0, 0.0), 3.0)
        ),
        Some(false),
        "the crossing lies outside the segment"
    );

    // Line–arc: the upper semicircle of radius 3 about the origin.
    let upper = || arc_edge((0.0, 0.0), 3.0, 0.0, PI);
    assert_eq!(
        crossed(line_edge((0.0, -5.0), (0.0, 5.0)), upper()),
        Some(true),
        "crossing at the top of the upper semicircle"
    );
    assert_eq!(
        crossed(line_edge((0.0, -5.0), (0.0, -1.0)), upper()),
        Some(false),
        "crossing only the lower (missing) semicircle"
    );
    assert_eq!(
        crossed(line_edge((-5.0, 3.0), (5.0, 3.0)), upper()),
        Some(true),
        "tangent at the top of the arc"
    );
    assert_eq!(
        crossed(line_edge((-5.0, -3.0), (5.0, -3.0)), upper()),
        Some(false),
        "tangent at the bottom, outside the arc"
    );
    assert_eq!(
        crossed(line_edge((-3.0, 0.0), (-5.0, 0.0)), upper()),
        Some(true),
        "endpoint of the line touches the arc endpoint"
    );

    // Clockwise arc (normal -Z) in the first quadrant: the same point set as
    // the counter-clockwise quarter arc, but with the opposite traversal sign.
    let quarter = || reversed_arc_edge((0.0, 0.0), 3.0, PI / 2.0, 0.0);
    assert_eq!(
        crossed(line_edge((0.0, 0.0), (10.0, 10.0)), quarter()),
        Some(true),
        "line through the quadrant-1 arc"
    );
    assert_eq!(
        crossed(line_edge((0.0, 0.0), (-10.0, -10.0)), quarter()),
        Some(false),
        "line through the missing quadrant-3 arc"
    );
}

#[test]
fn exact_rings_intersect_classifies_circle_and_arc_pairs() {
    // Full circles: separated, nested, internal tangent, external tangent, two
    // intersections, coincident and concentric-different-radius.
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 1.0), circle_edge((5.0, 0.0), 1.0)),
        Some(false),
        "separated circles"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 5.0), circle_edge((1.0, 0.0), 1.0)),
        Some(false),
        "one circle inside the other"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 5.0), circle_edge((3.0, 0.0), 2.0)),
        Some(true),
        "internal tangency 5 = 3 + 2"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 1.0), circle_edge((2.0, 0.0), 1.0)),
        Some(true),
        "external tangency 2 = 1 + 1"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 1.0), circle_edge((1.0, 0.0), 1.0)),
        Some(true),
        "two intersections"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 2.0), circle_edge((0.0, 0.0), 2.0)),
        Some(true),
        "coincident equal circles"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 2.0), circle_edge((0.0, 0.0), 3.0)),
        Some(false),
        "concentric circles of different radii"
    );

    // Arcs on the same circle: disjoint spans, shared endpoint, overlapping
    // spans, and an arc against the coincident full circle.
    assert_eq!(
        crossed(
            arc_edge((0.0, 0.0), 1.0, 0.0, PI / 2.0),
            arc_edge((0.0, 0.0), 1.0, PI, 3.0 * PI / 2.0)
        ),
        Some(false),
        "disjoint arcs: quadrants 1 and 3"
    );
    assert_eq!(
        crossed(
            arc_edge((0.0, 0.0), 1.0, 0.0, PI / 2.0),
            arc_edge((0.0, 0.0), 1.0, PI / 2.0, PI)
        ),
        Some(true),
        "arcs sharing the endpoint (0, 1)"
    );
    assert_eq!(
        crossed(
            arc_edge((0.0, 0.0), 3.0, 0.0, PI / 2.0),
            arc_edge((0.0, 0.0), 3.0, PI / 4.0, 3.0 * PI / 4.0)
        ),
        Some(true),
        "overlapping arc spans"
    );
    assert_eq!(
        crossed(
            arc_edge((0.0, 0.0), 1.0, 0.0, PI / 2.0),
            circle_edge((0.0, 0.0), 1.0)
        ),
        Some(true),
        "arc against its own full circle"
    );

    // Circle–arc tangency at an arc endpoint (inside the span) vs outside it.
    let upper = || arc_edge((0.0, 0.0), 3.0, 0.0, PI);
    assert_eq!(
        crossed(circle_edge((5.0, 0.0), 2.0), upper()),
        Some(true),
        "circle externally tangent at the arc start (3, 0)"
    );
    assert_eq!(
        crossed(circle_edge((0.0, -6.0), 3.0), upper()),
        Some(false),
        "circle tangent at (0, -3), outside the upper semicircle"
    );

    // Two semicircular arcs close exactly one full circle: the same tangency
    // and separation results as the full circle.
    let two_arcs = || BrepLoop {
        edges: vec![
            arc_edge((20.0, 20.0), 10.0, 0.0, PI),
            arc_edge((20.0, 20.0), 10.0, PI, TAU),
        ],
    };
    let angle = PI / 64.0;
    let sliver_inner = BrepLoop {
        edges: vec![BrepCurve::Circle {
            center: p(20.0 + 5.0 * angle.cos(), 20.0 + 5.0 * angle.sin(), 1.0),
            normal: p(0.0, 0.0, 1.0),
            u_dir: p(1.0, 0.0, 0.0),
            radius: 4.995,
        }],
    };
    let tangent_inner = BrepLoop {
        edges: vec![BrepCurve::Circle {
            center: p(20.0 + 5.005 * angle.cos(), 20.0 + 5.005 * angle.sin(), 1.0),
            normal: p(0.0, 0.0, 1.0),
            u_dir: p(1.0, 0.0, 0.0),
            radius: 4.995,
        }],
    };
    assert_eq!(
        exact_rings_intersect(&sliver_inner, &two_arcs(), unit_frame()),
        Some(false),
        "sliver inner circle against the two-arc outer loop"
    );
    assert_eq!(
        exact_rings_intersect(&tangent_inner, &two_arcs(), unit_frame()),
        Some(true),
        "tangent inner circle against the two-arc outer loop"
    );
}

#[test]
fn exact_rings_intersect_returns_none_without_an_exact_description() {
    let frame = unit_frame();
    let line = single_edge_loop(line_edge((0.0, -5.0), (0.0, 5.0)));
    let unsupported = single_edge_loop(BrepCurve::Unsupported {
        type_key: "test.unsupported".into(),
    });
    let tilted = single_edge_loop(BrepCurve::Circle {
        center: p(0.0, 0.0, 1.0),
        normal: p(1.0, 0.0, 0.0),
        u_dir: p(0.0, 1.0, 0.0),
        radius: 2.0,
    });
    let zero_radius = single_edge_loop(BrepCurve::Circle {
        center: p(0.0, 0.0, 1.0),
        normal: p(0.0, 0.0, 1.0),
        u_dir: p(1.0, 0.0, 0.0),
        radius: 0.0,
    });
    let empty = BrepLoop { edges: Vec::new() };

    for (label, other) in [
        ("unsupported edge", &unsupported),
        ("tilted circle", &tilted),
        ("zero-radius circle", &zero_radius),
        ("empty loop", &empty),
    ] {
        assert_eq!(
            exact_rings_intersect(&line, other, frame),
            None,
            "{label} in the second loop must fall back to the sampled polygon"
        );
        assert_eq!(
            exact_rings_intersect(other, &line, frame),
            None,
            "{label} in the first loop must fall back to the sampled polygon"
        );
    }
}
