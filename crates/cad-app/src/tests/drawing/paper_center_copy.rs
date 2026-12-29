//! `CENTERMARK` / `CENTERLINE` on drawing-copy geometry (`VIEW_*`/
//! `SECTION_*`/`DETAIL_*`): whole-entity model-space copies on one displayed
//! copy layer are projected through that layer's viewport and written as
//! static paper LINE annotations (layer 0, `draw_order = 805`, z = 0, one
//! transaction / undo). Arm length and `EXTENSION`/`GAP` are paper mm; copy
//! rows stay untouched and other selections keep the existing refusals.
#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::DashLayerOps;
use crate::tests::inquiry::app_from_builder;
use cad_db::Layer;
const PAPER_CENTER_ORDER: i64 = 805;
const DEFAULT_CENTERMARK_MESSAGE: &str = "CENTERMARK: arm length is 10% of the source radius \
     (the declared default; pass `CENTERMARK ARM <distance>` or `CENTERMARK <factor>x` to \
     override)";
fn layer(id: LayerId, name: &str, visible: bool) -> Layer {
    Layer {
        id,
        name: name.into(),
        visible,
    }
}
fn app_with(
    layers: &[(LayerId, &str, bool)],
    entities: Vec<DbEntity>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in layers {
        builder.insert_layer(layer(*id, name, *visible)).unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}
/// A document with layers, one paper sheet (id 1) carrying `viewports` and the
/// given entities; the session starts on that sheet.
fn sheet_with(
    layers: &[(LayerId, &str, bool)],
    viewports: Vec<cad_db::PaperViewport>,
    entities: Vec<DbEntity>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in layers {
        builder.insert_layer(layer(*id, name, *visible)).unwrap();
    }
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}
fn entity_on(
    id: u128,
    layer: LayerId,
    space: SpaceId,
    type_key: &str,
    geometry: SemanticGeometry,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry,
        draw_order: 0,
    }
}
fn model_circle(
    id: u128,
    center: (f64, f64, f64),
    normal: (f64, f64, f64),
    radius: f64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center: p3(center.0, center.1, center.2),
            normal: p3(normal.0, normal.1, normal.2),
            radius,
        },
        id as i64,
    )
}
fn model_line(id: u128, start: (f64, f64, f64), end: (f64, f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: p3(start.0, start.1, start.2),
            end: p3(end.0, end.1, end.2),
        },
        id as i64,
    )
}
fn copy_circle_on(id: u128, layer: LayerId, center: (f64, f64, f64), radius: f64) -> DbEntity {
    entity_on(
        id,
        layer,
        SpaceId::Model,
        "AcDbCircle",
        SemanticGeometry::Circle {
            center: p3(center.0, center.1, center.2),
            normal: p3(0.0, 0.0, 1.0),
            radius,
        },
    )
}
fn copy_line_on(
    id: u128,
    layer: LayerId,
    start: (f64, f64, f64),
    end: (f64, f64, f64),
) -> DbEntity {
    entity_on(
        id,
        layer,
        SpaceId::Model,
        "AcDbLine",
        SemanticGeometry::Line {
            start: p3(start.0, start.1, start.2),
            end: p3(end.0, end.1, end.2),
        },
    )
}
fn execute_payload(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}
fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    execute_payload(app, session, id, CommandPayload::None)
}
fn drawview(app: &mut Application, session: &mut SessionState, direction: &str) {
    execute_payload(
        app,
        session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: direction.into(),
            scale: 1.0,
            rotate: None,
            hidden: false,
        }),
    )
    .unwrap_or_else(|error| panic!("DRAWVIEW {direction}: {error}"));
}
fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}
fn arm_payload(arm: Option<crate::CenterArm>) -> CommandPayload {
    CommandPayload::Center(crate::CenterEditPayload::Mark(crate::CenterMarkCommand {
        arm,
        slot: None,
    }))
}
fn options_payload(extension: f64, gap: f64) -> CommandPayload {
    CommandPayload::Center(crate::CenterEditPayload::Line(crate::CenterLineCommand {
        extension,
        gap,
    }))
}
fn center_mark(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Extended(ExtendedCommandId::CenterMark), payload),
    )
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
fn undo(app: &mut Application, session: &mut SessionState) {
    execute(app, session, CommandId::Undo).expect("undo replays the recorded step");
}
fn expect_code(result: CadResult<CommandOutcome>, code: &str) -> String {
    let error = result.expect_err("command must be refused");
    let text = error.to_string();
    assert!(text.contains(code), "expected {code}, got {text}");
    text
}
fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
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
fn layout_of(session: &SessionState) -> LayoutId {
    match &session.active_space {
        SpaceId::Paper(layout) => *layout,
        other => panic!("the active space must be a paper sheet, got {other:?}"),
    }
}
fn supported_viewport(
    app: &Application,
    session: &SessionState,
    index: usize,
) -> Box<cad_representation::layout::ViewportTransform> {
    let layout = layout_of(session);
    let row = drawing(app).layout(layout).expect("layout").clone();
    match cad_representation::layout::viewport_transform(&row.viewports[index]) {
        cad_representation::layout::ViewportState::Supported(transform) => transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("viewport {index} must be supported: {}", reason.message)
        }
    }
}
fn layer_id(app: &Application, name: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"))
        .id
}
fn copy_id(app: &Application, layer_name: &str, pick: impl Fn(&DbEntity) -> bool) -> u128 {
    let layer = layer_id(app, layer_name);
    drawing(app)
        .entities()
        .find(|entity| entity.layer == layer && entity.space == SpaceId::Model && pick(entity))
        .unwrap_or_else(|| panic!("missing copy on {layer_name}"))
        .id
        .0
}
fn copy_entity(app: &Application, id: u128) -> DbEntity {
    drawing(app)
        .entity(EntityId(id))
        .unwrap_or_else(|| panic!("copy {id} exists"))
        .clone()
}
fn copy_line_at_y(app: &Application, layer_name: &str, y: f64) -> u128 {
    copy_id(app, layer_name, |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Line { start, end }
                if (start.y - y).abs() <= 1e-9 && (end.y - y).abs() <= 1e-9
        )
    })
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
fn assert_paper_created(entities: &[DbEntity], layout: LayoutId) {
    for entity in entities {
        assert_eq!(entity.object.type_key, "AcDbLine");
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Paper(layout));
        assert_eq!(entity.draw_order, PAPER_CENTER_ORDER);
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("a paper centre row is a LINE: {entity:?}");
        };
        assert_eq!(start.z, 0.0, "paper LINE z is flattened to 0");
        assert_eq!(end.z, 0.0, "paper LINE z is flattened to 0");
    }
}
fn points_close(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() <= 1e-9 && (a.y - b.y).abs() <= 1e-9 && (a.z - b.z).abs() <= 1e-9
}
fn line_matches(entity: &DbEntity, start: Point3, end: Point3) -> bool {
    match &entity.geometry {
        SemanticGeometry::Line {
            start: actual_start,
            end: actual_end,
        } => points_close(*actual_start, start) && points_close(*actual_end, end),
        _ => false,
    }
}
fn assert_line(entities: &[DbEntity], start: Point3, end: Point3) {
    assert!(
        entities
            .iter()
            .any(|entity| line_matches(entity, start, end)),
        "missing paper LINE {start:?} -> {end:?}; got {:?}",
        entities
            .iter()
            .map(|entity| entity.geometry.clone())
            .collect::<Vec<_>>()
    );
}
/// The expected centre-mark paper geometry for one copy circle: the paper
/// centre and the horizontal/vertical arm endpoints derived from the projected
/// (`paper`) radius, never the 3D model radius.
fn expected_mark(
    transform: &cad_representation::layout::ViewportTransform,
    center: Point3,
    radius: f64,
) -> (Point3, Point3, Point3, Point3, Point3) {
    let raw_center = transform.model_to_paper(center);
    let paper_center = p3(raw_center.x, raw_center.y, 0.0);
    let edge = transform.model_to_paper(p3(center.x + radius, center.y, center.z));
    let paper_radius = (edge.x - paper_center.x).hypot(edge.y - paper_center.y);
    let arm = paper_radius * 0.10;
    (
        paper_center,
        p3(paper_center.x - arm, paper_center.y, 0.0),
        p3(paper_center.x + arm, paper_center.y, 0.0),
        p3(paper_center.x, paper_center.y - arm, 0.0),
        p3(paper_center.x, paper_center.y + arm, 0.0),
    )
}
struct FrontCircle {
    app: Application,
    session: SessionState,
    copy_id: u128,
    layout: LayoutId,
    copy: DbEntity,
    paper_center: Point3,
    paper_radius: f64,
}
/// The FRONT view of a model circle in the XZ plane (normal +Y): the
/// `VIEW_FRONT` copy is a CIRCLE projected through viewport 1.
fn front_circle_fixture() -> FrontCircle {
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![model_circle(1, (10.0, 20.0, 3.0), (0.0, 1.0, 0.0), 10.0)],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let copy_id = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Circle { radius, .. } if (radius - 10.0).abs() <= 1e-6
        )
    });
    let copy = copy_entity(&app, copy_id);
    let (copy_center, copy_radius) = match &copy.geometry {
        SemanticGeometry::Circle { center, radius, .. } => (*center, *radius),
        other => panic!("the XZ circle must project to a FRONT circle copy: {other:?}"),
    };
    let layout = layout_of(&session);
    let transform = supported_viewport(&app, &session, 1);
    let raw_center = transform.model_to_paper(copy_center);
    let paper_center = p3(raw_center.x, raw_center.y, 0.0);
    let edge = transform.model_to_paper(p3(
        copy_center.x + copy_radius,
        copy_center.y,
        copy_center.z,
    ));
    let paper_radius = (edge.x - paper_center.x).hypot(edge.y - paper_center.y);
    assert!(paper_radius.is_finite() && paper_radius > 0.0);
    FrontCircle {
        app,
        session,
        copy_id,
        layout,
        copy,
        paper_center,
        paper_radius,
    }
}
struct FrontLines {
    app: Application,
    session: SessionState,
    layout: LayoutId,
    copy_a: u128,
    copy_b: u128,
    paper_start: Point3,
    paper_end: Point3,
}
/// Two parallel X lines at z = 10 and z = 30; FRONT projects them to y = 10
/// and y = 30 with an x overlap of `[20, 100]` (midway y = 20).
fn front_lines_fixture() -> FrontLines {
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![
            model_line(1, (0.0, 0.0, 10.0), (100.0, 0.0, 10.0)),
            model_line(2, (20.0, 0.0, 30.0), (120.0, 0.0, 30.0)),
        ],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let copy_a = copy_line_at_y(&app, "VIEW_FRONT", 10.0);
    let copy_b = copy_line_at_y(&app, "VIEW_FRONT", 30.0);
    let layout = layout_of(&session);
    let transform = supported_viewport(&app, &session, 1);
    let raw_start = transform.model_to_paper(p3(20.0, 20.0, 0.0));
    let raw_end = transform.model_to_paper(p3(100.0, 20.0, 0.0));
    FrontLines {
        app,
        session,
        layout,
        copy_a,
        copy_b,
        paper_start: p3(raw_start.x, raw_start.y, 0.0),
        paper_end: p3(raw_end.x, raw_end.y, 0.0),
    }
}
#[test]
fn centermark_on_front_copy_circle_writes_two_paper_lines_and_undoes_once() {
    let mut f = front_circle_fixture();
    let layout = f.layout;
    let paper_center = f.paper_center;
    let arm = f.paper_radius * 0.10;
    assert!(
        (arm - 1.0).abs() > 1e-6,
        "view scale must be != 1; paper arm {arm}"
    );
    let before_revision = revision(&f.app);
    let before_count = entity_count(&f.app);
    let before_depth = undo_depth(&f.app);
    select(&mut f.session, &[f.copy_id]);
    let outcome =
        center_mark(&mut f.app, &mut f.session, CommandPayload::None).expect("centermark");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    assert_eq!(entity_count(&f.app), before_count + 2);
    assert_eq!(revision(&f.app), Revision(before_revision.0 + 1));
    assert_eq!(
        undo_depth(&f.app),
        before_depth + 1,
        "one transaction / one undo step"
    );
    let entities = created(&f.app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(
        &entities,
        p3(paper_center.x - arm, paper_center.y, 0.0),
        p3(paper_center.x + arm, paper_center.y, 0.0),
    );
    assert_line(
        &entities,
        p3(paper_center.x, paper_center.y - arm, 0.0),
        p3(paper_center.x, paper_center.y + arm, 0.0),
    );
    let copy_after = copy_entity(&f.app, f.copy_id);
    assert_eq!(copy_after.geometry, f.copy.geometry);
    assert_eq!(copy_after.layer, f.copy.layer);
    assert_eq!(copy_after.space, f.copy.space);
    undo(&mut f.app, &mut f.session);
    assert_eq!(entity_count(&f.app), before_count);
    assert_eq!(undo_depth(&f.app), before_depth);
}
#[test]
fn centermark_on_copy_uses_the_paper_radius_for_arm_options_and_refuses_bad_arms() {
    let mut f = front_circle_fixture();
    let layout = f.layout;
    let center = f.paper_center;
    let radius = f.paper_radius;
    select(&mut f.session, &[f.copy_id]);
    let outcome = center_mark(
        &mut f.app,
        &mut f.session,
        arm_payload(Some(crate::CenterArm::Absolute(5.0))),
    )
    .expect("absolute arm");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length 5 drawing units"
    );
    let entities = created(&f.app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(
        &entities,
        p3(center.x - 5.0, center.y, 0.0),
        p3(center.x + 5.0, center.y, 0.0),
    );
    assert_line(
        &entities,
        p3(center.x, center.y - 5.0, 0.0),
        p3(center.x, center.y + 5.0, 0.0),
    );
    select(&mut f.session, &[f.copy_id]);
    let outcome = center_mark(
        &mut f.app,
        &mut f.session,
        arm_payload(Some(crate::CenterArm::Factor(2.0))),
    )
    .expect("radius factor");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length is 2 x the source radius"
    );
    let arm = radius * 2.0;
    let entities = created(&f.app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(
        &entities,
        p3(center.x - arm, center.y, 0.0),
        p3(center.x + arm, center.y, 0.0),
    );
    assert_line(
        &entities,
        p3(center.x, center.y - arm, 0.0),
        p3(center.x, center.y + arm, 0.0),
    );
    let before_revision = revision(&f.app);
    let depth = undo_depth(&f.app);
    let count = entity_count(&f.app);
    for arm in [
        crate::CenterArm::Absolute(0.0),
        crate::CenterArm::Absolute(f64::NAN),
        crate::CenterArm::Factor(-0.5),
        crate::CenterArm::Factor(f64::INFINITY),
    ] {
        select(&mut f.session, &[f.copy_id]);
        expect_code(
            center_mark(&mut f.app, &mut f.session, arm_payload(Some(arm))),
            "centermark.invalid_arm",
        );
        assert_eq!(revision(&f.app), before_revision);
        assert_eq!(undo_depth(&f.app), depth);
        assert_eq!(entity_count(&f.app), count);
    }
}
#[test]
fn centermark_on_two_same_layer_copy_circles_writes_four_paper_lines() {
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![
            model_circle(1, (10.0, 20.0, 3.0), (0.0, 1.0, 0.0), 10.0),
            model_circle(2, (40.0, 15.0, 5.0), (0.0, 1.0, 0.0), 5.0),
        ],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let first = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Circle { radius, .. } if (radius - 10.0).abs() <= 1e-6
        )
    });
    let second = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Circle { radius, .. } if (radius - 5.0).abs() <= 1e-6
        )
    });
    let layout = layout_of(&session);
    let transform = supported_viewport(&app, &session, 1);
    let mut expected = Vec::new();
    for id in [first, second] {
        let copy = copy_entity(&app, id);
        let (center, radius) = match &copy.geometry {
            SemanticGeometry::Circle { center, radius, .. } => (*center, *radius),
            other => panic!("expected a copy circle: {other:?}"),
        };
        expected.push(expected_mark(&transform, center, radius));
    }
    let before_revision = revision(&app);
    let before_count = entity_count(&app);
    let before_depth = undo_depth(&app);
    select(&mut session, &[first, second]);
    let outcome = center_mark(&mut app, &mut session, CommandPayload::None).expect("centermark");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(entity_count(&app), before_count + 4);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_depth + 1);
    let entities = created(&app, &outcome);
    assert_paper_created(&entities, layout);
    for (_, h_start, h_end, v_start, v_end) in expected {
        assert_line(&entities, h_start, h_end);
        assert_line(&entities, v_start, v_end);
    }
}
#[test]
fn centermark_copy_refusals_keep_the_existing_codes_and_write_nothing() {
    // (a) An ordinary model-space circle: the old `centermark.paper_space` gate.
    let (mut app, mut session) = sheet_with(
        &[(LayerId(0), "0", true)],
        Vec::new(),
        vec![model_circle(1, (5.0, 5.0, 2.0), (0.0, 0.0, 1.0), 10.0)],
    );
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[1]);
    let text = expect_code(
        center_mark(&mut app, &mut session, CommandPayload::None),
        "centermark.paper_space",
    );
    assert!(text.contains("entity 1 is not on sheet 1"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
    // (b) A copy LINE on the displayed copy layer is not a circle.
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![model_line(1, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0))],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let line_copy = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(&entity.geometry, SemanticGeometry::Line { .. })
    });
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[line_copy]);
    expect_code(
        center_mark(&mut app, &mut session, CommandPayload::None),
        "centermark.unsupported",
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
    // (c) A paper CIRCLE mixed with a copy CIRCLE: refused on the copy row.
    let (mut app, mut session) = sheet_with(
        &[(LayerId(0), "0", true), (LayerId(1), "VIEW_FRONT", true)],
        Vec::new(),
        vec![
            entity_on(
                1,
                LayerId(0),
                SpaceId::Paper(LayoutId(1)),
                "AcDbCircle",
                SemanticGeometry::Circle {
                    center: p3(50.0, 80.0, 0.0),
                    normal: p3(0.0, 0.0, 1.0),
                    radius: 10.0,
                },
            ),
            copy_circle_on(2, LayerId(1), (10.0, 10.0, 0.0), 5.0),
        ],
    );
    let before_revision = revision(&app);
    let count = entity_count(&app);
    for ids in [vec![1u128, 2], vec![2, 1]] {
        select(&mut session, &ids);
        let text = expect_code(
            center_mark(&mut app, &mut session, CommandPayload::None),
            "centermark.paper_space",
        );
        assert!(text.contains("entity 2 is not on sheet 1"), "{text}");
    }
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
    // (d) Two copy CIRCLEs on different copy layers.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_TOP", true),
        ],
        Vec::new(),
        vec![
            copy_circle_on(2, LayerId(1), (10.0, 10.0, 0.0), 5.0),
            copy_circle_on(3, LayerId(2), (20.0, 20.0, 0.0), 4.0),
        ],
    );
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[2, 3]);
    expect_code(
        center_mark(&mut app, &mut session, CommandPayload::None),
        "centermark.paper_space",
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
    // (e) A hidden copy layer (layer table) keeps the existing refusal.
    let mut f = front_circle_fixture();
    execute_payload(
        &mut f.app,
        &mut f.session,
        CommandId::SetLayerProperty,
        CommandPayload::DashLayer(DashLayerOps::Off(vec!["VIEW_FRONT".into()])),
    )
    .expect("-LAYER OFF VIEW_FRONT");
    assert!(
        !drawing(&f.app)
            .layer(layer_id(&f.app, "VIEW_FRONT"))
            .unwrap()
            .visible
    );
    let before_revision = revision(&f.app);
    let count = entity_count(&f.app);
    let depth = undo_depth(&f.app);
    select(&mut f.session, &[f.copy_id]);
    expect_code(
        center_mark(&mut f.app, &mut f.session, CommandPayload::None),
        "centermark.paper_space",
    );
    assert_eq!(revision(&f.app), before_revision);
    assert_eq!(entity_count(&f.app), count);
    assert_eq!(undo_depth(&f.app), depth);
    // (f) A manual `VIEW_CUSTOM` copy layer with no matching viewport.
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true), (LayerId(1), "VIEW_CUSTOM", true)],
        vec![
            model_circle(1, (0.0, 0.0, 0.0), (0.0, 0.0, 1.0), 5.0),
            copy_circle_on(2, LayerId(1), (10.0, 10.0, 0.0), 5.0),
        ],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[2]);
    expect_code(
        center_mark(&mut app, &mut session, CommandPayload::None),
        "centermark.paper_space",
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
}
#[test]
fn centerline_on_front_copy_lines_writes_one_paper_line_and_undoes_once() {
    let mut f = front_lines_fixture();
    let layout = f.layout;
    let before_revision = revision(&f.app);
    let before_count = entity_count(&f.app);
    let before_depth = undo_depth(&f.app);
    let copy_a_before = copy_entity(&f.app, f.copy_a);
    let copy_b_before = copy_entity(&f.app, f.copy_b);
    select(&mut f.session, &[f.copy_a, f.copy_b]);
    let outcome =
        center_line(&mut f.app, &mut f.session, CommandPayload::None).expect("centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERLINE: one midway LINE across the projection overlap with extension 0 and gap 0"
    );
    assert_eq!(entity_count(&f.app), before_count + 1);
    assert_eq!(revision(&f.app), Revision(before_revision.0 + 1));
    assert_eq!(
        undo_depth(&f.app),
        before_depth + 1,
        "one transaction / one undo step"
    );
    let entities = created(&f.app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(&entities, f.paper_start, f.paper_end);
    assert_eq!(
        copy_entity(&f.app, f.copy_a).geometry,
        copy_a_before.geometry
    );
    assert_eq!(
        copy_entity(&f.app, f.copy_b).geometry,
        copy_b_before.geometry
    );
    assert_eq!(copy_entity(&f.app, f.copy_a).space, SpaceId::Model);
    assert_eq!(
        copy_entity(&f.app, f.copy_b).layer,
        layer_id(&f.app, "VIEW_FRONT")
    );
    undo(&mut f.app, &mut f.session);
    assert_eq!(entity_count(&f.app), before_count);
    assert_eq!(undo_depth(&f.app), before_depth);
}
#[test]
fn centerline_on_copy_uses_paper_mm_extension_and_gap() {
    let mut f = front_lines_fixture();
    let layout = f.layout;
    let paper_start = f.paper_start;
    let paper_end = f.paper_end;
    // Overlap `[20, 100]` in FRONT paper mm grows by net = 5 - 2 = 3 at each end.
    select(&mut f.session, &[f.copy_a, f.copy_b]);
    let outcome = center_line(&mut f.app, &mut f.session, options_payload(5.0, 2.0))
        .expect("extension and gap");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERLINE: one midway LINE across the projection overlap with extension 5 and gap 2"
    );
    let entities = created(&f.app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(
        &entities,
        p3(paper_start.x - 3.0, paper_start.y, 0.0),
        p3(paper_end.x + 3.0, paper_end.y, 0.0),
    );
    let count = entity_count(&f.app);
    let before_revision = revision(&f.app);
    for (extension, gap) in [(-1.0, 0.0), (0.0, f64::NAN), (f64::INFINITY, 0.0)] {
        select(&mut f.session, &[f.copy_a, f.copy_b]);
        expect_code(
            center_line(&mut f.app, &mut f.session, options_payload(extension, gap)),
            "centerline.invalid_option",
        );
        assert_eq!(revision(&f.app), before_revision);
        assert_eq!(entity_count(&f.app), count);
    }
}
#[test]
fn centerline_copy_refusals_keep_the_existing_codes_and_write_nothing() {
    // One copy LINE only, copies from different view layers, a model LINE
    // mixed with a copy LINE.
    let mut f = front_lines_fixture();
    let top_line = copy_line_at_y(&f.app, "VIEW_TOP", 0.0);
    let before_revision = revision(&f.app);
    let count = entity_count(&f.app);
    for (ids, code) in [
        (vec![f.copy_a], "centerline.selection"),
        (vec![f.copy_a, top_line], "centerline.paper_space"),
        (vec![1, f.copy_a], "centerline.paper_space"),
    ] {
        select(&mut f.session, &ids);
        expect_code(
            center_line(&mut f.app, &mut f.session, CommandPayload::None),
            code,
        );
    }
    assert_eq!(revision(&f.app), before_revision);
    assert_eq!(entity_count(&f.app), count);
    // A hidden copy layer.
    execute_payload(
        &mut f.app,
        &mut f.session,
        CommandId::SetLayerProperty,
        CommandPayload::DashLayer(DashLayerOps::Off(vec!["VIEW_FRONT".into()])),
    )
    .expect("-LAYER OFF VIEW_FRONT");
    let before_revision = revision(&f.app);
    let count = entity_count(&f.app);
    let depth = undo_depth(&f.app);
    select(&mut f.session, &[f.copy_a, f.copy_b]);
    expect_code(
        center_line(&mut f.app, &mut f.session, CommandPayload::None),
        "centerline.paper_space",
    );
    assert_eq!(revision(&f.app), before_revision);
    assert_eq!(entity_count(&f.app), count);
    assert_eq!(undo_depth(&f.app), depth);
    // A non-LINE copy mixed with a copy LINE, then two perpendicular copies on
    // the same displayed copy layer (the new angle-bisector path).
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![
            model_line(1, (0.0, 0.0, 10.0), (100.0, 0.0, 10.0)),
            model_line(2, (20.0, 0.0, 30.0), (120.0, 0.0, 30.0)),
            model_line(3, (0.0, 0.0, 0.0), (0.0, 0.0, 50.0)),
            model_circle(4, (10.0, 20.0, 3.0), (0.0, 1.0, 0.0), 5.0),
        ],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let x_copy = copy_line_at_y(&app, "VIEW_FRONT", 10.0);
    let z_copy = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Line { start, end }
                if (start.x - end.x).abs() <= 1e-9 && (start.y - end.y).abs() > 1.0
        )
    });
    let circle_copy = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(&entity.geometry, SemanticGeometry::Circle { .. })
    });
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[x_copy, circle_copy]);
    expect_code(
        center_line(&mut app, &mut session, CommandPayload::None),
        "centerline.unsupported",
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
    // Two perpendicular copies form `normalize(u1 + u2)` through their
    // projected intersection instead of being refused: copy space (0,10) with
    // copies (0,10)→(100,10) and (0,0)→(0,50), bis 45°, endpoints (-5,5)→(50,60).
    let layout = match session.active_space {
        SpaceId::Paper(layout) => layout,
        other => panic!("active space must be a paper sheet: {other:?}"),
    };
    let transform = supported_viewport(&app, &session, 1);
    select(&mut session, &[x_copy, z_copy]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None)
        .expect("non-parallel copy centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    let entities = created(&app, &outcome);
    assert_paper_created(&entities, layout);
    let raw_start = transform.model_to_paper(p3(-5.0, 5.0, 0.0));
    let raw_end = transform.model_to_paper(p3(50.0, 60.0, 0.0));
    assert_line(
        &entities,
        p3(raw_start.x, raw_start.y, 0.0),
        p3(raw_end.x, raw_end.y, 0.0),
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(entity_count(&app), count + 1);
    undo(&mut app, &mut session);
    assert_eq!(entity_count(&app), count);
    // Two copy LINEs on a manual `VIEW_CUSTOM` layer whose viewport does not
    // display it (`MAKEDRAWING` freezes pre-existing copy layers).
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true), (LayerId(1), "VIEW_CUSTOM", true)],
        vec![
            model_line(1, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0)),
            copy_line_on(2, LayerId(1), (0.0, 10.0, 0.0), (100.0, 10.0, 0.0)),
            copy_line_on(3, LayerId(1), (0.0, 30.0, 0.0), (100.0, 30.0, 0.0)),
        ],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[2, 3]);
    expect_code(
        center_line(&mut app, &mut session, CommandPayload::None),
        "centerline.paper_space",
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
}
#[test]
fn standard_right_copy_circle_uses_the_right_viewport_for_centermark() {
    // A circle in the YZ plane (normal +X): the `VIEW_RIGHT` copy is a CIRCLE
    // displayed by the third viewport; the top/front copies collapse to lines.
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![model_circle(1, (10.0, 20.0, 30.0), (1.0, 0.0, 0.0), 4.0)],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "STANDARD");
    let right_copy = copy_id(&app, "VIEW_RIGHT", |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Circle { radius, .. } if (radius - 4.0).abs() <= 1e-6
        )
    });
    let copy = copy_entity(&app, right_copy);
    let (center, radius) = match &copy.geometry {
        SemanticGeometry::Circle { center, radius, .. } => (*center, *radius),
        other => panic!("the YZ circle must project to a RIGHT circle copy: {other:?}"),
    };
    let layout = layout_of(&session);
    let transform = supported_viewport(&app, &session, 2);
    let (_, h_start, h_end, v_start, v_end) = expected_mark(&transform, center, radius);
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[right_copy]);
    let outcome = center_mark(&mut app, &mut session, CommandPayload::None).expect("centermark");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(entity_count(&app), count + 2);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let entities = created(&app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(&entities, h_start, h_end);
    assert_line(&entities, v_start, v_end);
}
