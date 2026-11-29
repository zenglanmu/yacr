#![allow(unused_imports, unused_macros)]
use super::*;

/// Unmodelled source data is preserved verbatim in `reserved`, once per source
/// group, and makes the entity `Partial` (never `Complete`).
#[test]
pub(crate) fn reserved_bag_keeps_breaks_background_columns_and_line_bits() {
    let (doc, mut ml) = mleader_with_style();
    ml.context.background_fill_enabled = true;
    ml.context.background_scale_factor = 2.0;
    ml.context.column_type = 2;
    ml.context.column_width = 3.0;
    ml.context.column_sizes = vec![1.0, 2.0];
    ml.context.leader_roots[0]
        .break_points
        .push(acadrust::entities::StartEndPointPair::new(
            acadrust::types::Vector3::new(0.5, 0.0, 0.0),
            acadrust::types::Vector3::new(0.75, 0.0, 0.0),
        ));
    {
        let line = &mut ml.context.leader_roots[0].lines[0];
        line.break_points
            .push(acadrust::entities::StartEndPointPair::new(
                acadrust::types::Vector3::new(1.0, 0.0, 0.0),
                acadrust::types::Vector3::new(1.25, 0.0, 0.0),
            ));
        line.break_info_count = 1;
        line.line_color = acadrust::types::Color::Index(3);
        line.line_weight = acadrust::types::LineWeight::W0_50;
        line.line_type_handle = Some(acadrust::types::Handle::new(77));
    }
    // A second line carries complete `break_infos` **and** the legacy mirror:
    // only the complete record is stored, so a source pair is never written
    // twice (ADR 0019 C.2).
    let second_pair = acadrust::entities::StartEndPointPair::new(
        acadrust::types::Vector3::new(2.0, 0.0, 0.0),
        acadrust::types::Vector3::new(2.25, 0.0, 0.0),
    );
    {
        let root = &mut ml.context.leader_roots[0];
        let line = root.create_line(vec![
            acadrust::types::Vector3::new(2.0, 0.0, 0.0),
            acadrust::types::Vector3::new(4.0, 0.0, 0.0),
        ]);
        line.index = 1;
        line.break_info_count = 1;
        line.break_infos
            .push(acadrust::entities::multileader::LeaderLineBreakInfo {
                segment_index: 2,
                break_points: vec![second_pair],
            });
        line.break_points.push(second_pair);
    }
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, completeness) = builder.multileader_semantics(&ml);
    let multileader = migrated(&geometry);
    let reserved = multileader.reserved();

    assert_eq!(reserved.roots.len(), 1);
    assert_eq!(reserved.roots[0].breaks.len(), 1);
    assert_eq!(reserved.roots[0].breaks[0].start.x, 0.5);
    assert_eq!(reserved.lines.len(), 2);
    assert_eq!(reserved.lines[0].legacy_breaks.len(), 1);
    assert!(reserved.lines[0].breaks.is_empty());
    assert_eq!(reserved.lines[0].line_color.index, Some(3));
    assert_eq!(reserved.lines[0].line_type_handle, Some(77));
    assert_eq!(reserved.lines[0].root_index, 0);
    assert_eq!(reserved.lines[0].line_index, 0);
    assert_eq!(reserved.lines[1].breaks.len(), 1);
    assert_eq!(reserved.lines[1].breaks[0].segment_index, 2);
    assert!(reserved.lines[1].legacy_breaks.is_empty());
    assert_eq!(reserved.lines[1].line_index, 1);

    let background = reserved.background.expect("background preserved");
    assert!(background.fill_enabled);
    assert!(approx_value(background.scale_factor, 2.0));
    let columns = reserved.columns.as_ref().expect("columns preserved");
    assert_eq!(columns.column_type, 2);
    assert_eq!(columns.sizes, vec![1.0, 2.0]);

    match completeness {
        Completeness::Partial(reasons) => {
            assert!(
                reasons.iter().any(|r| r.contains("background")),
                "{reasons:?}"
            );
            assert!(reasons.iter().any(|r| r.contains("column")), "{reasons:?}");
            assert!(reasons.iter().any(|r| r.contains("breaks")), "{reasons:?}");
        }
        other => panic!("expected Partial, got {other:?}"),
    }
}
/// A translation moves every leader vertex, text and plane frame, and rebuilds
/// the display.
#[test]
pub(crate) fn multileader_translation_moves_geometry_and_rebuilds_display() {
    let (doc, ml) = mleader_with_style();
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, _) = builder.multileader_semantics(&ml);
    let multileader = migrated(&geometry).clone();
    let translate = Transform3::translation(Point3 {
        x: 10.0,
        y: -3.0,
        z: 2.0,
    });
    let moved = multileader
        .transformed(&translate)
        .expect("translation accepted");

    assert!(approx_point(
        moved.roots()[0].landing_point,
        Point3 {
            x: 19.0,
            y: -3.0,
            z: 2.0
        }
    ));
    assert!(approx_point(
        moved.lines()[0].points[0],
        Point3 {
            x: 10.0,
            y: -3.0,
            z: 2.0
        }
    ));
    assert!(approx_point(
        moved.plane().origin,
        Point3 {
            x: 10.0,
            y: -3.0,
            z: 2.0
        }
    ));
    match &moved.display()[0] {
        SemanticGeometry::Spline { control_points, .. } => {
            assert!(approx_point(
                control_points[0],
                Point3 {
                    x: 10.0,
                    y: -3.0,
                    z: 2.0
                }
            ));
        }
        other => panic!("expected the moved spline, got {other:?}"),
    }
    match &moved.display()[2] {
        SemanticGeometry::Line { start, end } => {
            assert!(approx_point(
                *start,
                Point3 {
                    x: 15.0,
                    y: -2.0,
                    z: 2.0
                }
            ));
            assert!(approx_point(
                *end,
                Point3 {
                    x: 15.339_549_875_050_866,
                    y: -2.084_887_468_762_717,
                    z: 2.0
                }
            ));
        }
        other => panic!("expected the moved dogleg, got {other:?}"),
    }
}
/// A rigid rotation rotates every leader vertex and the display, and adds the
/// same delta to the text rotation.
#[test]
pub(crate) fn multileader_rotation_moves_geometry_and_rebuilds_display() {
    let (doc, mut ml) = mleader_with_style();
    ml.context.has_text_contents = true;
    ml.context.text_string = "Note".into();
    ml.context.text_location = acadrust::types::Vector3::new(10.0, 2.0, 0.0);
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, _) = builder.multileader_semantics(&ml);
    let multileader = migrated(&geometry).clone();
    // 90 degrees counter-clockwise about +Z.
    let rotate = Transform3::from_basis(
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        Point3 {
            x: -1.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    let rotated = multileader.transformed(&rotate).expect("rotation accepted");
    assert!(approx_point(
        rotated.roots()[0].landing_point,
        Point3 {
            x: 0.0,
            y: 9.0,
            z: 0.0
        }
    ));
    match &rotated.display()[0] {
        SemanticGeometry::Spline { control_points, .. } => {
            assert!(approx_point(
                control_points[1],
                Point3 {
                    x: -1.0,
                    y: 1.0,
                    z: 0.0
                }
            ));
        }
        other => panic!("expected the rotated spline, got {other:?}"),
    }
    let text = rotated
        .display()
        .iter()
        .find_map(find_text)
        .expect("text child");
    match text {
        SemanticGeometry::Text {
            position, rotation, ..
        } => {
            assert!(approx_point(
                *position,
                Point3 {
                    x: -2.0,
                    y: 10.0,
                    z: 0.0
                }
            ));
            assert!(approx_value(*rotation, std::f64::consts::FRAC_PI_2));
        }
        other => panic!("expected text, got {other:?}"),
    }
}
/// Scaling (uniform or not) and mirroring are refused for the whole entity
/// (ADR 0019 C.5).
#[test]
pub(crate) fn multileader_refuses_scale_mirror_and_non_uniform_transform() {
    let (doc, ml) = mleader_with_style();
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, _) = builder.multileader_semantics(&ml);
    let multileader = migrated(&geometry).clone();

    let uniform = Transform3::scale(2.0);
    assert!(multileader.transformed(&uniform).is_err());
    // A true reflection: `from_basis` derives the Z column, so it would produce
    // a proper rotation here; flip X explicitly instead.
    let mut mirror = Transform3::identity();
    mirror.matrix[0][0] = -1.0;
    assert!(multileader.transformed(&mirror).is_err());
    let non_uniform = Transform3::from_basis(
        Point3 {
            x: 2.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    assert!(multileader.transformed(&non_uniform).is_err());
}
/// Block and tolerance content are first-class too: every `172` kind maps onto
/// the one `MultiLeader` variant, and the content payload is stored.
#[test]
pub(crate) fn block_and_tolerance_content_reach_the_one_variant() {
    // A tolerance leader: the entity kind reads as `None` in acadrust 0.6.8 for
    // `172 = 3`, so the kind comes from the style record (`170 = 3`) plus the text
    // payload — the only encoding DXF has.
    let (mut doc, mut ml) = mleader_with_style();
    ml.content_type = acadrust::entities::LeaderContentType::None; // what `172 = 3` parses as
    ml.context.has_text_contents = true;
    ml.context.text_string = "|0.05|A|B".into();
    ml.context.text_height = 0.25;
    ml.context.text_location = acadrust::types::Vector3::new(10.0, 2.0, 0.0);
    if let Some(acadrust::objects::ObjectType::MultiLeaderStyle(style)) =
        ml.style_handle.and_then(|handle| doc.objects.get(&handle))
    {
        let mut style = style.clone();
        style.content_type = acadrust::objects::LeaderContentType::Tolerance;
        doc.objects.insert(
            ml.style_handle.expect("style handle"),
            acadrust::objects::ObjectType::MultiLeaderStyle(style),
        );
    }
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, completeness) = builder.multileader_semantics(&ml);
    let SemanticGeometry::MultiLeader(leader) = &geometry else {
        panic!("tolerance content belongs to the variant: {geometry:?}");
    };
    assert_eq!(
        *leader.content(),
        MLeaderContent::Tolerance(cad_domain::MLeaderToleranceContent {
            text: "|0.05|A|B".into(),
            height: 0.25,
        })
    );
    assert!(matches!(completeness, Completeness::Partial(_)));
    // The frame is drawn: a closed border plus one text per compartment.
    assert!(leader
        .display()
        .iter()
        .any(|child| matches!(child, SemanticGeometry::Polyline { closed: true, .. })));

    // A block-content leader whose handle does not resolve keeps the kind and the
    // raw handle, and names the loss instead of silently dropping the annotation.
    let (doc, mut ml) = mleader_with_style();
    ml.content_type = acadrust::entities::LeaderContentType::Block;
    ml.context.has_block_contents = true;
    ml.context.block_content_handle = Some(acadrust::types::Handle::new(0x2A));
    ml.context.block_content_location = acadrust::types::Vector3::new(10.0, 2.0, 0.0);
    ml.context.block_content_scale = acadrust::types::Vector3::new(2.0, 3.0, 1.0);
    ml.context.block_rotation = 0.5;
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, completeness) = builder.multileader_semantics(&ml);
    let SemanticGeometry::MultiLeader(leader) = &geometry else {
        panic!("block content belongs to the variant: {geometry:?}");
    };
    assert_eq!(leader.content().kind(), MLeaderContentKind::Block);
    let block = leader.block_content().expect("the block payload");
    assert_eq!(block.handle, Some(0x2A));
    assert_eq!(block.block, None, "an unknown handle resolves no block");
    assert_eq!(block.scale.x, 2.0);
    assert_eq!(block.scale.y, 3.0);
    assert!((block.rotation - 0.5).abs() < 1e-12);
    assert!(
        !leader
            .display()
            .iter()
            .any(|child| matches!(child, SemanticGeometry::Insert { .. })),
        "an unresolved block draws no instance"
    );
    match completeness {
        Completeness::Partial(reasons) => assert!(
            reasons.iter().any(|r| r.contains("block content")),
            "{reasons:?}"
        ),
        other => panic!("expected Partial, got {other:?}"),
    }
}
/// B2: the variant path used to lose the entity-level custom arrowhead handle
/// (entity-tail `342`) silently. It now reports the pre-P7b reason and names the
/// dropped handle.
#[test]
pub(crate) fn entity_level_custom_arrowhead_is_a_named_deviation() {
    let (doc, mut ml) = mleader_with_style();
    ml.arrowhead_handle = Some(acadrust::types::Handle::new(0x2A));
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, completeness) = builder.multileader_semantics(&ml);
    assert!(
        matches!(geometry, SemanticGeometry::MultiLeader(_)),
        "MText content stays on the variant path: {geometry:?}"
    );

    let Completeness::Partial(reasons) = completeness else {
        panic!("expected Partial, got {completeness:?}");
    };
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("custom multileader arrowhead blocks are not expanded")),
        "{reasons:?}"
    );
    assert!(
        reasons.iter().any(|reason| reason.contains("2A")
            && reason.contains("entity-tail 342")
            && reason.contains("default arrowhead")),
        "{reasons:?}"
    );
}
