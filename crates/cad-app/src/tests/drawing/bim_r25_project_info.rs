//! Round-25 BIM project information: `PROJECTINFO LIST|SET|CLEAR`
//! (`tables/project-info.json`, `.ymodel` minor 114).
//!
//! The contracts cover the absent initial state, SET create/update/no-op, the
//! case-insensitive field tokens, trimmed values with spaces and the 256-char
//! boundary, CLEAR removing fields and dropping the empty table, LIST (and
//! bare `PROJECTINFO`) read-only reports, the strict refusals that leave
//! document/revision/undo untouched, and the save/reopen round trip. The
//! lower-minor archive gate lives at the store layer
//! (`crates/cad-store-zip/tests/project_info_minor.rs`).
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, declares `mod project_info;` in `app_arch.rs`, adds
//! `CommandId::ProjectInfo`,
//! `ArchCommand::ProjectInfo(ProjectInfoInput { action, field, value })`, the
//! crate-root re-export of `ProjectInfoInput`, the command table/dispatch entry
//! calling `Application::project_info`, and the
//! `PROJECTINFO LIST|SET <field> <value...>|CLEAR <field>` text parser.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{drawing, entity_count, execute, undo_depth};
use super::*;
use crate::command_payload::{KeynoteInput, ProjectInfoInput};
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{DrawingDatabase, DrawingDatabaseBuilder, Layer, ProjectInfo};
use std::sync::Arc;

/// A document with only layer `0` and no entities (default active layer `0`).
fn app_plain() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn payload(action: &str, field: Option<&str>, value: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ProjectInfo(ProjectInfoInput {
        action: action.to_string(),
        field: field.map(str::to_string),
        value: value.map(str::to_string),
    }))
}

fn set_payload(field: &str, value: &str) -> CommandPayload {
    payload("SET", Some(field), Some(value))
}

fn clear_payload(field: &str) -> CommandPayload {
    payload("CLEAR", Some(field), None)
}

fn list_payload() -> CommandPayload {
    payload("LIST", None, None)
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::ProjectInfo, request)
}

/// `(undo_depth, redo_depth)`.
fn depths(app: &Application) -> (usize, usize) {
    app.history
        .get(&DocumentId(1))
        .map(|history| (history.undo_depth(), history.redo_depth()))
        .unwrap_or((0, 0))
}

/// Revision, project information, entity count and undo depth.
fn state(app: &Application) -> (Revision, Option<ProjectInfo>, usize, usize) {
    let drawing = drawing(app);
    (
        drawing.revision(),
        drawing.project_info(),
        drawing.entities().count(),
        undo_depth(app),
    )
}

fn refuse(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
    marker: &str,
) {
    let before = state(app);
    let error = run(app, session, request).expect_err("PROJECTINFO must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(
        state(app),
        before,
        "refusal writes no revision/table/entity/undo"
    );
}

#[test]
fn project_info_starts_absent() {
    let (app, _session) = app_plain();
    assert_eq!(drawing(&app).project_info(), None);
    assert_eq!(drawing(&app).revision(), Revision(0));
    assert_eq!(depths(&app), (0, 0));
}

#[test]
fn project_info_set_creates_updates_and_noops() {
    let (mut app, mut session) = app_plain();

    let first = run(&mut app, &mut session, set_payload("name", "Tower")).expect("SET name");
    assert_eq!(first.diagnostics[0].code, "projectinfo.updated");
    assert!(first.diagnostics[0].message.contains("set name"));
    assert!(first.diagnostics[0].message.contains("Tower"));
    assert_eq!(drawing(&app).revision(), Revision(1));
    assert_eq!(depths(&app), (0, 0), "table writes record no undo step");
    let info = drawing(&app).project_info().expect("project info table");
    assert_eq!(info.name.as_deref(), Some("Tower"));
    assert_eq!(info.field_count(), 1);

    // A second field creates/updates the same record in one more revision.
    let second =
        run(&mut app, &mut session, set_payload("client", "Acme Corp")).expect("SET client");
    assert_eq!(second.diagnostics[0].code, "projectinfo.updated");
    assert_eq!(drawing(&app).revision(), Revision(2));
    let info = drawing(&app).project_info().expect("project info table");
    assert_eq!(info.client.as_deref(), Some("Acme Corp"));
    assert_eq!(info.name.as_deref(), Some("Tower"));
    assert_eq!(info.field_count(), 2);

    // Setting the already-stored value is a no-op: no revision is raised.
    let noop = run(&mut app, &mut session, set_payload("name", "Tower")).expect("no-op SET");
    assert_eq!(noop.diagnostics[0].code, "projectinfo.updated");
    assert!(
        noop.diagnostics[0].message.contains("nothing was written"),
        "{:?}",
        noop.diagnostics[0].message
    );
    assert_eq!(drawing(&app).revision(), Revision(2));
    assert_eq!(state(&app).1, Some(info));

    // A changed value updates the field in place, still one revision.
    let update = run(&mut app, &mut session, set_payload("name", "Tower Two")).expect("update");
    assert_eq!(update.diagnostics[0].code, "projectinfo.updated");
    assert!(update.diagnostics[0].message.contains("Tower Two"));
    assert_eq!(drawing(&app).revision(), Revision(3));
    let info = drawing(&app).project_info().expect("project info table");
    assert_eq!(info.name.as_deref(), Some("Tower Two"));
    assert_eq!(info.client.as_deref(), Some("Acme Corp"));
    assert_eq!(depths(&app), (0, 0));
    assert_eq!(entity_count(&app), 0);
}

#[test]
fn project_info_fields_are_case_insensitive_and_values_are_trimmed() {
    let (mut app, mut session) = app_plain();
    let outcome = run(
        &mut app,
        &mut session,
        set_payload("ISSUE_DATE", "  2026-12-30  "),
    )
    .expect("SET ISSUE_DATE");
    assert!(outcome.diagnostics[0].message.contains("issue_date"));
    let info = drawing(&app).project_info().expect("project info");
    assert_eq!(info.issue_date.as_deref(), Some("2026-12-30"));

    let outcome =
        run(&mut app, &mut session, set_payload("Author", "Jane Doe")).expect("SET Author");
    assert!(outcome.diagnostics[0].message.contains("author"));
    let info = drawing(&app).project_info().expect("project info");
    assert_eq!(info.author.as_deref(), Some("Jane Doe"));
    assert_eq!(info.issue_date.as_deref(), Some("2026-12-30"));

    // 256 characters after trimming is the inclusive boundary.
    let max = "v".repeat(256);
    let padded = format!("  {max}  ");
    let outcome =
        run(&mut app, &mut session, set_payload("address", &padded)).expect("SET 256 characters");
    assert_eq!(outcome.diagnostics[0].code, "projectinfo.updated");
    let info = drawing(&app).project_info().expect("project info");
    assert_eq!(info.address.as_deref(), Some(max.as_str()));
    assert_eq!(
        info.address.as_ref().map(|value| value.chars().count()),
        Some(256)
    );
    assert_eq!(depths(&app), (0, 0));
}

#[test]
fn project_info_clear_removes_fields_and_drops_the_table() {
    let (mut app, mut session) = app_plain();
    run(&mut app, &mut session, set_payload("name", "Tower")).unwrap();
    run(&mut app, &mut session, set_payload("status", "Design")).unwrap();
    assert_eq!(drawing(&app).revision(), Revision(2));

    let cleared = run(&mut app, &mut session, clear_payload("status")).expect("CLEAR status");
    assert_eq!(cleared.diagnostics[0].code, "projectinfo.cleared");
    assert!(cleared.diagnostics[0].message.contains("cleared status"));
    assert!(cleared.diagnostics[0].message.contains("1 field(s) remain"));
    assert_eq!(drawing(&app).revision(), Revision(3));
    let info = drawing(&app).project_info().expect("project info");
    assert_eq!(info.status, None);
    assert_eq!(info.name.as_deref(), Some("Tower"));

    // Clearing an already-unset field is a no-op with no revision.
    let noop = run(&mut app, &mut session, clear_payload("status")).expect("no-op CLEAR");
    assert_eq!(noop.diagnostics[0].code, "projectinfo.cleared");
    assert!(
        noop.diagnostics[0].message.contains("nothing was written"),
        "{:?}",
        noop.diagnostics[0].message
    );
    assert_eq!(drawing(&app).revision(), Revision(3));

    // Clearing the last field drops the table slot completely.
    let cleared = run(&mut app, &mut session, clear_payload("name")).expect("CLEAR last field");
    assert_eq!(cleared.diagnostics[0].code, "projectinfo.cleared");
    assert!(cleared.diagnostics[0].message.contains("0 field(s) remain"));
    assert_eq!(drawing(&app).revision(), Revision(4));
    assert_eq!(drawing(&app).project_info(), None);

    // Clearing a field of an absent table is a no-op.
    let noop = run(&mut app, &mut session, clear_payload("author")).expect("CLEAR absent");
    assert_eq!(noop.diagnostics[0].code, "projectinfo.cleared");
    assert!(noop.diagnostics[0].message.contains("nothing was written"));
    assert_eq!(drawing(&app).revision(), Revision(4));
    assert_eq!(depths(&app), (0, 0));
}

#[test]
fn project_info_list_is_read_only_reports_fields_in_fixed_order() {
    let (mut app, mut session) = app_plain();
    let empty = run(&mut app, &mut session, list_payload()).expect("LIST empty");
    assert_eq!(empty.diagnostics[0].code, "projectinfo.listed");
    assert!(
        empty.diagnostics[0]
            .message
            .contains("no project information"),
        "{:?}",
        empty.diagnostics[0].message
    );
    assert_eq!(drawing(&app).revision(), Revision(0));

    run(
        &mut app,
        &mut session,
        set_payload("status", "Construction"),
    )
    .unwrap();
    run(&mut app, &mut session, set_payload("name", "Tower")).unwrap();
    run(
        &mut app,
        &mut session,
        set_payload("issue_date", "2026-12-30"),
    )
    .unwrap();
    let revision = drawing(&app).revision();
    let listed = run(&mut app, &mut session, list_payload()).expect("LIST");
    assert_eq!(listed.diagnostics[0].code, "projectinfo.listed");
    let message = &listed.diagnostics[0].message;
    assert!(message.contains("3 field(s)"), "{message}");
    let name_at = message.find("name = Tower").expect("name row");
    let status_at = message.find("status = Construction").expect("status row");
    let date_at = message.find("issue_date = 2026-12-30").expect("date row");
    assert!(
        name_at < status_at && status_at < date_at,
        "fixed field order: {message}"
    );
    assert_eq!(drawing(&app).revision(), revision, "LIST is read-only");

    // The bare command (empty action) is the same read-only listing.
    let bare = run(&mut app, &mut session, payload("", None, None)).expect("bare LIST");
    assert_eq!(bare.diagnostics[0].code, "projectinfo.listed");
    assert_eq!(drawing(&app).revision(), revision);
    assert_eq!(depths(&app), (0, 0));
}

#[test]
fn project_info_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app_plain();
    run(&mut app, &mut session, set_payload("name", "Tower")).unwrap();
    let long_value = "V".repeat(257);
    let cases = [
        (CommandPayload::None, "projectinfo.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Keynote(KeynoteInput {
                x: 0.0,
                y: 0.0,
                key: "A1".into(),
            })),
            "projectinfo.payload",
        ),
        (payload("SET", None, Some("Tower")), "projectinfo.payload"),
        (payload("SET", Some("name"), None), "projectinfo.payload"),
        (
            payload("CLEAR", Some("name"), Some("Tower")),
            "projectinfo.payload",
        ),
        (payload("CLEAR", None, None), "projectinfo.payload"),
        (payload("LIST", Some("name"), None), "projectinfo.payload"),
        (payload("LIST", None, Some("Tower")), "projectinfo.payload"),
        (payload("", Some("name"), None), "projectinfo.payload"),
        (set_payload("title", "Tower"), "projectinfo.field"),
        (set_payload("", "Tower"), "projectinfo.field"),
        (set_payload("   ", "Tower"), "projectinfo.field"),
        (set_payload("name extra", "Tower"), "projectinfo.field"),
        (set_payload("na\u{7f}me", "Tower"), "projectinfo.field"),
        (clear_payload("title"), "projectinfo.field"),
        (set_payload("name", ""), "projectinfo.value"),
        (set_payload("name", "   "), "projectinfo.value"),
        (set_payload("name", &long_value), "projectinfo.value"),
        (
            set_payload("address", "1 Main St\nOther"),
            "projectinfo.value",
        ),
        (
            set_payload("address", "1 Main\u{0007}St"),
            "projectinfo.value",
        ),
        (
            set_payload("address", "1 Main\u{0085}St"),
            "projectinfo.value",
        ),
        (
            set_payload("author", "Jane\u{007f}Doe"),
            "projectinfo.value",
        ),
        (
            CommandPayload::Architecture(ArchCommand::ProjectInfo(ProjectInfoInput {
                action: "RENAME".into(),
                field: Some("name".into()),
                value: Some("Tower".into()),
            })),
            "projectinfo.action",
        ),
    ];
    for (request, marker) in cases {
        refuse(&mut app, &mut session, request, marker);
    }
    // The existing table is unchanged after every refusal.
    let info = drawing(&app).project_info().expect("project info table");
    assert_eq!(info.name.as_deref(), Some("Tower"));
    assert_eq!(info.field_count(), 1);
    assert_eq!(entity_count(&app), 0);
}

#[test]
fn project_info_round_trips_through_snapshot_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    for (field, value) in [
        ("name", "Tower"),
        ("number", "A-100"),
        ("client", "Acme"),
        ("address", "1 Main St"),
        ("status", "Construction"),
        ("issue_date", "2026-12-30"),
        ("author", "Jane Doe"),
    ] {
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
            .expect("PROJECTINFO SET");
    }

    let snapshot = host.snapshot_document().expect("snapshot");
    assert!(snapshot.has_project_info());
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("projectinfo.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    let info = db.project_info().expect("persisted project information");
    assert_eq!(info.name.as_deref(), Some("Tower"));
    assert_eq!(info.number.as_deref(), Some("A-100"));
    assert_eq!(info.client.as_deref(), Some("Acme"));
    assert_eq!(info.address.as_deref(), Some("1 Main St"));
    assert_eq!(info.status.as_deref(), Some("Construction"));
    assert_eq!(info.issue_date.as_deref(), Some("2026-12-30"));
    assert_eq!(info.author.as_deref(), Some("Jane Doe"));
    assert_eq!(info.field_count(), 7);

    // The reopened record still drives LIST and CLEAR.
    let listed = reopened
        .application
        .execute(
            &mut reopened.session,
            host_command(
                reopened_document,
                reopened.viewport_id,
                CommandId::ProjectInfo,
                list_payload(),
            ),
        )
        .expect("LIST after reopen");
    assert_eq!(listed.diagnostics[0].code, "projectinfo.listed");
    assert!(listed.diagnostics[0].message.contains("name = Tower"));
    assert!(listed.diagnostics[0]
        .message
        .contains("issue_date = 2026-12-30"));
    reopened
        .application
        .execute(
            &mut reopened.session,
            host_command(
                reopened_document,
                reopened.viewport_id,
                CommandId::ProjectInfo,
                clear_payload("author"),
            ),
        )
        .expect("CLEAR after reopen");
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    assert_eq!(
        db.project_info().and_then(|info| info.author),
        None,
        "the cleared field is not restored from the stale snapshot"
    );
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
