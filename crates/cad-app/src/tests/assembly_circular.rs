//! `COMPONENTPATTERN CIRCULAR` contracts: world-space rotations about the
//! world Z axis through a center point, SolidWorks equal spacing (a full turn
//! divides by `count`, a partial sweep by `count - 1`), fresh copy ids with the
//! source attributes/layer/space inherited, one transaction / one undo step,
//! and the named argument/selection/viewer refusals.

use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    AttributeAppearance, AttributeFlags, AttributeText, AttributeValue, BlockId, SubElementId,
};

fn attr(tag: &str, value: &str) -> AttributeValue {
    AttributeValue {
        tag: tag.into(),
        value: value.into(),
        flags: AttributeFlags::default(),
        text: AttributeText::default(),
        layer: LayerId(0),
        appearance: AttributeAppearance::default(),
        source_handle: None,
    }
}

fn insert_entity(
    id: u128,
    block: BlockId,
    transform: Transform3,
    attributes: Vec<AttributeValue>,
    space: SpaceId,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Insert {
            block,
            transform,
            attributes,
        },
        draw_order: id as i64,
    }
}

/// The assembly fixture: two model-space components (id 1 trans(1, 2), id 2
/// scale 2) with attributes, a model-space LINE (id 3), a nested block-space
/// INSERT (id 4), and a far component at (10, 0, 3) (id 5).
fn circular_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, name) in [
        (BlockId(10), "Bracket"),
        (BlockId(11), "Housing"),
        (BlockId(12), "Spacer"),
    ] {
        b.insert_block(BlockDefinition {
            id,
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
        b.set_block_metadata(
            id,
            name,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        )
        .unwrap();
    }
    b.insert_entity(insert_entity(
        1,
        BlockId(10),
        Transform3::translation(point(1.0, 2.0)),
        vec![attr("PART", "A")],
        SpaceId::Model,
    ))
    .unwrap();
    b.insert_entity(insert_entity(
        2,
        BlockId(10),
        Transform3::scale(2.0),
        vec![attr("PART", "B")],
        SpaceId::Model,
    ))
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(3),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(3),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        draw_order: 3,
    })
    .unwrap();
    b.insert_entity(insert_entity(
        4,
        BlockId(12),
        Transform3::identity(),
        Vec::new(),
        SpaceId::Block(BlockId(10)),
    ))
    .unwrap();
    b.insert_entity(insert_entity(
        5,
        BlockId(10),
        Transform3::translation(Point3 {
            x: 10.0,
            y: 0.0,
            z: 3.0,
        }),
        vec![attr("PART", "C")],
        SpaceId::Model,
    ))
    .unwrap();
    let drawing = b.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| ref_of(*id)));
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
}

fn insert_parts(app: &Application, id: u128) -> (BlockId, Transform3, Vec<AttributeValue>) {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("the component");
    match &entity.geometry {
        SemanticGeometry::Insert {
            block,
            transform,
            attributes,
        } => (*block, *transform, attributes.clone()),
        other => panic!("entity {id} is not an INSERT: {other:?}"),
    }
}

fn pattern_origin() -> Point3 {
    Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    }
}

fn pattern_circular(
    app: &mut Application,
    session: &mut SessionState,
    count: usize,
    angle_deg: f64,
    center: Point3,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::ComponentPattern,
            CommandPayload::ComponentPattern(ComponentPatternInput {
                count,
                mode: ComponentPatternMode::Circular { angle_deg, center },
            }),
        ),
    )
}

fn assert_circular_refused(
    app: &mut Application,
    session: &mut SessionState,
    count: usize,
    angle_deg: f64,
    center: Point3,
    code: &str,
) {
    let before = revision(app);
    let depth = undo_depth(app);
    let text = pattern_circular(app, session, count, angle_deg, center)
        .expect_err("must be refused")
        .to_string();
    assert!(text.contains(code), "expected {code}, got {text}");
    assert_eq!(
        revision(app),
        before,
        "a refusal must not bump the revision"
    );
    assert_eq!(undo_depth(app), depth, "a refusal must not record undo");
}

fn assert_transform_close(actual: Transform3, expected: Transform3, context: &str) {
    for row in 0..4 {
        for column in 0..4 {
            let (actual, expected) = (actual.matrix[row][column], expected.matrix[row][column]);
            assert!(
                (actual - expected).abs() < 1e-9,
                "{context}: entry [{row}][{column}] is {actual}, expected {expected}"
            );
        }
    }
}

fn assert_world_point_close(actual: Point3, expected: Point3, context: &str) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "{context}: point {actual:?}, expected {expected:?}"
    );
}

fn point3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

#[test]
fn component_pattern_circular_quarter_turn_rotates_copies_in_world_space() {
    let (mut app, mut session) = circular_app();
    select(&mut session, &[5]);
    let source_before = insert_parts(&app, 5);
    let before_rev = revision(&app);
    // A full 360-degree sweep with four instances gives quarter-turn (90-degree)
    // copies at 90, 180 and 270 degrees.
    let outcome = pattern_circular(&mut app, &mut session, 4, 360.0, pattern_origin())
        .expect("the circular pattern commits");

    assert_eq!(outcome.objects.len(), 3, "count 4 means three copies");
    assert_eq!(revision(&app).0, before_rev.0 + 1, "one revision bump");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert_eq!(
        insert_parts(&app, 5),
        source_before,
        "the source is untouched"
    );
    assert_eq!(outcome.changes.expect("a change set").changes.len(), 3);

    let rotate = |degrees: f64| {
        Transform3::rotation_axis(WorldAxis::Z, degrees.to_radians(), pattern_origin())
    };
    for (index, degrees) in [90.0_f64, 180.0, 270.0].into_iter().enumerate() {
        let (block, transform, attributes) = insert_parts(&app, outcome.objects[index].0);
        assert_eq!(block, BlockId(10));
        assert_eq!(attributes, source_before.2, "the attributes are copied");
        // The world rotation applies after the source placement:
        // `R(degrees) * source.transform`.
        assert_transform_close(
            transform,
            rotate(degrees).matrix_mul(&source_before.1),
            &format!("copy {index} at {degrees} degrees"),
        );
        assert_world_point_close(
            transform.apply_point(pattern_origin()),
            rotate(degrees).apply_point(point3(10.0, 0.0, 3.0)),
            &format!("copy {index} origin at {degrees} degrees"),
        );
    }
    // The 90-degree copy of (10, 0, 3) is (0, 10, 3): world space, not local.
    let (_, first, _) = insert_parts(&app, outcome.objects[0].0);
    assert_world_point_close(
        first.apply_point(pattern_origin()),
        point3(0.0, 10.0, 3.0),
        "the quarter-turn copy lands at (0, 10, 3)",
    );

    // The copies append after every existing model-space row in step order and
    // keep the source layer/space.
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    for (index, object) in outcome.objects.iter().enumerate() {
        let copy = drawing.entity(EntityId(object.0)).expect("the copy");
        assert_eq!(copy.layer, LayerId(0));
        assert_eq!(copy.space, SpaceId::Model);
        assert_eq!(copy.draw_order, 6 + index as i64);
    }

    undo(&mut app, &mut session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    for object in &outcome.objects {
        assert!(drawing.entity(EntityId(object.0)).is_none());
    }
    assert_eq!(insert_parts(&app, 5), source_before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn component_pattern_circular_full_turn_spaces_copies_by_count() {
    let (mut app, mut session) = circular_app();
    select(&mut session, &[1]);
    let source = insert_parts(&app, 1).1;
    let outcome = pattern_circular(&mut app, &mut session, 4, 360.0, pattern_origin())
        .expect("the full turn commits");
    assert_eq!(outcome.objects.len(), 3);
    // 360 / count = 90 degrees; the copies are at 90, 180 and 270 (not 120/240).
    for (index, degrees) in [90.0_f64, 180.0, 270.0].into_iter().enumerate() {
        let (_, transform, _) = insert_parts(&app, outcome.objects[index].0);
        let rotate =
            Transform3::rotation_axis(WorldAxis::Z, degrees.to_radians(), pattern_origin());
        assert_transform_close(
            transform,
            rotate.matrix_mul(&source),
            &format!("full-turn copy {index}"),
        );
    }
    // A negative full turn uses the same count division, in the other direction.
    let (mut app, mut session) = circular_app();
    select(&mut session, &[1]);
    let outcome = pattern_circular(&mut app, &mut session, 4, -360.0, pattern_origin())
        .expect("the negative full turn commits");
    assert_eq!(outcome.objects.len(), 3);
    let rotate =
        Transform3::rotation_axis(WorldAxis::Z, (-90.0_f64).to_radians(), pattern_origin());
    let (_, transform, _) = insert_parts(&app, outcome.objects[0].0);
    assert_transform_close(transform, rotate.matrix_mul(&source), "negative full turn");
}

#[test]
fn component_pattern_circular_partial_sweep_spaces_copies_by_count_minus_one() {
    let (mut app, mut session) = circular_app();
    select(&mut session, &[1]);
    let source = insert_parts(&app, 1).1;
    let outcome = pattern_circular(&mut app, &mut session, 3, 180.0, pattern_origin())
        .expect("the partial sweep commits");
    assert_eq!(outcome.objects.len(), 2);
    // 180 / (count - 1) = 90 degrees: the copies are at 90 and 180.
    for (index, degrees) in [90.0_f64, 180.0].into_iter().enumerate() {
        let (_, transform, _) = insert_parts(&app, outcome.objects[index].0);
        let rotate =
            Transform3::rotation_axis(WorldAxis::Z, degrees.to_radians(), pattern_origin());
        assert_transform_close(
            transform,
            rotate.matrix_mul(&source),
            &format!("partial-sweep copy {index}"),
        );
    }
}

#[test]
fn component_pattern_circular_negative_angle_and_offset_center_rotate_about_world_z() {
    let (mut app, mut session) = circular_app();
    select(&mut session, &[5]);
    let source = insert_parts(&app, 5).1;
    let outcome = pattern_circular(&mut app, &mut session, 2, -90.0, point3(5.0, 4.0, 0.0))
        .expect("the negative sweep commits");
    assert_eq!(outcome.objects.len(), 1);
    let (_, transform, _) = insert_parts(&app, outcome.objects[0].0);
    let rotate = Transform3::rotation_axis(
        WorldAxis::Z,
        (-90.0_f64).to_radians(),
        point3(5.0, 4.0, 0.0),
    );
    assert_transform_close(transform, rotate.matrix_mul(&source), "negative sweep");
    // (10, 0, 3) rotated -90 degrees about the world Z axis through (5, 4, 0)
    // lands at (1, -1, 3); the rotation axis keeps its own z.
    assert_world_point_close(
        transform.apply_point(pattern_origin()),
        point3(1.0, -1.0, 3.0),
        "the offset center rotates the world position",
    );
}

#[test]
fn component_pattern_circular_copies_every_selected_insert_and_keeps_attributes() {
    let (mut app, mut session) = circular_app();
    select(&mut session, &[1, 2, 1]);
    let outcome = pattern_circular(&mut app, &mut session, 2, 180.0, pattern_origin())
        .expect("the circular pattern commits");
    // Duplicate refs collapse to two sources; count 2 produces one copy each.
    assert_eq!(outcome.objects.len(), 2);
    let (block_one, transform_one, attrs_one) = insert_parts(&app, outcome.objects[0].0);
    let (block_two, transform_two, attrs_two) = insert_parts(&app, outcome.objects[1].0);
    assert_eq!(block_one, BlockId(10));
    assert_eq!(block_two, BlockId(10));
    assert_eq!(attrs_one[0].value, "A");
    assert_eq!(attrs_two[0].value, "B");
    let rotate = Transform3::rotation_axis(WorldAxis::Z, 180.0_f64.to_radians(), pattern_origin());
    assert_transform_close(
        transform_one,
        rotate.matrix_mul(&insert_parts(&app, 1).1),
        "source 1 copy",
    );
    assert_transform_close(
        transform_two,
        rotate.matrix_mul(&insert_parts(&app, 2).1),
        "source 2 copy",
    );
}

#[test]
fn component_pattern_circular_refuses_bad_arguments_and_non_component_selections() {
    let (mut app, mut session) = circular_app();
    select(&mut session, &[1]);
    for (count, angle_deg, center, code) in [
        (1, 90.0, pattern_origin(), "componentpattern.count"),
        (65, 90.0, pattern_origin(), "componentpattern.count"),
        (3, 0.0, pattern_origin(), "componentpattern.angle"),
        (3, 360.01, pattern_origin(), "componentpattern.angle"),
        (3, -360.01, pattern_origin(), "componentpattern.angle"),
        (3, f64::NAN, pattern_origin(), "componentpattern.angle"),
        (3, f64::INFINITY, pattern_origin(), "componentpattern.angle"),
        (
            3,
            90.0,
            point3(f64::NAN, 0.0, 0.0),
            "componentpattern.center",
        ),
        (
            3,
            90.0,
            point3(0.0, f64::INFINITY, 0.0),
            "componentpattern.center",
        ),
        (
            3,
            90.0,
            point3(0.0, 0.0, f64::NAN),
            "componentpattern.center",
        ),
    ] {
        assert_circular_refused(&mut app, &mut session, count, angle_deg, center, code);
    }

    session.selection = SelectionSet::default();
    assert_circular_refused(
        &mut app,
        &mut session,
        2,
        90.0,
        pattern_origin(),
        "componentpattern.selection",
    );
    // A model-space LINE is not a component.
    select(&mut session, &[3]);
    assert_circular_refused(
        &mut app,
        &mut session,
        2,
        90.0,
        pattern_origin(),
        "componentpattern.not_component",
    );
    // An INSERT outside model space is not a top-level component.
    select(&mut session, &[4]);
    assert_circular_refused(
        &mut app,
        &mut session,
        2,
        90.0,
        pattern_origin(),
        "componentpattern.not_component",
    );
    // One invalid member refuses the whole mixed selection before any write.
    select(&mut session, &[1, 3]);
    assert_circular_refused(
        &mut app,
        &mut session,
        2,
        90.0,
        pattern_origin(),
        "componentpattern.not_component",
    );
    // A sub-element reference is refused rather than treated as a whole INSERT.
    let mut with_sub = ref_of(1);
    with_sub.sub_element = Some(SubElementId {
        source_key: "face:0".into(),
        topology_revision: Revision(0),
    });
    session.selection = SelectionSet::from_refs([with_sub]);
    assert_circular_refused(
        &mut app,
        &mut session,
        2,
        90.0,
        pattern_origin(),
        "componentpattern.not_component",
    );
}

#[test]
fn component_pattern_circular_is_refused_in_viewer_mode_without_change() {
    let (mut app, mut session) = circular_app();
    select(&mut session, &[1]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = pattern_circular(&mut app, &mut session, 2, 90.0, pattern_origin()).unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
}
