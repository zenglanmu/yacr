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
    assert_eq!(after.breaks(), std::slice::from_ref(&gap));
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

fn vertical_line(x: f64) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: point(x, -10.0, 0.0),
        end: point(x, 0.0, 0.0),
    }
}

fn horizontal_line(y: f64) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: point(-1.0, y, 0.0),
        end: point(11.0, y, 0.0),
    }
}

fn associated_gap(
    target: DimensionBreakTarget,
    start: Point3,
    end: Point3,
    sources: Vec<DimensionBreakSource>,
) -> DimensionBreak {
    DimensionBreak::new(target, start, end)
        .expect("gap fixture")
        .with_sources(sources)
        .expect("source fixture")
}

#[test]
pub(crate) fn break_sources_are_validated_bounded_and_survive_transforms() {
    let source = DimensionBreakSource::new(EntityId(7), DimensionBreakSourceKind::Line)
        .expect("valid source");
    assert_eq!(source.entity(), EntityId(7));
    assert_eq!(source.kind(), DimensionBreakSourceKind::Line);
    assert!(
        DimensionBreakSource::new(EntityId(0), DimensionBreakSourceKind::Line).is_err(),
        "a zero entity id cannot address a source"
    );
    for (token, kind, geometry) in [
        ("line", DimensionBreakSourceKind::Line, vertical_line(2.0)),
        (
            "polyline",
            DimensionBreakSourceKind::Polyline,
            SemanticGeometry::Polyline {
                points: vec![point(2.0, -1.0, 0.0), point(2.0, 1.0, 0.0)],
                bulges: vec![0.0],
                closed: false,
                width: 0.0,
            },
        ),
        (
            "circle",
            DimensionBreakSourceKind::Circle,
            SemanticGeometry::Circle {
                center: point(2.0, -5.0, 0.0),
                radius: 1.0,
                normal: point(0.0, 0.0, 1.0),
            },
        ),
        (
            "arc",
            DimensionBreakSourceKind::Arc,
            SemanticGeometry::Arc {
                center: point(2.0, -5.0, 0.0),
                radius: 1.0,
                start: 0.0,
                sweep: std::f64::consts::PI,
                normal: point(0.0, 0.0, 1.0),
            },
        ),
    ] {
        assert_eq!(kind.token(), token);
        assert_eq!(DimensionBreakSourceKind::from_token(token), Some(kind));
        assert_eq!(DimensionBreakSourceKind::of_geometry(&geometry), Some(kind));
    }
    assert!(DimensionBreakSourceKind::from_token("spline").is_none());
    assert!(
        DimensionBreakSourceKind::of_geometry(&SemanticGeometry::Point(point(1.0, 2.0, 0.0)))
            .is_none()
    );

    let gap = associated_gap(
        DimensionBreakTarget::DimensionLine,
        point(4.5, -5.0, 0.0),
        point(5.5, -5.0, 0.0),
        vec![source.clone()],
    );
    assert!(!gap.is_static());
    assert_eq!(gap.sources(), std::slice::from_ref(&source));

    // Duplicate sources, a zero id and over-cap lists are refused.
    let error = DimensionBreak::new(
        DimensionBreakTarget::DimensionLine,
        point(4.5, -5.0, 0.0),
        point(5.5, -5.0, 0.0),
    )
    .expect("gap")
    .with_sources(vec![source.clone(), source.clone()])
    .expect_err("duplicate source refused");
    assert!(format!("{error}").contains("listed twice"), "{error}");
    let many: Vec<DimensionBreakSource> = (1..=17)
        .map(|id| {
            DimensionBreakSource::new(EntityId(id), DimensionBreakSourceKind::Line).expect("source")
        })
        .collect();
    let error = DimensionBreak::new(
        DimensionBreakTarget::DimensionLine,
        point(4.5, -5.0, 0.0),
        point(5.5, -5.0, 0.0),
    )
    .expect("gap")
    .with_sources(many)
    .expect_err("over-cap sources refused");
    assert!(format!("{error}").contains("at most"), "{error}");

    // The source list is identity, not geometry: a transform and a style
    // rebuild keep it verbatim.
    let decorated = linear()
        .with_breaks(vec![gap.clone()])
        .expect("break applies");
    let moved = decorated
        .transformed(&Transform3::translation(point(100.0, -20.0, 0.0)))
        .expect("translate");
    assert_eq!(moved.breaks()[0].sources(), gap.sources());
    assert!(approx(moved.breaks()[0].start().x, 104.5));
    let restyled = decorated
        .with_style("Other".to_string(), style())
        .expect("restyle");
    assert_eq!(restyled.breaks(), decorated.breaks());
}

#[test]
pub(crate) fn break_gaps_record_their_crossing_sources_and_merge_overlapping_intervals() {
    let dimension = linear();
    let line = vertical_line(5.0);
    let gaps = break_gaps_for_crossings(&dimension, &[(EntityId(7), &line)])
        .expect("gaps for one crossing line");
    assert_eq!(gaps.len(), 1, "{gaps:?}");
    assert_eq!(gaps[0].target(), DimensionBreakTarget::DimensionLine);
    assert!(approx(gaps[0].start().x, 4.5) && approx(gaps[0].end().x, 5.5));
    assert_eq!(
        gaps[0].sources(),
        &[DimensionBreakSource::new(EntityId(7), DimensionBreakSourceKind::Line).unwrap()]
    );

    // A line crossing both extension lines yields one gap on each, both
    // recording the source.
    let horizontal = horizontal_line(-2.0);
    let gaps = break_gaps_for_crossings(&dimension, &[(EntityId(8), &horizontal)])
        .expect("gaps for the extension-line crossing");
    assert_eq!(gaps.len(), 2, "{gaps:?}");
    assert!(gaps
        .iter()
        .all(|gap| gap.sources().len() == 1 && gap.sources()[0].entity() == EntityId(8)));

    // Two crossings whose fixed-width gaps overlap merge into one gap that
    // records both sources.
    let near = vertical_line(5.2);
    let gaps = break_gaps_for_crossings(&dimension, &[(EntityId(7), &line), (EntityId(9), &near)])
        .expect("merged gaps");
    assert_eq!(gaps.len(), 1, "{gaps:?}");
    assert!(approx(gaps[0].start().x, 4.5) && approx(gaps[0].end().x, 5.7));
    let entities: Vec<u128> = gaps[0].sources().iter().map(|s| s.entity().0).collect();
    assert_eq!(entities, vec![7, 9]);

    // Two disjoint crossings yield two gaps.
    let far = vertical_line(8.0);
    let gaps = break_gaps_for_crossings(&dimension, &[(EntityId(7), &line), (EntityId(10), &far)])
        .expect("disjoint gaps");
    assert_eq!(gaps.len(), 2, "{gaps:?}");
}

#[test]
pub(crate) fn associative_break_gaps_are_rebuilt_from_post_edit_sources() {
    use std::collections::BTreeMap;
    let source_id = EntityId(7);
    let line = vertical_line(5.0);
    let gaps = break_gaps_for_crossings(&linear(), &[(source_id, &line)]).expect("gaps");
    let gap = gaps[0].clone();
    // A static gap is kept beside the associative gap.
    let static_gap = DimensionBreak::new(
        DimensionBreakTarget::DimensionLine,
        point(7.5, -5.0, 0.0),
        point(8.5, -5.0, 0.0),
    )
    .expect("static gap");
    let dimension = linear()
        .with_breaks(vec![gap.clone(), static_gap.clone()])
        .expect("breaks apply");

    // Moved source: the associative gap follows, the static gap stays.
    let moved = vertical_line(6.0);
    let mut post = BTreeMap::new();
    post.insert(source_id, Some(moved.clone()));
    let rebuilt = rebuild_dimension_breaks(&dimension, &post);
    assert!(rebuilt.changed);
    assert_eq!(rebuilt.breaks.len(), 2, "{:?}", rebuilt.breaks);
    let associative = rebuilt
        .breaks
        .iter()
        .find(|candidate| !candidate.is_static())
        .expect("associative gap");
    assert!(approx(associative.start().x, 5.5) && approx(associative.end().x, 6.5));
    assert_eq!(associative.sources().len(), 1);
    assert_eq!(associative.sources()[0].entity(), source_id);
    assert!(
        rebuilt.breaks.contains(&static_gap),
        "the static gap is kept verbatim"
    );

    // A recompute that yields the stored list reports no change.
    let mut same = BTreeMap::new();
    same.insert(source_id, Some(line.clone()));
    assert!(!rebuild_dimension_breaks(&dimension, &same).changed);

    // Erased / unsupported / non-crossing sources remove the associative gap
    // and keep the static one.
    let mut lost = BTreeMap::new();
    lost.insert(source_id, None);
    let rebuilt = rebuild_dimension_breaks(&dimension, &lost);
    assert!(rebuilt.changed);
    assert_eq!(rebuilt.breaks, vec![static_gap.clone()]);

    let point_source = SemanticGeometry::Point(point(5.0, -5.0, 0.0));
    let mut unsupported = BTreeMap::new();
    unsupported.insert(source_id, Some(point_source));
    assert_eq!(
        rebuild_dimension_breaks(&dimension, &unsupported).breaks,
        vec![static_gap.clone()]
    );

    let far = horizontal_line(100.0);
    let mut miss = BTreeMap::new();
    miss.insert(source_id, Some(far));
    assert_eq!(
        rebuild_dimension_breaks(&dimension, &miss).breaks,
        vec![static_gap.clone()]
    );

    // A dimension with only static gaps is never touched.
    let only_static = linear()
        .with_breaks(vec![static_gap.clone()])
        .expect("breaks");
    let mut any = BTreeMap::new();
    any.insert(source_id, Some(moved));
    let rebuilt = rebuild_dimension_breaks(&only_static, &any);
    assert!(!rebuilt.changed);
    assert_eq!(rebuilt.breaks, vec![static_gap]);
}
