
#[test]
fn exact_distance_falls_back_to_the_sampled_polygon_for_unsupported_edges() {
    let frame = unit_frame();
    let point = [2.0, 1.0];
    let sampled = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]];

    let unsupported = BrepLoop {
        edges: vec![BrepCurve::Unsupported {
            type_key: "test.unsupported".into(),
        }],
    };
    let mixed = BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(4.0, 0.0, 1.0),
            },
            BrepCurve::Unsupported {
                type_key: "test.unsupported".into(),
            },
        ],
    };
    assert!(exact_distance_to_loop(&unsupported, frame, point).is_none());
    assert!(exact_distance_to_loop(&mixed, frame, point).is_none());

    // The fit helper then measures the sampled polygon: from (2,1) the
    // distance to the top edge y = 2 is 1.
    let fallback = loop_clearance(&unsupported, frame, point, &sampled);
    assert!(
        (fallback - 1.0).abs() < 1e-12,
        "unsupported fallback: {fallback}"
    );
    let fallback = loop_clearance(&mixed, frame, point, &sampled);
    assert!((fallback - 1.0).abs() < 1e-12, "mixed fallback: {fallback}");

    // A line-only loop uses the exact line distance (also 1 here).
    let lines = line_loop(&square_cycle(0.0, 0.0, 4.0));
    let exact = loop_clearance(&lines, frame, point, &sampled);
    assert!((exact - 1.0).abs() < 1e-12, "line exact: {exact}");

    // A circle whose plane does not match the face plane cannot be measured as
    // a 2D circle: it also returns None and falls back.
    let tilted = circle_loop_axis(p(2.0, 1.0, 1.0), 2.0, p(1.0, 0.0, 0.0));
    assert!(exact_distance_to_loop(&tilted, frame, point).is_none());
}
