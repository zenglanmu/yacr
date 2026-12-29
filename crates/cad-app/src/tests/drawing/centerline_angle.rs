//! `CENTERLINE` on two non-parallel LINEs: deterministic angle bisector on the
//! model, paper and view-copy paths. Parallel (including anti-parallel and
//! collinear) pairs keep the historical `midway_parallel_line` geometry/errors;
//! non-parallel pairs intersect in the XY plane and span the four endpoint
//! projections onto `normalize(u1 + u2)`. The `EXTENSION`/`GAP` option semantics,
//! layer/draw-order rules, one-transaction undo and `centerline.applied` message
//! stay on the old shared paths.

#![allow(unused_imports, unused_macros)]

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout};

const PAPER_CENTER_ORDER: i64 = 805;
const CENTERLINE_MESSAGE: &str =
    "CENTERLINE: one midway LINE across the projection overlap with extension 0 and gap 0";

fn paper_ent(id: u128, start: Point3, end: Point3, space: SpaceId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Line { start, end },
        draw_order: 0,
    }
}

fn circle_ent(id: u128, center: Point3, radius: f64, space: SpaceId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Circle {
            center,
            normal: p3(0.0, 0.0, 1.0),
            radius,
        },
        draw_order: 0,
    }
}

fn fixture(entities: Vec<DbEntity>, active: SpaceId) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    if matches!(active, SpaceId::Paper(_)) {
        b.insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    }
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(b);
    session.active_space = active;
    (app, session)
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn options_payload(extension: f64, gap: f64) -> CommandPayload {
    CommandPayload::Center(crate::CenterEditPayload::Line(crate::CenterLineCommand {
        extension,
        gap,
    }))
}

fn center_line(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Extended(ExtendedCommandId::CenterLine), payload),
    )
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn entity_count(app: &Application) -> usize {
    drawing(app).entities().count()
}

fn created(app: &Application, outcome: &CommandOutcome) -> Vec<DbEntity> {
    outcome
        .objects
        .iter()
        .map(|id| {
            drawing(app)
                .entity(EntityId(id.0))
                .expect("created entity is present")
                .clone()
        })
        .collect()
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

fn assert_point(actual: Point3, expected: Point3, tolerance: f64) {
    assert!(
        close(actual.x, expected.x, tolerance)
            && close(actual.y, expected.y, tolerance)
            && close(actual.z, expected.z, tolerance),
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_line_geometry(geometry: &SemanticGeometry, start: Point3, end: Point3, tolerance: f64) {
    match geometry {
        SemanticGeometry::Line {
            start: actual_start,
            end: actual_end,
        } => {
            assert_point(*actual_start, start, tolerance);
            assert_point(*actual_end, end, tolerance);
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
}

fn assert_no_write(app: &Application, revision_before: Revision, count: usize, depth: usize) {
    assert_eq!(revision(app), revision_before);
    assert_eq!(entity_count(app), count);
    assert_eq!(undo_depth(app), depth);
}

fn assert_model_created(entity: &DbEntity, start: Point3, end: Point3, tolerance: f64) {
    assert_eq!(entity.object.type_key, "AcDbLine");
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.space, SpaceId::Model);
    assert_line_geometry(&entity.geometry, start, end, tolerance);
}

fn assert_paper_created(entity: &DbEntity, layout: LayoutId, start: Point3, end: Point3) {
    assert_eq!(entity.object.type_key, "AcDbLine");
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.space, SpaceId::Paper(layout));
    assert_eq!(entity.draw_order, PAPER_CENTER_ORDER);
    assert_line_geometry(&entity.geometry, start, end, 1e-9);
    let SemanticGeometry::Line {
        start: actual_start,
        end: actual_end,
    } = &entity.geometry
    else {
        unreachable!("assert_line_geometry checked the LINE variant");
    };
    assert_eq!(actual_start.z, 0.0);
    assert_eq!(actual_end.z, 0.0);
}

#[test]
fn non_parallel_model_centerline_is_the_angle_bisector() {
    // Horizontal x-axis and a 45° line through (0, 4): the intersection is
    // (-4, 0) and `normalize(u1 + u2)` is 22.5°.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 4.0, 0.0), p3(5.0, 9.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    let before = revision(&app);
    select(&mut session, &[1, 2]);
    let outcome =
        center_line(&mut app, &mut session, CommandPayload::None).expect("non-parallel centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(outcome.diagnostics[0].message, CENTERLINE_MESSAGE);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(entity_count(&app), 3);

    let entities = created(&app, &outcome);
    // min/max projections of all four endpoints onto the 22.5° bisector:
    // t_min = 4·cos22.5°, t_max = 14·cos22.5°.
    assert_model_created(
        &entities[0],
        p3(
            std::f64::consts::SQRT_2 - 2.0,
            std::f64::consts::SQRT_2,
            0.0,
        ),
        p3(7.949747468305833, 4.949747468305833, 0.0),
        1e-9,
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(entity_count(&app), 2);
}

#[test]
fn non_parallel_model_centerline_uses_the_same_extension_gap_semantics() {
    // Two perpendicular LINEs from the origin at 90°: bisector 45°, projected
    // span 10/√2 from (0, 0) to (5, 5).
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 0.0, 0.0), p3(0.0, 10.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("base angle");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(0.0, 0.0, 0.0), p3(5.0, 5.0, 0.0), 1e-9);

    // NET = EXTENSION - GAP = 1 - 0.5 = 0.5 moves both ends outward by 0.5
    // along the bisector: span 10/√2 + 1.
    select(&mut session, &[1, 2]);
    let outcome =
        center_line(&mut app, &mut session, options_payload(1.0, 0.5)).expect("extension and gap");
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERLINE: one midway LINE across the projection overlap with extension 1 and gap 0.5"
    );
    let entities = created(&app, &outcome);
    assert_model_created(
        &entities[0],
        p3(-0.3535533905932738, -0.3535533905932738, 0.0),
        p3(5.353553390593274, 5.353553390593274, 0.0),
        1e-9,
    );
    assert_eq!(undo_depth(&app), 2);

    // A gap consuming the whole maintained span refuses before writing.
    let before = revision(&app);
    let count = entity_count(&app);
    let depth = undo_depth(&app);
    select(&mut session, &[1, 2]);
    let error = center_line(&mut app, &mut session, options_payload(0.0, 4.0))
        .expect_err("gap consumes the angle bisector");
    assert!(
        error.to_string().contains("centerline.degenerate"),
        "{error}"
    );
    assert_no_write(&app, before, count, depth);
}

#[test]
fn selection_order_and_direction_reversal_pick_the_ordered_bisector() {
    // Reversing selection order does not change `u1 + u2` or the geometry.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 0.0, 0.0), p3(0.0, 10.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[2, 1]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("swapped order");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(0.0, 0.0, 0.0), p3(5.0, 5.0, 0.0), 1e-9);

    // Reversing the second LINE's stored start→end direction swaps to the
    // other angle bisector: normalize((1,0) + (0,-1)) = 45° down-right.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 10.0, 0.0), p3(0.0, 0.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("reversed line");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(-5.0, 5.0, 0.0), p3(5.0, -5.0, 0.0), 1e-9);
}

#[test]
fn parallel_pairs_keep_the_old_midway_geometry_and_near_parallel_threshold() {
    // Parallel overlap (2, 8) -> midway y = 2, exactly the old behavior.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(2.0, 4.0, 0.0), p3(8.0, 4.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("parallel");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(2.0, 2.0, 0.0), p3(8.0, 2.0, 0.0), 1e-9);
    assert_eq!(outcome.diagnostics[0].message, CENTERLINE_MESSAGE);

    // Anti-parallel second line: old sign flip yields the same midway LINE.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(8.0, 4.0, 0.0), p3(2.0, 4.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("anti-parallel");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(2.0, 2.0, 0.0), p3(8.0, 2.0, 0.0), 1e-9);

    // Collinear lines: old path keeps the projection overlap on line A.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(2.0, 0.0, 0.0), p3(8.0, 0.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("collinear");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(2.0, 0.0, 0.0), p3(8.0, 0.0, 0.0), 1e-9);

    // Within the old PARALLEL_TOLERANCE (|u1 × u2| = 1e-11): the pair stays on
    // the old midway path instead of becoming an angle bisector.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 0.0, 0.0), p3(10.0, 1e-10, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("near parallel");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), 1e-9);

    // Parallel lines with no overlapping projection still refuse by name.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(20.0, 4.0, 0.0), p3(30.0, 4.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    let before = revision(&app);
    let count = entity_count(&app);
    let depth = undo_depth(&app);
    select(&mut session, &[1, 2]);
    let error = center_line(&mut app, &mut session, CommandPayload::None).expect_err("no overlap");
    assert!(
        error.to_string().contains("centerline.no_overlap"),
        "{error}"
    );
    assert_no_write(&app, before, count, depth);
}

#[test]
fn just_above_the_parallel_threshold_takes_a_finite_far_bisector() {
    // |u1 × u2| = 2e-9 > 1e-9: non-parallel, intersection at x = -5e9. The
    // bisector stays finite and tracks the midway y ≈ 5 across the endpoints.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(
                2,
                p3(0.0, 10.0, 0.0),
                p3(10.0, 10.0 + 2e-8, 0.0),
                SpaceId::Model,
            ),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome =
        center_line(&mut app, &mut session, CommandPayload::None).expect("far finite intersection");
    let entities = created(&app, &outcome);
    assert_eq!(outcome.objects.len(), 1);
    let SemanticGeometry::Line { start, end } = &entities[0].geometry else {
        panic!("expected a LINE");
    };
    assert!(start.x.is_finite() && start.y.is_finite() && start.z.is_finite());
    assert!(end.x.is_finite() && end.y.is_finite() && end.z.is_finite());
    // Cancellation at the 5e9 intersection leaves ~1e-6-scale error.
    assert_point(*start, p3(0.0, 5.0, 0.0), 1e-4);
    assert_point(*end, p3(10.0, 5.0, 0.0), 1e-4);
    let direction = cad_geometry::sub(*end, *start);
    let span = cad_geometry::length(direction);
    assert!((span - 10.0).abs() < 1e-4, "span {span}");
}

#[test]
fn angle_bisector_keeps_selection_and_degenerate_refusals() {
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 4.0, 0.0), p3(5.0, 9.0, 0.0), SpaceId::Model),
            paper_ent(3, p3(0.0, 20.0, 0.0), p3(10.0, 20.0, 0.0), SpaceId::Model),
            circle_ent(4, p3(5.0, 5.0, 0.0), 2.0, SpaceId::Model),
            paper_ent(5, p3(5.0, 5.0, 0.0), p3(5.0, 5.0, 0.0), SpaceId::Model),
            // Vertical in 3D, so its XY projection has no 2D direction.
            paper_ent(6, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 10.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    let before = revision(&app);
    let count = entity_count(&app);
    let depth = undo_depth(&app);
    for (ids, code) in [
        (vec![1u128], "centerline.selection"),
        (vec![1, 2, 3], "centerline.selection"),
        (vec![1, 4], "centerline.unsupported"),
        (vec![1, 5], "centerline.degenerate"),
        (vec![1, 6], "centerline.degenerate"),
    ] {
        select(&mut session, &ids);
        let error = center_line(&mut app, &mut session, CommandPayload::None)
            .expect_err("refused centerline");
        let text = error.to_string();
        assert!(text.contains(code), "{ids:?}: expected {code}, got {text}");
    }
    assert_no_write(&app, before, count, depth);
}

#[test]
fn paper_non_parallel_centerline_matches_the_model_geometry_and_paper_rules() {
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(
                1,
                p3(0.0, 0.0, 0.0),
                p3(10.0, 0.0, 0.0),
                SpaceId::Paper(LayoutId(1)),
            ),
            paper_ent(
                2,
                p3(0.0, 4.0, 0.0),
                p3(5.0, 9.0, 0.0),
                SpaceId::Paper(LayoutId(1)),
            ),
        ],
        SpaceId::Paper(LayoutId(1)),
    );
    let before = revision(&app);
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("paper angle");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(outcome.diagnostics[0].message, CENTERLINE_MESSAGE);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(entity_count(&app), 3);
    let entities = created(&app, &outcome);
    assert_paper_created(
        &entities[0],
        LayoutId(1),
        p3(
            std::f64::consts::SQRT_2 - 2.0,
            std::f64::consts::SQRT_2,
            0.0,
        ),
        p3(7.949747468305833, 4.949747468305833, 0.0),
    );

    // The options are paper mm on the same bisector.
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, options_payload(1.0, 0.5))
        .expect("paper angle options");
    let entities = created(&app, &outcome);
    let direction = p3(0.9238795325112867, 0.3826834323650898, 0.0);
    assert_paper_created(
        &entities[0],
        LayoutId(1),
        p3(
            std::f64::consts::SQRT_2 - 2.0 - 0.5 * direction.x,
            std::f64::consts::SQRT_2 - 0.5 * direction.y,
            0.0,
        ),
        p3(
            7.949747468305833 + 0.5 * direction.x,
            4.949747468305833 + 0.5 * direction.y,
            0.0,
        ),
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(entity_count(&app), 2);
}

fn layer_id(app: &Application, name: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"))
        .id
}

fn copy_line(
    app: &Application,
    layer: LayerId,
    pick: impl Fn(&DbEntity) -> bool,
) -> (u128, Point3, Point3) {
    let entity = drawing(app)
        .entities()
        .find(|entity| entity.layer == layer && entity.space == SpaceId::Model && pick(entity))
        .unwrap_or_else(|| panic!("missing copy on layer {}", layer.0));
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("copy is a LINE: {entity:?}");
    };
    (entity.id.0, *start, *end)
}

#[test]
fn front_copy_non_parallel_lines_write_the_paper_angle_bisector() {
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 10.0), p3(100.0, 0.0, 10.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 50.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    execute(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING");
    execute(
        &mut app,
        &mut session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: "FRONT".into(),
            scale: 1.0,
            rotate: None,
            hidden: false,
        }),
    )
    .expect("DRAWVIEW FRONT");

    let front = layer_id(&app, "VIEW_FRONT");
    let (x_copy, x_start, x_end) = copy_line(&app, front, |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Line { start, end }
                if (start.y - 10.0).abs() <= 1e-9 && (end.y - 10.0).abs() <= 1e-9
        )
    });
    let (z_copy, z_start, z_end) = copy_line(&app, front, |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Line { start, end }
                if (start.x - end.x).abs() <= 1e-9 && (start.y - end.y).abs() > 1.0
        )
    });
    // FRONT: paper x = model x, paper y = model z; stored endpoint order is
    // kept, so the copies are (0,10)→(100,10) and (0,0)→(0,50).
    assert_point(x_start, p3(0.0, 10.0, 0.0), 1e-9);
    assert_point(x_end, p3(100.0, 10.0, 0.0), 1e-9);
    assert_point(z_start, p3(0.0, 0.0, 0.0), 1e-9);
    assert_point(z_end, p3(0.0, 50.0, 0.0), 1e-9);

    let layout = match session.active_space {
        SpaceId::Paper(layout) => layout,
        other => panic!("active space must be a paper sheet: {other:?}"),
    };
    let row = drawing(&app).layout(layout).expect("layout").clone();
    let transform = match cad_representation::layout::viewport_transform(&row.viewports[1]) {
        cad_representation::layout::ViewportState::Supported(transform) => transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("FRONT viewport must be supported: {}", reason.message)
        }
    };
    let copy_a_before = drawing(&app).entity(EntityId(x_copy)).unwrap().clone();
    let copy_b_before = drawing(&app).entity(EntityId(z_copy)).unwrap().clone();

    let before = revision(&app);
    let count = entity_count(&app);
    let depth = undo_depth(&app);
    select(&mut session, &[x_copy, z_copy]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None)
        .expect("non-parallel copy centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(outcome.diagnostics[0].message, CENTERLINE_MESSAGE);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), depth + 1);
    assert_eq!(entity_count(&app), count + 1);

    // Copy coords: P = (0, 10), bis = 45°, endpoint projections min = -10/√2
    // and max = 100/√2, so the copy-space LINE runs (-5, 5) → (50, 60); the
    // viewport then maps it to paper.
    let raw_start = transform.model_to_paper(p3(-5.0, 5.0, 0.0));
    let raw_end = transform.model_to_paper(p3(50.0, 60.0, 0.0));
    let expected_start = p3(raw_start.x, raw_start.y, 0.0);
    let expected_end = p3(raw_end.x, raw_end.y, 0.0);
    let entities = created(&app, &outcome);
    assert_paper_created(&entities[0], layout, expected_start, expected_end);

    // The copy rows themselves stay untouched.
    assert_eq!(
        drawing(&app).entity(EntityId(x_copy)).unwrap().geometry,
        copy_a_before.geometry
    );
    assert_eq!(
        drawing(&app).entity(EntityId(z_copy)).unwrap().geometry,
        copy_b_before.geometry
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), count);
    assert_eq!(undo_depth(&app), depth);
}
