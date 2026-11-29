#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn offset_options_payload_reaches_the_option_entry_point_through_dispatch() {
    let mut app = two_layer_line_app();
    let options = OffsetOptions {
        refs: vec![ref_of(1)],
        side_points: vec![point(5.0, 3.0)],
        mode: OffsetMode::Distance(2.0),
        erase_source: true,
        layer: OffsetLayer::Current(LayerId(1)),
        gap: OffsetGapType::Sharp,
    };
    let outcome = execute(
        &mut app,
        &mut SessionState::new(DocumentId(1), AppMode::Work),
        CommandId::OffsetEntity,
        CommandPayload::OffsetOptions(Box::new(options)),
    )
    .expect("OffsetOptions routes");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.entity(EntityId(1)).is_none(), "erase_source routed");
    let created = EntityId(outcome.objects[0].0);
    assert!((line_y(&app, created) - 2.0).abs() < 1e-9);
    assert_eq!(drawing.entity(created).unwrap().layer, LayerId(1));
    assert_eq!(undo_depth(&app), 1);

    // `Through` + source layer is the legacy shape, still expressible as data.
    let mut app = two_layer_line_app();
    let options = OffsetOptions {
        refs: vec![ref_of(1)],
        side_points: vec![point(5.0, 3.0)],
        mode: OffsetMode::Through,
        erase_source: false,
        layer: OffsetLayer::Source,
        gap: OffsetGapType::Sharp,
    };
    let outcome = execute(
        &mut app,
        &mut SessionState::new(DocumentId(1), AppMode::Work),
        CommandId::OffsetEntity,
        CommandPayload::OffsetOptions(Box::new(options)),
    )
    .expect("Through routes");
    let created = EntityId(outcome.objects[0].0);
    assert!((line_y(&app, created) - 3.0).abs() < 1e-9);
}
#[test]
pub(crate) fn offset_ellipse_and_elliptical_arc_produce_a_spline_not_an_ellipse() {
    for sweep in [std::f64::consts::TAU, 1.5] {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
        b.insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
        b.insert_entity(ent(
            1,
            SemanticGeometry::Ellipse {
                center: point(0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                major_axis: p3(5.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep,
            },
            0,
        ))
        .unwrap();
        let mut app = app_with_drawing(b.finish().unwrap());
        // (0, 8) is 5.5 world units beyond the ellipse's top point (0, 2.5).
        let outcome = execute(
            &mut app,
            &mut SessionState::new(DocumentId(1), AppMode::Work),
            CommandId::OffsetEntity,
            CommandPayload::Offset {
                refs: vec![ref_of(1)],
                side_point: point(0.0, 8.0),
            },
        )
        .unwrap();
        let created = EntityId(outcome.objects[0].0);
        let geometry = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(created)
            .unwrap()
            .geometry
            .clone();
        let SemanticGeometry::Spline {
            degree,
            control_points,
            ..
        } = geometry
        else {
            panic!("the ellipse offset must be a SPLINE, got {geometry:?}");
        };
        assert_eq!(degree, 3);
        assert!(control_points.len() >= 16, "sampled spline");
        // The sampled offset's top extreme is near y = 8 (2.5 + 5.5). Sampling is
        // a documented approximation, so the nearest control point is within a
        // fraction of a sampling step of that extreme.
        if sweep > 1.6 {
            assert!(
                control_points
                    .iter()
                    .any(|p| (p.y - 8.0).abs() < 0.2 && p.x.abs() < 0.2),
                "top offset sample: {control_points:?}"
            );
            assert!(
                control_points
                    .iter()
                    .any(|p| (p.x - 10.5).abs() < 0.2 && p.y.abs() < 0.2),
                "right offset sample: {control_points:?}"
            );
        }
        assert_eq!(undo_depth(&app), 1);
    }
}
#[test]
pub(crate) fn offset_spline_source_offsets_to_a_spline_and_refuses_a_non_planar_one() {
    fn spline_app(control_points: Vec<Point3>) -> Application {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
        b.insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
        b.insert_entity(ent(
            1,
            SemanticGeometry::Spline {
                degree: 3,
                knots: Vec::new(),
                control_points,
                weights: Vec::new(),
                closed: false,
            },
            0,
        ))
        .unwrap();
        app_with_drawing(b.finish().unwrap())
    }
    // A planar spline offsets into a new spline.
    let mut app = spline_app(vec![
        p3(0.0, 0.0, 0.0),
        p3(2.0, 2.0, 0.0),
        p3(4.0, 0.0, 0.0),
        p3(6.0, 2.0, 0.0),
    ]);
    let outcome = execute(
        &mut app,
        &mut SessionState::new(DocumentId(1), AppMode::Work),
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(3.0, 10.0),
        },
    )
    .unwrap();
    let geometry = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .unwrap()
        .geometry
        .clone();
    assert!(
        matches!(geometry, SemanticGeometry::Spline { .. }),
        "a spline offset stays a spline, got {geometry:?}"
    );

    // A non-planar spline has no single offset side: named refusal, no write.
    let mut app = spline_app(vec![
        p3(0.0, 0.0, 0.0),
        p3(2.0, 2.0, 0.5),
        p3(4.0, 0.0, 0.0),
        p3(6.0, 2.0, 0.0),
    ]);
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut SessionState::new(DocumentId(1), AppMode::Work),
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(3.0, 10.0),
        },
    )
    .unwrap_err();
    match err {
        CadError::Unsupported(reason) => {
            assert!(reason.contains("offset.non_planar"), "{reason}");
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
}
