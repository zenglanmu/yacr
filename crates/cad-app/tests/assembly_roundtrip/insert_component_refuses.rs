
#[test]
pub(crate) fn insert_component_refuses_non_finite_placements_and_unknown_blocks_without_writing() {
    let mut controller = controller_with(database_with_base_point(BASE));
    let document = controller.document_id;
    let entity_count = controller.drawing().expect("drawing").entity_count();
    let depth_before = controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    let insertion = Point3 {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    let cases = [
        (
            component(
                Some("COMP_Z"),
                Point3 {
                    x: f64::NAN,
                    y: 0.0,
                    z: 0.0,
                },
                0.0,
                1.0,
            ),
            "insertcomponent.invalid",
        ),
        (
            component(
                Some("COMP_Z"),
                Point3 {
                    x: 0.0,
                    y: f64::INFINITY,
                    z: 0.0,
                },
                0.0,
                1.0,
            ),
            "insertcomponent.invalid",
        ),
        (
            component(
                Some("COMP_Z"),
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: f64::NAN,
                },
                0.0,
                1.0,
            ),
            "insertcomponent.invalid",
        ),
        (
            component(Some("COMP_Z"), insertion, f64::NAN, 1.0),
            "insertcomponent.rotation",
        ),
        (
            component(Some("COMP_Z"), insertion, f64::INFINITY, 1.0),
            "insertcomponent.rotation",
        ),
        (
            component(Some("COMP_Z"), insertion, 1.0e6 + 1.0, 1.0),
            "insert.invalid_rotation",
        ),
        (
            component(Some("MISSING"), insertion, 0.0, 1.0),
            "insertcomponent.no_block",
        ),
        (
            component(Some("COMP_Z"), insertion, 0.0, 0.0),
            "insertcomponent.scale",
        ),
        (
            component(Some("COMP_Z"), insertion, 0.0, -1.0),
            "insertcomponent.scale",
        ),
        (
            component(Some("COMP_Z"), insertion, 0.0, f64::NAN),
            "insertcomponent.scale",
        ),
        (
            component(Some("COMP_Z"), insertion, 0.0, f64::INFINITY),
            "insertcomponent.scale",
        ),
        (
            component(Some("COMP_Z"), insertion, 0.0, 1.0e6 + 1.0),
            "insert.scale_too_large",
        ),
    ];
    for (payload, code) in cases {
        let error = execute(&mut controller, payload).unwrap_err();
        match error {
            CadError::InvalidInput(message) => {
                assert!(message.contains(code), "expected {code}, got {message}")
            }
            other => panic!("expected InvalidInput({code}), got {other:?}"),
        }
        assert_eq!(
            controller.drawing().expect("drawing").entity_count(),
            entity_count,
            "{code} must not write"
        );
        assert_eq!(
            controller
                .application
                .history
                .get(&document)
                .map(|history| history.undo_depth())
                .unwrap_or(0),
            depth_before,
            "{code} must not record undo"
        );
    }
}

#[test]
pub(crate) fn insert_component_applies_uniform_scale_about_the_base_point() {
    let mut controller = controller_with(database_with_base_point(BASE));
    let insertion = Point3 {
        x: 5.0,
        y: 6.0,
        z: 7.0,
    };
    // `T(5,6,7) · Rz(90) · S(2) · T(-base)`: the scale is uniform, in block
    // axes, and applied about the base point before the rotation and insertion.
    let outcome = execute(
        &mut controller,
        component(Some("COMP_Z"), insertion, 90.0, 2.0),
    )
    .expect("scaled component");
    assert_point_close(
        placed_point(&controller, &outcome, BASE),
        insertion,
        "scaled base point to insertion",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 2.0,
                y: 2.0,
                z: 3.0,
            },
        ),
        Point3 {
            x: 5.0,
            y: 8.0,
            z: 7.0,
        },
        "block offset doubled then rotated 90 degrees",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 9.0,
            y: 8.0,
            z: 1.0,
        },
        "member end scaled then rotated",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 9.0,
            y: 4.0,
            z: 1.0,
        },
        "block origin corner scaled then rotated",
    );

    // Explicit `SCALE 1` is the same placement as the legacy payload.
    let flat = Point3 {
        x: 5.0,
        y: 6.0,
        z: 0.0,
    };
    let explicit_one = execute(&mut controller, component(Some("COMP_Z"), flat, 0.0, 1.0))
        .expect("unit scale component");
    assert_point_close(
        placed_point(
            &controller,
            &explicit_one,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 4.0,
            y: 4.0,
            z: -3.0,
        },
        "SCALE 1 matches the legacy block origin corner",
    );
    assert_point_close(
        placed_point(
            &controller,
            &explicit_one,
            Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 6.0,
            y: 4.0,
            z: -3.0,
        },
        "SCALE 1 matches the legacy member end",
    );
}
