//! Additional title-block field contracts: the new `ProjectNumber`, `Client`
//! and `IssueDate` cells on every supported sheet format and the
//! `PROJECTINFO` automatic defaults on `MAKEDRAWING` / `NEWSHEET`.

use super::*;
use crate::drawing_title::DrawingTitleField;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, Layer, ProjectInfo};
use cad_domain::{DatabaseId, EntityId, LayerId, LayoutId, SpaceId};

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
fn new_title_fields_fit_each_title_block_cell_on_a4_a3_and_ansi() {
    for format in [
        crate::SheetFormat::A4,
        crate::SheetFormat::A3,
        crate::SheetFormat::AnsiA,
        crate::SheetFormat::AnsiB,
        crate::SheetFormat::AnsiC,
    ] {
        let width = format.width();
        let left = width - 130.0;
        let divider = left + 63.0;
        let right = width - 10.0;
        // (lower row, upper row, cell left, cell right, cell top)
        let cells = [
            (
                DrawingTitleField::Title,
                DrawingTitleField::ProjectNumber,
                left,
                divider,
                48.0,
            ),
            (
                DrawingTitleField::Sheet,
                DrawingTitleField::IssueDate,
                divider,
                right,
                48.0,
            ),
            (
                DrawingTitleField::Scale,
                DrawingTitleField::Client,
                left,
                divider,
                29.0,
            ),
            (
                DrawingTitleField::Project,
                DrawingTitleField::Author,
                divider,
                right,
                29.0,
            ),
        ];
        for (lower, upper, cell_left, cell_right, cell_top) in cells {
            let lower_anchor = lower.anchor_on(width);
            let upper_anchor = upper.anchor_on(width);
            for (field, anchor) in [(lower, lower_anchor), (upper, upper_anchor)] {
                let entity = crate::drawing_title::text_entity(
                    EntityId(1),
                    LayoutId(1),
                    field,
                    width,
                    "X".into(),
                    0,
                );
                let SemanticGeometry::Text {
                    position, height, ..
                } = &entity.geometry
                else {
                    panic!("title field must be a TEXT row");
                };
                assert_eq!(*height, 4.0, "{} on {}", field.token(), format.token());
                assert!(
                    (position.x - anchor.x).abs() <= 1e-9 && (position.y - anchor.y).abs() <= 1e-9,
                    "{} anchor on {}",
                    field.token(),
                    format.token()
                );
                assert!(
                    position.x >= cell_left && position.x < cell_right,
                    "{} starts inside its cell on {}: {} not in [{}, {})",
                    field.token(),
                    format.token(),
                    position.x,
                    cell_left,
                    cell_right
                );
                assert!(
                    position.y >= 10.0 && position.y + *height <= cell_top + 1e-9,
                    "{} fits under the cell top on {}: baseline {} height {} top {}",
                    field.token(),
                    format.token(),
                    position.y,
                    height,
                    cell_top
                );
            }
            assert!(
                lower_anchor.y + 4.0 <= upper_anchor.y,
                "{} does not overlap {} on {}: lower top {} vs upper baseline {}",
                lower.token(),
                upper.token(),
                format.token(),
                lower_anchor.y + 4.0,
                upper_anchor.y
            );
            assert!((lower_anchor.y - 15.0).abs() <= 1e-9 || (lower_anchor.y - 33.0).abs() <= 1e-9);
            assert!((upper_anchor.y - 24.0).abs() <= 1e-9 || (upper_anchor.y - 42.0).abs() <= 1e-9);
        }
        // The three new fields specifically sit in the second row of their
        // cells at the documented anchors.
        assert_eq!(
            {
                let anchor = DrawingTitleField::ProjectNumber.anchor_on(width);
                (anchor.x, anchor.y)
            },
            (left + 3.0, 42.0),
            "ProjectNumber anchor on {}",
            format.token()
        );
        assert_eq!(
            {
                let anchor = DrawingTitleField::Client.anchor_on(width);
                (anchor.x, anchor.y)
            },
            (left + 3.0, 24.0),
            "Client anchor on {}",
            format.token()
        );
        assert_eq!(
            {
                let anchor = DrawingTitleField::IssueDate.anchor_on(width);
                (anchor.x, anchor.y)
            },
            (left + 66.0, 42.0),
            "IssueDate anchor on {}",
            format.token()
        );
    }
}

#[test]
fn makedrawing_and_newsheet_fill_project_number_client_and_issue_date_from_project_info() {
    // All three set: both MAKEDRAWING and NEWSHEET take them from PROJECTINFO.
    let info = ProjectInfo {
        number: Some("PN-42".into()),
        client: Some("ACME Corp".into()),
        issue_date: Some("2026-12-31".into()),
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
    assert_eq!(
        field_value(&app, first, "project_number").as_deref(),
        Some("PN-42")
    );
    assert_eq!(
        field_value(&app, first, "client").as_deref(),
        Some("ACME Corp")
    );
    assert_eq!(
        field_value(&app, first, "issue_date").as_deref(),
        Some("2026-12-31")
    );
    assert_eq!(
        paper_text_at(&app, first, 170.0, 42.0).as_deref(),
        Some("PN-42")
    );
    assert_eq!(
        paper_text_at(&app, first, 170.0, 24.0).as_deref(),
        Some("ACME Corp")
    );
    assert_eq!(
        paper_text_at(&app, first, 233.0, 42.0).as_deref(),
        Some("2026-12-31")
    );

    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("NEWSHEET");
    let second = layout_ids(&app)[1];
    assert_eq!(
        field_value(&app, second, "project_number").as_deref(),
        Some("PN-42")
    );
    assert_eq!(
        field_value(&app, second, "client").as_deref(),
        Some("ACME Corp")
    );
    assert_eq!(
        field_value(&app, second, "issue_date").as_deref(),
        Some("2026-12-31")
    );
    assert_eq!(
        paper_text_at(&app, second, 170.0, 42.0).as_deref(),
        Some("PN-42")
    );
    assert_eq!(
        paper_text_at(&app, second, 170.0, 24.0).as_deref(),
        Some("ACME Corp")
    );
    assert_eq!(
        paper_text_at(&app, second, 233.0, 42.0).as_deref(),
        Some("2026-12-31")
    );

    // Each field set on its own, the other two keep their defaults.
    let cases = [
        (
            ProjectInfo {
                number: Some("ONLY NUMBER".into()),
                ..Default::default()
            },
            "ONLY NUMBER",
            "CLIENT",
            "ISSUE DATE",
        ),
        (
            ProjectInfo {
                client: Some("ONLY CLIENT".into()),
                ..Default::default()
            },
            "PROJECT NO.",
            "ONLY CLIENT",
            "ISSUE DATE",
        ),
        (
            ProjectInfo {
                issue_date: Some("ONLY DATE".into()),
                ..Default::default()
            },
            "PROJECT NO.",
            "CLIENT",
            "ONLY DATE",
        ),
    ];
    for (info, number, client, issue_date) in cases {
        let (mut app, mut session) = app_with_project_info(Some(info));
        run(
            &mut app,
            &mut session,
            CommandId::MakeDrawing,
            CommandPayload::None,
        )
        .expect("MAKEDRAWING one field");
        let layout = layout_ids(&app)[0];
        assert_eq!(
            field_value(&app, layout, "project_number").as_deref(),
            Some(number)
        );
        assert_eq!(field_value(&app, layout, "client").as_deref(), Some(client));
        assert_eq!(
            field_value(&app, layout, "issue_date").as_deref(),
            Some(issue_date)
        );
    }
}
