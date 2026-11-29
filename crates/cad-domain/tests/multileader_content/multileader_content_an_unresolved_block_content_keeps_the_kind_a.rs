#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_unresolved_block_content_keeps_the_kind_and_reports_the_loss() {
    let leader = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: style(),
        style_name: "Standard".into(),
        override_mask: 0,
        content: MLeaderContent::Block(MLeaderBlockContent {
            block: None,
            name: "GONE".into(),
            handle: Some(0x2A),
            base_point: None,
            location: point(10.0, 5.0),
            scale: point(1.0, 1.0),
            rotation: 0.0,
            connection: 0,
        }),
        text: MLeaderText {
            string: String::new(),
            location: point(10.0, 5.0),
            rotation: 0.0,
            height: 0.2,
            width: 0.0,
            attachment_point: 2,
            left_attachment: 2,
        },
        roots: vec![MLeaderRoot {
            leader_index: 0,
            landing_point: point(10.0, 5.0),
            dogleg_vector: point(1.0, 0.0),
            dogleg_length: 2.0,
        }],
        lines: vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points: vec![point(0.0, 0.0), point(8.0, 5.0)],
            path_type: MLeaderPathType::StraightLineSegments,
            override_flags: 0,
            arrowhead_size: 0.5,
            arrowhead_handle: None,
        }],
        reserved: MLeaderReserved::default(),
        plane: PlaneFrame::default(),
    })
    .0;
    assert_eq!(leader.content().kind(), MLeaderContentKind::Block);
    assert_eq!(leader.block_content().expect("payload").handle, Some(0x2A));
    assert!(
        !leader
            .display()
            .iter()
            .any(|child| matches!(child, SemanticGeometry::Insert { .. })),
        "an unresolved block draws no instance"
    );
}
#[test]
pub(crate) fn tolerance_content_stores_the_frame_and_draws_border_dividers_and_cells() {
    let leader = created(MLeaderCreateContent::Tolerance {
        text: "|0.05|A|B".into(),
    });
    assert_eq!(leader.content().kind(), MLeaderContentKind::Tolerance);
    let tolerance = leader.tolerance_content().expect("the tolerance payload");
    assert_eq!(tolerance.text, "|0.05|A|B");
    // The frame height is the resolved style text height, and the stored
    // annotation height mirrors it (one DXF home: CONTEXT_DATA 41).
    assert!((tolerance.height - 0.2).abs() < 1e-12, "{tolerance:?}");
    assert!((leader.text().height - 0.2).abs() < 1e-12);
    assert_eq!(tolerance.cells(), vec!["0.05", "A", "B"]);

    // The leader path is one polyline, the frame border a second (closed) one;
    // the frame also draws one divider per internal boundary and one cell text.
    let polylines = leader
        .display()
        .iter()
        .filter(|child| matches!(child, SemanticGeometry::Polyline { .. }))
        .count();
    let closed = leader
        .display()
        .iter()
        .filter(|child| matches!(child, SemanticGeometry::Polyline { closed: true, .. }))
        .count();
    let lines = leader
        .display()
        .iter()
        .filter(|child| matches!(child, SemanticGeometry::Line { .. }))
        .count();
    let texts: Vec<&SemanticGeometry> = leader
        .display()
        .iter()
        .filter(|child| matches!(child, SemanticGeometry::Text { .. }))
        .collect();
    assert_eq!(polylines, 2, "the leader path and the frame border");
    assert_eq!(closed, 1, "one closed border rectangle");
    // One dogleg line plus one divider per internal compartment boundary.
    assert_eq!(lines, 3, "the dogleg and two compartment dividers");
    let dividers = leader
        .display()
        .iter()
        .filter(|child| match child {
            // A divider is vertical, full row height, and starts on the frame's
            // bottom edge.
            SemanticGeometry::Line { start, end } => {
                (start.x - end.x).abs() < 1e-12
                    && start.y <= 5.0 + 1e-12
                    && (end.y - start.y - 0.32).abs() < 1e-9
            }
            _ => false,
        })
        .count();
    assert_eq!(dividers, 2, "one divider per internal boundary");
    assert_eq!(texts.len(), 3, "one TEXT per compartment");
    let cells: Vec<String> = texts
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(cells, vec!["0.05", "A", "B"]);

    // The border is a closed four-vertex rectangle anchored at the content point.
    let border = leader
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Polyline { points, closed, .. } if *closed => {
                Some((points.clone(), *closed))
            }
            _ => None,
        })
        .expect("the border");
    assert!(border.1, "the border is closed");
    assert_eq!(border.0.len(), 4);
    assert_eq!(border.0[0], point(10.0, 5.0));
    // Every drawn text carries the frame height.
    for child in texts {
        if let SemanticGeometry::Text { height, .. } = child {
            assert!((height - 0.2).abs() < 1e-12, "{height}");
        }
    }
}
#[test]
pub(crate) fn a_tolerance_frame_without_any_compartment_draws_nothing_and_says_so() {
    let leader = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: style(),
        style_name: "Standard".into(),
        override_mask: 0,
        content: MLeaderContent::Tolerance(MLeaderToleranceContent {
            text: "||".into(),
            height: 0.2,
        }),
        text: MLeaderText {
            string: String::new(),
            location: point(10.0, 5.0),
            rotation: 0.0,
            height: 0.2,
            width: 0.0,
            attachment_point: 2,
            left_attachment: 2,
        },
        roots: vec![MLeaderRoot {
            leader_index: 0,
            landing_point: point(10.0, 5.0),
            dogleg_vector: point(1.0, 0.0),
            dogleg_length: 2.0,
        }],
        lines: vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points: vec![point(0.0, 0.0), point(8.0, 5.0)],
            path_type: MLeaderPathType::StraightLineSegments,
            override_flags: 0,
            arrowhead_size: 0.5,
            arrowhead_handle: None,
        }],
        reserved: MLeaderReserved::default(),
        plane: PlaneFrame::default(),
    });
    assert!(
        !leader
            .0
            .display()
            .iter()
            .any(|child| matches!(child, SemanticGeometry::Text { .. })),
        "no compartment means no cell text"
    );
    assert!(
        leader
            .1
            .iter()
            .any(|reason| reason.contains("tolerance content has no compartment")),
        "{:?}",
        leader.1
    );
}
#[test]
pub(crate) fn tolerance_content_refuses_an_empty_frame_and_a_non_finite_height() {
    let error = MultiLeaderGeometry::created_with_content(
        style(),
        "Standard".into(),
        2,
        point(0.0, 0.0),
        point(10.0, 5.0),
        MLeaderCreateContent::Tolerance { text: "   ".into() },
        Default::default(),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message)
            if message.contains("mleader.tolerance_text_required")),
        "{error:?}"
    );

    let mut bad_style = style();
    bad_style.text_height = f64::NAN;
    let error = MultiLeaderGeometry::created_with_content(
        bad_style,
        "Standard".into(),
        2,
        point(0.0, 0.0),
        point(10.0, 5.0),
        MLeaderCreateContent::Tolerance {
            text: "|0.05|A".into(),
        },
        Default::default(),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message)
            if message.contains("mleader.tolerance_height")),
        "{error:?}"
    );

    // The domain constructor refuses the same payload when it is built directly
    // (the import/creation funnels cannot store an undrawable frame).
    let error = MultiLeaderGeometry::new(MultiLeaderParts {
        style: style(),
        style_name: "Standard".into(),
        override_mask: 0,
        content: MLeaderContent::Tolerance(MLeaderToleranceContent {
            text: "|0.05".into(),
            height: f64::INFINITY,
        }),
        text: MLeaderText {
            string: String::new(),
            location: point(10.0, 5.0),
            rotation: 0.0,
            height: 0.2,
            width: 0.0,
            attachment_point: 2,
            left_attachment: 2,
        },
        roots: vec![MLeaderRoot {
            leader_index: 0,
            landing_point: point(10.0, 5.0),
            dogleg_vector: point(1.0, 0.0),
            dogleg_length: 2.0,
        }],
        lines: vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points: vec![point(0.0, 0.0), point(8.0, 5.0)],
            path_type: MLeaderPathType::StraightLineSegments,
            override_flags: 0,
            arrowhead_size: 0.5,
            arrowhead_handle: None,
        }],
        reserved: MLeaderReserved::default(),
        plane: PlaneFrame::default(),
    })
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message)
            if message.contains("mleader.tolerance_height")),
        "{error:?}"
    );
}
#[test]
pub(crate) fn block_content_refuses_a_non_finite_or_collapsing_scale() {
    for scale in [
        point(f64::NAN, 1.0),
        point(0.0, 1.0),
        point(1.0, f64::INFINITY),
    ] {
        let error = MultiLeaderGeometry::created_with_content(
            style(),
            "Standard".into(),
            2,
            point(0.0, 0.0),
            point(10.0, 5.0),
            MLeaderCreateContent::Block {
                block: BlockId(1),
                name: "Door".into(),
                base_point: Some(origin()),
            },
            Default::default(),
        );
        assert!(error.is_ok(), "creation always uses unit scale: {error:?}");

        // The constructor validates a stored payload (the import path).
        let error = MultiLeaderGeometry::new(MultiLeaderParts {
            style: style(),
            style_name: "Standard".into(),
            override_mask: 0,
            content: MLeaderContent::Block(MLeaderBlockContent {
                block: Some(BlockId(1)),
                name: "Door".into(),
                handle: None,
                base_point: Some(origin()),
                location: point(10.0, 5.0),
                scale,
                rotation: 0.0,
                connection: 0,
            }),
            text: MLeaderText {
                string: String::new(),
                location: point(10.0, 5.0),
                rotation: 0.0,
                height: 0.2,
                width: 0.0,
                attachment_point: 2,
                left_attachment: 2,
            },
            roots: vec![MLeaderRoot {
                leader_index: 0,
                landing_point: point(10.0, 5.0),
                dogleg_vector: point(1.0, 0.0),
                dogleg_length: 2.0,
            }],
            lines: vec![MLeaderLine {
                root_index: 0,
                index: 0,
                points: vec![point(0.0, 0.0), point(8.0, 5.0)],
                path_type: MLeaderPathType::StraightLineSegments,
                override_flags: 0,
                arrowhead_size: 0.5,
                arrowhead_handle: None,
            }],
            reserved: MLeaderReserved::default(),
            plane: PlaneFrame::default(),
        })
        .unwrap_err();
        assert!(
            matches!(error, CadError::InvalidInput(ref message)
                if message.contains("mleader.block_content_invalid")),
            "{scale:?}: {error:?}"
        );
    }
}
#[test]
pub(crate) fn mtext_and_content_less_creation_are_unchanged_by_the_content_channel() {
    let text = "Note";
    let by_text = MultiLeaderGeometry::created(
        style(),
        "Standard".into(),
        2,
        point(0.0, 0.0),
        point(10.0, 5.0),
        text.into(),
    )
    .expect("the pre-existing rule");
    let by_channel = created(MLeaderCreateContent::Text(text.into()));
    assert_eq!(by_text, by_channel, "MText creation is byte-identical");

    let content_less = MultiLeaderGeometry::created(
        style(),
        "Standard".into(),
        2,
        point(0.0, 0.0),
        point(10.0, 5.0),
        "  ".into(),
    )
    .expect("an empty text is a content-less leader");
    assert_eq!(content_less.content().kind(), MLeaderContentKind::None);
    assert_eq!(
        content_less,
        created(MLeaderCreateContent::Text("  ".into()))
    );

    // A block/tolerance leader has no replaceable text.
    for content in [
        MLeaderCreateContent::Block {
            block: BlockId(1),
            name: "Door".into(),
            base_point: Some(origin()),
        },
        MLeaderCreateContent::Tolerance {
            text: "|0.05".into(),
        },
    ] {
        let leader = created(content);
        let error = leader.with_text("x").unwrap_err();
        assert!(
            matches!(error, CadError::Unsupported(ref message)
                if message.contains("mleader.content_not_text")),
            "{error:?}"
        );
    }
}
