#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
pub(crate) fn style() -> MLeaderStyleValues {
    MLeaderStyleValues {
        path_type: MLeaderPathType::StraightLineSegments,
        enable_landing: true,
        enable_dogleg: true,
        landing_distance: 2.0,
        landing_gap: 0.1,
        arrowhead_size: 0.5,
        text_height: 0.2,
        text_style: StyleId(0),
        text_style_name: "Standard".into(),
        text_font: Some("arial.ttf".into()),
        scale_factor: 1.0,
        text_angle_type: MLeaderTextAngle::Horizontal,
    }
}
/// The raw creation result (for the refusal tests).
pub(crate) fn created_result(
    content: MLeaderCreateContent,
) -> cad_domain::CadResult<MultiLeaderGeometry> {
    MultiLeaderGeometry::created_with_content(
        style(),
        "Standard".into(),
        2,
        point(0.0, 0.0),
        point(10.0, 5.0),
        content,
        Default::default(),
    )
}
pub(crate) fn created(content: MLeaderCreateContent) -> MultiLeaderGeometry {
    MultiLeaderGeometry::created_with_content(
        style(),
        "Standard".into(),
        2,
        point(0.0, 0.0),
        point(10.0, 5.0),
        content,
        Default::default(),
    )
    .expect("a valid created leader")
}
/// The block instance of a block-content leader's display.
pub(crate) fn block_insert(leader: &MultiLeaderGeometry) -> (BlockId, cad_domain::Transform3) {
    leader
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Insert {
                block, transform, ..
            } => Some((*block, *transform)),
            _ => None,
        })
        .expect("block content draws one block instance")
}
/// The stored base point a created block content uses (`base_point` argument of
/// every `MLeaderCreateContent::Block` in these tests unless stated otherwise).
pub(crate) fn origin() -> Point3 {
    point(0.0, 0.0)
}
#[test]
pub(crate) fn the_four_content_kinds_use_the_dxf_codes() {
    for (kind, code) in [
        (MLeaderContentKind::None, 0),
        (MLeaderContentKind::Block, 1),
        (MLeaderContentKind::Text, 2),
        (MLeaderContentKind::Tolerance, 3),
    ] {
        assert_eq!(kind.dxf(), code);
        assert_eq!(MLeaderContentKind::from_dxf(code), Some(kind));
    }
    assert_eq!(MLeaderContentKind::from_dxf(4), None);
    assert_eq!(MLeaderContentKind::from_dxf(-1), None);
}
#[test]
pub(crate) fn block_content_stores_its_identity_and_draws_one_block_instance() {
    let leader = created(MLeaderCreateContent::Block {
        block: BlockId(7),
        name: "Door".into(),
        base_point: Some(origin()),
    });
    assert_eq!(leader.content().kind(), MLeaderContentKind::Block);
    let block = leader.block_content().expect("the block payload");
    assert_eq!(block.block, Some(BlockId(7)));
    assert_eq!(block.name, "Door");
    // Created content carries no source handle and unit placement.
    assert_eq!(block.handle, None);
    assert_eq!(block.location, point(10.0, 5.0));
    assert_eq!(block.rotation, 0.0);
    assert_eq!(block.connection, 0);
    assert_eq!(block.scale.x, 1.0);
    assert_eq!(block.scale.y, 1.0);
    assert_eq!(block.scale.z, 1.0);
    // The annotation string stays empty: a block-content leader has no MText.
    assert_eq!(leader.text().string, "");

    let (block_id, transform) = block_insert(&leader);
    assert_eq!(block_id, BlockId(7));
    // The content point is where the block is placed (the import/export and
    // display composition the pre-P7b compound path already used).
    let placed = transform.apply_point(point(0.0, 0.0));
    assert!((placed.x - 10.0).abs() < 1e-12, "{placed:?}");
    assert!((placed.y - 5.0).abs() < 1e-12, "{placed:?}");
}
#[test]
pub(crate) fn a_non_zero_base_point_lands_on_the_content_point() {
    // The content point receives the block's **base point**, exactly like an
    // `INSERT`: `T(location) · R(rotation) · S(scale) · T(−base)`.
    let base = point(3.0, -2.0);
    let leader = created(MLeaderCreateContent::Block {
        block: BlockId(7),
        name: "Door".into(),
        base_point: Some(base),
    });
    let block = leader.block_content().expect("the payload");
    assert_eq!(block.base_point, Some(base));
    assert_eq!(block.location, point(10.0, 5.0));
    let (_, transform) = block_insert(&leader);
    // The base point is what lands on the content point…
    let placed = transform.apply_point(base);
    assert!((placed.x - 10.0).abs() < 1e-12, "{placed:?}");
    assert!((placed.y - 5.0).abs() < 1e-12, "{placed:?}");
    // …and the definition origin moves by the negated base point.
    let origin_placed = transform.apply_point(origin());
    assert!((origin_placed.x - 7.0).abs() < 1e-12, "{origin_placed:?}");
    assert!((origin_placed.y - 7.0).abs() < 1e-12, "{origin_placed:?}");
}
#[test]
pub(crate) fn the_block_placement_composes_rotation_and_scale_before_the_base_offset() {
    // A stored payload with rotation and non-uniform scale: the linear part is
    // `R · S`, and the translation is `location − R · S · base`.
    let base = point(1.0, 2.0);
    let (leader, _) = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: style(),
        style_name: "Standard".into(),
        override_mask: 0,
        content: MLeaderContent::Block(MLeaderBlockContent {
            block: Some(BlockId(7)),
            name: "Door".into(),
            handle: None,
            base_point: Some(base),
            location: point(10.0, 5.0),
            scale: Point3 {
                x: 2.0,
                y: 3.0,
                z: 1.0,
            },
            rotation: std::f64::consts::FRAC_PI_2,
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
    });
    let (_, transform) = block_insert(&leader);
    // R(90°) · S(2,3) maps (x, y) to (-3y, 2x).
    assert!(
        (transform.matrix[0][0] - 0.0).abs() < 1e-12,
        "{:?}",
        transform.matrix
    );
    assert!(
        (transform.matrix[0][1] + 3.0).abs() < 1e-12,
        "{:?}",
        transform.matrix
    );
    assert!(
        (transform.matrix[1][0] - 2.0).abs() < 1e-12,
        "{:?}",
        transform.matrix
    );
    assert!(
        (transform.matrix[1][1] - 0.0).abs() < 1e-12,
        "{:?}",
        transform.matrix
    );
    // base (1,2) → (-6, 2); the content point (10,5) places it: t = (16, 3).
    let placed = transform.apply_point(base);
    assert!((placed.x - 10.0).abs() < 1e-12, "{placed:?}");
    assert!((placed.y - 5.0).abs() < 1e-12, "{placed:?}");
    assert!(
        (transform.matrix[0][3] - 16.0).abs() < 1e-12,
        "{:?}",
        transform.matrix
    );
    assert!(
        (transform.matrix[1][3] - 3.0).abs() < 1e-12,
        "{:?}",
        transform.matrix
    );
}
#[test]
pub(crate) fn a_zero_base_point_placement_is_the_identity_base_factor() {
    // The pre-compensation formula was `T(location) · R · S`; with a zero base
    // point the new composition is that same matrix, byte for byte.
    let (leader, _) = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: style(),
        style_name: "Standard".into(),
        override_mask: 0,
        content: MLeaderContent::Block(MLeaderBlockContent {
            block: Some(BlockId(7)),
            name: "Door".into(),
            handle: None,
            base_point: Some(origin()),
            location: point(10.0, 5.0),
            scale: Point3 {
                x: 2.0,
                y: 3.0,
                z: 1.0,
            },
            rotation: 0.25,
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
    });
    let (_, transform) = block_insert(&leader);
    // The old formula, written out independently.
    let (sin, cos) = 0.25_f64.sin_cos();
    let expected = [
        [cos * 2.0, -sin * 3.0, 0.0, 10.0],
        [sin * 2.0, cos * 3.0, 0.0, 5.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    for row in 0..4 {
        for column in 0..4 {
            assert!(
                (transform.matrix[row][column] - expected[row][column]).abs() < 1e-12,
                "({row}, {column}): {:?} != {expected:?}",
                transform.matrix
            );
        }
    }
}
#[test]
pub(crate) fn block_content_without_a_base_point_is_refused_by_name() {
    let error = created_result(MLeaderCreateContent::Block {
        block: BlockId(7),
        name: "Door".into(),
        base_point: None,
    })
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message)
            if message.contains("mleader.block_metadata_missing")),
        "{error:?}"
    );
}
#[test]
pub(crate) fn an_imported_block_without_a_base_point_draws_nothing_and_says_so() {
    let (leader, reasons) = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: style(),
        style_name: "Standard".into(),
        override_mask: 0,
        content: MLeaderContent::Block(MLeaderBlockContent {
            block: Some(BlockId(7)),
            name: "Door".into(),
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
    });
    assert!(
        !leader
            .display()
            .iter()
            .any(|child| matches!(child, SemanticGeometry::Insert { .. })),
        "a block with no base point is never placed at a guessed origin"
    );
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("no stored base point")),
        "{reasons:?}"
    );
}
