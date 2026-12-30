//! `SCHEDULEREFRESH <name...>`: rebuild one static `SCHEDULE` table from the
//! current BIM category counts.
//!
//! Looks up one `schedule` BIM element by exact name then exact `Identity Data`
//! / `Title` (lowest entity id wins ties; the diagnostic notes candidates),
//! reads the old origin/title/name and `Schedule Data` entity record, recounts
//! current BIM categories excluding the target's own identity, and swaps the old
//! rows and BIM identity for a freshly built table at the same origin with the
//! same title and auto name in one revision/undo step (identical counts still
//! rebuild). Refusals (`schedulerefresh.payload`, `.name`, `.not_found`,
//! `.legacy`, `.table`, `schedule.empty`) write nothing. Covered: layout/pset
//! checks, undo/redo, title matching with duplicates and name-over-title
//! precedence, identical-count rebuilds, added/removed elements, every refusal,
//! and a snapshot save/reopen round trip (no `draw_order` assertion).
//!
//! Wiring: declare this test module from `tests/drawing/mod.rs`, declare
//! `mod schedule_refresh;` in `app_arch.rs`, add `CommandId::ScheduleRefresh`,
//! `ArchCommand::ScheduleRefresh(ScheduleRefreshInput { name })`, the crate-root
//! re-export, the command table/dispatch entry calling
//! `Application::schedule_refresh`, and the `SCHEDULEREFRESH <name...>` parser
//! (trimmed rest of line, may contain spaces).

#![allow(unused_imports, unused_macros)]
use super::bim_r2_legend::{bim_element, Harness};
use super::*;
use crate::command_payload::{ScheduleInput, ScheduleRefreshInput};
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{BimElement, BimValue, DatabaseId, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use std::sync::Arc;

fn schedule(x: f64, y: f64, title: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Schedule(ScheduleInput {
        x,
        y,
        title: title.map(str::to_string),
    }))
}

fn refresh(name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ScheduleRefresh(ScheduleRefreshInput {
        name: name.to_string(),
    }))
}

fn line_entity(id: u128) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        id as i64,
    )
}

fn assert_point(actual: Point3, expected: Point3) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

fn ids_of(outcome: &CommandOutcome) -> Vec<EntityId> {
    outcome.objects.iter().map(|id| EntityId(id.0)).collect()
}

fn text_rows(h: &Harness, ids: &[EntityId]) -> Vec<(String, Point3, f64)> {
    ids.iter()
        .filter_map(
            |id| match &h.drawing().entity(*id).expect("schedule row").geometry {
                SemanticGeometry::Text {
                    text,
                    position,
                    height,
                    ..
                } => Some((text.clone(), *position, *height)),
                _ => None,
            },
        )
        .collect()
}

fn line_rows(h: &Harness, ids: &[EntityId]) -> Vec<(Point3, Point3)> {
    ids.iter()
        .filter_map(
            |id| match &h.drawing().entity(*id).expect("schedule row").geometry {
                SemanticGeometry::Line { start, end } => Some((*start, *end)),
                _ => None,
            },
        )
        .collect()
}

fn count_kinds(h: &Harness, ids: &[EntityId]) -> (usize, usize) {
    let mut texts = 0usize;
    let mut lines = 0usize;
    for id in ids {
        match &h.drawing().entity(*id).expect("schedule row").geometry {
            SemanticGeometry::Text { .. } => texts += 1,
            SemanticGeometry::Line { .. } => lines += 1,
            other => panic!("unexpected schedule row {other:?}"),
        }
    }
    (texts, lines)
}

fn text_values(h: &Harness, ids: &[EntityId]) -> Vec<String> {
    text_rows(h, ids)
        .into_iter()
        .map(|(text, _, _)| text)
        .collect()
}

/// Every table entity id recorded in `Schedule Data` (all chunks), in order.
fn recorded_ids(element: &BimElement) -> Vec<EntityId> {
    let count = match element.pset_value("Schedule Data", "EntityCount") {
        Some(BimValue::Integer(count)) => *count as usize,
        other => panic!("Schedule Data.EntityCount: {other:?}"),
    };
    let mut ids = Vec::new();
    let mut index = 1usize;
    loop {
        let name = if index == 1 {
            "Entities".to_string()
        } else {
            format!("Entities {index}")
        };
        let Some(text) = element.pset_text("Schedule Data", &name) else {
            break;
        };
        for part in text.split(',') {
            ids.push(EntityId(part.parse::<u128>().expect("decimal entity id")));
        }
        index += 1;
    }
    assert_eq!(ids.len(), count, "EntityCount matches the recorded ids");
    ids
}

fn entities_of(h: &Harness) -> Vec<DbEntity> {
    h.drawing().entities().cloned().collect()
}

fn bims_of(h: &Harness) -> Vec<(u128, BimElement)> {
    h.drawing()
        .bim_elements()
        .iter()
        .map(|(id, element)| (id.0, element.clone()))
        .collect()
}

fn base_harness(wall_id: u128) -> Harness {
    Harness::with(
        vec![line_entity(wall_id)],
        vec![(wall_id, bim_element(Some("wall"), None, None))],
    )
}

fn set_schedule_property(element: &mut BimElement, property: &str, value: BimValue) {
    let set = element
        .psets
        .iter_mut()
        .find(|set| set.name == "Schedule Data")
        .expect("Schedule Data pset");
    let property = set
        .properties
        .iter_mut()
        .find(|candidate| candidate.name == property)
        .expect("Schedule Data property");
    property.value = value;
}

/// Create one schedule in a wall-only document, then mutate its schedule BIM
/// element before rebuilding the harness (for legacy/malformed fixtures).
fn schedule_fixture_with(wall_id: u128, mutate: impl FnOnce(&mut BimElement)) -> Harness {
    let mut h = base_harness(wall_id);
    h.run(CommandId::Schedule, schedule(0.0, 0.0, Some("Fixture")))
        .expect("SCHEDULE");
    let entities = entities_of(&h);
    let mut bims = bims_of(&h);
    for (_, element) in &mut bims {
        if element.category.as_deref() == Some("schedule") {
            mutate(element);
        }
    }
    Harness::with(entities, bims)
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

fn host_run(
    host: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    let command = host_command(host.document_id, host.viewport_id, id, payload);
    host.application.execute(&mut host.session, command)
}

#[test]
fn schedulerefresh_rebuilds_in_place_preserves_name_and_undoes_in_one_step() {
    let mut h = Harness::with(
        vec![line_entity(101), line_entity(102), line_entity(103)],
        vec![
            (101, bim_element(Some("Wall"), Some("Wall A"), None)),
            (102, bim_element(Some("wall"), Some("Wall B"), None)),
            (103, bim_element(Some("Door"), Some("Door A"), None)),
        ],
    );
    let created = h
        .run(
            CommandId::Schedule,
            schedule(20.0, 10.0, Some("Room Summary")),
        )
        .expect("SCHEDULE");
    let old_ids = ids_of(&created);
    // door(1) + wall(2) => 9 + 3*2 = 15 rows.
    assert_eq!(old_ids.len(), 15);
    let old_texts = text_rows(&h, &old_ids);
    let old_lines = line_rows(&h, &old_ids);
    let old_element = h
        .drawing()
        .bim_element(old_ids[0])
        .cloned()
        .expect("old identity");
    assert_eq!(old_element.name.as_deref(), Some("Schedule 1"));
    assert_eq!(recorded_ids(&old_element), old_ids);

    // Add one new category (`level`) after the table was created.
    h.run(
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 3.0,
            name: Some("L1".into()),
        })),
    )
    .expect("LEVEL");
    let rows_before = h.drawing().entities().count();
    let bims_before = h.drawing().bim_elements().len();
    let revision_before = revision(&h.app);
    let undo_before = h.undo_depth();

    let outcome = h
        .run(CommandId::ScheduleRefresh, refresh("Schedule 1"))
        .expect("SCHEDULEREFRESH");
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 1));
    assert_eq!(h.undo_depth(), undo_before + 1);
    assert_eq!(bims_before, 5);
    // Old 15 rows replaced by door(1) + level(1) + wall(2) => 18 rows.
    assert_eq!(outcome.objects.len(), 18);
    assert_eq!(h.drawing().entities().count(), rows_before - 15 + 18);
    assert_eq!(h.drawing().bim_elements().len(), bims_before);
    let new_ids = ids_of(&outcome);
    assert_ne!(new_ids, old_ids);
    assert_eq!(count_kinds(&h, &new_ids), (9, 9));

    // Every old row and its BIM identity are gone; only the first new row has
    // the BIM identity, still named `Schedule 1`.
    for id in &old_ids {
        assert!(h.drawing().entity(*id).is_none(), "old row {id:?} removed");
        assert!(h.drawing().bim_element(*id).is_none());
    }
    for id in &new_ids {
        let entity = h.drawing().entity(*id).expect("new row");
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Model);
    }
    let schedule_elements: Vec<(&EntityId, &BimElement)> = h
        .drawing()
        .bim_elements()
        .iter()
        .filter(|(_, element)| element.category.as_deref() == Some("schedule"))
        .collect();
    assert_eq!(schedule_elements.len(), 1, "still exactly one schedule");
    assert_eq!(schedule_elements[0].0, &new_ids[0]);
    for other in &new_ids[1..] {
        assert!(h.drawing().bim_element(*other).is_none());
    }

    // Layout, title and origin are rebuilt exactly like SCHEDULE.
    let texts = text_rows(&h, &new_ids);
    let expected_texts = [
        ("Room Summary", p3(20.0, 9.2, 0.0), 0.8),
        ("Category", p3(20.0, 7.6, 0.0), 0.6),
        ("Count", p3(28.0, 7.6, 0.0), 0.6),
        ("door", p3(20.0, 6.4, 0.0), 0.6),
        ("1", p3(28.0, 6.4, 0.0), 0.6),
        ("level", p3(20.0, 5.2, 0.0), 0.6),
        ("1", p3(28.0, 5.2, 0.0), 0.6),
        ("wall", p3(20.0, 4.0, 0.0), 0.6),
        ("2", p3(28.0, 4.0, 0.0), 0.6),
    ];
    for (actual, (want_text, want_pos, want_height)) in texts.iter().zip(expected_texts) {
        assert_eq!(actual.0, want_text);
        assert_point(actual.1, want_pos);
        assert_close(actual.2, want_height);
    }
    let lines = line_rows(&h, &new_ids);
    assert_eq!(lines.len(), 9);
    for (index, y) in [10.0, 8.5, 7.3, 6.1, 4.9, 3.7].into_iter().enumerate() {
        assert_point(lines[index].0, p3(20.0, y, 0.0));
        assert_point(lines[index].1, p3(32.0, y, 0.0));
    }
    for (index, x) in [20.0, 28.0, 32.0].into_iter().enumerate() {
        assert_point(lines[6 + index].0, p3(x, 10.0, 0.0));
        assert_point(lines[6 + index].1, p3(x, 3.7, 0.0));
    }

    // BIM identity: preserved auto name, new title/origin/counts and entity
    // record.
    let element = h
        .drawing()
        .bim_element(new_ids[0])
        .expect("refreshed identity");
    assert_eq!(element.category.as_deref(), Some("schedule"));
    assert_eq!(element.name.as_deref(), Some("Schedule 1"));
    assert_eq!(
        element.pset_text("Identity Data", "Title"),
        Some("Room Summary")
    );
    assert_eq!(element.pset_real("Dimensions", "OriginX"), Some(20.0));
    assert_eq!(element.pset_real("Dimensions", "OriginY"), Some(10.0));
    assert_eq!(
        element.pset_value("Dimensions", "RowCount"),
        Some(&BimValue::Integer(5))
    );
    assert_eq!(
        element.pset_value("Dimensions", "CategoryCount"),
        Some(&BimValue::Integer(3))
    );
    assert_eq!(
        element.pset_value("Schedule Data", "EntityCount"),
        Some(&BimValue::Integer(18))
    );
    assert_eq!(recorded_ids(element), new_ids);

    // Diagnostic reports name, title, old/new counts, new ids and match tier.
    assert_eq!(outcome.diagnostics.len(), 1);
    let applied = &outcome.diagnostics[0];
    assert_eq!(applied.code, "schedulerefresh.applied");
    assert_eq!(applied.object, outcome.objects.first().copied());
    let message = &applied.message;
    assert!(message.contains("refreshed `Schedule 1` titled `Room Summary`"));
    assert!(message.contains("old entities 15 -> new entities 18"));
    assert!(message.contains("old categories 2 -> new categories 3"));
    let ids_text = new_ids
        .iter()
        .map(|id| id.0.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    assert!(message.contains(&format!("new entity ids [{ids_text}]")));
    assert!(message.contains("matched by name"));
    assert!(!message.contains("candidates matched"));

    // One undo restores every old row and the old BIM identity (name, psets
    // and entity record); the new rows and identity disappear.
    h.step(CommandId::Undo);
    assert_eq!(h.undo_depth(), undo_before);
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 2));
    assert_eq!(h.drawing().entities().count(), rows_before);
    assert_eq!(h.drawing().bim_elements().len(), bims_before);
    for id in &new_ids {
        assert!(h.drawing().entity(*id).is_none());
        assert!(h.drawing().bim_element(*id).is_none());
    }
    for id in &old_ids {
        assert!(h.drawing().entity(*id).is_some());
    }
    assert_eq!(text_rows(&h, &old_ids), old_texts);
    assert_eq!(line_rows(&h, &old_ids), old_lines);
    assert_eq!(h.drawing().bim_element(old_ids[0]), Some(&old_element));

    // Redo restores the new table.
    h.step(CommandId::Redo);
    assert_eq!(h.undo_depth(), undo_before + 1);
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 3));
    for id in &old_ids {
        assert!(h.drawing().entity(*id).is_none());
        assert!(h.drawing().bim_element(*id).is_none());
    }
    for id in &new_ids {
        assert!(h.drawing().entity(*id).is_some());
    }
    let redone = h
        .drawing()
        .bim_element(new_ids[0])
        .expect("redone identity");
    assert_eq!(redone.name.as_deref(), Some("Schedule 1"));
    assert_eq!(
        redone.pset_text("Identity Data", "Title"),
        Some("Room Summary")
    );
    assert_eq!(recorded_ids(redone), new_ids);
    assert_eq!(h.text(new_ids[0]).0, "Room Summary");
}

#[test]
fn schedulerefresh_matches_title_counts_other_schedules_and_breaks_ties_by_lowest_id() {
    let mut h = base_harness(201);
    let a = h
        .run(
            CommandId::Schedule,
            schedule(0.0, 0.0, Some("Shared Title")),
        )
        .expect("SCHEDULE A");
    let a_ids = ids_of(&a);
    assert_eq!(a_ids.len(), 12, "wall only => 1 category");
    let b = h
        .run(
            CommandId::Schedule,
            schedule(40.0, 0.0, Some("Shared Title")),
        )
        .expect("SCHEDULE B");
    let b_ids = ids_of(&b);
    // wall + schedule A => 2 categories.
    assert_eq!(b_ids.len(), 15);
    let c = h
        .run(CommandId::Schedule, schedule(80.0, 0.0, Some("Schedule 1")))
        .expect("SCHEDULE C");
    let c_ids = ids_of(&c);
    // wall + two schedule categories => 2 categories.
    assert_eq!(c_ids.len(), 15);
    for (id, name) in [
        (a_ids[0], "Schedule 1"),
        (b_ids[0], "Schedule 2"),
        (c_ids[0], "Schedule 3"),
    ] {
        assert_eq!(
            h.drawing().bim_element(id).unwrap().name.as_deref(),
            Some(name)
        );
    }
    let b_before = text_rows(&h, &b_ids);
    let c_before = text_rows(&h, &c_ids);

    // Two tables are titled `Shared Title`; the lowest entity id (A) wins and
    // the other two schedules are counted as the `schedule` category.
    let revision_before = revision(&h.app);
    let outcome = h
        .run(CommandId::ScheduleRefresh, refresh("Shared Title"))
        .expect("refresh by title");
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 1));
    let new_a_ids = ids_of(&outcome);
    assert_eq!(new_a_ids.len(), 15);
    for id in &a_ids {
        assert!(h.drawing().entity(*id).is_none());
        assert!(h.drawing().bim_element(*id).is_none());
    }
    assert_eq!(
        text_values(&h, &new_a_ids),
        vec![
            "Shared Title",
            "Category",
            "Count",
            "schedule",
            "2",
            "wall",
            "1"
        ]
    );
    let element = h
        .drawing()
        .bim_element(new_a_ids[0])
        .expect("refreshed A identity");
    assert_eq!(element.name.as_deref(), Some("Schedule 1"));
    assert_eq!(
        element.pset_text("Identity Data", "Title"),
        Some("Shared Title")
    );
    assert_eq!(
        element.pset_value("Dimensions", "CategoryCount"),
        Some(&BimValue::Integer(2))
    );
    assert_eq!(recorded_ids(element), new_a_ids);
    let applied = &outcome.diagnostics[0];
    assert_eq!(applied.code, "schedulerefresh.applied");
    let message = &applied.message;
    assert!(message.contains("matched by title"));
    assert!(message.contains(&format!(
        "2 candidates matched, selected lowest entity id {}",
        a_ids[0].0
    )));
    assert!(message.contains("old entities 12 -> new entities 15"));
    assert!(message.contains("old categories 1 -> new categories 2"));
    // B and C are untouched.
    for id in b_ids.iter().chain(c_ids.iter()) {
        assert!(h.drawing().entity(*id).is_some());
    }
    assert_eq!(text_rows(&h, &b_ids), b_before);
    assert_eq!(text_rows(&h, &c_ids), c_before);

    // `Schedule 1` matches A by name; C's Title `Schedule 1` is only in the
    // second tier, so the name match is unique and noted as such.
    let outcome = h
        .run(CommandId::ScheduleRefresh, refresh("Schedule 1"))
        .expect("refresh by name over title tier");
    let second_a_ids = ids_of(&outcome);
    assert_eq!(second_a_ids.len(), 15);
    for id in &new_a_ids {
        assert!(h.drawing().entity(*id).is_none());
        assert!(h.drawing().bim_element(*id).is_none());
    }
    for id in b_ids.iter().chain(c_ids.iter()) {
        assert!(h.drawing().entity(*id).is_some());
    }
    assert_eq!(text_rows(&h, &b_ids), b_before);
    assert_eq!(text_rows(&h, &c_ids), c_before);
    let element = h
        .drawing()
        .bim_element(second_a_ids[0])
        .expect("second refreshed A identity");
    assert_eq!(element.name.as_deref(), Some("Schedule 1"));
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("matched by name"));
    assert!(!message.contains("candidates matched"));
}

#[test]
fn schedulerefresh_rebuilds_even_when_counts_match_and_follows_added_and_removed_elements() {
    let mut h = Harness::with(
        vec![line_entity(301), line_entity(302)],
        vec![
            (301, bim_element(Some("wall"), None, None)),
            (302, bim_element(Some("door"), None, None)),
        ],
    );
    let created = h
        .run(CommandId::Schedule, schedule(10.0, 20.0, Some("Counts")))
        .expect("SCHEDULE");
    let old_ids = ids_of(&created);
    assert_eq!(old_ids.len(), 15, "door + wall => 2 categories");
    let old_texts = text_rows(&h, &old_ids);

    // No element changed and the refreshed counts equal the old counts, yet
    // the table is rebuilt with fresh ids.
    let revision_before = revision(&h.app);
    let undo_before = h.undo_depth();
    let outcome = h
        .run(CommandId::ScheduleRefresh, refresh("Schedule 1"))
        .expect("identical refresh");
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 1));
    assert_eq!(h.undo_depth(), undo_before + 1);
    let first_ids = ids_of(&outcome);
    assert_eq!(first_ids.len(), 15);
    assert!(first_ids.iter().all(|id| !old_ids.contains(id)));
    for id in &old_ids {
        assert!(h.drawing().entity(*id).is_none());
        assert!(h.drawing().bim_element(*id).is_none());
    }
    assert_eq!(text_rows(&h, &first_ids), old_texts);
    let element = h
        .drawing()
        .bim_element(first_ids[0])
        .expect("first refresh identity");
    assert_eq!(element.name.as_deref(), Some("Schedule 1"));
    assert_eq!(recorded_ids(element), first_ids);
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("old entities 15 -> new entities 15"));
    assert!(message.contains("old categories 2 -> new categories 2"));
    assert!(message.contains("matched by name"));

    // A later LEVEL adds the `level` category and two non-table entities.
    h.run(
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 1.0,
            name: Some("L1".into()),
        })),
    )
    .expect("LEVEL");
    let outcome = h
        .run(CommandId::ScheduleRefresh, refresh("Schedule 1"))
        .expect("refresh after LEVEL");
    let second_ids = ids_of(&outcome);
    assert_eq!(second_ids.len(), 18, "door + level + wall => 3 categories");
    for id in &first_ids {
        assert!(h.drawing().entity(*id).is_none());
        assert!(h.drawing().bim_element(*id).is_none());
    }
    assert_eq!(
        text_values(&h, &second_ids),
        vec!["Counts", "Category", "Count", "door", "1", "level", "1", "wall", "1"]
    );
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("old entities 15 -> new entities 18"));
    assert!(message.contains("old categories 2 -> new categories 3"));

    // Deleting the level removes a category and shrinks the refreshed table.
    h.run(
        CommandId::LevelEdit,
        CommandPayload::Architecture(ArchCommand::LevelEdit(LevelEditInput::Delete {
            name: "L1".into(),
        })),
    )
    .expect("LEVELEDIT DELETE");
    let outcome = h
        .run(CommandId::ScheduleRefresh, refresh("Schedule 1"))
        .expect("refresh after delete");
    let third_ids = ids_of(&outcome);
    assert_eq!(third_ids.len(), 15, "door + wall => 2 categories");
    for id in &second_ids {
        assert!(h.drawing().entity(*id).is_none());
        assert!(h.drawing().bim_element(*id).is_none());
    }
    assert_eq!(
        text_values(&h, &third_ids),
        vec!["Counts", "Category", "Count", "door", "1", "wall", "1"]
    );
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("old entities 18 -> new entities 15"));
    assert!(message.contains("old categories 3 -> new categories 2"));
    let element = h
        .drawing()
        .bim_element(third_ids[0])
        .expect("third refresh identity");
    assert_eq!(element.name.as_deref(), Some("Schedule 1"));
    assert_eq!(element.pset_text("Identity Data", "Title"), Some("Counts"));
    assert_eq!(element.pset_real("Dimensions", "OriginX"), Some(10.0));
    assert_eq!(element.pset_real("Dimensions", "OriginY"), Some(20.0));
    assert_eq!(recorded_ids(element), third_ids);
}

#[test]
fn schedulerefresh_refuses_invalid_names_and_payload_without_writing() {
    let mut h = base_harness(701);
    h.run(
        CommandId::Schedule,
        schedule(0.0, 0.0, Some("Room Summary")),
    )
    .expect("SCHEDULE");
    let long_name = "x".repeat(65);
    let cases = [
        (CommandPayload::None, "schedulerefresh.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Room(RoomInput {
                name: "Room".into(),
            })),
            "schedulerefresh.payload",
        ),
        (refresh(""), "schedulerefresh.name"),
        (refresh("   "), "schedulerefresh.name"),
        (refresh(&long_name), "schedulerefresh.name"),
        (refresh("Bad\nName"), "schedulerefresh.name"),
        (refresh("Bad\tName"), "schedulerefresh.name"),
        (refresh("Bad\u{7}Name"), "schedulerefresh.name"),
        (refresh("Bad\u{7f}Name"), "schedulerefresh.name"),
        (refresh("Bad\u{85}Name"), "schedulerefresh.name"),
    ];
    for (payload, marker) in cases {
        h.refuse(CommandId::ScheduleRefresh, payload, marker);
    }

    // Leading/trailing whitespace in the name is trimmed before lookup, so the
    // padded `Schedule 1` still matches by element name.
    let revision_before = revision(&h.app);
    let outcome = h
        .run(CommandId::ScheduleRefresh, refresh("  Schedule 1  "))
        .expect("padded name");
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 1));
    assert_eq!(outcome.objects.len(), 12, "wall only => 1 category");
    let new_ids = ids_of(&outcome);
    let element = h.drawing().bim_element(new_ids[0]).expect("identity");
    assert_eq!(element.name.as_deref(), Some("Schedule 1"));
    assert_eq!(
        element.pset_text("Identity Data", "Title"),
        Some("Room Summary")
    );

    // A 64-character title is accepted as a refresh name (boundary), matched
    // through the Title pset.
    let max_name = "y".repeat(64);
    h.run(
        CommandId::Schedule,
        schedule(30.0, 0.0, Some(max_name.as_str())),
    )
    .expect("second SCHEDULE");
    let outcome = h
        .run(CommandId::ScheduleRefresh, refresh(max_name.as_str()))
        .expect("64-char name");
    assert_eq!(outcome.objects.len(), 15);
    let refreshed = ids_of(&outcome);
    let element = h
        .drawing()
        .bim_element(refreshed[0])
        .expect("64-char identity");
    assert_eq!(element.name.as_deref(), Some("Schedule 2"));
    assert_eq!(
        element.pset_text("Identity Data", "Title"),
        Some(max_name.as_str())
    );
    assert_eq!(recorded_ids(element), refreshed);
}

#[test]
fn schedulerefresh_refuses_missing_target_legacy_bad_records_missing_entities_and_empty_categories()
{
    // No schedule element exists: name and title lookups both fail.
    let mut h = base_harness(801);
    h.refuse(
        CommandId::ScheduleRefresh,
        refresh("Schedule 1"),
        "schedulerefresh.not_found",
    );
    h.refuse(
        CommandId::ScheduleRefresh,
        refresh("No Such Title"),
        "schedulerefresh.not_found",
    );

    // Old-format table: the `Schedule Data` record is absent.
    {
        let mut h = base_harness(811);
        h.run(CommandId::Schedule, schedule(0.0, 0.0, Some("Legacy")))
            .expect("SCHEDULE");
        let entities = entities_of(&h);
        let mut bims = bims_of(&h);
        for (_, element) in &mut bims {
            if element.category.as_deref() == Some("schedule") {
                element.psets.retain(|set| set.name != "Schedule Data");
            }
        }
        let mut legacy = Harness::with(entities, bims);
        legacy.refuse(
            CommandId::ScheduleRefresh,
            refresh("Schedule 1"),
            "schedulerefresh.legacy",
        );
    }

    // Malformed records: non-numeric ids, a wrong EntityCount and a duplicated
    // entity id.
    let mutators: [fn(&mut BimElement); 3] = [
        |element| set_schedule_property(element, "Entities", BimValue::Text("not-an-id".into())),
        |element| set_schedule_property(element, "EntityCount", BimValue::Integer(99)),
        |element| {
            let ids = element
                .pset_text("Schedule Data", "Entities")
                .expect("recorded ids")
                .split(',')
                .next()
                .expect("first id")
                .to_string();
            let duplicated = format!("{ids},{ids}");
            set_schedule_property(element, "Entities", BimValue::Text(duplicated));
            set_schedule_property(element, "EntityCount", BimValue::Integer(2));
        },
    ];
    for mutate in mutators {
        let mut bad = schedule_fixture_with(821, mutate);
        bad.refuse(
            CommandId::ScheduleRefresh,
            refresh("Schedule 1"),
            "schedulerefresh.table",
        );
    }

    // A recorded entity that no longer exists in the drawing.
    {
        let mut h = base_harness(831);
        let created = h
            .run(CommandId::Schedule, schedule(0.0, 0.0, Some("Missing")))
            .expect("SCHEDULE");
        let old_ids = ids_of(&created);
        let missing = *old_ids.last().expect("last row");
        let entities: Vec<DbEntity> = entities_of(&h)
            .into_iter()
            .filter(|entity| entity.id != missing)
            .collect();
        let mut broken = Harness::with(entities, bims_of(&h));
        broken.refuse(
            CommandId::ScheduleRefresh,
            refresh("Schedule 1"),
            "schedulerefresh.table",
        );
    }

    // After excluding the target table's own identity there is no BIM element
    // with a non-blank category left: `schedule.empty`, zero writes.
    {
        let mut h = base_harness(841);
        let created = h
            .run(CommandId::Schedule, schedule(0.0, 0.0, Some("Alone")))
            .expect("SCHEDULE");
        assert_eq!(ids_of(&created).len(), 12);
        let entities: Vec<DbEntity> = entities_of(&h)
            .into_iter()
            .filter(|entity| entity.id != EntityId(841))
            .collect();
        let bims: Vec<(u128, BimElement)> = bims_of(&h)
            .into_iter()
            .filter(|(id, _)| *id != 841)
            .collect();
        assert_eq!(bims.len(), 1, "only the schedule identity remains");
        let mut alone = Harness::with(entities, bims);
        alone.refuse(
            CommandId::ScheduleRefresh,
            refresh("Schedule 1"),
            "schedule.empty",
        );
    }
}

#[test]
fn schedulerefresh_round_trips_through_snapshot_and_reopen() {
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
    for (id, category) in [(21u128, "wall"), (22u128, "door"), (23u128, "wall")] {
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(id),
                    type_key: "AcDbLine".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(id),
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry: SemanticGeometry::Line {
                    start: p3(0.0, 0.0, 0.0),
                    end: p3(1.0, 0.0, 0.0),
                },
                draw_order: id as i64,
            })
            .unwrap();
        builder
            .set_entity_bim(
                EntityId(id),
                bim_element(Some(category), Some("Fixture"), None),
            )
            .unwrap();
    }
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());

    host_run(
        &mut host,
        CommandId::Schedule,
        schedule(20.0, 10.0, Some("Round Trip")),
    )
    .expect("SCHEDULE");
    let old_ids = {
        let db = &host.application.workspace.documents[&document].drawing;
        let element = db
            .bim_elements()
            .values()
            .find(|element| element.category.as_deref() == Some("schedule"))
            .expect("schedule identity");
        assert_eq!(element.name.as_deref(), Some("Schedule 1"));
        assert_eq!(
            element.pset_text("Identity Data", "Title"),
            Some("Round Trip")
        );
        recorded_ids(element)
    };
    assert_eq!(old_ids.len(), 15, "door + wall => 2 categories");
    host_run(
        &mut host,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 1.0,
            name: Some("L1".into()),
        })),
    )
    .expect("LEVEL");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("schedulerefresh.ymodel".into()),
        )
        .expect("install");

    let outcome = host_run(
        &mut reopened,
        CommandId::ScheduleRefresh,
        refresh("Round Trip"),
    )
    .expect("SCHEDULEREFRESH after reopen");
    let new_ids = ids_of(&outcome);
    assert_eq!(new_ids.len(), 18, "door + level + wall => 3 categories");
    let db = &reopened.application.workspace.documents[&reopened.document_id].drawing;
    for id in &old_ids {
        assert!(db.entity(*id).is_none());
        assert!(db.bim_element(*id).is_none());
    }
    for (index, id) in new_ids.iter().enumerate() {
        let entity = db.entity(*id).expect("new row");
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Model);
        assert_eq!(db.bim_element(*id).is_some(), index == 0);
    }
    let element = db
        .bim_element(new_ids[0])
        .expect("refreshed identity after reopen");
    assert_eq!(element.category.as_deref(), Some("schedule"));
    assert_eq!(element.name.as_deref(), Some("Schedule 1"));
    assert_eq!(
        element.pset_text("Identity Data", "Title"),
        Some("Round Trip")
    );
    assert_eq!(element.pset_real("Dimensions", "OriginX"), Some(20.0));
    assert_eq!(element.pset_real("Dimensions", "OriginY"), Some(10.0));
    assert_eq!(
        element.pset_value("Dimensions", "CategoryCount"),
        Some(&BimValue::Integer(3))
    );
    assert_eq!(
        element.pset_value("Dimensions", "RowCount"),
        Some(&BimValue::Integer(5))
    );
    assert_eq!(recorded_ids(element), new_ids);
    let texts: Vec<String> = new_ids
        .iter()
        .filter_map(|id| match &db.entity(*id).expect("new row").geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        texts,
        vec![
            "Round Trip",
            "Category",
            "Count",
            "door",
            "1",
            "level",
            "1",
            "wall",
            "2"
        ]
    );
    let applied = &outcome.diagnostics[0];
    assert_eq!(applied.code, "schedulerefresh.applied");
    let message = &applied.message;
    assert!(message.contains("refreshed `Schedule 1` titled `Round Trip`"));
    assert!(message.contains("old entities 15 -> new entities 18"));
    assert!(message.contains("old categories 2 -> new categories 3"));
    assert!(message.contains("matched by title"));
}
