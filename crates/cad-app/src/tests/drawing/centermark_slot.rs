//! `CENTERMARK SLOT CENTER|ENDS`: straight-slot centre marks on model space,
//! active sheets and projected drawing-copy layers. The historical CIRCLE/ARC
//! `CENTERMARK` path is untouched and never auto-detects a slot; every
//! malformed slot argument or non-slot selection is zero-write.

#![allow(unused_imports, unused_macros)]

use super::*;
use crate::command_payload::DashLayerOps;
use crate::tests::inquiry::app_from_builder;

const DEFAULT_CENTERMARK_MESSAGE: &str = "CENTERMARK: arm length is 10% of the source radius \
     (the declared default; pass `CENTERMARK ARM <distance>` or `CENTERMARK <factor>x` to \
     override)";
const PAPER_CENTER_ORDER: i64 = 805;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn entity(
    id: u128,
    layer: LayerId,
    space: SpaceId,
    type_key: &str,
    geometry: SemanticGeometry,
    draw_order: i64,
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
        draw_order,
    }
}

fn fixture(
    layers: &[(LayerId, &str, bool)],
    paper_layout: Option<LayoutId>,
    entities: Vec<DbEntity>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in layers {
        builder
            .insert_layer(Layer {
                id: *id,
                name: (*name).into(),
                visible: *visible,
            })
            .unwrap();
    }
    if let Some(id) = paper_layout {
        builder
            .insert_layout(Layout {
                id,
                name: "Sheet1".into(),
                viewports: Vec::new(),
            })
            .unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(builder);
    if let Some(id) = paper_layout {
        session.active_space = SpaceId::Paper(id);
    }
    (app, session)
}

fn slot_geometries(start: Point3, end: Point3, width: f64) -> Vec<SemanticGeometry> {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = dx.hypot(dy);
    let (ux, uy) = (dx / length, dy / length);
    let (nx, ny) = (-uy, ux);
    let half = width * 0.5;
    let at = |base: Point3, sx: f64, sy: f64| Point3 {
        x: base.x + sx * half,
        y: base.y + sy * half,
        z: base.z,
    };
    let start_plus = at(start, nx, ny);
    let start_minus = at(start, -nx, -ny);
    let end_plus = at(end, nx, ny);
    let end_minus = at(end, -nx, -ny);
    let angle = dy.atan2(dx);
    let normal = p3(0.0, 0.0, 1.0);
    vec![
        SemanticGeometry::Line {
            start: start_plus,
            end: end_plus,
        },
        SemanticGeometry::Line {
            start: start_minus,
            end: end_minus,
        },
        SemanticGeometry::Arc {
            center: start,
            normal,
            radius: half,
            start: angle + std::f64::consts::FRAC_PI_2,
            sweep: std::f64::consts::PI,
        },
        SemanticGeometry::Arc {
            center: end,
            normal,
            radius: half,
            start: angle + std::f64::consts::FRAC_PI_2,
            sweep: -std::f64::consts::PI,
        },
    ]
}

fn slot_entities(
    start: Point3,
    end: Point3,
    width: f64,
    space: SpaceId,
    layer: LayerId,
    first_id: u128,
) -> Vec<DbEntity> {
    slot_geometries(start, end, width)
        .into_iter()
        .enumerate()
        .map(|(index, geometry)| {
            let type_key = if index < 2 { "AcDbLine" } else { "AcDbArc" };
            entity(
                first_id + index as u128,
                layer,
                space.clone(),
                type_key,
                geometry,
                index as i64,
            )
        })
        .collect()
}

fn line_entity(id: u128, start: Point3, end: Point3, space: SpaceId) -> DbEntity {
    entity(
        id,
        LayerId(0),
        space,
        "AcDbLine",
        SemanticGeometry::Line { start, end },
        id as i64,
    )
}

fn circle_entity(id: u128, center: Point3, radius: f64, space: SpaceId) -> DbEntity {
    entity(
        id,
        LayerId(0),
        space,
        "AcDbCircle",
        SemanticGeometry::Circle {
            center,
            normal: p3(0.0, 0.0, 1.0),
            radius,
        },
        id as i64,
    )
}

fn drawing(app: &Application) -> &DrawingDatabase {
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

fn model_count(app: &Application) -> usize {
    drawing(app).model_space().len()
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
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

fn undo(app: &mut Application, session: &mut SessionState) {
    execute(app, session, CommandId::Undo).expect("undo replays the recorded step");
}

fn slot_payload(mode: crate::SlotCenterMode, arm: Option<crate::CenterArm>) -> CommandPayload {
    CommandPayload::Center(crate::CenterEditPayload::Mark(crate::CenterMarkCommand {
        arm,
        slot: Some(mode),
    }))
}

fn run_mark(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute_payload(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::CenterMark),
        payload,
    )
}

fn run_slot(
    app: &mut Application,
    session: &mut SessionState,
    start: Point3,
    end: Point3,
    width: f64,
) -> CadResult<CommandOutcome> {
    execute_payload(
        app,
        session,
        CommandId::Slot,
        CommandPayload::Slot(crate::SlotInput { start, end, width }),
    )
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

fn copy_entities(app: &Application, layer: LayerId) -> Vec<DbEntity> {
    drawing(app)
        .entities()
        .filter(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .cloned()
        .collect()
}

fn created_geometries(app: &Application, outcome: &CommandOutcome) -> Vec<SemanticGeometry> {
    outcome
        .objects
        .iter()
        .map(|object| {
            drawing(app)
                .entity(EntityId(object.0))
                .expect("created entity is present")
                .geometry
                .clone()
        })
        .collect()
}

fn points_close(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() <= 1e-9 && (a.y - b.y).abs() <= 1e-9 && (a.z - b.z).abs() <= 1e-9
}

fn has_line(geometries: &[SemanticGeometry], start: Point3, end: Point3) -> bool {
    geometries.iter().any(|geometry| match geometry {
        SemanticGeometry::Line {
            start: actual_start,
            end: actual_end,
        } => points_close(*actual_start, start) && points_close(*actual_end, end),
        _ => false,
    })
}

fn assert_cross(geometries: &[SemanticGeometry], center: Point3, arm: f64) {
    assert!(
        has_line(
            geometries,
            p3(center.x - arm, center.y, center.z),
            p3(center.x + arm, center.y, center.z)
        ),
        "missing horizontal arm at {center:?}; got {geometries:?}"
    );
    assert!(
        has_line(
            geometries,
            p3(center.x, center.y - arm, center.z),
            p3(center.x, center.y + arm, center.z)
        ),
        "missing vertical arm at {center:?}; got {geometries:?}"
    );
}

fn assert_paper_line_rows(app: &Application, outcome: &CommandOutcome, layout: LayoutId) {
    for object in &outcome.objects {
        let entity = drawing(app)
            .entity(EntityId(object.0))
            .expect("created paper entity is present");
        assert_eq!(entity.object.type_key, "AcDbLine");
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Paper(layout));
        assert_eq!(entity.draw_order, PAPER_CENTER_ORDER);
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                assert_eq!(start.z, 0.0, "paper LINE z is flattened to 0");
                assert_eq!(end.z, 0.0, "paper LINE z is flattened to 0");
            }
            other => panic!("a paper centre row is a LINE: {other:?}"),
        }
    }
}

fn assert_slot_selection_refusal(entities: Vec<DbEntity>, ids: &[u128]) -> String {
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, entities);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);
    select(&mut session, ids);
    let error = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect_err("the slot mode must refuse");
    let text = error.to_string();
    assert!(text.contains("centermark.slot_selection"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(entity_count(&app), before_count);
    text
}

#[test]
fn slot_ends_in_model_writes_four_lines_on_the_active_layer_and_undoes_once() {
    let (mut app, mut session) = application_with_document();
    let made = run_slot(
        &mut app,
        &mut session,
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
    )
    .expect("SLOT");
    let ids: Vec<u128> = made.objects.iter().map(|object| object.0).collect();
    assert_eq!(ids.len(), 4);
    session.active_layer = LayerId(3);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = model_count(&app);
    select(&mut session, &[ids[3], ids[1], ids[0], ids[2]]);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect("slot ends");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_depth + 1);
    assert_eq!(model_count(&app), before_count + 4);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    let geometries = created_geometries(&app, &outcome);
    for center in [p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)] {
        assert_cross(&geometries, center, 0.1);
    }
    for object in &outcome.objects {
        let created = drawing(&app).entity(EntityId(object.0)).unwrap();
        assert_eq!(created.layer, LayerId(3));
        assert_eq!(created.space, SpaceId::Model);
    }
    undo(&mut app, &mut session);
    assert_eq!(model_count(&app), before_count);
    assert_eq!(undo_depth(&app), before_depth);
}

#[test]
fn slot_center_and_arm_options_follow_the_slot_radius() {
    let (mut app, mut session) = application_with_document();
    let made = run_slot(
        &mut app,
        &mut session,
        p3(0.0, 0.0, 0.0),
        p3(10.0, 4.0, 0.0),
        4.0,
    )
    .expect("SLOT");
    let ids: Vec<u128> = made.objects.iter().map(|object| object.0).collect();

    select(&mut session, &ids);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Center, None),
    )
    .expect("slot center");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(5.0, 2.0, 0.0), 0.2);

    select(&mut session, &ids);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(
            crate::SlotCenterMode::Ends,
            Some(crate::CenterArm::Absolute(3.0)),
        ),
    )
    .expect("slot ends absolute arm");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length 3 drawing units"
    );
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(0.0, 0.0, 0.0), 3.0);
    assert_cross(&geometries, p3(10.0, 4.0, 0.0), 3.0);

    select(&mut session, &ids);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(
            crate::SlotCenterMode::Center,
            Some(crate::CenterArm::Factor(0.25)),
        ),
    )
    .expect("slot center factor arm");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length is 0.25 x the source radius"
    );
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(5.0, 2.0, 0.0), 0.5);

    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = model_count(&app);
    for arm in [
        crate::CenterArm::Absolute(0.0),
        crate::CenterArm::Absolute(f64::NAN),
        crate::CenterArm::Factor(-0.5),
        crate::CenterArm::Factor(f64::INFINITY),
    ] {
        select(&mut session, &ids);
        let error = run_mark(
            &mut app,
            &mut session,
            slot_payload(crate::SlotCenterMode::Ends, Some(arm)),
        )
        .expect_err("bad slot arm");
        assert!(
            error.to_string().contains("centermark.invalid_arm"),
            "{error}"
        );
        assert_eq!(revision(&app), before_revision);
        assert_eq!(undo_depth(&app), before_depth);
        assert_eq!(model_count(&app), before_count);
    }
}

#[test]
fn slot_marks_on_a_sheet_write_paper_lines_with_layer_zero_order_805_and_z_zero() {
    let paper = slot_entities(
        p3(10.0, 20.0, 5.0),
        p3(30.0, 20.0, 5.0),
        4.0,
        SpaceId::Paper(LayoutId(1)),
        LayerId(0),
        1,
    );
    let ids: Vec<u128> = paper.iter().map(|entity| entity.id.0).collect();
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], Some(LayoutId(1)), paper);
    let layout = LayoutId(1);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);

    select(&mut session, &[ids[3], ids[0], ids[2], ids[1]]);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect("slot ends paper");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_depth + 1);
    assert_eq!(entity_count(&app), before_count + 4);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    assert_paper_line_rows(&app, &outcome, layout);
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(10.0, 20.0, 0.0), 0.2);
    assert_cross(&geometries, p3(30.0, 20.0, 0.0), 0.2);

    select(&mut session, &ids);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(
            crate::SlotCenterMode::Center,
            Some(crate::CenterArm::Factor(0.25)),
        ),
    )
    .expect("slot center paper");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length is 0.25 x the source radius"
    );
    assert_paper_line_rows(&app, &outcome, layout);
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(20.0, 20.0, 0.0), 0.5);
    assert_eq!(revision(&app), Revision(before_revision.0 + 2));
    assert_eq!(undo_depth(&app), before_depth + 2);
    assert_eq!(entity_count(&app), before_count + 6);
    undo(&mut app, &mut session);
    assert_eq!(entity_count(&app), before_count + 4);
    undo(&mut app, &mut session);
    assert_eq!(entity_count(&app), before_count);
    assert_eq!(undo_depth(&app), before_depth);
}

#[test]
fn slot_marks_on_projected_copy_geometry_write_paper_and_leave_copies_untouched() {
    let model = slot_entities(
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
        SpaceId::Model,
        LayerId(0),
        10,
    );
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, model);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "BOTTOM");
    let layer = layer_id(&app, "VIEW_BOTTOM");
    let copies = copy_entities(&app, layer);
    assert_eq!(copies.len(), 4);
    let ids: Vec<u128> = copies.iter().map(|entity| entity.id.0).collect();
    let layout = layout_of(&session);
    let transform = supported_viewport(&app, &session, 1);
    let mut expected_centers = Vec::new();
    let mut expected_radius = 0.0;
    for copy in &copies {
        if let SemanticGeometry::Arc { center, radius, .. } = &copy.geometry {
            let raw_center = transform.model_to_paper(*center);
            let paper_center = p3(raw_center.x, raw_center.y, 0.0);
            let edge = transform.model_to_paper(p3(center.x + *radius, center.y, center.z));
            let paper_radius = (edge.x - paper_center.x).hypot(edge.y - paper_center.y);
            expected_centers.push(paper_center);
            expected_radius = paper_radius;
        }
    }
    assert_eq!(expected_centers.len(), 2);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);

    select(&mut session, &[ids[3], ids[1], ids[0], ids[2]]);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect("copy slot ends");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_depth + 1);
    assert_eq!(entity_count(&app), before_count + 4);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    assert_paper_line_rows(&app, &outcome, layout);
    let geometries = created_geometries(&app, &outcome);
    let arm = expected_radius * 0.10;
    for center in &expected_centers {
        assert_cross(&geometries, *center, arm);
    }
    for before in &copies {
        let after = drawing(&app)
            .entity(before.id)
            .expect("copy row stays present");
        assert_eq!(after.geometry, before.geometry);
        assert_eq!(after.layer, before.layer);
        assert_eq!(after.space, before.space);
        assert_eq!(after.draw_order, before.draw_order);
    }

    let midpoint = p3(
        (expected_centers[0].x + expected_centers[1].x) * 0.5,
        (expected_centers[0].y + expected_centers[1].y) * 0.5,
        0.0,
    );
    select(&mut session, &ids);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(
            crate::SlotCenterMode::Center,
            Some(crate::CenterArm::Factor(0.5)),
        ),
    )
    .expect("copy slot center");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length is 0.5 x the source radius"
    );
    assert_paper_line_rows(&app, &outcome, layout);
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, midpoint, expected_radius * 0.5);
}

#[test]
fn slot_mode_refuses_front_copy_geometry_without_writing() {
    let model = slot_entities(
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
        SpaceId::Model,
        LayerId(0),
        10,
    );
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, model);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let layer = layer_id(&app, "VIEW_FRONT");
    let copies = copy_entities(&app, layer);
    let ids: Vec<u128> = copies.iter().map(|entity| entity.id.0).collect();
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);
    select(&mut session, &ids);
    let error = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Center, None),
    )
    .expect_err("front projection is not a slot");
    assert!(
        error.to_string().contains("centermark.slot_selection"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(entity_count(&app), before_count);
}

#[test]
fn slot_mode_refuses_a_hidden_copy_layer_with_the_existing_paper_space_gate() {
    let model = slot_entities(
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
        SpaceId::Model,
        LayerId(0),
        10,
    );
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, model);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "BOTTOM");
    let layer = layer_id(&app, "VIEW_BOTTOM");
    let ids: Vec<u128> = copy_entities(&app, layer)
        .iter()
        .map(|entity| entity.id.0)
        .collect();
    execute_payload(
        &mut app,
        &mut session,
        CommandId::SetLayerProperty,
        CommandPayload::DashLayer(DashLayerOps::Off(vec!["VIEW_BOTTOM".into()])),
    )
    .expect("-LAYER OFF VIEW_BOTTOM");
    assert!(!drawing(&app).layer(layer).unwrap().visible);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);
    select(&mut session, &ids);
    let error = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect_err("hidden copy layer");
    assert!(
        error.to_string().contains("centermark.paper_space"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(entity_count(&app), before_count);
}

#[test]
fn slot_mode_refuses_every_non_straight_slot_selection_without_writing() {
    let base = || {
        slot_entities(
            p3(0.0, 0.0, 0.0),
            p3(10.0, 0.0, 0.0),
            2.0,
            SpaceId::Model,
            LayerId(0),
            1,
        )
    };

    let entities = base();
    let text = assert_slot_selection_refusal(entities, &[1, 2, 3]);
    assert!(text.contains("has 3 entities"), "{text}");

    let four_lines = vec![
        line_entity(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
        line_entity(2, p3(0.0, 2.0, 0.0), p3(10.0, 2.0, 0.0), SpaceId::Model),
        line_entity(3, p3(0.0, 0.0, 0.0), p3(0.0, 2.0, 0.0), SpaceId::Model),
        line_entity(4, p3(10.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), SpaceId::Model),
    ];
    assert_slot_selection_refusal(four_lines, &[1, 2, 3, 4]);

    let four_circles: Vec<DbEntity> = (0u128..4)
        .map(|index| {
            circle_entity(
                index + 1,
                p3(index as f64 * 10.0, 0.0, 0.0),
                1.0,
                SpaceId::Model,
            )
        })
        .collect();
    assert_slot_selection_refusal(four_circles, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Arc { radius, .. } = &mut entities[3].geometry {
        *radius = 1.5;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Arc { sweep, .. } = &mut entities[2].geometry {
        *sweep = std::f64::consts::FRAC_PI_2;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Arc { normal, .. } = &mut entities[2].geometry {
        *normal = p3(1.0, 0.0, 0.0);
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Line { end, .. } = &mut entities[1].geometry {
        end.y += 1.0;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Line { end, .. } = &mut entities[0].geometry {
        end.x = 5.0;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    let start_center = match &entities[2].geometry {
        SemanticGeometry::Arc { center, .. } => *center,
        _ => unreachable!("the fixture arc"),
    };
    if let SemanticGeometry::Arc { center, .. } = &mut entities[3].geometry {
        *center = start_center;
    }
    let text = assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);
    assert!(text.contains("coincide"), "{text}");

    let mut entities = base();
    if let SemanticGeometry::Arc { center, .. } = &mut entities[3].geometry {
        center.z = 1.0;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Line { start, end } = &mut entities[0].geometry {
        start.y += 0.5;
        end.y += 0.5;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);
}

#[test]
fn slot_mode_keeps_the_paper_space_gate_for_a_cross_space_selection() {
    let mut entities = slot_entities(
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
        SpaceId::Paper(LayoutId(1)),
        LayerId(0),
        1,
    );
    entities.push(line_entity(
        99,
        p3(0.0, 0.0, 0.0),
        p3(1.0, 0.0, 0.0),
        SpaceId::Model,
    ));
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], Some(LayoutId(1)), entities);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);
    select(&mut session, &[1, 2, 3, 4, 99]);
    let error = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect_err("mixed selection");
    let text = error.to_string();
    assert!(text.contains("centermark.paper_space"), "{text}");
    assert!(text.contains("entity 99 is not on sheet 1"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(entity_count(&app), before_count);
}

#[test]
fn old_centermark_keeps_circle_semantics_and_never_auto_detects_a_slot() {
    let circles = vec![
        circle_entity(1, p3(0.0, 0.0, 0.0), 10.0, SpaceId::Model),
        circle_entity(2, p3(20.0, 0.0, 2.0), 5.0, SpaceId::Model),
    ];
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, circles);
    let before_revision = revision(&app);
    select(&mut session, &[1, 2]);
    let outcome = run_mark(&mut app, &mut session, CommandPayload::None).expect("bare CENTERMARK");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(0.0, 0.0, 0.0), 1.0);
    assert_cross(&geometries, p3(20.0, 0.0, 2.0), 0.5);

    let slot_rows = slot_entities(
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
        SpaceId::Model,
        LayerId(0),
        1,
    );
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, slot_rows);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);
    select(&mut session, &[1, 2, 3, 4]);
    let error = run_mark(&mut app, &mut session, CommandPayload::None)
        .expect_err("old CENTERMARK without SLOT must refuse the slot rows");
    assert!(
        error.to_string().contains("centermark.unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(entity_count(&app), before_count);
}
