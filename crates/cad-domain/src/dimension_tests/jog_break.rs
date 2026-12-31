//! `DIMJOGLINE` / `DIMBREAK` domain decorations: jog and break records, the
//! derived display geometry, and the subtype/picture/overlap refusals.

#![allow(unused_imports, unused_macros)]
use super::*;

fn linear() -> DimensionGeometry {
    DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::Linear { rotation: 0.0 },
            points: DimensionPoints::Linear {
                first: point(0.0, 0.0, 0.0),
                second: point(10.0, 0.0, 0.0),
                dimension_line: point(5.0, -5.0, 0.0),
            },
            text_middle: point(0.0, 0.0, 0.0),
            text_rotation: 0.0,
            normal: point(0.0, 0.0, 1.0),
        },
        "Standard".to_string(),
        style(),
        Some("<>".to_string()),
    )
    .expect("linear fixture")
}

fn radial() -> DimensionGeometry {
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
            normal: point(0.0, 0.0, 1.0),
        },
        "Standard".to_string(),
        style(),
        None,
    )
    .expect("radial fixture")
}

fn text_child(dimension: &DimensionGeometry) -> Option<SemanticGeometry> {
    dimension
        .display()
        .iter()
        .find(|child| matches!(child, SemanticGeometry::Text { .. }))
        .cloned()
}

fn line_count(dimension: &DimensionGeometry) -> usize {
    dimension
        .display()
        .iter()
        .filter(|child| matches!(child, SemanticGeometry::Line { .. }))
        .count()
}

/// Horizontal spans of display lines on `y`.
fn horizontal_spans(dimension: &DimensionGeometry, y: f64) -> Vec<(f64, f64)> {
    let mut spans: Vec<(f64, f64)> = dimension
        .display()
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Line { start, end }
                if approx(start.y, y) && approx(end.y, y) && (start.x - end.x).abs() > 1e-12 =>
            {
                Some((start.x.min(end.x), start.x.max(end.x)))
            }
            _ => None,
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans
}

fn jog_at_middle() -> DimensionJog {
    DimensionJog::new(point(5.0, -5.0, 0.0), 2.5).expect("jog fixture")
}

fn gap_at_middle() -> DimensionBreak {
    DimensionBreak::new(
        DimensionBreakTarget::DimensionLine,
        point(4.5, -5.0, 0.0),
        point(5.5, -5.0, 0.0),
    )
    .expect("gap fixture")
}

#[test]
pub(crate) fn a_jog_splits_the_dimension_line_and_keeps_measurement_and_text() {
    let base = linear();
    let base_text = text_child(&base);
    let base_lines = line_count(&base);
    assert_eq!(base_lines, 3, "two extension lines + the dimension line");
    assert!(approx(base.measurement(), 10.0));

    let jog = jog_at_middle();
    let after = base.with_jog(Some(jog.clone())).expect("jog applies");
    assert_eq!(after.jog(), Some(&jog));
    assert!(after.breaks().is_empty());
    assert_eq!(after.measurement(), base.measurement());
    assert_eq!(text_child(&after), base_text, "the text is unchanged");
    // The dimension line is split at [3.75, 6.25] and three raised segments
    // are added (r = min(height/2, span/4) = 1.25).
    assert_eq!(line_count(&after), base_lines + 4);
    let spans = horizontal_spans(&after, -5.0);
    assert_eq!(spans.len(), 2, "{spans:?}");
    assert!(
        approx(spans[0].0, 0.0) && approx(spans[0].1, 3.75),
        "{spans:?}"
    );
    assert!(
        approx(spans[1].0, 6.25) && approx(spans[1].1, 10.0),
        "{spans:?}"
    );
    // The raised horizontal segment is at y = -5 + 2.5.
    assert!(
        after.display().iter().any(|child| matches!(
            child,
            SemanticGeometry::Line { start, end }
                if approx(start.y, -2.5) && approx(end.y, -2.5)
        )),
        "the jog symbol has a raised horizontal segment"
    );

    // Clearing the jog re-synthesizes the plain dimension exactly.
    let cleared = after.with_jog(None).expect("clear jog");
    assert!(cleared.jog().is_none());
    assert_eq!(cleared, base);
}

#[test]
pub(crate) fn a_break_gap_splits_the_line_and_overlaps_are_refused() {
    let base = linear();
    let base_text = text_child(&base);
    let base_lines = line_count(&base);

    let gap = gap_at_middle();
    let after = base.with_breaks(vec![gap.clone()]).expect("break applies");
    assert_eq!(after.breaks(), &[gap.clone()]);
    assert!(after.jog().is_none());
    assert_eq!(after.measurement(), base.measurement());
    assert_eq!(text_child(&after), base_text, "the text is unchanged");
    assert_eq!(line_count(&after), base_lines + 1);
    let spans = horizontal_spans(&after, -5.0);
    assert_eq!(spans.len(), 2, "{spans:?}");
    assert!(
        approx(spans[0].0, 0.0) && approx(spans[0].1, 4.5),
        "{spans:?}"
    );
    assert!(
        approx(spans[1].0, 5.5) && approx(spans[1].1, 10.0),
        "{spans:?}"
    );

    // Two gaps that overlap on the same target line are refused.
    let overlapping = DimensionBreak::new(
        DimensionBreakTarget::DimensionLine,
        point(5.0, -5.0, 0.0),
        point(6.0, -5.0, 0.0),
    )
    .expect("gap");
    let error = base
        .with_breaks(vec![gap.clone(), overlapping])
        .expect_err("overlapping gaps are refused");
    assert!(
        format!("{error}").contains("overlap"),
        "the refusal names the overlap: {error}"
    );
    // Disjoint gaps on the same target and an overlapping projection on a
    // different target are accepted.
    let disjoint = DimensionBreak::new(
        DimensionBreakTarget::DimensionLine,
        point(7.5, -5.0, 0.0),
        point(8.5, -5.0, 0.0),
    )
    .expect("gap");
    let other_target = DimensionBreak::new(
        DimensionBreakTarget::ExtensionLine1,
        point(5.0, -5.5, 0.0),
        point(5.0, -4.5, 0.0),
    )
    .expect("gap");
    let both = base
        .with_breaks(vec![gap, disjoint, other_target])
        .expect("disjoint records apply");
    assert_eq!(both.breaks().len(), 3);
    assert_eq!(both.measurement(), base.measurement());
    assert_eq!(text_child(&both), base_text);
}

#[test]
pub(crate) fn non_linear_and_picture_dimensions_refuse_decorations() {
    let radial = radial();
    let error = radial
        .with_jog(Some(jog_at_middle()))
        .expect_err("a radius dimension has no dimension line");
    assert!(
        format!("{error}").contains("only a linear or aligned dimension"),
        "{error}"
    );
    let error = radial
        .with_breaks(vec![gap_at_middle()])
        .expect_err("a radius dimension has no dimension line");
    assert!(
        format!("{error}").contains("only a linear or aligned dimension"),
        "{error}"
    );

    // A picture-display linear dimension has no synthesized line to decorate.
    let picture = DimensionGeometry::from_picture(
        linear().definition().clone(),
        "Standard".to_string(),
        style(),
        None,
        vec![SemanticGeometry::Line {
            start: point(0.0, 0.0, 0.0),
            end: point(10.0, 0.0, 0.0),
        }],
    )
    .expect("picture fixture");
    let error = picture
        .with_jog(Some(jog_at_middle()))
        .expect_err("picture display has no synthesized line");
    assert!(format!("{error}").contains("picture-display"), "{error}");
    let error = picture
        .with_breaks(vec![gap_at_middle()])
        .expect_err("picture display has no synthesized line");
    assert!(format!("{error}").contains("picture-display"), "{error}");
    // Clearing both on a picture dimension is a no-op that keeps it verbatim.
    let unchanged = picture
        .with_line_decorations(None, Vec::new())
        .expect("no decorations");
    assert_eq!(unchanged, picture);
}

#[test]
pub(crate) fn decorations_survive_a_style_rebuild_and_scale_with_the_transform() {
    let decorated = linear()
        .with_line_decorations(Some(jog_at_middle()), vec![gap_at_middle()])
        .expect("decorations apply");
    assert!(decorated.jog().is_some());
    assert_eq!(decorated.breaks().len(), 1);

    // A style rebuild re-synthesizes the decorated display: records and
    // measurement survive.
    let restyled = decorated
        .with_style("Other".to_string(), style())
        .expect("restyle");
    assert_eq!(restyled.jog(), decorated.jog());
    assert_eq!(restyled.breaks(), decorated.breaks());
    assert_eq!(restyled.measurement(), decorated.measurement());
    assert_eq!(restyled.display(), decorated.display());

    // A translation moves the jog position and the gap endpoints.
    let moved = decorated
        .transformed(&Transform3::translation(point(100.0, -20.0, 0.0)))
        .expect("translate");
    let moved_jog = moved.jog().expect("jog survives");
    assert!(approx(moved_jog.position().x, 105.0));
    assert!(approx(moved_jog.position().y, -25.0));
    assert!(approx(moved_jog.height(), 2.5));
    let moved_gap = &moved.breaks()[0];
    assert!(approx(moved_gap.start().x, 104.5) && approx(moved_gap.start().y, -25.0));
    assert!(approx(moved_gap.end().x, 105.5) && approx(moved_gap.end().y, -25.0));
    assert!(approx(moved.measurement(), 10.0));

    // A uniform scale of 2 doubles the jog height and the gap length.
    let scaled = decorated
        .transformed(&Transform3::scale(2.0))
        .expect("scale");
    assert!(approx(scaled.jog().expect("jog survives").height(), 5.0));
    assert!(approx(scaled.breaks()[0].width(), 2.0));
    assert!(approx(scaled.measurement(), 20.0));
}
