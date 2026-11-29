#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn dragging_the_linear_second_point_recomputes_the_measurement() {
    let definition = linear_definition();
    let entity = dimension_entity(43, definition.clone());
    // `Linear { rotation: 0.0 }` measures along +X, so the measurement is
    // `|second.x - first.x|` = 11.75 for the fixture.
    let original = dimension_geometry(definition.clone(), None);
    assert_eq!(original.measurement(), 11.75);

    let dragged = dragged_dimension(
        apply_grip(
            &entity.geometry,
            &grip_id(43, GripKind::DefinitionPoint, 1),
            p3(2.5, 3.5, 0.25),
        )
        .expect("moving `second` is supported"),
    );
    // Exact: both x values are binary-exact and the rule subtracts them.
    assert_eq!(dragged.measurement(), 2.0);
}
#[test]
pub(crate) fn dragging_the_radial_point_on_arc_recomputes_the_measurement() {
    let definition = radial_definition();
    let entity = dimension_entity(44, definition.clone());
    let original = dimension_geometry(definition.clone(), None);
    // `(3, 4, 0)` is an exact 3-4-5 vector.
    assert_eq!(original.measurement(), 5.0);

    let dragged = dragged_dimension(
        apply_grip(
            &entity.geometry,
            &grip_id(44, GripKind::DefinitionPoint, 1),
            // `center + (6, 8, 0)`: another exact 3-4-5 multiple.
            p3(6.5, 6.25, 2.5),
        )
        .expect("moving `point_on_arc` is supported"),
    );
    assert_eq!(dragged.measurement(), 10.0);
    // The centre and `leader_length` (a scalar, not a handle) are untouched.
    match &dragged.definition().points {
        DimensionPoints::Radial {
            center,
            point_on_arc,
            leader_length,
        } => {
            assert_bits_eq(*center, p3(0.5, -1.75, 2.5), "the centre");
            assert_bits_eq(*point_on_arc, p3(6.5, 6.25, 2.5), "the moved point");
            assert_eq!(
                leader_length.to_bits(),
                1.25f64.to_bits(),
                "group 40 is not a grip and is preserved"
            );
        }
        other => panic!("expected radial points, got {other:?}"),
    }
}
#[test]
pub(crate) fn dragging_an_angular_2ln_line_end_recomputes_the_angle() {
    let definition = angular_2ln_definition();
    let entity = dimension_entity(45, definition.clone());
    let original = dimension_geometry(definition.clone(), None);
    // Two perpendicular lines: 90 degrees (degrees of an `atan2` sweep, so this is
    // a tolerance assertion, not a bit comparison).
    assert!((original.measurement() - 90.0).abs() < 1e-12);

    // Swing line 1 to 45 degrees; line 2 stays vertical and the vertex stays put.
    let dragged = dragged_dimension(
        apply_grip(
            &entity.geometry,
            &grip_id(45, GripKind::DefinitionPoint, 1),
            p3(8.5, 5.75, 0.0),
        )
        .expect("moving `line1_end` is supported"),
    );
    assert!(
        (dragged.measurement() - 45.0).abs() < 1e-9,
        "expected a 45 degree sector, got {}",
        dragged.measurement()
    );
}
#[test]
pub(crate) fn dragging_an_angular_3pt_second_point_keeps_the_right_angle() {
    let definition = angular_3pt_definition();
    let entity = dimension_entity(46, definition.clone());
    let original = dimension_geometry(definition.clone(), None);
    assert!((original.measurement() - 90.0).abs() < 1e-12);

    // Sliding `second` further along +Y keeps it on the same ray, so the measured
    // sector stays a right angle while the stored point really moves.
    let dragged = dragged_dimension(
        apply_grip(
            &entity.geometry,
            &grip_id(46, GripKind::DefinitionPoint, 2),
            p3(0.5, 11.75, 0.0),
        )
        .expect("moving `second` is supported"),
    );
    assert!((dragged.measurement() - 90.0).abs() < 1e-12);
}
#[test]
pub(crate) fn dragging_the_ordinate_feature_recomputes_the_datum_relative_measurement() {
    let definition = ordinate_definition();
    let entity = dimension_entity(47, definition.clone());
    let original = dimension_geometry(definition.clone(), None);
    // `|feature.x - base.x|` = |9.125 - 1.0| = 8.125.
    assert_eq!(original.measurement(), 8.125);

    let dragged = dragged_dimension(
        apply_grip(
            &entity.geometry,
            &grip_id(47, GripKind::DefinitionPoint, 0),
            p3(12.375, -2.5, 1.5),
        )
        .expect("moving `feature` is supported"),
    );
    assert_eq!(dragged.measurement(), 11.375);
    match &dragged.definition().points {
        DimensionPoints::Ordinate {
            feature,
            leader_end,
            base,
        } => {
            assert_bits_eq(*feature, p3(12.375, -2.5, 1.5), "the moved feature");
            assert_bits_eq(*leader_end, p3(9.125, -8.5, 1.5), "the leader end");
            assert_bits_eq(*base, p3(1.0, -2.5, 1.5), "the datum base");
        }
        other => panic!("expected ordinate points, got {other:?}"),
    }
}
#[test]
pub(crate) fn dragging_the_text_middle_point_moves_only_that_point() {
    for definition in definitions() {
        let entity = dimension_entity(48, definition.clone());
        let original = dimension_geometry(definition.clone(), None);
        let slots = documented_slots(&definition);
        let text_index = slots.len() - 1;
        let target = p3(-31.5, 42.25, 7.0);
        let dragged = dragged_dimension(
            apply_grip(
                &entity.geometry,
                &grip_id(48, GripKind::DefinitionPoint, text_index as u8),
                target,
            )
            .unwrap_or_else(|error| panic!("{:?} text middle: {error:?}", definition.kind)),
        );
        // Only the text middle point moved...
        assert_bits_eq(
            dragged.definition().text_middle,
            target,
            "the dragged text middle point",
        );
        for (slot, position) in documented_slots(&definition)
            .into_iter()
            .take(text_index)
            .enumerate()
        {
            assert_bits_eq(
                documented_slots(dragged.definition())[slot],
                position,
                &format!("{:?} definition point {slot}", definition.kind),
            );
        }
        // ...the measurement does not depend on it...
        assert_eq!(
            dragged.measurement().to_bits(),
            original.measurement().to_bits(),
            "{:?} text middle must not change the measurement",
            definition.kind
        );
        // ...and the display is still a full synthesis.
        assert!(!dragged.display().is_empty());
    }
}
#[test]
pub(crate) fn a_kept_text_override_survives_a_definition_point_drag() {
    // The constructor takes the override, so a drag neither drops it nor
    // substitutes its own string: the drawn text still carries the user template.
    let definition = linear_definition();
    let geometry =
        SemanticGeometry::Dimension(Box::new(dimension_geometry(definition, Some(OVERRIDE))));
    let dragged = dragged_dimension(
        apply_grip(
            &geometry,
            &grip_id(49, GripKind::DefinitionPoint, 1),
            p3(2.5, 3.5, 0.25),
        )
        .expect("moving `second` is supported"),
    );
    assert_eq!(dragged.text_override(), Some(OVERRIDE));
    let Some(SemanticGeometry::Text { text, .. }) = dragged.display().last() else {
        panic!("the synthesis always appends the measurement text");
    };
    assert_eq!(text, "2.0000 mm", "the override's `<>` takes the new value");
}
#[test]
pub(crate) fn a_picture_branch_dimension_is_re_synthesized_by_a_drag() {
    // Declared limitation (see `grips/dimension.rs`): `DisplaySource` is private to
    // `cad-domain`, so a drag cannot tell the imported-picture branch from our
    // synthesis and always re-synthesizes. Pinned here so the behaviour is a
    // documented contract instead of a silent surprise: the picture is replaced by
    // our synthesis and the measurement follows the mutated definition.
    let definition = linear_definition();
    let picture = vec![SemanticGeometry::Line {
        start: p3(0.0, 0.0, 0.0),
        end: p3(1.0, 1.0, 0.0),
    }];
    let geometry = SemanticGeometry::Dimension(Box::new(
        DimensionGeometry::from_picture(
            definition,
            STYLE_NAME.to_string(),
            style(),
            None,
            picture.clone(),
        )
        .expect("the fixture definition measures"),
    ));
    let dragged = dragged_dimension(
        apply_grip(
            &geometry,
            &grip_id(50, GripKind::DefinitionPoint, 1),
            p3(2.5, 3.5, 0.25),
        )
        .expect("moving `second` is supported"),
    );
    assert_eq!(dragged.measurement(), 2.0, "recomputed from the definition");
    assert_ne!(
        dragged.display(),
        picture.as_slice(),
        "the picture display is replaced by the synthesis"
    );
    assert!(dragged.display().len() > 1, "a full synthesized display");
}

// ---------------------------------------------------------------------------
// 3. Refusals: wrong kind, stale index, non-finite target, zero displacement, and
//    the degenerate mutations (named, never clamped).
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_non_definition_point_kind_on_a_dimension_is_a_stale_handle() {
    let definition = linear_definition();
    let entity = dimension_entity(51, definition);
    for kind in [
        GripKind::Endpoint,
        GripKind::Midpoint,
        GripKind::Center,
        GripKind::Quadrant,
        GripKind::Vertex,
        GripKind::ControlPoint,
        GripKind::Point,
        GripKind::Insertion,
    ] {
        let error = apply_grip(
            &entity.geometry,
            &grip_id(51, kind, 0),
            p3(300.5, -300.25, 1.0),
        )
        .unwrap_err();
        assert_reason(error, REASON_STALE_HANDLE);
    }
}
#[test]
pub(crate) fn an_index_past_the_subtypes_handle_count_is_a_stale_handle() {
    for definition in definitions() {
        let entity = dimension_entity(52, definition.clone());
        let count = documented_slots(&definition).len();
        for index in [count as u8, (count + 1) as u8, u8::MAX] {
            let error = apply_grip(
                &entity.geometry,
                &grip_id(52, GripKind::DefinitionPoint, index),
                target_for(0),
            )
            .unwrap_err();
            assert_reason(error, REASON_STALE_HANDLE);
        }
    }
}
#[test]
pub(crate) fn a_non_finite_dimension_target_is_refused_before_the_geometry_is_read() {
    let entity = dimension_entity(53, linear_definition());
    for target in [
        p3(f64::NAN, 0.0, 0.0),
        p3(0.0, f64::INFINITY, 0.0),
        p3(0.0, 0.0, f64::NEG_INFINITY),
    ] {
        let error = apply_grip(
            &entity.geometry,
            &grip_id(53, GripKind::DefinitionPoint, 0),
            target,
        )
        .unwrap_err();
        assert_reason(error, REASON_NON_FINITE_TARGET);
    }
}
#[test]
pub(crate) fn dragging_a_dimension_point_onto_itself_is_zero_displacement() {
    for definition in definitions() {
        let entity = dimension_entity(54, definition.clone());
        for (index, position) in documented_slots(&definition).into_iter().enumerate() {
            let error = apply_grip(
                &entity.geometry,
                &grip_id(54, GripKind::DefinitionPoint, index as u8),
                position,
            )
            .unwrap_err();
            assert_reason(error, REASON_ZERO_DISPLACEMENT);
        }
    }
}
#[test]
pub(crate) fn a_radial_point_on_arc_dragged_onto_the_centre_is_degenerate() {
    // The one case the requirement calls out: `point_on_arc == center` has no
    // radius, so the synthesis refuses. The drag must name the reason **before** it
    // can produce anything, and must never emit a `NaN` measurement or an empty
    // display (`apply_grip` returns `Err`, so there is no geometry at all).
    let definition = radial_definition();
    let entity = dimension_entity(55, definition.clone());
    let centre = match &definition.points {
        DimensionPoints::Radial { center, .. } => *center,
        other => panic!("expected radial points, got {other:?}"),
    };
    let error = apply_grip(
        &entity.geometry,
        &grip_id(55, GripKind::DefinitionPoint, 1),
        centre,
    )
    .unwrap_err();
    assert_reason(error, REASON_DIMENSION_DEGENERATE);

    // Same rule for a diameter dimension: dragging the group-10 slot (the opposite
    // chord point) onto `point_on_arc` collapses the leader all the same.
    let diameter = DimensionDefinition {
        kind: DimensionKind::Diameter,
        ..radial_definition()
    };
    let entity = dimension_entity(56, diameter.clone());
    let point_on_arc = match &diameter.points {
        DimensionPoints::Radial { point_on_arc, .. } => *point_on_arc,
        other => panic!("expected radial points, got {other:?}"),
    };
    let error = apply_grip(
        &entity.geometry,
        &grip_id(56, GripKind::DefinitionPoint, 0),
        point_on_arc,
    )
    .unwrap_err();
    assert_reason(error, REASON_DIMENSION_DEGENERATE);
}
#[test]
pub(crate) fn an_angular_arc_location_on_the_vertex_is_degenerate() {
    let definition = angular_3pt_definition();
    let entity = dimension_entity(57, definition.clone());
    let vertex = match &definition.points {
        DimensionPoints::Angular3Pt { vertex, .. } => *vertex,
        other => panic!("expected three-point points, got {other:?}"),
    };
    let error = apply_grip(
        &entity.geometry,
        &grip_id(57, GripKind::DefinitionPoint, 3),
        vertex,
    )
    .unwrap_err();
    assert_reason(error, REASON_DIMENSION_DEGENERATE);
}
#[test]
pub(crate) fn two_line_angular_dimension_driven_parallel_is_degenerate() {
    let definition = angular_2ln_definition();
    let entity = dimension_entity(58, definition);
    // Make line 2 horizontal as well: no vertex exists, so the dimension cannot be
    // synthesized and the drag refuses by name instead of storing a `NaN` group 42.
    let error = apply_grip(
        &entity.geometry,
        &grip_id(58, GripKind::DefinitionPoint, 3),
        p3(8.5, 6.75, 0.0),
    )
    .unwrap_err();
    assert_reason(error, REASON_DIMENSION_DEGENERATE);
}
#[test]
pub(crate) fn a_refused_dimension_drag_leaves_the_pure_model_untouched() {
    // The model is a pure function: the entity it was handed is not modified, so a
    // refused drag cannot have half-applied a point.
    let definition = radial_definition();
    let entity = dimension_entity(59, definition.clone());
    let before = entity.geometry.clone();
    let centre = match &definition.points {
        DimensionPoints::Radial { center, .. } => *center,
        other => panic!("expected radial points, got {other:?}"),
    };
    let _ = apply_grip(
        &entity.geometry,
        &grip_id(59, GripKind::DefinitionPoint, 1),
        centre,
    );
    assert_eq!(entity.geometry, before);
}

// ---------------------------------------------------------------------------
// 4. Hit-testing: exact hit, plan-view hit, tie-break and miss.
// ---------------------------------------------------------------------------
