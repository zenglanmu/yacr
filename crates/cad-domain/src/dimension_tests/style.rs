#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn style() -> DimensionStyleValues {
    DimensionStyleValues {
        text_format: Default::default(),
        arrow_size: 2.5,
        ext_offset: 0.625,
        ext_beyond: 1.25,
        text_height: 2.5,
        text_gap: 0.625,
        center_mark: 0.0,
        dim_line_increment: 3.75,
        text_vertical: 1,
        text_vertical_position: 0.0,
        suppress_ext1: false,
        suppress_ext2: false,
        suppress_dim1: false,
        suppress_dim2: false,
        linear_factor: 1.0,
        decimals: 4,
        rounding: 0.0,
        postfix: String::new(),
        zero_suppression: 0,
        linear_unit_format: 2,
        decimal_separator: 46,
        text_style_name: "Standard".to_string(),
        text_style: StyleId(0),
        text_font: None,
    }
}
pub(crate) fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}
pub(crate) fn point(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn aligned_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Aligned,
        points: DimensionPoints::Linear {
            first: point(-21.0, 0.0, 0.0),
            second: point(21.0, 0.0, 0.0),
            dimension_line: point(-21.0, -30.0, 0.0),
        },
        text_middle: point(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: point(0.0, 0.0, 1.0),
    }
}
#[test]
pub(crate) fn linear_synthesis_builds_extension_lines_dimension_line_and_arrows() {
    let geometry = linear_synthesis(
        point(-21.0, 0.0, 0.0),
        point(21.0, 0.0, 0.0),
        point(-21.0, -30.0, 0.0),
        point(1.0, 0.0, 0.0),
        &style(),
    )
    .expect("synthesized");
    assert!(approx(geometry.measurement, 42.0));
    assert_eq!(
        geometry
            .children
            .iter()
            .filter(|c| matches!(c, SemanticGeometry::Line { .. }))
            .count(),
        3
    );
    assert_eq!(
        geometry
            .children
            .iter()
            .filter(|c| matches!(c, SemanticGeometry::Mesh(_)))
            .count(),
        2
    );
    assert!(approx(geometry.text_position.x, 0.0));
    assert!(approx(geometry.text_rotation, 0.0));
}
#[test]
pub(crate) fn vertical_linear_synthesis_rotates_text() {
    let geometry = linear_synthesis(
        point(30.0, 3.0, 0.0),
        point(30.0, -3.0, 0.0),
        point(45.0, 3.0, 0.0),
        point(0.0, 1.0, 0.0),
        &style(),
    )
    .expect("synthesized");
    assert!(approx(geometry.measurement, 6.0));
    assert!(approx(geometry.text_rotation, 90.0_f64.to_radians()));
}
#[test]
pub(crate) fn radial_synthesis_measures_the_leader() {
    let geometry = radial_synthesis(
        point(30.0, 0.0, 0.0),
        point(33.0, -4.0, 0.0),
        point(30.0, 0.0, 0.0),
        false,
        &style(),
    )
    .expect("synthesized");
    assert!(approx(geometry.measurement, 5.0));
    assert_eq!(
        geometry
            .children
            .iter()
            .filter(|c| matches!(c, SemanticGeometry::Mesh(_)))
            .count(),
        1
    );
}
#[test]
pub(crate) fn angular_synthesis_measures_the_arc() {
    // The arc-location pick sits in the counter-clockwise sector from +X to +Y,
    // so the measured angle is 90 degrees and the arc radius is its distance to
    // the vertex.
    let geometry = angular_synthesis(
        point(0.0, 0.0, 0.0),
        point(1.0, 0.0, 0.0),
        point(0.0, 1.0, 0.0),
        point(1.0, 1.0, 0.0),
        point(0.0, 0.0, 1.0),
        &style(),
    )
    .expect("angular geometry");
    assert!(approx(geometry.measurement, 90.0));
}
/// P5e / ADR 0017 U-1: the arc-location pick selects which angle is measured.
/// On the reflex side the same two rays measure 270 degrees.
#[test]
pub(crate) fn angular_synthesis_uses_the_arc_location_to_select_the_angle() {
    let geometry = angular_synthesis(
        point(0.0, 0.0, 0.0),
        point(1.0, 0.0, 0.0),
        point(0.0, 1.0, 0.0),
        point(-1.0, -1.0, 0.0),
        point(0.0, 0.0, 1.0),
        &style(),
    )
    .expect("angular geometry");
    assert!(
        approx(geometry.measurement, 270.0),
        "the reflex sector contains the arc pick: {}",
        geometry.measurement
    );
}
/// P5e / ADR 0017 U-8, pinned against the committed QCAD fixture `*D65` in
/// `fixtures/dxf/qcad-examples/entities.dxf`: line 1 is 13->14, line 2 is
/// 15->10, the vertex is their **intersection** (90, 40), and group 16 selects
/// the 113.172-degree sector. Group 42 in the fixture is the same value in
/// radians, and the anonymous block's ARC is centred on the intersection.
#[test]
pub(crate) fn angular_lines_synthesis_uses_the_intersection_and_the_arc_sector() {
    let geometry = angular_lines_synthesis(
        point(42.36353347545233, 19.58437148947957, 0.0),
        point(90.57446564376129, 40.24619956161199, 0.0),
        point(89.99999999999999, 39.37500000000001, 0.0),
        point(89.99999999999999, 71.31330052888579, 0.0),
        point(79.36581327116616, 53.74273154912756, 0.0),
        point(0.0, 0.0, 1.0),
        &style(),
    )
    .expect("angular line geometry");
    assert!(
        approx(geometry.measurement, 113.198_590_513_648_18),
        "group 42 is 1.975688113 rad = 113.19859 deg: {}",
        geometry.measurement
    );
    let arc = geometry
        .children
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Arc { center, .. } => Some(*center),
            _ => None,
        })
        .expect("an angular arc child");
    assert!(
        approx(arc.x, 90.0) && approx(arc.y, 40.0),
        "the arc is centred on the lines' intersection, got {arc:?}"
    );
}
#[test]
pub(crate) fn resolve_measurement_text_suppresses_trailing_zeros() {
    let mut style = style();
    style.decimals = 2;
    style.zero_suppression = 8;
    assert_eq!(resolve_measurement_text(None, "", "", 42.0, &style), "42");
    assert_eq!(resolve_measurement_text(None, "R", "", 5.0, &style), "R5");
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.0, &style),
        "45°"
    );
    assert_eq!(
        resolve_measurement_text(Some("R<>"), "R", "", 5.0, &style),
        "R5"
    );
}
#[test]
pub(crate) fn measurement_text_applies_the_linear_factor() {
    // Review: the formatting path had no DIMLFAC != 1 test.
    let mut style = style();
    style.linear_factor = 2.0;
    style.decimals = 2;
    assert_eq!(
        resolve_measurement_text(None, "", "", 21.0, &style),
        "42.00"
    );
}
#[test]
pub(crate) fn picture_branch_transformed_refuses_an_unplaceable_member() {
    // ADR 0017 A.5: a picture member the transform surface cannot place
    // (Spline/Shape/Opaque) refuses the whole entity, never a partial picture.
    let members = vec![
        SemanticGeometry::Line {
            start: point(0.0, 0.0, 0.0),
            end: point(1.0, 0.0, 0.0),
        },
        SemanticGeometry::Opaque {
            type_key: "AcDbProxyEntity".into(),
            version: 1,
            payload: vec![1],
        },
    ];
    let geometry = DimensionGeometry::from_picture(
        aligned_definition(),
        "Standard".to_string(),
        style(),
        None,
        members,
    )
    .expect("from_picture");
    assert!(
        geometry
            .transformed(&Transform3::translation(point(1.0, 0.0, 0.0)))
            .is_err(),
        "an unplaceable picture member must refuse the whole entity"
    );
}
#[test]
pub(crate) fn synthesized_display_matches_synthesis_of_the_definition() {
    // A.4 invariant 1: display == synthesis(definition, style).
    let definition = aligned_definition();
    let geometry =
        DimensionGeometry::synthesized(definition.clone(), "Standard".to_string(), style(), None)
            .expect("synthesized");
    let synthesized = synthesize(&definition, geometry.style()).expect("synthesis");
    let text = place_text(
        &definition,
        &synthesized,
        geometry.style(),
        None,
        "",
        "",
        TextAlignH::Center,
    );
    let mut expected = synthesized.children;
    expected.push(text);
    assert_eq!(geometry.display(), expected.as_slice());
    assert!(approx(geometry.measurement(), 42.0));
}
#[test]
pub(crate) fn text_h_align_rewrites_only_the_text_child_and_survives_transform() {
    let geometry =
        DimensionGeometry::synthesized(aligned_definition(), "Standard".to_string(), style(), None)
            .expect("synthesized");
    assert_eq!(geometry.text_h_align(), TextAlignH::Center);
    let text_before = geometry
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text {
                position,
                rotation,
                height,
                v_align,
                ..
            } => Some((*position, *rotation, *height, *v_align)),
            _ => None,
        })
        .expect("text child");

    let left = geometry.clone().with_text_h_align(TextAlignH::Left);
    assert_eq!(left.text_h_align(), TextAlignH::Left);
    // Every non-text child, and the text's position/rotation/height/vertical
    // alignment, are unchanged: only `h_align` is rewritten.
    let non_text_before: Vec<_> = geometry
        .display()
        .iter()
        .filter(|child| !matches!(child, SemanticGeometry::Text { .. }))
        .collect();
    let non_text_after: Vec<_> = left
        .display()
        .iter()
        .filter(|child| !matches!(child, SemanticGeometry::Text { .. }))
        .collect();
    assert_eq!(non_text_before, non_text_after);
    let text_after = left
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text {
                position,
                rotation,
                height,
                h_align,
                v_align,
                ..
            } => Some((*position, *rotation, *height, *h_align, *v_align)),
            _ => None,
        })
        .expect("text child");
    assert_eq!(
        text_after,
        (
            text_before.0,
            text_before.1,
            text_before.2,
            TextAlignH::Left,
            text_before.3,
        )
    );

    // A similarity copies the alignment and keeps the transformed text child in
    // step with it.
    let moved = left
        .transformed(&Transform3::translation(point(10.0, -2.0, 0.0)))
        .expect("transformed");
    assert_eq!(moved.text_h_align(), TextAlignH::Left);
    let moved_text = moved
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text { h_align, .. } => Some(*h_align),
            _ => None,
        })
        .expect("text child");
    assert_eq!(moved_text, TextAlignH::Left);
}
#[test]
pub(crate) fn translation_moves_definition_and_display_together() {
    let geometry =
        DimensionGeometry::synthesized(aligned_definition(), "Standard".to_string(), style(), None)
            .expect("synthesized");
    let delta = point(100.0, -5.0, 0.0);
    let moved = geometry
        .transformed(&Transform3::translation(delta))
        .expect("transformed");
    // Measurement is unchanged by a pure translation.
    assert!(approx(moved.measurement(), geometry.measurement()));
    // Every display child moved by exactly the translation.
    let text_of = |g: &DimensionGeometry| match g.display().last() {
        Some(SemanticGeometry::Text { position, .. }) => *position,
        other => panic!("expected text child, got {other:?}"),
    };
    let before = text_of(&geometry);
    let after = text_of(&moved);
    assert!(approx(after.x, before.x + delta.x));
    assert!(approx(after.y, before.y + delta.y));
    // The definition moved with the display.
    match moved.definition().points {
        DimensionPoints::Linear { first, .. } => {
            assert!(approx(first.x, 79.0));
            assert!(approx(first.y, -5.0));
        }
        ref other => panic!("expected linear points, got {other:?}"),
    }
}
#[test]
pub(crate) fn uniform_scale_rescales_measurement_and_text() {
    let geometry =
        DimensionGeometry::synthesized(aligned_definition(), "Standard".to_string(), style(), None)
            .expect("synthesized");
    let scaled = geometry
        .transformed(&Transform3::scale(3.0))
        .expect("transformed");
    // measurement is recomputed from the transformed definition: 42 * 3.
    assert!(approx(scaled.measurement(), 126.0));
    // text content tracks the measurement.
    let text = scaled
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .expect("text child");
    assert_eq!(text, "126.0000");
}
#[test]
pub(crate) fn non_uniform_scale_is_refused() {
    let geometry =
        DimensionGeometry::synthesized(aligned_definition(), "Standard".to_string(), style(), None)
            .expect("synthesized");
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = 2.0;
    matrix[1][1] = 3.0;
    let non_uniform = Transform3 { matrix };
    assert!(geometry.transformed(&non_uniform).is_err());
}
