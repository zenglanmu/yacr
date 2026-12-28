//! Paper-space `CENTERMARK` / `CENTERLINE`: static paper LINE annotations on
//! the active sheet (`layer 0`, `draw_order = 805`, z = 0) with the model
//! commands' geometry rules, options, error codes and diagnostics. A selection
//! that crosses spaces is refused by name; the model-space branch is unchanged.

#![allow(unused_imports, unused_macros)]

use super::*;
use crate::tests::inquiry::app_from_builder;

const PAPER_CENTER_ORDER: i64 = 805;
const DEFAULT_CENTERMARK_MESSAGE: &str = "CENTERMARK: arm length is 10% of the source radius \
     (the declared default; pass `CENTERMARK ARM <distance>` or `CENTERMARK <factor>x` to \
     override)";

fn paper_ent(id: u128, type_key: &str, geometry: SemanticGeometry, space: SpaceId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order: 0,
    }
}

fn circle(id: u128, center: Point3, radius: f64, space: SpaceId) -> DbEntity {
    paper_ent(
        id,
        "AcDbCircle",
        SemanticGeometry::Circle {
            center,
            normal: p3(0.0, 0.0, 1.0),
            radius,
        },
        space,
    )
}

fn arc(id: u128, center: Point3, radius: f64, space: SpaceId) -> DbEntity {
    paper_ent(
        id,
        "AcDbArc",
        SemanticGeometry::Arc {
            center,
            normal: p3(0.0, 0.0, 1.0),
            radius,
            start: 0.0,
            sweep: 1.0,
        },
        space,
    )
}

fn line_ent(id: u128, start: Point3, end: Point3, space: SpaceId) -> DbEntity {
    paper_ent(
        id,
        "AcDbLine",
        SemanticGeometry::Line { start, end },
        space,
    )
}

/// A document with layers 0, two A4-style layouts and the given entities; the
/// session starts on the first paper sheet.
fn fixture(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, name) in [(LayoutId(1), "Sheet1"), (LayoutId(2), "Sheet2")] {
        b.insert_layout(Layout {
            id,
            name: name.into(),
            viewports: Vec::new(),
        })
        .unwrap();
    }
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

/// A fixture whose document deliberately has no layer 0.
fn sheet_without_layer_zero(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(1),
        name: "NOTES".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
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

fn arm_payload(arm: Option<crate::CenterArm>) -> CommandPayload {
    CommandPayload::Center(crate::CenterEditPayload::Mark(crate::CenterMarkCommand { arm }))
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
        command(
            CommandId::Extended(ExtendedCommandId::CenterMark),
            payload,
        ),
    )
}

fn center_line(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::CenterLine),
            payload,
        ),
    )
}

fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo replays the recorded step");
}

fn revision_of(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count()
}

fn created(app: &Application, outcome: &CommandOutcome) -> Vec<DbEntity> {
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    outcome
        .objects
        .iter()
        .map(|id| {
            drawing
                .entity(EntityId(id.0))
                .expect("created entity is present")
                .clone()
        })
        .collect()
}

fn geometry_line(start: Point3, end: Point3) -> SemanticGeometry {
    SemanticGeometry::Line { start, end }
}

fn paper_geometry_lines(entities: &[DbEntity]) -> Vec<SemanticGeometry> {
    entities
        .iter()
        .map(|entity| entity.geometry.clone())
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

#[test]
fn paper_centermark_default_arm_writes_two_crossing_paper_lines_and_undoes_once() {
    let (mut app, mut session) = fixture(vec![circle(
        1,
        p3(50.0, 100.0, 0.0),
        10.0,
        SpaceId::Paper(LayoutId(1)),
    )]);
    let before = revision_of(&app);
    select(&mut session, &[1]);

    let outcome = center_mark(&mut app, &mut session, CommandPayload::None).expect("centermark");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    assert_eq!(entity_count(&app), 3, "two marks plus the source circle");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1, "one transaction / one undo step");

    let entities = created(&app, &outcome);
    assert_paper_created(&entities, LayoutId(1));
    let lines = paper_geometry_lines(&entities);
    assert_eq!(lines.len(), 2);
    assert!(
        lines.contains(&geometry_line(p3(49.0, 100.0, 0.0), p3(51.0, 100.0, 0.0))),
        "horizontal arm is 10% of the radius on each side"
    );
    assert!(
        lines.contains(&geometry_line(p3(50.0, 99.0, 0.0), p3(50.0, 101.0, 0.0))),
        "vertical arm is 10% of the radius on each side"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(LayoutId(1)))
            .count(),
        3,
        "only the active paper sheet receives rows"
    );

    undo(&mut app, &mut session);
    assert_eq!(entity_count(&app), 1, "one undo removes both paper marks");
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn paper_centermark_accepts_a_paper_arc_at_its_center_and_radius() {
    let (mut app, mut session) = fixture(vec![arc(
        1,
        p3(50.0, 100.0, 0.0),
        10.0,
        SpaceId::Paper(LayoutId(1)),
    )]);
    select(&mut session, &[1]);
    let outcome = center_mark(&mut app, &mut session, CommandPayload::None).expect("centermark");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    let entities = created(&app, &outcome);
    assert_paper_created(&entities, LayoutId(1));
    let lines = paper_geometry_lines(&entities);
    assert!(lines.contains(&geometry_line(
        p3(49.0, 100.0, 0.0),
        p3(51.0, 100.0, 0.0)
    )));
    assert!(lines.contains(&geometry_line(
        p3(50.0, 99.0, 0.0),
        p3(50.0, 101.0, 0.0)
    )));
}

#[test]
fn paper_centermark_arm_options_match_the_model_branch() {
    let (mut app, mut session) = fixture(vec![circle(
        1,
        p3(50.0, 100.0, 0.0),
        10.0,
        SpaceId::Paper(LayoutId(1)),
    )]);
    select(&mut session, &[1]);

    let outcome = center_mark(
        &mut app,
        &mut session,
        arm_payload(Some(crate::CenterArm::Absolute(5.0))),
    )
    .expect("absolute arm");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length 5 drawing units"
    );
    let entities = created(&app, &outcome);
    assert_paper_created(&entities, LayoutId(1));
    let lines = paper_geometry_lines(&entities);
    assert!(lines.contains(&geometry_line(
        p3(45.0, 100.0, 0.0),
        p3(55.0, 100.0, 0.0)
    )));
    assert!(lines.contains(&geometry_line(
        p3(50.0, 95.0, 0.0),
        p3(50.0, 105.0, 0.0)
    )));

    select(&mut session, &[1]);
    let outcome = center_mark(
        &mut app,
        &mut session,
        arm_payload(Some(crate::CenterArm::Factor(0.5))),
    )
    .expect("radius factor");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length is 0.5 x the source radius"
    );
    let entities = created(&app, &outcome);
    assert_paper_created(&entities, LayoutId(1));
    let lines = paper_geometry_lines(&entities);
    assert!(lines.contains(&geometry_line(
        p3(45.0, 100.0, 0.0),
        p3(55.0, 100.0, 0.0)
    )));
    assert!(lines.contains(&geometry_line(
        p3(50.0, 95.0, 0.0),
        p3(50.0, 105.0, 0.0)
    )));
}

#[test]
fn paper_centermark_refuses_invalid_arms_without_writing() {
    let (mut app, mut session) = fixture(vec![circle(
        1,
        p3(50.0, 100.0, 0.0),
        10.0,
        SpaceId::Paper(LayoutId(1)),
    )]);
    select(&mut session, &[1]);
    let before = revision_of(&app);
    let depth = undo_depth(&app);
    let count = entity_count(&app);
    for arm in [
        crate::CenterArm::Absolute(0.0),
        crate::CenterArm::Absolute(-1.0),
        crate::CenterArm::Absolute(f64::NAN),
        crate::CenterArm::Absolute(f64::INFINITY),
        crate::CenterArm::Factor(0.0),
        crate::CenterArm::Factor(-0.5),
        crate::CenterArm::Factor(f64::NAN),
        crate::CenterArm::Factor(f64::INFINITY),
    ] {
        let error = center_mark(&mut app, &mut session, arm_payload(Some(arm)))
            .expect_err("invalid arm");
        assert!(
            error.to_string().contains("centermark.invalid_arm"),
            "{error}"
        );
        assert_eq!(revision_of(&app), before);
        assert_eq!(undo_depth(&app), depth);
        assert_eq!(entity_count(&app), count);
    }
}

#[test]
fn paper_centermark_refuses_a_model_or_other_sheet_selection_by_name() {
    let (mut app, mut session) = fixture(vec![
        circle(1, p3(50.0, 100.0, 0.0), 10.0, SpaceId::Paper(LayoutId(1))),
        circle(2, p3(0.0, 0.0, 0.0), 5.0, SpaceId::Model),
        circle(3, p3(10.0, 10.0, 0.0), 2.0, SpaceId::Paper(LayoutId(2))),
    ]);
    let before = revision_of(&app);
    let count = entity_count(&app);
    for (ids, subject) in [
        (vec![1u128, 2], "entity 2 is not on sheet 1"),
        (vec![2], "entity 2 is not on sheet 1"),
        (vec![3], "entity 3 is not on sheet 1"),
    ] {
        select(&mut session, &ids);
        let error = center_mark(&mut app, &mut session, CommandPayload::None)
            .expect_err("wrong sheet");
        let text = error.to_string();
        assert!(text.contains("centermark.paper_space"), "{text}");
        assert!(text.contains(subject), "{text}");
    }
    // The payload refusal still comes before the space branch.
    select(&mut session, &[1]);
    let error = center_mark(&mut app, &mut session, options_payload(0.0, 0.0))
        .expect_err("centerline payload");
    assert!(error.to_string().contains("centermark.payload"));
    assert_eq!(revision_of(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(entity_count(&app), count);
}

#[test]
fn paper_centerline_creates_one_midway_paper_line_spanning_the_overlap() {
    let (mut app, mut session) = fixture(vec![
        line_ent(
            1,
            p3(0.0, 90.0, 0.0),
            p3(100.0, 90.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            2,
            p3(20.0, 110.0, 0.0),
            p3(120.0, 110.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
    ]);
    let before = revision_of(&app);
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERLINE: one midway LINE across the projection overlap with extension 0 and gap 0"
    );
    assert_eq!(entity_count(&app), 3, "one midway line plus the two sources");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1, "one transaction / one undo step");

    let entities = created(&app, &outcome);
    assert_paper_created(&entities, LayoutId(1));
    assert_eq!(
        entities[0].geometry,
        geometry_line(p3(20.0, 100.0, 0.0), p3(100.0, 100.0, 0.0))
    );

    undo(&mut app, &mut session);
    assert_eq!(entity_count(&app), 2, "one undo removes the paper centreline");
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn paper_centerline_extension_and_gap_options_match_the_model_branch() {
    let (mut app, mut session) = fixture(vec![
        line_ent(
            1,
            p3(0.0, 90.0, 0.0),
            p3(100.0, 90.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            2,
            p3(20.0, 110.0, 0.0),
            p3(120.0, 110.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
    ]);
    let before = revision_of(&app);
    // Overlap (20, 100) grows by net = 5 - 2 = 3 at each end: (17, 103).
    let payload = options_payload(5.0, 2.0);
    let outcome = {
        select(&mut session, &[1, 2]);
        center_line(&mut app, &mut session, payload).expect("extension and gap")
    };
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERLINE: one midway LINE across the projection overlap with extension 5 and gap 2"
    );
    let entities = created(&app, &outcome);
    assert_paper_created(&entities, LayoutId(1));
    assert_eq!(
        entities[0].geometry,
        geometry_line(p3(17.0, 100.0, 0.0), p3(103.0, 100.0, 0.0))
    );

    // Invalid extension/gap still refuses before any write.
    let count = entity_count(&app);
    for (extension, gap) in [(-1.0, 0.0), (0.0, f64::NAN), (f64::INFINITY, 0.0)] {
        select(&mut session, &[1, 2]);
        let error = center_line(&mut app, &mut session, options_payload(extension, gap))
            .expect_err("invalid option");
        assert!(
            error.to_string().contains("centerline.invalid_option"),
            "{error}"
        );
        assert_eq!(entity_count(&app), count);
    }
    assert_eq!(undo_depth(&app), 1, "only the valid option wrote one step");
    assert_ne!(revision_of(&app), before);
}

#[test]
fn paper_centerline_refuses_bad_selections_and_wrong_spaces_by_name() {
    let (mut app, mut session) = fixture(vec![
        line_ent(
            1,
            p3(0.0, 90.0, 0.0),
            p3(100.0, 90.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            2,
            p3(20.0, 110.0, 0.0),
            p3(120.0, 110.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            3,
            p3(0.0, 0.0, 0.0),
            p3(10.0, 10.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        circle(4, p3(5.0, 5.0, 0.0), 2.0, SpaceId::Paper(LayoutId(1))),
        line_ent(
            5,
            p3(0.0, 0.0, 0.0),
            p3(10.0, 0.0, 0.0),
            SpaceId::Model,
        ),
        line_ent(
            6,
            p3(0.0, 4.0, 0.0),
            p3(10.0, 4.0, 0.0),
            SpaceId::Model,
        ),
        line_ent(
            7,
            p3(0.0, 50.0, 0.0),
            p3(10.0, 50.0, 0.0),
            SpaceId::Paper(LayoutId(2)),
        ),
        line_ent(
            8,
            p3(0.0, 0.0, 0.0),
            p3(10.0, 0.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            9,
            p3(20.0, 10.0, 0.0),
            p3(30.0, 10.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            10,
            p3(5.0, 5.0, 0.0),
            p3(5.0, 5.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
    ]);
    let before = revision_of(&app);
    let count = entity_count(&app);
    for (ids, code) in [
        (vec![1u128], "centerline.selection"),
        (vec![1, 2, 3], "centerline.selection"),
        (vec![1, 4], "centerline.unsupported"),
        (vec![1, 3], "centerline.not_parallel"),
        (vec![1, 5], "centerline.paper_space"),
        (vec![5, 6], "centerline.paper_space"),
        (vec![1, 7], "centerline.paper_space"),
        (vec![8, 9], "centerline.no_overlap"),
        (vec![10, 8], "centerline.degenerate"),
    ] {
        select(&mut session, &ids);
        let error = center_line(&mut app, &mut session, CommandPayload::None)
            .expect_err("refused centerline");
        let text = error.to_string();
        assert!(text.contains(code), "{ids:?}: expected {code}, got {text}");
    }
    // Wrong-space refusals name the offending row and the active sheet.
    for (ids, subject) in [
        (vec![1u128, 5], "entity 5 is not on sheet 1"),
        (vec![5, 6], "entity 5 is not on sheet 1"),
        (vec![1, 7], "entity 7 is not on sheet 1"),
    ] {
        select(&mut session, &ids);
        let error = center_line(&mut app, &mut session, CommandPayload::None)
            .expect_err("wrong sheet");
        let text = error.to_string();
        assert!(text.contains("centerline.paper_space"), "{text}");
        assert!(text.contains(subject), "{text}");
    }
    assert_eq!(revision_of(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(entity_count(&app), count);
}

#[test]
fn paper_center_commands_require_layer_zero_on_the_sheet() {
    let (mut app, mut session) = sheet_without_layer_zero(vec![
        circle(1, p3(50.0, 100.0, 0.0), 10.0, SpaceId::Paper(LayoutId(1))),
        line_ent(
            2,
            p3(0.0, 90.0, 0.0),
            p3(100.0, 90.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            3,
            p3(20.0, 110.0, 0.0),
            p3(120.0, 110.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
    ]);
    let before = revision_of(&app);
    select(&mut session, &[1]);
    let error = center_mark(&mut app, &mut session, CommandPayload::None)
        .expect_err("no layer 0 for centermark");
    assert!(
        error.to_string().contains("drawing.missing_layer"),
        "{error}"
    );
    assert!(
        error.to_string().contains("CENTERMARK writes on layer 0"),
        "{error}"
    );
    select(&mut session, &[2, 3]);
    let error = center_line(&mut app, &mut session, CommandPayload::None)
        .expect_err("no layer 0 for centerline");
    assert!(
        error.to_string().contains("drawing.missing_layer"),
        "{error}"
    );
    assert!(
        error.to_string().contains("CENTERLINE writes on layer 0"),
        "{error}"
    );
    assert_eq!(revision_of(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(entity_count(&app), 3);
}

#[test]
fn center_mark_and_center_line_keep_the_model_space_branch_unchanged() {
    let (mut app, mut session) = fixture(vec![
        circle(1, p3(5.0, 5.0, 2.0), 10.0, SpaceId::Model),
        line_ent(
            2,
            p3(0.0, 0.0, 0.0),
            p3(10.0, 0.0, 0.0),
            SpaceId::Model,
        ),
        line_ent(
            3,
            p3(2.0, 4.0, 0.0),
            p3(8.0, 4.0, 0.0),
            SpaceId::Model,
        ),
    ]);
    session.active_space = SpaceId::Model;

    select(&mut session, &[1]);
    let outcome = center_mark(&mut app, &mut session, CommandPayload::None).expect("centermark");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    let entities = created(&app, &outcome);
    for entity in &entities {
        assert_eq!(entity.object.type_key, "AcDbLine");
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Model, "model branch writes model rows");
    }
    let lines = paper_geometry_lines(&entities);
    assert!(lines.contains(&geometry_line(
        p3(4.0, 5.0, 2.0),
        p3(6.0, 5.0, 2.0)
    )));
    assert!(lines.contains(&geometry_line(
        p3(5.0, 4.0, 2.0),
        p3(5.0, 6.0, 2.0)
    )));

    select(&mut session, &[2, 3]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERLINE: one midway LINE across the projection overlap with extension 0 and gap 0"
    );
    let entities = created(&app, &outcome);
    assert_eq!(entities[0].space, SpaceId::Model);
    assert_eq!(
        entities[0].geometry,
        geometry_line(p3(2.0, 2.0, 0.0), p3(8.0, 2.0, 0.0))
    );
}
