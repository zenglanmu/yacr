#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn stretch_circle_moves_only_when_its_centre_is_enclosed() {
    let circle = || SemanticGeometry::Circle {
        center: point(5.0, 5.0),
        normal: p3(0.0, 0.0, 1.0),
        radius: 3.0,
    };
    // Fully enclosed: the whole circle is moved.
    let (mut app, mut session) = build(vec![ent(1, circle(), 0)], Vec::new());
    stretch(
        &mut app,
        &mut session,
        window(point(0.0, 0.0), point(10.0, 10.0)),
        point(0.0, 0.0),
        point(2.0, 3.0),
    )
    .unwrap();
    let (center, radius) = circle_of(&app, 1);
    assert!(near(center, point(7.0, 8.0)), "{center:?}");
    assert!((radius - 3.0).abs() < 1e-9, "radius is unchanged");

    // Centre enclosed but the circle is not fully enclosed: AutoCAD moves the
    // whole circle (it cannot be stretched), so the centre shifts.
    let (mut app2, mut session2) = build(vec![ent(1, circle(), 0)], Vec::new());
    stretch(
        &mut app2,
        &mut session2,
        window(point(0.0, 0.0), point(6.0, 6.0)),
        point(0.0, 0.0),
        point(1.0, 1.0),
    )
    .unwrap();
    let (center, radius) = circle_of(&app2, 1);
    assert!(near(center, point(6.0, 6.0)), "{center:?}");
    assert!((radius - 3.0).abs() < 1e-9);

    // Centre outside the crossing window: unchanged plus the named reason.
    let (mut app3, mut session3) = build(vec![ent(1, circle(), 0)], Vec::new());
    let before = revision(&app3);
    let outcome = stretch(
        &mut app3,
        &mut session3,
        window(point(0.0, 0.0), point(4.0, 4.0)),
        point(0.0, 0.0),
        point(1.0, 1.0),
    )
    .unwrap();
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app3), before);
    let (center, radius) = circle_of(&app3, 1);
    assert!(near(center, point(5.0, 5.0)), "{center:?}");
    assert!((radius - 3.0).abs() < 1e-9);
    assert!(
        has_code(&outcome, "drawing.stretch.circle_center_outside"),
        "{:?}",
        outcome.diagnostics
    );
}
/// A drawing with an INSERT (id 1) of a block whose member is a unit line, placed
/// at `(5, 5)`.
pub(crate) fn insert_app() -> (Application, SessionState) {
    let member = ent_in(
        100,
        SpaceId::Block(BlockId(0)),
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        0,
    );
    let insert = ent(
        1,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(p3(5.0, 5.0, 0.0)),
            attributes: Vec::new(),
        },
        1,
    );
    build(
        vec![member, insert],
        vec![BlockDefinition {
            id: BlockId(0),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        }],
    )
}
/// A fully enclosed INSERT is still translated as a whole. The **partial** case is
/// no longer "unchanged + `not_stretchable`": since the declared insertion-point
/// rule a partially enclosed block reference moves rigidly iff its insertion point
/// is inside the window, otherwise it is unchanged with
/// `drawing.stretch.insert_outside` — pinned in
/// `tests/drawing/stretch_insert.rs` (both arms, plus the rotated/scaled
/// no-refit case and the mixed insert+line window).
#[test]
pub(crate) fn stretch_fully_enclosed_insert_is_moved_whole() {
    // Fully enclosed: the insert's placement is translated by the displacement.
    let (mut app, mut session) = insert_app();
    stretch(
        &mut app,
        &mut session,
        window(point(0.0, 0.0), point(10.0, 10.0)),
        point(0.0, 0.0),
        point(2.0, 3.0),
    )
    .unwrap();
    let transform = insert_transform(&app, 1);
    assert!(
        near(transform.apply_point(point(0.0, 0.0)), point(7.0, 8.0)),
        "{transform:?}"
    );
}
/// A fully enclosed ARC is still translated as a whole. The **partial** case is
/// no longer "unchanged": since ADR 0016 decision E's per-vertex refinement an arc
/// stretches per endpoint under the declared rule, pinned in
/// `tests/drawing/stretch_curves.rs` (`stretch_arc_moves_only_the_in_window_*`,
/// the three refusals, and the clockwise case).
#[test]
pub(crate) fn stretch_fully_enclosed_arc_is_moved_whole() {
    let arc = || SemanticGeometry::Arc {
        center: point(5.0, 5.0),
        normal: p3(0.0, 0.0, 1.0),
        radius: 3.0,
        start: 0.0,
        sweep: std::f64::consts::PI,
    };
    let (mut app, mut session) = build(vec![ent(1, arc(), 0)], Vec::new());
    stretch(
        &mut app,
        &mut session,
        window(point(0.0, 0.0), point(10.0, 10.0)),
        point(0.0, 0.0),
        point(2.0, 3.0),
    )
    .unwrap();
    let (center, radius) = arc_of(&app, 1);
    assert!(near(center, point(7.0, 8.0)), "{center:?}");
    assert!((radius - 3.0).abs() < 1e-9);
    // The move is a translation: the stored angles are copied, never recomputed.
    match geometry_of(&app, 1) {
        SemanticGeometry::Arc { start, sweep, .. } => {
            assert_eq!(start, 0.0);
            assert_eq!(sweep, std::f64::consts::PI);
        }
        other => panic!("expected an arc, got {other:?}"),
    }
}
#[test]
pub(crate) fn stretch_text_moves_only_when_its_insertion_point_is_enclosed() {
    let text = || SemanticGeometry::Text {
        text: "AB".into(),
        position: point(5.0, 5.0),
        style: StyleId(0),
        height: 1.0,
        rotation: 0.0,
        font: None,
        h_align: Default::default(),
        v_align: Default::default(),
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    };
    // The insertion point is inside a crossing window that does not fully enclose
    // the run: TEXT/MTEXT follow the insertion-point rule, so the whole run moves.
    let (mut app, mut session) = build(vec![ent(1, text(), 0)], Vec::new());
    stretch(
        &mut app,
        &mut session,
        window(point(4.0, 4.0), point(6.0, 6.0)),
        point(0.0, 0.0),
        point(1.0, 1.0),
    )
    .unwrap();
    let SemanticGeometry::Text { position, .. } = geometry_of(&app, 1) else {
        panic!("expected TEXT");
    };
    assert!(near(position, point(6.0, 6.0)), "{position:?}");

    // The window crosses the run but the insertion point is outside: unchanged
    // plus the named `text_outside` reason.
    let mut outside = text();
    if let SemanticGeometry::Text { position, .. } = &mut outside {
        *position = point(0.0, 0.0);
    }
    let (mut app2, mut session2) = build(vec![ent(1, outside, 0)], Vec::new());
    let before = revision(&app2);
    let outcome = stretch(
        &mut app2,
        &mut session2,
        window(point(0.4, -1.0), point(3.0, 2.0)),
        point(0.0, 0.0),
        point(1.0, 1.0),
    )
    .unwrap();
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app2), before);
    assert!(
        has_code(&outcome, "drawing.stretch.text_outside"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn stretch_refuses_non_finite_degenerate_and_zero_displacement_inputs_without_change() {
    let cases: [(&str, [[f64; 2]; 2], Point3, Point3); 5] = [
        (
            "non-finite window corner",
            [[0.0, 0.0], [f64::NAN, 1.0]],
            point(0.0, 0.0),
            point(1.0, 1.0),
        ),
        (
            "non-finite base",
            window(point(-1.0, -1.0), point(2.0, 1.0)),
            point(f64::INFINITY, 0.0),
            point(1.0, 1.0),
        ),
        (
            "non-finite displacement",
            window(point(-1.0, -1.0), point(2.0, 1.0)),
            point(0.0, 0.0),
            point(f64::NAN, 1.0),
        ),
        (
            "degenerate rectangle (zero width)",
            window(point(0.0, 0.0), point(0.0, 5.0)),
            point(0.0, 0.0),
            point(1.0, 1.0),
        ),
        (
            "zero displacement",
            window(point(-1.0, -1.0), point(2.0, 1.0)),
            point(0.0, 0.0),
            point(0.0, 0.0),
        ),
    ];
    for (label, rect, base, delta) in cases {
        let (mut app, mut session) = build(
            vec![line(1, point(0.0, 0.0), point(10.0, 0.0), 0)],
            Vec::new(),
        );
        let before = revision(&app);
        let error = stretch(&mut app, &mut session, rect, base, delta).unwrap_err();
        assert!(
            matches!(error, CadError::InvalidInput(_)),
            "{label}: {error:?}"
        );
        assert_eq!(revision(&app), before, "{label} must change nothing");
        assert_eq!(entity_count(&app), 1, "{label}");
        assert_eq!(undo_depth(&app), 0, "{label} must record no history");
        let (start, end) = line_of(&app, 1);
        assert!(
            near(start, point(0.0, 0.0)) && near(end, point(10.0, 0.0)),
            "{label}: the geometry must be untouched"
        );
    }
}
#[test]
pub(crate) fn stretch_is_one_transaction_one_undo_step_and_undo_restores_exactly() {
    let (mut app, mut session) = build(
        vec![
            line(1, point(0.0, 0.0), point(10.0, 0.0), 0),
            line(2, point(0.0, 3.0), point(10.0, 3.0), 1),
        ],
        Vec::new(),
    );
    let original_1 = line_of(&app, 1);
    let original_2 = line_of(&app, 2);
    let before = revision(&app);
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(-1.0, -1.0), point(2.0, 4.0)),
        point(0.0, 0.0),
        point(0.0, 5.0),
    )
    .unwrap();
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step covers both entities");
    assert_eq!(outcome.objects.len(), 2, "both entities changed");
    assert_ne!(line_of(&app, 1), original_1);
    assert_ne!(line_of(&app, 2), original_2);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(line_of(&app, 1), original_1);
    assert_eq!(line_of(&app, 2), original_2);
    assert_eq!(undo_depth(&app), 0);
}
pub(crate) fn linear_dimension_geometry() -> SemanticGeometry {
    let style = DimensionStyleValues {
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
        text_style_name: "Standard".into(),
        text_style: StyleId(0),
        text_font: None,
    };
    let definition = DimensionDefinition {
        kind: DimensionKind::Aligned,
        points: DimensionPoints::Linear {
            first: point(0.0, 0.0),
            second: point(10.0, 0.0),
            dimension_line: point(5.0, -5.0),
        },
        text_middle: point(5.0, -5.0),
        text_rotation: 0.0,
        normal: p3(0.0, 0.0, 1.0),
    };
    let dimension =
        DimensionGeometry::synthesized(definition, "Standard".into(), style, None).unwrap();
    SemanticGeometry::Dimension(Box::new(dimension))
}
#[test]
pub(crate) fn stretch_moves_only_the_dimension_definition_points_inside_the_window() {
    let (mut app, mut session) = build(vec![ent(1, linear_dimension_geometry(), 0)], Vec::new());
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(-2.0, -2.0), point(2.0, 2.0)),
        point(0.0, 0.0),
        point(3.0, 4.0),
    )
    .unwrap();
    assert_eq!(undo_depth(&app), 1, "one undo step");
    let SemanticGeometry::Dimension(dimension) = geometry_of(&app, 1) else {
        panic!("expected a DIMENSION");
    };
    let DimensionPoints::Linear {
        first,
        second,
        dimension_line,
    } = &dimension.definition().points
    else {
        panic!("expected a linear definition");
    };
    assert!(
        near(*first, point(3.0, 4.0)),
        "in-window point moves: {first:?}"
    );
    assert!(
        near(*second, point(10.0, 0.0)),
        "outside point stays: {second:?}"
    );
    assert!(
        near(*dimension_line, point(5.0, -5.0)),
        "outside dimension line stays: {dimension_line:?}"
    );
    // The display and measurement were re-synthesized from the moved definition.
    assert!(!dimension.display().is_empty());
    assert!((dimension.measurement() - (7.0_f64 * 7.0 + 4.0 * 4.0).sqrt()).abs() < 1e-9);
    assert!(has_code(&outcome, "drawing.stretch"));
}
