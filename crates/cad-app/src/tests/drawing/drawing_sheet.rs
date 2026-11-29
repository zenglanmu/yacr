//! `MAKEDRAWING`: one sheet with a title block and one projected model view.
//!
//! The view is a real paper viewport (the representation layer clips/projects
//! model geometry into it), the title block is ordinary paper-space LINE rows, and
//! the layout + rows + id counters commit as one revision and one undo step.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn rectangle(id: u128, z: f64) -> Vec<DbEntity> {
    let p = |x: f64, y: f64| p3(x, y, z);
    vec![
        ent(
            id,
            SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(100.0, 0.0),
            },
            id as i64,
        ),
        ent(
            id + 1,
            SemanticGeometry::Line {
                start: p(100.0, 0.0),
                end: p(100.0, 60.0),
            },
            id as i64 + 1,
        ),
        ent(
            id + 2,
            SemanticGeometry::Line {
                start: p(100.0, 60.0),
                end: p(0.0, 60.0),
            },
            id as i64 + 2,
        ),
        ent(
            id + 3,
            SemanticGeometry::Line {
                start: p(0.0, 60.0),
                end: p(0.0, 0.0),
            },
            id as i64 + 3,
        ),
    ]
}

fn sheet_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn make(app: &mut Application, session: &mut SessionState) -> CommandOutcome {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::MakeDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("MAKEDRAWING")
}

#[test]
fn makedrawing_creates_one_sheet_title_block_and_projected_view_in_one_undo_step() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = make(&mut app, &mut session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;

    assert_eq!(drawing.revision(), Revision(before.0 + 1), "one revision");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1, "one undo step");
    assert_eq!(
        outcome.objects.len(),
        17,
        "8 frame + 6 title-block lines + 3 TEXT fields"
    );
    let layouts: Vec<_> = drawing.layouts().collect();
    assert_eq!(layouts.len(), 1);
    assert_eq!(layouts[0].name, "Sheet1");
    assert_eq!(layouts[0].viewports.len(), 1);
    assert_eq!(layouts[0].viewports[0].clip.len(), 4);
    assert!(layouts[0].viewports[0].model_to_paper.matrix[0][0] > 0.0);
    assert!(matches!(
        session.active_space,
        cad_domain::SpaceId::Paper(id) if id == layouts[0].id
    ));
    assert_eq!(
        drawing.entity_count(),
        before_entities + 17,
        "the title block is ordinary paper entities"
    );
    let paper = drawing
        .entities()
        .filter(|entity| matches!(entity.space, cad_domain::SpaceId::Paper(_)))
        .count();
    assert_eq!(paper, 17);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.sheet_created"));
    // The stored transform is paper→model: the clip centre maps to the model
    // bounds centre.
    let viewport = &layouts[0].viewports[0];
    let paper_center = p3((30.0 + 277.0) * 0.5, (60.0 + 190.0) * 0.5, 0.0);
    let center = viewport.model_to_paper.apply_point(paper_center);
    assert!((center.x - 50.0).abs() < 1e-6, "{center:?}");
    assert!((center.y - 30.0).abs() < 1e-6, "{center:?}");
}

#[test]
fn makedrawing_refuses_an_empty_model_before_writing() {
    let (mut app, mut session) = sheet_app(Vec::new());
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::MakeDrawing,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("an empty model is refused");
    assert!(
        format!("{error}").contains("drawing.empty_model"),
        "{error}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .is_none());
}

fn paper_texts(app: &Application) -> Vec<(Point3, String)> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => Some((*position, text.clone())),
            _ => None,
        })
        .collect()
}

fn command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload,
    }
}

#[test]
fn makedrawing_writes_three_default_title_fields_at_their_anchors() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    make(&mut app, &mut session);
    let layout = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id;
    let fields =
        crate::drawing_title_fields(&app.workspace.documents[&DocumentId(1)].drawing, layout);
    assert_eq!(fields.len(), 3);
    assert_eq!(fields[0].field, "title");
    assert_eq!(fields[0].value, "YACR DRAWING");
    assert_eq!(fields[1].field, "sheet");
    assert_eq!(fields[1].value, "SHEET 1/1");
    assert_eq!(fields[2].field, "scale");
    assert!(
        fields[2].value.starts_with("SCALE 1:"),
        "{}",
        fields[2].value
    );
}

#[test]
fn drawtitle_rewrites_one_field_and_undo_restores_it() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    make(&mut app, &mut session);
    let layout = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id;
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::DrawTitle,
                CommandPayload::DrawingTitle(crate::DrawingTitleInput {
                    field: "title".into(),
                    value: "ACCEPTANCE PART".into(),
                }),
            ),
        )
        .expect("DRAWTITLE");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    let fields =
        crate::drawing_title_fields(&app.workspace.documents[&DocumentId(1)].drawing, layout);
    assert_eq!(fields[0].value, "ACCEPTANCE PART");
    assert!(paper_texts(&app)
        .iter()
        .any(|(_, text)| text == "ACCEPTANCE PART"));

    // The same write is a no-op the second time.
    let path = app.workspace.documents[&DocumentId(1)].drawing.clone();
    app.execute(
        &mut session,
        command(
            CommandId::DrawTitle,
            CommandPayload::DrawingTitle(crate::DrawingTitleInput {
                field: "title".into(),
                value: "ACCEPTANCE PART".into(),
            }),
        ),
    )
    .expect("unchanged title");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "an unchanged title does not bump the revision"
    );
    let _ = path;
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let fields =
        crate::drawing_title_fields(&app.workspace.documents[&DocumentId(1)].drawing, layout);
    assert_eq!(fields[0].value, "YACR DRAWING", "undo restored the text");
}

#[test]
fn drawdim_measures_the_model_distance_between_two_paper_points() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    make(&mut app, &mut session);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::DrawDim,
                CommandPayload::Points(vec![p3(70.0, 90.0, 0.0), p3(220.0, 90.0, 0.0)]),
            ),
        )
        .expect("DRAWDIM");
    assert_eq!(outcome.objects.len(), 4, "line, two ticks, value text");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    let texts = paper_texts(&app);
    let value = texts
        .iter()
        .map(|(_, text)| text)
        .find(|text| text.parse::<f64>().is_ok())
        .expect("a numeric dimension value");
    let shown: f64 = value.parse().expect("number");
    let layout = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet");
    let model_per_paper = layout.viewports[0].model_to_paper.matrix[0][0];
    let expected = 150.0 * model_per_paper;
    assert!((shown - expected).abs() < 0.01, "{shown} vs {expected}");

    let outside = app
        .execute(
            &mut session,
            command(
                CommandId::DrawDim,
                CommandPayload::Points(vec![p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 0.0)]),
            ),
        )
        .expect_err("points outside the view are refused");
    assert!(
        format!("{outside}").contains("drawdim.outside_view"),
        "{outside}"
    );
}
