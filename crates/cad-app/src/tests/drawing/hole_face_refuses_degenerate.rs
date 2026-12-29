
#[test]
fn hole_face_refuses_degenerate_or_unbounded_face_areas_with_face_bounds() {
    // Collinear closed loop: three distinct points, zero area.
    let collinear = BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(1.0, 0.0, 1.0),
            },
            BrepCurve::Line {
                start: p(1.0, 0.0, 1.0),
                end: p(2.0, 0.0, 1.0),
            },
            BrepCurve::Line {
                start: p(2.0, 0.0, 1.0),
                end: p(0.0, 0.0, 1.0),
            },
        ],
    };
    expect_face_bounds_code(
        "a collinear zero-area loop",
        top_face_with_loops(vec![collinear]),
        "no finite area",
    );

    // An unsupported curve mixed with a sampled curve cannot be bounded.
    let mixed = BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(1.0, 0.0, 1.0),
            },
            BrepCurve::Unsupported {
                type_key: "test.unsupported".into(),
            },
        ],
    };
    expect_face_bounds_code(
        "an unsupported mixed boundary curve",
        top_face_with_loops(vec![mixed]),
        "unsupported boundary curve",
    );
}

#[test]
fn hole_face_refuses_an_inner_loop_equal_to_the_outer_loop_with_face_loops() {
    // The pre-round-119 fixture asserted `hole.face_bounds` here because a
    // largest-area outer loop minus an identical inner loop left zero material
    // area. The topology check now runs first: neither identical ring strictly
    // contains the other's vertices, so no outer loop candidate exists and the
    // stable code is `hole.face_loops` (still zero writes / no kernel call).
    let unit = square(0.0, 0.0, 1.0, 1.0);
    let entity = face_from_cycles(&unit, &[unit.as_slice()]);
    expect_face_loops_code(
        "an inner loop equal to the outer loop",
        entity,
        "no ring contains the others",
    );
}
