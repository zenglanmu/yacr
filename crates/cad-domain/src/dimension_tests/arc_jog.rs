//! Round 56: arc-length (`DimensionKind::ArcLength`) and jogged large-radius
//! (`DimensionKind::LargeRadial`) domain contracts.

#![allow(unused_imports, unused_macros)]
use super::*;

fn arc_definition() -> DimensionDefinition {
    let radius = 5.0;
    let mid = std::f64::consts::FRAC_PI_4;
    DimensionDefinition {
        kind: DimensionKind::ArcLength {
            radius,
            start_angle: 0.0,
            end_angle: std::f64::consts::FRAC_PI_2,
            is_partial: false,
            has_leader: false,
        },
        points: DimensionPoints::ArcLength {
            center: point(0.0, 0.0, 0.0),
            first_extension: point(radius, 0.0, 0.0),
            second_extension: point(0.0, radius, 0.0),
            arc_point: point(radius * mid.cos(), radius * mid.sin(), 0.0),
            first_leader: point(0.0, 0.0, 0.0),
            second_leader: point(0.0, 0.0, 0.0),
        },
        text_middle: point(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: point(0.0, 0.0, 1.0),
    }
}

fn large_radial_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::LargeRadial { jog_angle: 0.0 },
        points: DimensionPoints::LargeRadial {
            definition: point(0.0, 0.0, 0.0),
            chord: point(0.0, 10.0, 0.0),
            override_center: point(20.0, 0.0, 0.0),
            jog: point(10.0, 5.0, 0.0),
        },
        text_middle: point(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: point(0.0, 0.0, 1.0),
    }
}

#[test]
pub(crate) fn arc_length_measures_radius_times_theta_and_renders_the_arc() {
    let geometry =
        DimensionGeometry::synthesized(arc_definition(), "Standard".to_string(), style(), None)
            .expect("arc-length dimension synthesizes");
    assert!(approx(
        geometry.measurement(),
        5.0 * std::f64::consts::FRAC_PI_2
    ));
    assert!(matches!(
        geometry.kind(),
        DimensionKind::ArcLength { radius, .. } if approx(radius, 5.0)
    ));
    assert_eq!(
        geometry
            .display()
            .iter()
            .filter(|child| matches!(child, SemanticGeometry::Arc { .. }))
            .count(),
        1,
        "one dimension arc"
    );
    assert_eq!(
        geometry
            .display()
            .iter()
            .filter(|child| matches!(child, SemanticGeometry::Mesh(_)))
            .count(),
        2,
        "two tangential arrowheads"
    );
    let text = geometry
        .display()
        .iter()
        .rev()
        .find_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .expect("measurement text");
    assert_eq!(text, "7.8540");
}

#[test]
pub(crate) fn arc_length_full_turn_and_parameter_fallback_match_upstream_measurement() {
    let mut full = arc_definition();
    if let DimensionKind::ArcLength {
        start_angle,
        end_angle,
        ..
    } = &mut full.kind
    {
        *start_angle = 0.0;
        *end_angle = std::f64::consts::TAU;
    }
    let geometry =
        DimensionGeometry::synthesized(full, "Standard".to_string(), style(), None).unwrap();
    assert!(approx(geometry.measurement(), 5.0 * std::f64::consts::TAU));

    // Identical start/end parameters fall back to the extension-point angles.
    let mut fallback = arc_definition();
    if let DimensionKind::ArcLength {
        start_angle,
        end_angle,
        ..
    } = &mut fallback.kind
    {
        *start_angle = 0.0;
        *end_angle = 0.0;
    }
    let geometry =
        DimensionGeometry::synthesized(fallback, "Standard".to_string(), style(), None).unwrap();
    assert!(approx(
        geometry.measurement(),
        5.0 * std::f64::consts::FRAC_PI_2
    ));

    // Equal parameters AND extension points give a zero sweep, which is refused.
    let mut empty = arc_definition();
    if let DimensionKind::ArcLength {
        start_angle,
        end_angle,
        ..
    } = &mut empty.kind
    {
        *start_angle = 0.0;
        *end_angle = 0.0;
    }
    if let DimensionPoints::ArcLength {
        second_extension, ..
    } = &mut empty.points
    {
        *second_extension = point(5.0, 0.0, 0.0);
    }
    assert!(DimensionGeometry::synthesized(empty, "Standard".to_string(), style(), None).is_err());
}

#[test]
pub(crate) fn large_radial_measures_definition_to_chord_and_renders_jog_leader() {
    let geometry = DimensionGeometry::synthesized(
        large_radial_definition(),
        "Standard".to_string(),
        style(),
        None,
    )
    .expect("large-radial dimension synthesizes");
    assert!(approx(geometry.measurement(), 10.0));
    let lines = geometry
        .display()
        .iter()
        .filter(|child| matches!(child, SemanticGeometry::Line { .. }))
        .count();
    assert_eq!(lines, 3, "radial leader, jog segment and connector");
    let text = geometry
        .display()
        .iter()
        .rev()
        .find_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .expect("measurement text");
    assert_eq!(text, "R10.0000");

    // The jog angle changes the synthesized jog geometry.
    let mut jogged = large_radial_definition();
    if let DimensionKind::LargeRadial { jog_angle } = &mut jogged.kind {
        *jog_angle = std::f64::consts::FRAC_PI_2;
    }
    let rotated =
        DimensionGeometry::synthesized(jogged, "Standard".to_string(), style(), None).unwrap();
    assert!(
        approx(rotated.measurement(), 10.0),
        "measurement is angle-independent"
    );
    assert_ne!(geometry.display(), rotated.display());
}

#[test]
pub(crate) fn arc_and_jogged_kinds_transform_with_rotation_and_uniform_scale() {
    let quarter = std::f64::consts::FRAC_PI_2;
    let rotated =
        DimensionGeometry::synthesized(arc_definition(), "Standard".to_string(), style(), None)
            .unwrap()
            .transformed(&rotation_z(quarter))
            .expect("rotated");
    match rotated.definition().kind {
        DimensionKind::ArcLength {
            radius,
            start_angle,
            end_angle,
            ..
        } => {
            assert!(approx(radius, 5.0));
            assert!(approx(start_angle, quarter));
            assert!(approx(end_angle, quarter + std::f64::consts::FRAC_PI_2));
        }
        other => panic!("expected ArcLength, got {other:?}"),
    }
    assert!(approx(
        rotated.measurement(),
        5.0 * std::f64::consts::FRAC_PI_2
    ));
    match &rotated.definition().points {
        DimensionPoints::ArcLength {
            first_extension, ..
        } => assert!(approx(first_extension.x, 0.0) && approx(first_extension.y, 5.0)),
        other => panic!("expected ArcLength points, got {other:?}"),
    }

    let scaled =
        DimensionGeometry::synthesized(arc_definition(), "Standard".to_string(), style(), None)
            .unwrap()
            .transformed(&Transform3::scale(2.0))
            .expect("scaled");
    assert!(approx(
        scaled.measurement(),
        10.0 * std::f64::consts::FRAC_PI_2
    ));
    match scaled.definition().kind {
        DimensionKind::ArcLength { radius, .. } => assert!(approx(radius, 10.0)),
        other => panic!("expected ArcLength, got {other:?}"),
    }

    let rotated_jog = DimensionGeometry::synthesized(
        large_radial_definition(),
        "Standard".to_string(),
        style(),
        None,
    )
    .unwrap()
    .transformed(&rotation_z(quarter))
    .expect("rotated jog");
    match rotated_jog.definition().kind {
        DimensionKind::LargeRadial { jog_angle } => assert!(approx(jog_angle, quarter)),
        other => panic!("expected LargeRadial, got {other:?}"),
    }
    assert!(approx(rotated_jog.measurement(), 10.0));
}

#[test]
pub(crate) fn inconsistent_arc_and_jogged_definitions_are_refused() {
    // Kind/points mismatch.
    let mut mismatched = arc_definition();
    mismatched.points = large_radial_definition().points;
    assert!(!mismatched.is_consistent());
    assert!(
        DimensionGeometry::synthesized(mismatched, "Standard".to_string(), style(), None).is_err()
    );

    // Non-finite or non-positive scalars.
    let mut bad_radius = arc_definition();
    if let DimensionKind::ArcLength { radius, .. } = &mut bad_radius.kind {
        *radius = 0.0;
    }
    assert!(!bad_radius.is_consistent());
    let mut bad_angle = large_radial_definition();
    if let DimensionKind::LargeRadial { jog_angle } = &mut bad_angle.kind {
        *jog_angle = f64::NAN;
    }
    assert!(!bad_angle.is_consistent());
    let mut bad_point = large_radial_definition();
    if let DimensionPoints::LargeRadial { chord, .. } = &mut bad_point.points {
        chord.x = f64::INFINITY;
    }
    assert!(!bad_point.is_consistent());
}
