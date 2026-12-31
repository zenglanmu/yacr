//! Round-38 BIM: `PROJECTINFO SET|CLEAR` synchronises every sheet's title block.
//!
//! The project-information table write keeps its historical semantics: one
//! revision and no undo step. The title-block sync is a separate single entity
//! transaction across every sheet: one more revision and one undo step when a
//! TEXT row really changes, and no empty entity transaction when the document
//! has no sheet/anchor or every row already reads the value. `UNDO` therefore
//! restores the title text while the project-information table stays at the
//! new value, and `REDO` rewrites the title text again.
//!
//! Field mapping: `name` → `project`, `number` → `project_number`, `client` →
//! `client`, `issue_date` → `issue_date`, `author` → `author`; `address` and
//! `status` have no title-block field and only touch the table. `CLEAR`
//! restores the field's `DrawingTitleField::default_text` (`PROJECT`,
//! `PROJECT NO.`, `CLIENT`, `ISSUE DATE`, `AUTHOR`). Older sheets missing an
//! anchor are skipped and never backfilled.
//!
//! Undo/redo, refusals and the DRAWTITLE/manual-edit sync live in
//! `bim_r38_project_title_sync_undo.rs`; the fixtures here are shared with it.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::ProjectInfoInput;
use crate::drawing_title::DrawingTitleField;
use crate::host::HostController;
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
use cad_db::{DbEntity, DrawingDatabase, Layer, ProjectInfo, ProjectInfoField};
use cad_domain::{DatabaseId, EntityId, LayerId, LayoutId, SpaceId};
use std::sync::Arc;

pub(super) fn run(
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

pub(super) fn payload(action: &str, field: Option<&str>, value: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ProjectInfo(ProjectInfoInput {
        action: action.to_string(),
        field: field.map(str::to_string),
        value: value.map(str::to_string),
    }))
}

pub(super) fn set_payload(field: &str, value: &str) -> CommandPayload {
    payload("SET", Some(field), Some(value))
}

pub(super) fn clear_payload(field: &str) -> CommandPayload {
    payload("CLEAR", Some(field), None)
}

pub(super) fn drawing(app: &Application) -> &DrawingDatabase {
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

fn base_builder(info: Option<ProjectInfo>) -> DrawingDatabaseBuilder {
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
    builder
}

/// A document with two default A4 sheets (`MAKEDRAWING` + `NEWSHEET`), both
/// carrying the eight title-block fields in their defaults.
pub(super) fn app_with_two_sheets() -> (Application, SessionState) {
    let (mut app, mut session, _) = app_from_builder(base_builder(None));
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("NEWSHEET");
    (app, session)
}

pub(super) fn layout_ids(app: &Application) -> Vec<LayoutId> {
    let mut ids: Vec<LayoutId> = drawing(app).layouts().map(|layout| layout.id).collect();
    ids.sort_by_key(|layout| layout.0);
    ids
}

pub(super) fn field_value(app: &Application, layout: LayoutId, token: &str) -> Option<String> {
    crate::drawing_title_fields(drawing(app), layout)
        .into_iter()
        .find(|field| field.field == token)
        .map(|field| field.value)
}

pub(super) fn paper_text_at(app: &Application, layout: LayoutId, x: f64, y: f64) -> Option<String> {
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

/// The raw TEXT at a title field's A4 anchor (all generated sheets are A4).
pub(super) fn anchor_text(
    app: &Application,
    layout: LayoutId,
    field: DrawingTitleField,
) -> Option<String> {
    let anchor = field.anchor_on(297.0);
    paper_text_at(app, layout, anchor.x, anchor.y)
}

pub(super) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

pub(super) fn redo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.redo_depth())
        .unwrap_or(0)
}

pub(super) fn entity_count(app: &Application) -> usize {
    drawing(app).entities().count()
}

/// `(layout, [(field, value)])` for every layout, in ascending layout order.
pub(super) fn all_title_values(app: &Application) -> Vec<(LayoutId, Vec<(String, String)>)> {
    layout_ids(app)
        .into_iter()
        .map(|layout| {
            (
                layout,
                crate::drawing_title_fields(drawing(app), layout)
                    .into_iter()
                    .map(|value| (value.field, value.value))
                    .collect::<Vec<(String, String)>>(),
            )
        })
        .collect()
}

/// Assert that one title field changed to `expected` on every layout and no
/// other title field moved.
pub(super) fn assert_only_title_field_changed(
    before: &[(LayoutId, Vec<(String, String)>)],
    after: &[(LayoutId, Vec<(String, String)>)],
    token: &str,
    expected: &str,
) {
    assert_eq!(before.len(), after.len(), "layout roster is stable");
    for ((layout_before, fields_before), (layout_after, fields_after)) in
        before.iter().zip(after.iter())
    {
        assert_eq!(layout_before, layout_after);
        assert_eq!(
            fields_before.len(),
            fields_after.len(),
            "layout {} keeps its exact title field set",
            layout_after.0
        );
        for ((field_before, value_before), (field_after, value_after)) in
            fields_before.iter().zip(fields_after.iter())
        {
            assert_eq!(field_before, field_after);
            if field_before == token {
                assert_eq!(
                    value_after, expected,
                    "layout {} field {token} takes the new value",
                    layout_after.0
                );
            } else {
                assert_eq!(
                    value_before, value_after,
                    "layout {} field {field_after} is untouched",
                    layout_after.0
                );
            }
        }
    }
}

pub(super) fn project_field(field: &str) -> ProjectInfoField {
    ProjectInfoField::parse(field).expect("canonical project-info field")
}

/// The stored project-information value of one field, as an owned string.
pub(super) fn project_value(app: &Application, field: &str) -> Option<String> {
    drawing(app)
        .project_info()
        .and_then(|info| info.field(project_field(field)).map(str::to_string))
}

#[test]
fn set_syncs_all_five_title_fields_on_every_sheet() {
    let (mut app, mut session) = app_with_two_sheets();
    let sheets = layout_ids(&app);
    assert_eq!(sheets.len(), 2);
    let entities_before = entity_count(&app);
    let mut revision = drawing(&app).revision();
    let mut undo = undo_depth(&app);
    let cases = [
        ("name", "  Pump Station 2  ", "Pump Station 2", "project"),
        ("number", "PS-2026-001", "PS-2026-001", "project_number"),
        ("client", "Acme Engineering", "Acme Engineering", "client"),
        ("issue_date", "2026-12-30", "2026-12-30", "issue_date"),
        ("author", "Jane Q. Public", "Jane Q. Public", "author"),
    ];
    for (field, raw_value, stored, token) in cases {
        let before_titles = all_title_values(&app);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::ProjectInfo,
            set_payload(field, raw_value),
        )
        .unwrap_or_else(|error| panic!("SET {field}: {error}"));
        assert_eq!(outcome.diagnostics[0].code, "projectinfo.updated");
        let message = &outcome.diagnostics[0].message;
        assert!(message.contains(&format!("set {field}")), "{message}");
        assert!(message.contains(stored), "{message}");
        assert_eq!(
            drawing(&app).revision().0,
            revision.0 + 2,
            "SET {field}: table write + one title entity transaction"
        );
        revision = drawing(&app).revision();
        assert_eq!(
            undo_depth(&app),
            undo + 1,
            "SET {field}: the title sync is exactly one undo step"
        );
        undo = undo_depth(&app);
        assert_eq!(
            project_value(&app, field).as_deref(),
            Some(stored),
            "SET {field}: the project-information table stores the trimmed value"
        );
        assert_eq!(
            entity_count(&app),
            entities_before,
            "SET {field}: only existing TEXT rows are rewritten, no entity is added"
        );
        for layout in &sheets {
            assert_eq!(
                field_value(&app, *layout, token).as_deref(),
                Some(stored),
                "SET {field}: drawing_title_fields on layout {}",
                layout.0
            );
            let title_field = DrawingTitleField::from_token(token).expect("title token");
            assert_eq!(
                anchor_text(&app, *layout, title_field).as_deref(),
                Some(stored),
                "SET {field}: raw title TEXT on layout {}",
                layout.0
            );
        }
        assert_only_title_field_changed(&before_titles, &all_title_values(&app), token, stored);
    }
    // The document now carries all five mapped values.
    let info = drawing(&app).project_info().expect("project info");
    assert_eq!(info.field_count(), 5);
    assert_eq!(info.name.as_deref(), Some("Pump Station 2"));
}

#[test]
fn clear_restores_the_default_title_text_on_every_sheet() {
    let (mut app, mut session) = app_with_two_sheets();
    let sheets = layout_ids(&app);
    let cases = [
        ("name", "Tower", "project", "PROJECT"),
        ("number", "A-100", "project_number", "PROJECT NO."),
        ("client", "Acme", "client", "CLIENT"),
        ("issue_date", "2026-12-30", "issue_date", "ISSUE DATE"),
        ("author", "Jane Doe", "author", "AUTHOR"),
    ];
    for (field, value, _, _) in cases {
        run(
            &mut app,
            &mut session,
            CommandId::ProjectInfo,
            set_payload(field, value),
        )
        .unwrap_or_else(|error| panic!("SET {field}: {error}"));
    }
    assert_eq!(
        drawing(&app).project_info().map(|info| info.field_count()),
        Some(5)
    );

    for (field, _, token, default) in cases {
        let before_titles = all_title_values(&app);
        let before_revision = drawing(&app).revision();
        let before_undo = undo_depth(&app);
        assert!(
            project_value(&app, field).is_some(),
            "CLEAR {field}: field is set before clearing"
        );
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::ProjectInfo,
            clear_payload(field),
        )
        .unwrap_or_else(|error| panic!("CLEAR {field}: {error}"));
        assert_eq!(outcome.diagnostics[0].code, "projectinfo.cleared");
        let message = &outcome.diagnostics[0].message;
        assert!(message.contains(&format!("cleared {field}")), "{message}");
        assert_eq!(
            drawing(&app).revision().0,
            before_revision.0 + 2,
            "CLEAR {field}: table write + one title entity transaction"
        );
        assert_eq!(
            undo_depth(&app),
            before_undo + 1,
            "CLEAR {field}: the title sync is exactly one undo step"
        );
        assert_eq!(
            project_value(&app, field),
            None,
            "CLEAR {field}: the field is removed"
        );
        for layout in &sheets {
            assert_eq!(
                field_value(&app, *layout, token).as_deref(),
                Some(default),
                "CLEAR {field}: drawing_title_fields on layout {}",
                layout.0
            );
            let title_field = DrawingTitleField::from_token(token).expect("title token");
            assert_eq!(
                anchor_text(&app, *layout, title_field).as_deref(),
                Some(default),
                "CLEAR {field}: raw title TEXT on layout {}",
                layout.0
            );
        }
        assert_only_title_field_changed(&before_titles, &all_title_values(&app), token, default);
    }
    assert_eq!(
        drawing(&app).project_info(),
        None,
        "clearing the last field drops the table"
    );
}

#[test]
fn legacy_sheet_missing_anchors_is_skipped_without_backfill() {
    let legacy = LayoutId(1);
    let mut builder = base_builder(None);
    builder
        .insert_layout(Layout {
            id: legacy,
            name: "Legacy".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    // The older 5-field title block (Title/Sheet/Scale/Project/Author); the
    // newer ProjectNumber/Client/IssueDate anchors never existed on it.
    for (offset, (field, text)) in [
        (DrawingTitleField::Title, "OLD title"),
        (DrawingTitleField::Sheet, "OLD sheet"),
        (DrawingTitleField::Scale, "OLD scale"),
        (DrawingTitleField::Project, "OLD PROJECT"),
        (DrawingTitleField::Author, "OLD AUTHOR"),
    ]
    .into_iter()
    .enumerate()
    {
        builder
            .insert_entity(crate::drawing_title::text_entity(
                EntityId(100 + offset as u128),
                legacy,
                field,
                297.0,
                text.into(),
                100 + offset as i64,
            ))
            .unwrap();
    }
    // A non-anchor paper text must stay untouched.
    builder
        .insert_entity(crate::drawing_title::paper_text(
            EntityId(200),
            legacy,
            p3(50.0, 50.0, 0.0),
            "MISC NOTE".into(),
            4.0,
            200,
        ))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING");
    let sheets = layout_ids(&app);
    assert_eq!(sheets, vec![legacy, LayoutId(2)]);
    let modern = sheets[1];
    assert_eq!(
        crate::drawing_title_fields(drawing(&app), legacy)
            .iter()
            .map(|value| value.field.as_str())
            .collect::<Vec<_>>(),
        vec!["title", "sheet", "scale", "project", "author"],
        "the legacy sheet keeps its five fields"
    );
    let entities_before = entity_count(&app);

    // `name` maps to Project, which the legacy sheet does have: both sheets sync.
    run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        set_payload("name", "Tower"),
    )
    .expect("SET name");
    assert_eq!(
        anchor_text(&app, legacy, DrawingTitleField::Project).as_deref(),
        Some("Tower")
    );
    assert_eq!(
        anchor_text(&app, legacy, DrawingTitleField::Author).as_deref(),
        Some("OLD AUTHOR"),
        "the sibling Author row is untouched"
    );
    assert_eq!(
        anchor_text(&app, modern, DrawingTitleField::Project).as_deref(),
        Some("Tower")
    );

    // `number`/`client`/`issue_date` have no anchor on the legacy sheet: only
    // the modern sheet syncs and the legacy sheet is never backfilled.
    for (field, value, token) in [
        ("number", "PN-7", "project_number"),
        ("client", "Acme", "client"),
        ("issue_date", "2026-12-30", "issue_date"),
    ] {
        let before_undo = undo_depth(&app);
        run(
            &mut app,
            &mut session,
            CommandId::ProjectInfo,
            set_payload(field, value),
        )
        .unwrap_or_else(|error| panic!("SET {field}: {error}"));
        assert_eq!(
            undo_depth(&app),
            before_undo + 1,
            "SET {field}: the modern sheet still gets one title sync step"
        );
        assert_eq!(
            field_value(&app, modern, token).as_deref(),
            Some(value),
            "SET {field}: modern sheet"
        );
        assert_eq!(
            crate::drawing_title_fields(drawing(&app), legacy)
                .iter()
                .map(|value| value.field.as_str())
                .collect::<Vec<_>>(),
            vec!["title", "sheet", "scale", "project", "author"],
            "SET {field}: the legacy sheet gains no field"
        );
    }
    assert_eq!(
        paper_text_at(&app, legacy, 50.0, 50.0).as_deref(),
        Some("MISC NOTE"),
        "non-anchor text on the legacy sheet is untouched"
    );
    assert_eq!(
        entity_count(&app),
        entities_before,
        "no text row was added anywhere"
    );
    assert_eq!(
        anchor_text(&app, legacy, DrawingTitleField::Project).as_deref(),
        Some("Tower")
    );
    assert_eq!(
        anchor_text(&app, legacy, DrawingTitleField::Author).as_deref(),
        Some("OLD AUTHOR")
    );
    assert_eq!(
        field_value(&app, legacy, "project").as_deref(),
        Some("Tower")
    );

    // CLEAR resets only the modern sheet; the legacy sheet's existing Project
    // anchor is reset too, while its missing newer anchors stay absent.
    run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        clear_payload("number"),
    )
    .expect("CLEAR number");
    assert_eq!(
        field_value(&app, modern, "project_number").as_deref(),
        Some("PROJECT NO.")
    );
    assert_eq!(
        crate::drawing_title_fields(drawing(&app), legacy).len(),
        5,
        "CLEAR never backfills an anchor the legacy sheet lacks"
    );
    run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        clear_payload("name"),
    )
    .expect("CLEAR name");
    assert_eq!(
        anchor_text(&app, legacy, DrawingTitleField::Project).as_deref(),
        Some("PROJECT")
    );
    assert_eq!(
        field_value(&app, modern, "project").as_deref(),
        Some("PROJECT")
    );
    assert_eq!(
        entity_count(&app),
        entities_before,
        "no entity was created or deleted across the sync"
    );
}

#[test]
fn no_sheet_project_info_keeps_one_revision_and_no_undo_step() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);

    let set = run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        set_payload("name", "Tower"),
    )
    .expect("SET without sheets");
    assert_eq!(set.diagnostics[0].code, "projectinfo.updated");
    assert_eq!(
        drawing(&app).revision(),
        Revision(1),
        "only the project-information table write"
    );
    assert_eq!(
        undo_depth(&app),
        0,
        "no empty entity transaction is recorded"
    );
    assert_eq!(
        drawing(&app).project_info().and_then(|info| info.name),
        Some("Tower".into())
    );

    let cleared = run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        clear_payload("name"),
    )
    .expect("CLEAR without sheets");
    assert_eq!(cleared.diagnostics[0].code, "projectinfo.cleared");
    assert_eq!(drawing(&app).revision(), Revision(2));
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(drawing(&app).project_info(), None);
}

/// A sheet that has no matching anchor for the field at all: the table write
/// runs alone (one revision) and no empty entity transaction/undo step is
/// recorded; the legacy three-field sheet is never backfilled.
#[test]
fn sheet_without_the_anchor_skips_the_title_sync_without_an_empty_transaction() {
    let layout = LayoutId(1);
    let mut builder = base_builder(None);
    builder
        .insert_layout(Layout {
            id: layout,
            name: "Legacy".into(),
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
    let before_titles = all_title_values(&app);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    for (field, value) in [("name", "Tower"), ("number", "A-1")] {
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::ProjectInfo,
            set_payload(field, value),
        )
        .unwrap_or_else(|error| panic!("SET {field}: {error}"));
        assert_eq!(outcome.diagnostics[0].code, "projectinfo.updated");
        assert!(
            !outcome.diagnostics[0].message.contains("synced"),
            "{:?}",
            outcome.diagnostics[0].message
        );
    }
    assert_eq!(
        drawing(&app).revision().0,
        before_revision.0 + 2,
        "two table writes, no entity transaction"
    );
    assert_eq!(undo_depth(&app), 0, "no empty undo step");
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(
        all_title_values(&app),
        before_titles,
        "the legacy three-field sheet is never backfilled"
    );
    assert_eq!(project_value(&app, "name").as_deref(), Some("Tower"));
    assert_eq!(project_value(&app, "number").as_deref(), Some("A-1"));

    let before_revision = drawing(&app).revision();
    run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        clear_payload("name"),
    )
    .expect("CLEAR name");
    assert_eq!(
        drawing(&app).revision().0,
        before_revision.0 + 1,
        "CLEAR likewise keeps the table-only revision"
    );
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(all_title_values(&app), before_titles);
}

#[test]
fn address_and_status_only_touch_the_project_info_table() {
    let (mut app, mut session) = app_with_two_sheets();
    let before_titles = all_title_values(&app);
    let before_undo = undo_depth(&app);
    let before_revision = drawing(&app).revision();

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        set_payload("address", "1 Main St"),
    )
    .expect("SET address");
    assert_eq!(outcome.diagnostics[0].code, "projectinfo.updated");
    assert_eq!(
        drawing(&app).revision().0,
        before_revision.0 + 1,
        "address has no title field: only the table revision"
    );
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(
        all_title_values(&app),
        before_titles,
        "address leaves every title field untouched"
    );

    let before_revision = drawing(&app).revision();
    run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        set_payload("status", "Design"),
    )
    .expect("SET status");
    assert_eq!(drawing(&app).revision().0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(
        all_title_values(&app),
        before_titles,
        "status leaves every title field untouched"
    );
    let info = drawing(&app).project_info().expect("project info");
    assert_eq!(info.address.as_deref(), Some("1 Main St"));
    assert_eq!(info.status.as_deref(), Some("Design"));

    // CLEAR address/status likewise only touches the table.
    let before_revision = drawing(&app).revision();
    run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        clear_payload("address"),
    )
    .expect("CLEAR address");
    assert_eq!(drawing(&app).revision().0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(all_title_values(&app), before_titles);
}

#[test]
fn project_info_title_sync_round_trips_through_snapshot_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let builder = base_builder(None);
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::MakeDrawing,
                CommandPayload::None,
            ),
        )
        .expect("MAKEDRAWING");
    let cases = [
        ("name", "Pump Station 2", "project"),
        ("number", "PS-2026-001", "project_number"),
        ("client", "Acme Engineering", "client"),
        ("issue_date", "2026-12-30", "issue_date"),
        ("author", "Jane Q. Public", "author"),
    ];
    for (field, value, _) in cases {
        host.application
            .execute(
                &mut host.session,
                host_command(
                    document,
                    host.viewport_id,
                    CommandId::ProjectInfo,
                    set_payload(field, value),
                ),
            )
            .unwrap_or_else(|error| panic!("PROJECTINFO SET {field}: {error}"));
    }

    let snapshot = host.snapshot_document().expect("snapshot");
    assert!(snapshot.has_project_info());
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("projectsync.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    let info = db.project_info().expect("persisted project information");
    assert_eq!(info.name.as_deref(), Some("Pump Station 2"));
    assert_eq!(info.number.as_deref(), Some("PS-2026-001"));
    assert_eq!(info.client.as_deref(), Some("Acme Engineering"));
    assert_eq!(info.issue_date.as_deref(), Some("2026-12-30"));
    assert_eq!(info.author.as_deref(), Some("Jane Q. Public"));

    let layout = db
        .layouts()
        .map(|layout| layout.id)
        .next()
        .expect("sheet layout");
    let fields: Vec<(String, String)> = crate::drawing_title_fields(db, layout)
        .into_iter()
        .map(|value| (value.field, value.value))
        .collect();
    let lookup = |token: &str| {
        fields
            .iter()
            .find(|(field, _)| field == token)
            .map(|(_, value)| value.clone())
    };
    for (field, value, token) in cases {
        assert_eq!(
            lookup(token).as_deref(),
            Some(value),
            "reopened drawing_title_fields {field}"
        );
        let title_field = DrawingTitleField::from_token(token).expect("title token");
        let anchor = title_field.anchor_on(297.0);
        let raw = db
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(layout))
            .find_map(|entity| match &entity.geometry {
                SemanticGeometry::Text { position, text, .. }
                    if (position.x - anchor.x).abs() <= 1e-6
                        && (position.y - anchor.y).abs() <= 1e-6 =>
                {
                    Some(text.clone())
                }
                _ => None,
            })
            .expect("title TEXT row");
        assert_eq!(raw, value, "reopened raw title TEXT for {token}");
    }
}

fn host_command(
    document: DocumentId,
    viewport: ViewportId,
    id: CommandId,
    payload: CommandPayload,
) -> Command {
    Command {
        schema_version: 1,
        id,
        document,
        viewport,
        payload,
    }
}
