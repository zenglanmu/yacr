//! Bounded associative dimensions: the domain rebuild helper and record
//! validation (radial, diameter, arc-length, jogged large radius).

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::{DimensionAssocAnchor, DimensionAssociativity, EntityId};

fn up() -> Point3 {
    point(0.0, 0.0, 1.0)
}

fn circle(center: Point3, radius: f64) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center,
        normal: up(),
        radius,
    }
}

fn arc(center: Point3, radius: f64, start: f64, sweep: f64) -> SemanticGeometry {
    SemanticGeometry::Arc {
        center,
        normal: up(),
        radius,
        start,
        sweep,
    }
}

fn assoc(anchor: DimensionAssocAnchor) -> DimensionAssociativity {
    DimensionAssociativity::new(EntityId(7), anchor)
}

fn radius_dimension() -> DimensionGeometry {
    DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::Radius,
            points: DimensionPoints::Radial {
                center: point(0.0, 0.0, 0.0),
                point_on_arc: point(5.0, 0.0, 0.0),
                leader_length: 0.0,
            },
            text_middle: point(0.0, 0.0, 0.0),
            text_rotation: 0.0,
            normal: up(),
        },
        "Standard".to_string(),
        style(),
        Some("R<>".to_string()),
    )
    .expect("radius fixture")
    .with_associativity(Some(assoc(DimensionAssocAnchor::CenterRadius)))
    .expect("valid association")
}

fn diameter_dimension() -> DimensionGeometry {
    DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::Diameter,
            points: DimensionPoints::Radial {
                center: point(-5.0, 0.0, 0.0),
                point_on_arc: point(5.0, 0.0, 0.0),
                leader_length: 0.0,
            },
            text_middle: point(0.0, 0.0, 0.0),
            text_rotation: 0.0,
            normal: up(),
        },
        "Standard".to_string(),
        style(),
        None,
    )
    .expect("diameter fixture")
    .with_associativity(Some(assoc(DimensionAssocAnchor::CenterRadius)))
    .expect("valid association")
}

fn arc_length_dimension(arc_point_radius: f64) -> DimensionGeometry {
    let middle = std::f64::consts::FRAC_PI_4;
    DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::ArcLength {
                radius: 5.0,
                start_angle: 0.0,
                end_angle: std::f64::consts::FRAC_PI_2,
                is_partial: false,
                has_leader: false,
            },
            points: DimensionPoints::ArcLength {
                center: point(0.0, 0.0, 0.0),
                first_extension: point(5.0, 0.0, 0.0),
                second_extension: point(0.0, 5.0, 0.0),
                arc_point: point(
                    arc_point_radius * middle.cos(),
                    arc_point_radius * middle.sin(),
                    0.0,
                ),
                first_leader: point(0.0, 0.0, 0.0),
                second_leader: point(0.0, 0.0, 0.0),
            },
            text_middle: point(0.0, 0.0, 0.0),
            text_rotation: 0.0,
            normal: up(),
        },
        "Standard".to_string(),
        style(),
        None,
    )
    .expect("arc-length fixture")
    .with_associativity(Some(assoc(DimensionAssocAnchor::CenterRadiusAngles)))
    .expect("valid association")
}

fn large_radial_dimension() -> DimensionGeometry {
    DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::LargeRadial {
                jog_angle: std::f64::consts::FRAC_PI_4,
            },
            points: DimensionPoints::LargeRadial {
                definition: point(0.0, 0.0, 0.0),
                chord: point(5.0, 0.0, 0.0),
                override_center: point(12.0, 0.0, 0.0),
                jog: point(8.0, 0.0, 0.0),
            },
            text_middle: point(0.0, 0.0, 0.0),
            text_rotation: 0.0,
            normal: up(),
        },
        "Standard".to_string(),
        style(),
        None,
    )
    .expect("large-radial fixture")
    .with_associativity(Some(assoc(DimensionAssocAnchor::CenterRadiusChord)))
    .expect("valid association")
}

#[test]
pub(crate) fn a_radius_dimension_rebuilds_its_centre_and_radius_and_keeps_its_presentation() {
    let dimension = radius_dimension();
    let old = circle(point(0.0, 0.0, 0.0), 5.0);
    let new = circle(point(10.0, 20.0, 0.0), 8.0);
    let rebuilt = dimension
        .rebuilt_for_source_change(&old, &new)
        .expect("rebuilds");
    match &rebuilt.definition().points {
        DimensionPoints::Radial {
            center,
            point_on_arc,
            leader_length,
        } => {
            assert!(
                approx(center.x, 10.0) && approx(center.y, 20.0),
                "{center:?}"
            );
            // The leader keeps its stored direction (+X) and takes the new radius.
            assert!(
                approx(point_on_arc.x, 18.0) && approx(point_on_arc.y, 20.0),
                "{point_on_arc:?}"
            );
            assert_eq!(*leader_length, 0.0);
        }
        other => panic!("expected radial points, got {other:?}"),
    }
    assert!(matches!(rebuilt.kind(), DimensionKind::Radius));
    assert!(approx(rebuilt.measurement(), 8.0));
    assert_eq!(rebuilt.style_name(), dimension.style_name());
    assert_eq!(rebuilt.style(), dimension.style());
    assert_eq!(rebuilt.text_override(), Some("R<>"));
    assert_eq!(rebuilt.assoc(), dimension.assoc());
    assert_ne!(
        rebuilt.display(),
        dimension.display(),
        "the display follows the rebuilt definition"
    );
}

#[test]
pub(crate) fn a_diameter_dimension_rebuilds_the_opposite_chord_point() {
    let rebuilt = diameter_dimension()
        .rebuilt_for_source_change(
            &circle(point(0.0, 0.0, 0.0), 5.0),
            &circle(point(10.0, 20.0, 0.0), 8.0),
        )
        .expect("rebuilds");
    match &rebuilt.definition().points {
        DimensionPoints::Radial {
            center,
            point_on_arc,
            ..
        } => {
            assert!(
                approx(center.x, 2.0) && approx(center.y, 20.0),
                "{center:?}"
            );
            assert!(
                approx(point_on_arc.x, 18.0) && approx(point_on_arc.y, 20.0),
                "{point_on_arc:?}"
            );
        }
        other => panic!("expected radial points, got {other:?}"),
    }
    assert!(matches!(rebuilt.kind(), DimensionKind::Diameter));
    assert!(approx(rebuilt.measurement(), 16.0));
}

#[test]
pub(crate) fn an_arc_length_dimension_follows_the_source_arc_angles_radius_and_centre() {
    let dimension = arc_length_dimension(5.0);
    let old = arc(point(0.0, 0.0, 0.0), 5.0, 0.0, std::f64::consts::FRAC_PI_2);
    let new = arc(
        point(1.0, 2.0, 0.0),
        10.0,
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
    );
    let rebuilt = dimension
        .rebuilt_for_source_change(&old, &new)
        .expect("rebuilds");
    match rebuilt.kind() {
        DimensionKind::ArcLength {
            radius,
            start_angle,
            end_angle,
            is_partial,
            has_leader,
        } => {
            assert!(approx(radius, 10.0), "{radius}");
            assert!(approx(start_angle, std::f64::consts::FRAC_PI_2));
            assert!(approx(end_angle, std::f64::consts::PI * 1.5));
            assert!(!is_partial && !has_leader);
        }
        other => panic!("expected arc length, got {other:?}"),
    }
    match &rebuilt.definition().points {
        DimensionPoints::ArcLength {
            center,
            first_extension,
            second_extension,
            arc_point,
            ..
        } => {
            assert!(approx(center.x, 1.0) && approx(center.y, 2.0), "{center:?}");
            assert!(
                approx(first_extension.x, 1.0) && approx(first_extension.y, 12.0),
                "{first_extension:?}"
            );
            assert!(
                approx(second_extension.x, 1.0) && approx(second_extension.y, -8.0),
                "{second_extension:?}"
            );
            assert!(
                approx(arc_point.x, -9.0) && approx(arc_point.y, 2.0),
                "{arc_point:?}"
            );
        }
        other => panic!("expected arc-length points, got {other:?}"),
    }
    assert!(approx(rebuilt.measurement(), 10.0 * std::f64::consts::PI));
    assert_eq!(rebuilt.assoc(), dimension.assoc());
}

#[test]
pub(crate) fn an_arc_length_dimension_keeps_its_offset_dimension_arc_radius_ratio() {
    let dimension = arc_length_dimension(7.0);
    let old = arc(point(0.0, 0.0, 0.0), 5.0, 0.0, std::f64::consts::FRAC_PI_2);
    let new = arc(point(0.0, 0.0, 0.0), 10.0, 0.0, std::f64::consts::FRAC_PI_2);
    let rebuilt = dimension
        .rebuilt_for_source_change(&old, &new)
        .expect("rebuilds");
    let DimensionPoints::ArcLength { arc_point, .. } = &rebuilt.definition().points else {
        panic!("expected arc-length points");
    };
    // 7/5 * 10 = 14: the offset dimension arc stays offset by the same ratio.
    let radius = arc_point.x.hypot(arc_point.y);
    assert!(approx(radius, 14.0), "{radius}");
}

#[test]
pub(crate) fn a_jogged_dimension_follows_the_source_centre_and_radius_keeping_the_jog() {
    let dimension = large_radial_dimension();
    let old = circle(point(0.0, 0.0, 0.0), 5.0);
    let new = circle(point(2.0, 3.0, 0.0), 6.0);
    let rebuilt = dimension
        .rebuilt_for_source_change(&old, &new)
        .expect("rebuilds");
    match &rebuilt.definition().points {
        DimensionPoints::LargeRadial {
            definition,
            chord,
            override_center,
            jog,
        } => {
            assert!(approx(definition.x, 2.0) && approx(definition.y, 3.0));
            assert!(approx(chord.x, 8.0) && approx(chord.y, 3.0), "{chord:?}");
            // The override centre and jog point follow the source centre delta.
            assert!(approx(override_center.x, 14.0) && approx(override_center.y, 3.0));
            assert!(approx(jog.x, 10.0) && approx(jog.y, 3.0));
        }
        other => panic!("expected large-radial points, got {other:?}"),
    }
    assert!(approx(rebuilt.measurement(), 6.0));
    assert_eq!(rebuilt.assoc(), dimension.assoc());
}

#[test]
pub(crate) fn an_explicit_text_middle_follows_the_source_centre_and_the_sentinel_stays_zero() {
    // The auto sentinel (0,0,0) stays zero so the synthesizer re-places the text.
    let auto = radius_dimension();
    let rebuilt = auto
        .rebuilt_for_source_change(
            &circle(point(0.0, 0.0, 0.0), 5.0),
            &circle(point(10.0, 20.0, 0.0), 8.0),
        )
        .expect("rebuilds");
    assert_eq!(rebuilt.definition().text_middle, point(0.0, 0.0, 0.0));

    // An explicit anchor is translated with the dimension's own centre.
    let mut definition = auto.definition().clone();
    definition.text_middle = point(3.0, 4.0, 0.0);
    let explicit = DimensionGeometry::synthesized(
        definition,
        "Standard".to_string(),
        style(),
        Some("R<>".to_string()),
    )
    .expect("explicit fixture")
    .with_associativity(auto.assoc().cloned())
    .expect("valid association");
    let rebuilt = explicit
        .rebuilt_for_source_change(
            &circle(point(0.0, 0.0, 0.0), 5.0),
            &circle(point(2.0, 3.0, 0.0), 8.0),
        )
        .expect("rebuilds");
    assert_eq!(rebuilt.definition().text_middle, point(5.0, 7.0, 0.0));
}

#[test]
pub(crate) fn invalid_or_missing_sources_are_refused_by_reason() {
    let radius = radius_dimension();
    let old = circle(point(0.0, 0.0, 0.0), 5.0);
    let line = SemanticGeometry::Line {
        start: point(0.0, 0.0, 0.0),
        end: point(1.0, 0.0, 0.0),
    };
    assert!(format!(
        "{:?}",
        radius.rebuilt_for_source_change(&old, &line).unwrap_err()
    )
    .contains("not a CIRCLE or ARC"));
    assert!(format!(
        "{:?}",
        radius
            .rebuilt_for_source_change(&old, &circle(point(0.0, 0.0, 0.0), 0.0))
            .unwrap_err()
    )
    .contains("zero or non-finite radius"));
    let off_plane = SemanticGeometry::Circle {
        center: point(0.0, 0.0, 0.0),
        normal: point(1.0, 0.0, 0.0),
        radius: 5.0,
    };
    assert!(format!(
        "{:?}",
        radius
            .rebuilt_for_source_change(&old, &off_plane)
            .unwrap_err()
    )
    .contains("XY plane"));
    let arc_length = arc_length_dimension(5.0);
    assert!(format!(
        "{:?}",
        arc_length
            .rebuilt_for_source_change(&old, &circle(point(0.0, 0.0, 0.0), 5.0))
            .unwrap_err()
    )
    .contains("needs an ARC source"));
    let old_arc = arc(point(0.0, 0.0, 0.0), 5.0, 0.0, std::f64::consts::FRAC_PI_2);
    let zero_sweep = arc(point(0.0, 0.0, 0.0), 5.0, 0.0, 0.0);
    assert!(format!(
        "{:?}",
        arc_length
            .rebuilt_for_source_change(&old_arc, &zero_sweep)
            .unwrap_err()
    )
    .contains("zero sweep"));
}

#[test]
pub(crate) fn a_non_associative_dimension_is_never_rebuilt_and_the_record_is_validated() {
    let auto = radius_dimension()
        .with_associativity(None)
        .expect("clearing is allowed");
    assert!(auto.assoc().is_none());
    let error = auto
        .rebuilt_for_source_change(
            &circle(point(0.0, 0.0, 0.0), 5.0),
            &circle(point(10.0, 0.0, 0.0), 8.0),
        )
        .expect_err("a non-associative dimension has no rebuild");
    assert!(format!("{error:?}").contains("no association record"));

    // A record whose anchor does not match the subtype is refused on attach.
    let error = radius_dimension()
        .with_associativity(Some(assoc(DimensionAssocAnchor::CenterRadiusChord)))
        .expect_err("anchor mismatch");
    assert!(format!("{error:?}").contains("does not match the dimension subtype"));

    // A picture-display dimension has no synthesized display to rebuild.
    let picture = DimensionGeometry::from_persisted(
        radius_dimension().definition().clone(),
        "Standard".to_string(),
        style(),
        5.0,
        None,
        Vec::new(),
        TextAlignH::Center,
        DisplaySource::Picture,
        None,
        None,
        Vec::new(),
    );
    let error = picture
        .with_associativity(Some(assoc(DimensionAssocAnchor::CenterRadius)))
        .expect_err("picture display cannot be associated");
    assert!(format!("{error:?}").contains("picture-display"));
}

#[test]
pub(crate) fn the_association_survives_a_style_rebuild_and_a_transform() {
    let dimension = radius_dimension();
    let restyled = dimension
        .with_style("Other".to_string(), style())
        .expect("restyle");
    assert_eq!(restyled.assoc(), dimension.assoc());
    let moved = dimension
        .transformed(&Transform3::translation(point(3.0, 4.0, 0.0)))
        .expect("translate");
    assert_eq!(moved.assoc(), dimension.assoc());
}

#[test]
pub(crate) fn the_anchor_centre_derives_from_each_subtype_definition() {
    assert_eq!(
        radius_dimension().anchor_center().expect("radius"),
        point(0.0, 0.0, 0.0)
    );
    assert_eq!(
        diameter_dimension().anchor_center().expect("diameter"),
        point(0.0, 0.0, 0.0),
        "the diameter centre is the chord midpoint"
    );
    assert_eq!(
        arc_length_dimension(5.0).anchor_center().expect("arc"),
        point(0.0, 0.0, 0.0)
    );
    assert_eq!(
        large_radial_dimension().anchor_center().expect("jogged"),
        point(0.0, 0.0, 0.0),
        "the jogged definition point is the source centre"
    );
}
