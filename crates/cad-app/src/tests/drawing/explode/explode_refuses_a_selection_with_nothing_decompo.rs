#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn explode_refuses_a_selection_with_nothing_decomposable_and_writes_nothing() {
    for geometry in [
        line(0.0, 0.0, 1.0, 0.0),
        text_geometry(),
        SemanticGeometry::Spline {
            degree: 3,
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            control_points: vec![
                point(0.0, 0.0),
                point(1.0, 0.0),
                point(1.0, 1.0),
                point(2.0, 1.0),
            ],
            weights: vec![1.0; 4],
            closed: false,
        },
        SemanticGeometry::Shape {
            shape_name: "x".into(),
            code: 1,
            position: point(0.0, 0.0),
            size: 1.0,
            rotation: 0.0,
            font: None,
        },
        SemanticGeometry::Opaque {
            type_key: "ACAD_PROXY_ENTITY".into(),
            version: 1,
            payload: vec![1, 2, 3],
        },
    ] {
        let (mut app, mut session) = single_app(geometry, "AcDbEntity");
        let before = revision(&app);
        select_one(&mut app, &mut session, 1);
        let error = explode(&mut app, &mut session).expect_err("not decomposable");
        assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
        assert_eq!(revision(&app), before, "a refusal changes nothing");
        assert_eq!(entity_count(&app), 1);
        assert_eq!(undo_depth(&app), 0);
    }

    // An empty selection is an explicit refusal.
    let (mut app, mut session) =
        polyline_app(vec![point(0.0, 0.0), point(2.0, 0.0)], vec![0.0], false);
    let before = revision(&app);
    let error = explode(&mut app, &mut session).expect_err("an empty selection is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 1);
}
#[test]
pub(crate) fn explode_refuses_a_non_decomposable_child_explicitly_by_kind() {
    // A Compound whose child is Text (only reachable via a compound in this
    // build). ADR 0019 decision B made Text transformable, so the refusal is now
    // its **own named reason** (`push_produced`/`child_refusal`), not a transform
    // side effect — and the behaviour (whole command fails) is unchanged.
    for geometry in [
        text_geometry(),
        SemanticGeometry::Spline {
            degree: 3,
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            control_points: vec![
                point(0.0, 0.0),
                point(1.0, 0.0),
                point(1.0, 1.0),
                point(2.0, 1.0),
            ],
            weights: vec![1.0; 4],
            closed: false,
        },
        SemanticGeometry::Shape {
            shape_name: "x".into(),
            code: 1,
            position: point(0.0, 0.0),
            size: 1.0,
            rotation: 0.0,
            font: None,
        },
        SemanticGeometry::Opaque {
            type_key: "ACAD_PROXY_ENTITY".into(),
            version: 1,
            payload: vec![1, 2, 3],
        },
    ] {
        let kind = crate::app_drawing::class_name(&geometry);
        let compound = SemanticGeometry::Compound(vec![line(0.0, 0.0, 1.0, 0.0), geometry]);
        let (mut app, mut session) = single_app(compound, "AcDbCompound");
        let before = revision(&app);
        select_one(&mut app, &mut session, 1);
        let error = explode(&mut app, &mut session).expect_err("non-decomposable child");
        match error {
            CadError::Unsupported(reason) => {
                assert!(
                    reason.contains(kind),
                    "the refusal must name {kind}: {reason}"
                );
                assert!(
                    reason.contains("EXPLODE does not decompose"),
                    "the refusal must be the explicit kind refusal: {reason}"
                );
            }
            other => panic!("expected an Unsupported refusal, got {other:?}"),
        }
        assert_eq!(revision(&app), before, "a refusal changes nothing");
        assert_eq!(entity_count(&app), 1);
        assert_eq!(undo_depth(&app), 0);
    }
}
#[test]
pub(crate) fn explode_refuses_image_and_mask_by_policy_not_by_the_transform_layer() {
    // IMAGE/MASK are transformable, so their refusal is a stated policy choice.
    for geometry in [image_geometry(), mask_geometry()] {
        // Top-level: the policy reason.
        let (mut app, mut session) = single_app(geometry.clone(), "AcDbRasterImage");
        select_one(&mut app, &mut session, 1);
        let error = explode(&mut app, &mut session).expect_err("image/mask refused");
        match error {
            CadError::Unsupported(reason) => assert!(
                reason.contains("policy"),
                "the refusal must state the policy reason: {reason}"
            ),
            other => panic!("expected an Unsupported policy refusal, got {other:?}"),
        }

        // As a Compound child the same policy reason applies.
        let compound = SemanticGeometry::Compound(vec![geometry]);
        let (mut app, mut session) = single_app(compound, "AcDbCompound");
        select_one(&mut app, &mut session, 1);
        let error = explode(&mut app, &mut session).expect_err("image/mask child refused");
        match error {
            CadError::Unsupported(reason) => assert!(
                reason.contains("policy"),
                "the refusal must state the policy reason: {reason}"
            ),
            other => panic!("expected an Unsupported policy refusal, got {other:?}"),
        }
    }
}
#[test]
pub(crate) fn explode_refuses_a_dimension_like_compound_by_type_key() {
    for type_key in ["AcDbDimension", "AcDbTable", "AcDbMultiLeader"] {
        let compound = SemanticGeometry::Compound(vec![line(0.0, 0.0, 1.0, 0.0)]);
        let (mut app, mut session) = single_app(compound, type_key);
        let before = revision(&app);
        select_one(&mut app, &mut session, 1);
        let error = explode(&mut app, &mut session).expect_err("dimension-like compound refused");
        match error {
            CadError::Unsupported(reason) => assert!(
                reason.contains("type_key"),
                "the refusal must name the type_key reason: {reason}"
            ),
            other => panic!("expected an Unsupported type_key refusal, got {other:?}"),
        }
        assert_eq!(revision(&app), before);
        assert_eq!(entity_count(&app), 1);
        assert_eq!(undo_depth(&app), 0);
    }
}
#[test]
pub(crate) fn explode_dimension_produces_its_display_children_and_deletes_the_source() {
    // ADR 0017 A.8 / AutoCAD: EXPLODE loses associativity and yields the
    // dimension's real display objects (lines, the angular arc if any, arrow
    // triangle meshes and the measurement text) on the dimension's layer, space
    // and draw order; the source is deleted in the same one-undo transaction.
    let dimension = DimensionGeometry::synthesized(
        dimension_definition(),
        "Standard".into(),
        dimension_style(),
        None,
    )
    .expect("synthesized");
    let display = dimension.display().to_vec();
    let (mut app, mut session) = single_app(
        SemanticGeometry::Dimension(Box::new(dimension)),
        "AcDbDimension",
    );
    let source = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .cloned()
        .expect("the dimension source");
    select_one(&mut app, &mut session, 1);
    let outcome = explode(&mut app, &mut session).unwrap();

    assert_eq!(
        outcome.objects.len(),
        display.len(),
        "every display child becomes one real entity"
    );
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1))
            .is_none(),
        "the dimension source is deleted"
    );
    let produced = model_geometry(&app);
    assert_eq!(produced.len(), display.len());
    let mut remaining = display;
    for (id, geometry) in &produced {
        let index = remaining
            .iter()
            .position(|child| child == geometry)
            .expect("each display child is produced exactly once");
        remaining.remove(index);
        let entity = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(*id)
            .cloned()
            .expect("the produced entity");
        assert_eq!(entity.layer, source.layer, "the dimension's layer");
        assert_eq!(entity.space, source.space, "the dimension's space");
        assert_eq!(
            entity.draw_order, source.draw_order,
            "the dimension's draw order"
        );
    }
    assert!(remaining.is_empty(), "no display child is dropped");
    assert!(
        produced
            .iter()
            .any(|(_, geometry)| matches!(geometry, SemanticGeometry::Line { .. })),
        "the dimension lines are real LINE entities"
    );
    assert!(
        produced
            .iter()
            .any(|(_, geometry)| matches!(geometry, SemanticGeometry::Mesh(_))),
        "the arrowheads are triangle meshes"
    );
    let text = produced
        .iter()
        .find_map(|(id, geometry)| match geometry {
            SemanticGeometry::Text { text, .. } => Some((*id, text.clone())),
            _ => None,
        })
        .expect("the measurement text is a real TEXT entity");
    assert!(!text.1.is_empty());
    let text_entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(text.0)
        .cloned()
        .expect("the produced text");
    assert_eq!(text_entity.object.type_key, "AcDbText");
    assert_eq!(undo_depth(&app), 1, "one transaction / one undo step");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1))
            .is_some(),
        "one undo restores the dimension source"
    );
    assert_eq!(
        entity_count(&app),
        1,
        "one undo also removes every produced child"
    );
}
/// A synthesized dimension's style snapshot for the EXPLODE tests.
pub(crate) fn dimension_style() -> DimensionStyleValues {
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
        text_style_name: "Standard".into(),
        text_style: StyleId(0),
        text_font: None,
    }
}
pub(crate) fn dimension_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Aligned,
        points: DimensionPoints::Linear {
            first: point(0.0, 0.0),
            second: point(10.0, 0.0),
            dimension_line: point(0.0, -5.0),
        },
        text_middle: point(0.0, 0.0),
        text_rotation: 0.0,
        normal: p3(0.0, 0.0, 1.0),
    }
}
/// A first-class solid HATCH over a 4x4 square (boundary + fill mesh).
pub(crate) fn hatch_geometry() -> SemanticGeometry {
    let hatch = HatchGeometry::new(
        vec![HatchLoop::new(
            vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]],
            vec![0.0; 4],
            HatchLoopFlags::default(),
        )],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::UserDefined,
    )
    .expect("valid hatch");
    SemanticGeometry::Hatch(Box::new(hatch))
}
#[test]
pub(crate) fn explode_first_class_hatch_keeps_boundary_and_fill() {
    // ADR 0018 E: EXPLODE keeps today's decomposition (boundary polylines plus
    // the fill mesh), exactly what the old `Compound` hatch produced.
    let (mut app, mut session) = single_app(hatch_geometry(), "AcDbHatch");
    assert_eq!(
        crate::app_drawing::class_name(&hatch_geometry()),
        "AcDbHatch"
    );
    select_one(&mut app, &mut session, 1);
    let outcome = explode(&mut app, &mut session).unwrap();
    assert_eq!(outcome.objects.len(), 2, "boundary + fill mesh");
    let produced = model_geometry(&app);
    assert_eq!(produced.len(), 2);
    assert_eq!(
        produced
            .iter()
            .filter(|(_, geometry)| matches!(geometry, SemanticGeometry::Polyline { .. }))
            .count(),
        1,
        "the boundary loop is produced"
    );
    assert_eq!(
        produced
            .iter()
            .filter(|(_, geometry)| matches!(geometry, SemanticGeometry::Mesh(_)))
            .count(),
        1,
        "the fill mesh is produced"
    );
}
#[test]
pub(crate) fn explode_insert_with_a_hatch_member_keeps_the_in_block_refusal() {
    // Before P6a a hatch inside a block was a `Compound` and `push_produced`
    // refused it; the first-class variant must keep that refusal.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(1),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(part(
        100,
        hatch_geometry(),
        LayerId(0),
        SpaceId::Block(cad_domain::BlockId(1)),
        "AcDbHatch",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        1,
        insert(1, Transform3::translation(p3(5.0, 0.0, 0.0))),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        1,
    ))
    .unwrap();
    let (mut app, mut session) = app_from(b.finish().unwrap());
    let before = revision(&app);
    select_one(&mut app, &mut session, 1);
    let error = explode(&mut app, &mut session).expect_err("the hatch member is refused");
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(entity_count(&app), 2);
    assert_eq!(undo_depth(&app), 0);
}
