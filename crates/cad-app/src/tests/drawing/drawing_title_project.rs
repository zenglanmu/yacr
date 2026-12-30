//! Title-block project name and author fields: tokens, anchors, automatic
//! defaults from `PROJECTINFO`, `DRAWTITLE PROJECT|AUTHOR`, undo/redo and the
//! legacy-sheet refusal.
//!
//! `MAKEDRAWING`/`NEWSHEET` write five anchored TEXT rows in `ALL` order
//! (title, sheet, scale, project, author). Project and author take the
//! document's `ProjectInfo` `name`/`author` when set and otherwise fall back to
//! the literal `PROJECT`/`AUTHOR` defaults. An older sheet without those two
//! anchors is left untouched: `drawing_title_fields` keeps returning only the
//! present fields and `DRAWTITLE PROJECT` refuses `drawing.title_missing`.

use super::*;
use crate::drawing_title::DrawingTitleField;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, Layer, ProjectInfo};
use cad_domain::{DatabaseId, EntityId, LayerId, LayoutId, Point3, SpaceId};

fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn rectangle_entities() -> Vec<DbEntity> {
    [
        ((0.0, 0.0), (100.0, 0.0)),
        ((100.0, 0.0), (100.0, 60.0)),
        ((100.0, 60.0), (0.0, 60.0)),
        ((0.0, 60.0), (0.0, 0.0)),
    ]
    .iter()
    .enumerate()
    .map(|(index, (a, b))| {
        ent(
            index as u128 + 1,
            SemanticGeometry::Line {
                start: p3(a.0, a.1, 0.0),
                end: p3(b.0, b.1, 0.0),
            },
            index as i64,
        )
    })
    .collect()
}

fn app_with_project_info(info: Option<ProjectInfo>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in rectangle_entities() {
        builder.insert_entity(entity).unwrap();
    }
    builder.set_project_info(info).unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn layout_ids(app: &Application) -> Vec<LayoutId> {
    drawing(app).layouts().map(|layout| layout.id).collect()
}

fn paper_text_at(app: &Application, layout: LayoutId, x: f64, y: f64) -> Option<String> {
    drawing(app)
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. }
                if (position.x - x).abs() <= 1e-9 && (position.y - y).abs() <= 1e-9 =>
            {
                Some(text.clone())
            }
            _ => None,
        })
}

fn field_value(app: &Application, layout: LayoutId, token: &str) -> Option<String> {
    crate::drawing_title_fields(drawing(app), layout)
        .into_iter()
        .find(|field| field.field == token)
        .map(|field| field.value)
}

#[test]
fn project_and_author_tokens_anchors_and_height_match_the_contract() {
    assert_eq!(
        DrawingTitleField::ALL.map(|field| field.token()),
        ["title", "sheet", "scale", "project", "author"]
    );
    assert_eq!(
        DrawingTitleField::from_token("project"),
        Some(DrawingTitleField::Project)
    );
    assert_eq!(
        DrawingTitleField::from_token("PROJECT"),
        Some(DrawingTitleField::Project)
    );
    assert_eq!(
        DrawingTitleField::from_token("author"),
        Some(DrawingTitleField::Author)
    );
    assert_eq!(
        DrawingTitleField::from_token("Author"),
        Some(DrawingTitleField::Author)
    );
    assert_eq!(DrawingTitleField::from_token("owner"), None);

    // A4 (297 mm wide): left = 167, divider = 230, right = 287. The lower-right
    // cell is x = 230..287, y = 10..29.
    let a4_left = 297.0 - 130.0;
    let project = DrawingTitleField::Project.anchor_on(297.0);
    let author = DrawingTitleField::Author.anchor_on(297.0);
    assert_eq!(
        (project.x, project.y, project.z),
        (a4_left + 66.0, 15.0, 0.0)
    );
    assert_eq!((author.x, author.y, author.z), (a4_left + 66.0, 24.0, 0.0));
    assert!(project.x > a4_left + 63.0 && project.x < 297.0 - 10.0);
    assert!(author.x > a4_left + 63.0 && author.x < 297.0 - 10.0);
    // Both rows are 4 mm high: baseline 15 -> top 19, baseline 24 -> top 28,
    // leaving the baseline-24 row below the baseline-15 top and inside the
    // y = 29 cell divider.
    for field in [DrawingTitleField::Project, DrawingTitleField::Author] {
        let entity = crate::drawing_title::text_entity(
            EntityId(1),
            LayoutId(1),
            field,
            297.0,
            "X".into(),
            0,
        );
        let SemanticGeometry::Text {
            position, height, ..
        } = &entity.geometry
        else {
            panic!("title field must be a TEXT row");
        };
        assert_eq!(*height, 4.0);
        let anchor = field.anchor_on(297.0);
        assert!((position.x - anchor.x).abs() <= 1e-9);
        assert!((position.y - anchor.y).abs() <= 1e-9);
        assert!(
            position.y + *height
                <= if field == DrawingTitleField::Project {
                    24.0
                } else {
                    29.0
                }
        );
    }
    // Existing anchors are unchanged on A4.
    assert_eq!(
        {
            let anchor = DrawingTitleField::Title.anchor_on(297.0);
            (anchor.x, anchor.y)
        },
        (170.0, 33.0)
    );
    assert_eq!(
        {
            let anchor = DrawingTitleField::Sheet.anchor_on(297.0);
            (anchor.x, anchor.y)
        },
        (233.0, 33.0)
    );
    assert_eq!(
        {
            let anchor = DrawingTitleField::Scale.anchor_on(297.0);
            (anchor.x, anchor.y)
        },
        (170.0, 15.0)
    );
    // A3 (420 mm wide): left = 290, so both new fields sit at x = 356.
    let a3_left = 420.0 - 130.0;
    assert_eq!(
        DrawingTitleField::Project.anchor_on(420.0),
        Point3 {
            x: a3_left + 66.0,
            y: 15.0,
            z: 0.0
        }
    );
    assert_eq!(
        DrawingTitleField::Author.anchor_on(420.0),
        Point3 {
            x: a3_left + 66.0,
            y: 24.0,
            z: 0.0
        }
    );
}

#[test]
fn makedrawing_and_newsheet_default_project_and_author_from_project_info() {
    let info = ProjectInfo {
        name: Some("Tower".into()),
        author: Some("Jane Doe".into()),
        ..Default::default()
    };
    let (mut app, mut session) = app_with_project_info(Some(info));
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING");
    let first = layout_ids(&app)[0];
    let fields = crate::drawing_title_fields(drawing(&app), first);
    assert_eq!(
        fields
            .iter()
            .map(|field| field.field.as_str())
            .collect::<Vec<_>>(),
        vec!["title", "sheet", "scale", "project", "author"]
    );
    assert_eq!(fields[0].value, "YACR DRAWING");
    assert_eq!(fields[1].value, "SHEET 1/1");
    assert!(
        fields[2].value.starts_with("SCALE 1:"),
        "{}",
        fields[2].value
    );
    assert_eq!(fields[3].value, "Tower");
    assert_eq!(fields[4].value, "Jane Doe");
    assert_eq!(
        paper_text_at(&app, first, 233.0, 15.0).as_deref(),
        Some("Tower")
    );
    assert_eq!(
        paper_text_at(&app, first, 233.0, 24.0).as_deref(),
        Some("Jane Doe")
    );

    // NEWSHEET uses the same document project information.
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("NEWSHEET");
    let second = layout_ids(&app)[1];
    assert_eq!(
        field_value(&app, second, "project").as_deref(),
        Some("Tower")
    );
    assert_eq!(
        field_value(&app, second, "author").as_deref(),
        Some("Jane Doe")
    );
    assert_eq!(
        paper_text_at(&app, second, 233.0, 15.0).as_deref(),
        Some("Tower")
    );
    assert_eq!(
        paper_text_at(&app, second, 233.0, 24.0).as_deref(),
        Some("Jane Doe")
    );

    // Name only: author keeps its default; author only: project keeps its
    // default; no record: both keep their defaults.
    let (mut app, mut session) = app_with_project_info(Some(ProjectInfo {
        name: Some("Only Name".into()),
        ..Default::default()
    }));
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING name only");
    let layout = layout_ids(&app)[0];
    assert_eq!(
        field_value(&app, layout, "project").as_deref(),
        Some("Only Name")
    );
    assert_eq!(
        field_value(&app, layout, "author").as_deref(),
        Some("AUTHOR")
    );

    let (mut app, mut session) = app_with_project_info(Some(ProjectInfo {
        author: Some("Only Author".into()),
        ..Default::default()
    }));
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING author only");
    let layout = layout_ids(&app)[0];
    assert_eq!(
        field_value(&app, layout, "project").as_deref(),
        Some("PROJECT")
    );
    assert_eq!(
        field_value(&app, layout, "author").as_deref(),
        Some("Only Author")
    );

    let (mut app, mut session) = app_with_project_info(None);
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING no project info");
    let layout = layout_ids(&app)[0];
    assert_eq!(
        field_value(&app, layout, "project").as_deref(),
        Some("PROJECT")
    );
    assert_eq!(
        field_value(&app, layout, "author").as_deref(),
        Some("AUTHOR")
    );
}

#[test]
fn drawtitle_rewrites_project_and_author_and_undo_redo_restore_them() {
    let (mut app, mut session) = app_with_project_info(None);
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING");
    let layout = layout_ids(&app)[0];

    run(
        &mut app,
        &mut session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "project".into(),
            value: "ROOF PLAN".into(),
        }),
    )
    .expect("DRAWTITLE PROJECT");
    assert_eq!(
        field_value(&app, layout, "project").as_deref(),
        Some("ROOF PLAN")
    );
    assert_eq!(
        paper_text_at(&app, layout, 233.0, 15.0).as_deref(),
        Some("ROOF PLAN")
    );
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo project");
    assert_eq!(
        field_value(&app, layout, "project").as_deref(),
        Some("PROJECT")
    );
    assert_eq!(
        paper_text_at(&app, layout, 233.0, 15.0).as_deref(),
        Some("PROJECT")
    );
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo project");
    assert_eq!(
        field_value(&app, layout, "project").as_deref(),
        Some("ROOF PLAN")
    );

    run(
        &mut app,
        &mut session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "author".into(),
            value: "JANE DOE".into(),
        }),
    )
    .expect("DRAWTITLE AUTHOR");
    assert_eq!(
        field_value(&app, layout, "author").as_deref(),
        Some("JANE DOE")
    );
    assert_eq!(
        paper_text_at(&app, layout, 233.0, 24.0).as_deref(),
        Some("JANE DOE")
    );
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo author");
    assert_eq!(
        field_value(&app, layout, "author").as_deref(),
        Some("AUTHOR")
    );
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo author");
    assert_eq!(
        field_value(&app, layout, "author").as_deref(),
        Some("JANE DOE")
    );
}

#[test]
fn legacy_sheet_without_new_anchors_refuses_drawtitle_project() {
    let layout = LayoutId(1);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: layout,
            name: "Manual".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for (offset, field) in [
        DrawingTitleField::Title,
        DrawingTitleField::Sheet,
        DrawingTitleField::Scale,
    ]
    .into_iter()
    .enumerate()
    {
        builder
            .insert_entity(crate::drawing_title::text_entity(
                EntityId(100 + offset as u128),
                layout,
                field,
                297.0,
                format!("OLD {}", field.token()),
                100 + offset as i64,
            ))
            .unwrap();
    }
    let (mut app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(layout);
    assert_eq!(
        drawing(&app)
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(layout))
            .count(),
        3,
        "the legacy sheet has only the three old title rows"
    );
    assert_eq!(
        crate::drawing_title_fields(drawing(&app), layout)
            .iter()
            .map(|field| field.field.as_str())
            .collect::<Vec<_>>(),
        vec!["title", "sheet", "scale"]
    );
    let before_revision = drawing(&app).revision();
    let before_count = drawing(&app).entities().count();
    let before_undo = app
        .history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0);

    let error = run(
        &mut app,
        &mut session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "project".into(),
            value: "NEW".into(),
        }),
    )
    .expect_err("legacy sheet has no Project anchor");
    let message = format!("{error}");
    assert!(message.contains("drawing.title_missing"), "{message}");
    assert_eq!(drawing(&app).revision(), before_revision, "zero writes");
    assert_eq!(drawing(&app).entities().count(), before_count);
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        before_undo,
        "no undo record on refusal"
    );
    assert_eq!(
        crate::drawing_title_fields(drawing(&app), layout)
            .iter()
            .map(|field| field.field.as_str())
            .collect::<Vec<_>>(),
        vec!["title", "sheet", "scale"],
        "the old sheet gains no project/author field"
    );
}
