//! `DRAWMODELITEMS`: one derived linear dimension per visible model line.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn rectangle(id: u128) -> Vec<DbEntity> {
    let p = |x: f64, y: f64| p3(x, y, 0.0);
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

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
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

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
}

fn paper_texts(app: &Application) -> Vec<String> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn model_items_writes_one_linear_dimension_per_visible_line_in_one_undo() {
    let (mut app, mut session) = app_with(rectangle(10));
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        16,
        "four lines x (dim line + 2 ticks + text)"
    );
    let after = app.workspace.documents[&DocumentId(1)].drawing.revision();
    assert_eq!(after, Revision(before.0 + 1), "one revision");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 16
    );
    let texts = paper_texts(&app);
    assert_eq!(
        texts
            .iter()
            .filter(|text| text.parse::<f64>().is_ok())
            .count(),
        4
    );
    assert!(texts.iter().any(|text| text == "100.00"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "60.00"), "{texts:?}");

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn model_items_needs_an_active_sheet_and_visible_lines() {
    let (mut app, mut session) = app_with(rectangle(10));
    let error =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect_err("no sheet is active");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
}
