#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn dimlinear_capture_confirms_one_dimension_and_maps_the_exact_picks() {
    // The host path end to end: begin the DIMLINEAR tool, capture the three
    // picks, map the intent onto the command payload, then confirm exactly one
    // entity. DIMLINEAR is fixed arity 3, so two picks are not confirmable.
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.new_blank_document().unwrap();
    let count = controller.drawing().unwrap().entity_count();

    controller.begin_draw_tool(DrawToolKind::DimLinear).unwrap();
    let first = p(0.0, 0.0);
    let second = p(10.0, 5.0);
    let location = p(5.0, 12.0);
    controller.capture_tool_point(first).unwrap();
    controller.capture_tool_point(second).unwrap();
    let preview = controller.session.draw_preview().unwrap();
    assert!(!preview.can_confirm(), "two picks are not a dimension");
    assert_eq!(preview.remaining_points(), Some(1));
    assert!(!preview.is_open_ended());
    assert!(controller.confirm_draw().is_err());

    controller.capture_tool_point(location).unwrap();
    let preview = controller.session.draw_preview().unwrap();
    assert!(preview.can_confirm());
    assert_eq!(preview.points, vec![first, second, location]);

    let intent = controller.session.draw_intent().unwrap();
    assert_eq!(
        intent,
        crate::DrawIntent::DimLinear {
            first,
            second,
            location,
        }
    );
    let command = controller.command_for_draw_intent(intent, &[]).unwrap();
    assert_eq!(command.id, crate::CommandId::DimLinear);
    match command.payload {
        crate::CommandPayload::Points(points) => {
            assert_eq!(
                points,
                vec![first, second, location],
                "payload matches capture"
            )
        }
        _ => panic!("expected a Points payload"),
    }

    let outcome = controller.confirm_draw().unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(controller.drawing().unwrap().entity_count(), count + 1);
    let entity = controller
        .drawing()
        .unwrap()
        .entity(cad_domain::EntityId(outcome.objects[0].0))
        .cloned()
        .expect("the created dimension");
    assert_eq!(entity.object.type_key, "AcDbDimension");
}
/// A `Point3` with `z = 0` plus a `+Z` normal, for the host fixtures.
pub(crate) fn z_up() -> cad_domain::Point3 {
    cad_domain::Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    }
}
pub(crate) fn host_entity(id: u128, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: crate::app_drawing::class_name(&geometry).to_string(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}
/// Replace the controller's drawing with one circle (r 100 at the origin) and a
/// `Standard` DIMSTYLE carrying `center_mark`.
pub(crate) fn circle_fixture(center_mark: f64) -> HostController {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(host_entity(
            301,
            SemanticGeometry::Circle {
                center: p(0.0, 0.0),
                normal: z_up(),
                radius: 100.0,
            },
            0,
        ))
        .unwrap();
    builder
        .insert_dim_style(cad_db::DimStyle {
            center_mark,
            ..cad_db::DimStyle::standard_metric(cad_domain::DimStyleId(0))
        })
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&controller.document_id)
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());
    controller.set_snap_enabled(false);
    controller
}
#[test]
pub(crate) fn dimradius_capture_picks_the_circle_then_takes_the_location() {
    // The host path end to end: the first click is an **entity pick** resolved
    // through the same pick path TRIM/EXTEND use (a miss is refused and consumes
    // no step); the second click is the free location point.
    let mut controller = circle_fixture(0.0);
    let count = controller.drawing().unwrap().entity_count();

    controller.begin_draw_tool(DrawToolKind::DimRadius).unwrap();
    // An empty-space click at the **pick step** is a miss: refused, and no step
    // is consumed.
    assert!(controller.capture_tool_point(p(1000.0, 1000.0)).is_err());
    let preview = controller.session.draw_preview().unwrap();
    assert_eq!(preview.picks.len(), 0);
    assert_eq!(preview.points.len(), 0);

    controller.capture_tool_point(p(100.0, 0.0)).unwrap();
    let preview = controller.session.draw_preview().unwrap();
    assert_eq!(preview.picks.len(), 1, "the circle pick resolved");
    assert_eq!(preview.points.len(), 1);
    assert!(!preview.can_confirm(), "the location is still needed");
    assert_eq!(preview.remaining_points(), Some(1));

    controller.capture_tool_point(p(0.0, 120.0)).unwrap();
    let preview = controller.session.draw_preview().unwrap();
    assert!(preview.can_confirm());
    assert_eq!(preview.points.len(), 2);
    assert_eq!(preview.picks.len(), 1);

    let intent = controller.session.draw_intent().unwrap();
    assert!(
        matches!(intent, crate::DrawIntent::DimRadius { .. }),
        "{intent:?}"
    );
    let command = controller.command_for_draw_intent(intent, &[]).unwrap();
    assert_eq!(command.id, crate::CommandId::DimRadius);
    match command.payload {
        crate::CommandPayload::DimRadial(input) => {
            assert_eq!(input.target.entity, cad_domain::EntityId(301));
            assert_eq!(input.location, p(0.0, 120.0));
        }
        _ => panic!("expected a DimRadial payload"),
    }

    let outcome = controller.confirm_draw().unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(controller.drawing().unwrap().entity_count(), count + 1);
    let entity = controller
        .drawing()
        .unwrap()
        .entity(cad_domain::EntityId(outcome.objects[0].0))
        .cloned()
        .expect("the created dimension");
    assert_eq!(entity.object.type_key, "AcDbDimension");
}
/// Replace the controller's drawing with two crossing lines and a `Standard`
/// DIMSTYLE, for the two-line angular capture.
pub(crate) fn crossing_lines_fixture() -> HostController {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(host_entity(
            401,
            SemanticGeometry::Line {
                start: p(-50.0, 0.0),
                end: p(50.0, 0.0),
            },
            0,
        ))
        .unwrap();
    builder
        .insert_entity(host_entity(
            402,
            SemanticGeometry::Line {
                start: p(0.0, -50.0),
                end: p(0.0, 50.0),
            },
            1,
        ))
        .unwrap();
    builder
        .insert_dim_style(cad_db::DimStyle::standard_metric(cad_domain::DimStyleId(0)))
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&controller.document_id)
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());
    controller.set_snap_enabled(false);
    controller
}
/// Compare two derived points with the trig tolerance of an arc endpoint
/// (`cos(π/2)` is not exactly `0`).
fn assert_point3_near(actual: cad_domain::Point3, expected: cad_domain::Point3) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "expected {expected:?}, got {actual:?}"
    );
}

/// Replace the controller's drawing with one quarter arc (r 100 at the origin,
/// sweeping 90° counter-clockwise on the +Z plane) and a `Standard` DIMSTYLE, for
/// the arc-derived angular capture.
pub(crate) fn arc_fixture() -> HostController {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(host_entity(
            501,
            SemanticGeometry::Arc {
                center: p(0.0, 0.0),
                normal: z_up(),
                radius: 100.0,
                start: 0.0,
                sweep: std::f64::consts::FRAC_PI_2,
            },
            0,
        ))
        .unwrap();
    builder
        .insert_dim_style(cad_db::DimStyle::standard_metric(cad_domain::DimStyleId(0)))
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&controller.document_id)
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());
    controller.set_snap_enabled(false);
    controller
}

/// A circle pick is official DIMANGULAR's "select a circle" method: it derives the
/// centre and the first angle endpoint, asks for the second endpoint, then the
/// dimension-arc location, and commits the existing three-point payload.
#[test]
pub(crate) fn dimangular_circle_pick_starts_the_three_point_form() {
    let mut controller = circle_fixture(0.0);
    let count = controller.drawing().unwrap().entity_count();

    controller
        .begin_draw_tool(DrawToolKind::DimAngular)
        .unwrap();
    controller
        .capture_tool_point(p(100.0, 0.0))
        .expect("the circle pick");
    let preview = controller.session.draw_preview().unwrap();
    assert_eq!(
        preview.points,
        vec![p(0.0, 0.0), p(100.0, 0.0)],
        "centre, then the click projected onto the circle"
    );
    assert!(
        preview.picks.is_empty(),
        "the circle is not stored as a line ref"
    );
    assert_eq!(
        preview.remaining_points(),
        Some(2),
        "the second endpoint and the location are still pending"
    );
    assert!(!preview.can_confirm());

    controller
        .capture_tool_point(p(0.0, 100.0))
        .expect("the second angle endpoint");
    assert!(
        !controller.session.draw_preview().unwrap().can_confirm(),
        "the arc location is still needed"
    );
    let location = p(50.0, 50.0);
    controller
        .capture_tool_point(location)
        .expect("the arc location");

    let intent = controller.session.draw_intent().unwrap();
    assert_eq!(
        intent,
        crate::DrawIntent::DimAngular(crate::draw_tool::AngularPicks::ThreePoint {
            vertex: p(0.0, 0.0),
            first: p(100.0, 0.0),
            second: p(0.0, 100.0),
            location,
        })
    );
    let command = controller.command_for_draw_intent(intent, &[]).unwrap();
    assert_eq!(command.id, crate::CommandId::DimAngular);
    match command.payload {
        crate::CommandPayload::DimAngular(input) => match input.as_ref() {
            crate::AngularDimensionInput::ThreePoint {
                vertex: v,
                first: f,
                second: s,
                location: l,
            } => assert_eq!(
                (*v, *f, *s, *l),
                (p(0.0, 0.0), p(100.0, 0.0), p(0.0, 100.0), location)
            ),
            other => panic!("expected the three-point input, got {other:?}"),
        },
        _ => panic!("expected a DimAngular payload"),
    }

    let outcome = controller.confirm_draw().unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(controller.drawing().unwrap().entity_count(), count + 1);
    let entity = controller
        .drawing()
        .unwrap()
        .entity(cad_domain::EntityId(outcome.objects[0].0))
        .cloned()
        .expect("the created dimension");
    assert_eq!(entity.object.type_key, "AcDbDimension");
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => {
            assert_eq!(dimension.kind(), cad_domain::DimensionKind::Angular3Pt);
            assert!(
                (dimension.measurement() - 90.0).abs() < 1e-9,
                "the quarter sector measures 90 degrees: {}",
                dimension.measurement()
            );
        }
        other => panic!("expected a dimension, got {other:?}"),
    }
}

/// An arc pick is official DIMANGULAR's "select an arc" method: the arc's own
/// centre/start/end define the angle, so only the dimension-arc location remains.
#[test]
pub(crate) fn dimangular_arc_pick_needs_only_the_location() {
    let mut controller = arc_fixture();
    let count = controller.drawing().unwrap().entity_count();

    controller
        .begin_draw_tool(DrawToolKind::DimAngular)
        .unwrap();
    controller
        .capture_tool_point(p(100.0, 0.0))
        .expect("the arc pick");
    let preview = controller.session.draw_preview().unwrap();
    assert_eq!(preview.points.len(), 3, "centre, arc start, arc end");
    for (actual, expected) in preview
        .points
        .iter()
        .zip([p(0.0, 0.0), p(100.0, 0.0), p(0.0, 100.0)])
    {
        assert_point3_near(*actual, expected);
    }
    assert!(
        preview.picks.is_empty(),
        "the arc is not stored as a line ref"
    );
    assert_eq!(
        preview.remaining_points(),
        Some(1),
        "only the dimension-arc location is pending"
    );
    assert!(!preview.can_confirm());

    let location = p(50.0, 50.0);
    controller
        .capture_tool_point(location)
        .expect("the arc location");

    let intent = controller.session.draw_intent().unwrap();
    match &intent {
        crate::DrawIntent::DimAngular(crate::draw_tool::AngularPicks::ThreePoint {
            vertex,
            first,
            second,
            location: actual_location,
        }) => {
            assert_point3_near(*vertex, p(0.0, 0.0));
            assert_point3_near(*first, p(100.0, 0.0));
            assert_point3_near(*second, p(0.0, 100.0));
            assert_point3_near(*actual_location, location);
        }
        other => panic!("expected the three-point intent, got {other:?}"),
    }
    let command = controller.command_for_draw_intent(intent, &[]).unwrap();
    assert_eq!(command.id, crate::CommandId::DimAngular);

    let outcome = controller.confirm_draw().unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(controller.drawing().unwrap().entity_count(), count + 1);
    let entity = controller
        .drawing()
        .unwrap()
        .entity(cad_domain::EntityId(outcome.objects[0].0))
        .cloned()
        .expect("the created dimension");
    assert_eq!(entity.object.type_key, "AcDbDimension");
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => {
            assert_eq!(dimension.kind(), cad_domain::DimensionKind::Angular3Pt);
            assert!(
                (dimension.measurement() - 90.0).abs() < 1e-9,
                "the quarter sector measures 90 degrees: {}",
                dimension.measurement()
            );
        }
        other => panic!("expected a dimension, got {other:?}"),
    }
}

#[test]
pub(crate) fn dimangular_capture_picks_both_lines_then_the_arc_location() {
    let mut controller = crossing_lines_fixture();
    let count = controller.drawing().unwrap().entity_count();

    controller
        .begin_draw_tool(DrawToolKind::DimAngular)
        .unwrap();
    // The two leading steps are entity picks; the third is a free point.
    controller.capture_tool_point(p(25.0, 0.0)).unwrap();
    let preview = controller.session.draw_preview().unwrap();
    assert_eq!(preview.picks.len(), 1);
    assert_eq!(preview.remaining_points(), Some(2));

    controller.capture_tool_point(p(0.0, 25.0)).unwrap();
    let preview = controller.session.draw_preview().unwrap();
    assert_eq!(preview.picks.len(), 2);
    assert!(!preview.can_confirm(), "the arc location is still needed");
    assert_eq!(preview.remaining_points(), Some(1));

    let location = p(25.0, 25.0);
    controller.capture_tool_point(location).unwrap();
    let intent = controller.session.draw_intent().unwrap();
    let command = controller.command_for_draw_intent(intent, &[]).unwrap();
    assert_eq!(command.id, crate::CommandId::DimAngular);
    match command.payload {
        crate::CommandPayload::DimAngular(input) => match input.as_ref() {
            crate::AngularDimensionInput::TwoLine {
                first,
                second,
                location: arc_location,
            } => {
                assert_eq!(first.entity, cad_domain::EntityId(401));
                assert_eq!(second.entity, cad_domain::EntityId(402));
                assert_eq!(*arc_location, location);
            }
            other => panic!("expected a TwoLine input, got {other:?}"),
        },
        _ => panic!("expected a DimAngular payload"),
    }

    let outcome = controller.confirm_draw().unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(controller.drawing().unwrap().entity_count(), count + 1);
    let entity = controller
        .drawing()
        .unwrap()
        .entity(cad_domain::EntityId(outcome.objects[0].0))
        .cloned()
        .expect("the created dimension");
    assert_eq!(entity.object.type_key, "AcDbDimension");
}
#[test]
pub(crate) fn dimangular_three_point_capture_measures_the_angle_in_one_undo_step() {
    // The **same** interactive tool reaches DIMANGULAR's other form: AutoCAD's
    // first prompt is "select a line **or** specify a vertex", so a click that
    // resolves no line is the three-point form's vertex. The created dimension
    // measures the sector the arc-location pick selects, in one transaction.
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.new_blank_document().unwrap();
    let count = controller.drawing().unwrap().entity_count();
    let undo_before = undo_depth(&controller);

    controller
        .begin_draw_tool(DrawToolKind::DimAngular)
        .unwrap();
    let vertex = p(0.0, 0.0);
    let first = p(10.0, 0.0);
    let second = p(0.0, 10.0);
    let location = p(1.0, 1.0);

    controller.capture_tool_point(vertex).unwrap();
    let preview = controller.session.draw_preview().unwrap();
    assert!(preview.picks.is_empty(), "no line was picked");
    assert_eq!(preview.points, vec![vertex]);
    assert_eq!(
        preview.remaining_points(),
        Some(3),
        "the three-point form needs the vertex's two sides and the location"
    );
    assert!(!preview.can_confirm());

    controller.capture_tool_point(first).unwrap();
    controller.capture_tool_point(second).unwrap();
    assert!(
        !controller.session.draw_preview().unwrap().can_confirm(),
        "the arc location is still needed"
    );
    assert!(controller.confirm_draw().is_err());

    controller.capture_tool_point(location).unwrap();
    let intent = controller.session.draw_intent().unwrap();
    assert_eq!(
        intent,
        crate::DrawIntent::DimAngular(crate::draw_tool::AngularPicks::ThreePoint {
            vertex,
            first,
            second,
            location,
        })
    );
    let command = controller.command_for_draw_intent(intent, &[]).unwrap();
    assert_eq!(command.id, crate::CommandId::DimAngular);
    match command.payload {
        crate::CommandPayload::DimAngular(input) => match input.as_ref() {
            crate::AngularDimensionInput::ThreePoint {
                vertex: v,
                first: f,
                second: s,
                location: l,
            } => assert_eq!((*v, *f, *s, *l), (vertex, first, second, location)),
            other => panic!("expected the three-point input, got {other:?}"),
        },
        _ => panic!("expected a DimAngular payload"),
    }

    let outcome = controller.confirm_draw().unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(controller.drawing().unwrap().entity_count(), count + 1);
    assert_eq!(undo_depth(&controller), undo_before + 1, "one undo step");
    let entity = controller
        .drawing()
        .unwrap()
        .entity(cad_domain::EntityId(outcome.objects[0].0))
        .cloned()
        .expect("the created dimension");
    assert_eq!(entity.object.type_key, "AcDbDimension");
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => {
            assert_eq!(dimension.kind(), cad_domain::DimensionKind::Angular3Pt);
            assert!(
                (dimension.measurement() - 90.0).abs() < 1e-9,
                "the quarter sector measures 90 degrees: {}",
                dimension.measurement()
            );
        }
        other => panic!("expected a dimension, got {other:?}"),
    }
}
pub(crate) fn undo_depth(controller: &HostController) -> usize {
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
