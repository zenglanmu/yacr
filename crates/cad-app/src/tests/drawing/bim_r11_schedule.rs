//! `SCHEDULE`: static independent model-space element schedules (round-11 BIM).
//!
//! `SCHEDULE <x> <y> [title]` writes one static table at the requested origin
//! (top-left corner, `z = 0`): a title TEXT, a grid of `Line` entities, a
//! `Category`/`Count` header and one row per case-insensitive BIM `category`
//! (displayed lowercase, sorted ascending). One `schedule` BIM element is
//! attached to the title TEXT; the table does not update after later changes,
//! and needs no solid modeler. The identity also records every table entity
//! id in `Schedule Data` (`EntityCount` plus comma-separated `Entities`) so
//! `SCHEDULEREFRESH` can replace the table without leaving orphan rows.
//! Refusals write nothing.

#![allow(unused_imports, unused_macros)]
use super::bim_r2_legend::{bim_element, Harness};
use super::*;
use crate::command_payload::ScheduleInput;
use cad_db::{BimElement, BimEvidence, BimValue};

fn schedule(x: f64, y: f64, title: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Schedule(ScheduleInput {
        x,
        y,
        title: title.map(str::to_string),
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

fn ids_of(outcome: &CommandOutcome) -> Vec<EntityId> {
    outcome.objects.iter().map(|id| EntityId(id.0)).collect()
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

#[test]
fn schedule_creates_table_with_texts_lines_bim_and_one_undo() {
    let mut h = Harness::with(
        vec![
            line_entity(101),
            line_entity(102),
            line_entity(103),
            line_entity(104),
            line_entity(105),
            line_entity(106),
        ],
        vec![
            (101, bim_element(Some("Wall"), Some("Wall A"), None)),
            (102, bim_element(Some("wall"), Some("Wall B"), None)),
            (103, bim_element(Some("FLOOR"), None, None)),
            (104, bim_element(Some("Roof"), None, None)),
            // `None` is a valid stored category (the database rejects blank
            // category strings) and exercises the skipped/unclassified branch.
            (105, bim_element(None, Some("No Category"), None)),
            // Non-blank with surrounding whitespace: valid in the database and
            // trimmed into the `wall` group.
            (
                106,
                bim_element(Some("  Wall  "), Some("Padded Wall"), None),
            ),
        ],
    );
    let rows_before = h.drawing().entities().count();
    let (before, undo_before) = (revision(&h.app), h.undo_depth());
    let outcome = h
        .run(
            CommandId::Schedule,
            schedule(20.0, 10.0, Some("Room Summary")),
        )
        .expect("SCHEDULE");
    assert_eq!(revision(&h.app), Revision(before.0 + 1));
    assert_eq!(h.undo_depth(), undo_before + 1);
    // floor, roof, wall = 3 categories (the padded `Wall` joins `wall`)
    // => 9 + 3*3 = 18 rows.
    assert_eq!(outcome.objects.len(), 18);
    assert_eq!(h.drawing().entities().count(), rows_before + 18);
    let ids = ids_of(&outcome);
    assert_eq!(count_kinds(&h, &ids), (9, 9), "9 TEXT and 9 LINE rows");

    // Title TEXT at the top-left origin, then the Category/Count header and
    // one lowercase category row per distinct category in ascending order.
    let texts = text_rows(&h, &ids);
    assert_eq!(texts.len(), 9);
    let expected = [
        ("Room Summary", p3(20.0, 9.2, 0.0), 0.8),
        ("Category", p3(20.0, 7.6, 0.0), 0.6),
        ("Count", p3(28.0, 7.6, 0.0), 0.6),
        ("floor", p3(20.0, 6.4, 0.0), 0.6),
        ("1", p3(28.0, 6.4, 0.0), 0.6),
        ("roof", p3(20.0, 5.2, 0.0), 0.6),
        ("1", p3(28.0, 5.2, 0.0), 0.6),
        ("wall", p3(20.0, 4.0, 0.0), 0.6),
        ("3", p3(28.0, 4.0, 0.0), 0.6),
    ];
    for (actual, (want_text, want_pos, want_height)) in texts.iter().zip(expected) {
        assert_eq!(actual.0, want_text);
        assert_point(actual.1, want_pos);
        assert_close(actual.2, want_height);
    }

    // Horizontal rules (top, title/header, header/row, row bottoms) then three
    // vertical rules from the top to the table bottom.
    let lines = line_rows(&h, &ids);
    assert_eq!(lines.len(), 9);
    let horizontal_ys = [10.0, 8.5, 7.3, 6.1, 4.9, 3.7];
    for (index, y) in horizontal_ys.into_iter().enumerate() {
        assert_point(lines[index].0, p3(20.0, y, 0.0));
        assert_point(lines[index].1, p3(32.0, y, 0.0));
    }
    for (index, x) in [20.0, 28.0, 32.0].into_iter().enumerate() {
        assert_point(lines[6 + index].0, p3(x, 10.0, 0.0));
        assert_point(lines[6 + index].1, p3(x, 3.7, 0.0));
    }

    // Every new row is model-space, on the active layer, with ascending
    // draw_order (existing model max draw_order is 106), and z = 0.
    for (index, id) in ids.iter().enumerate() {
        let entity = h.drawing().entity(*id).expect("new schedule row");
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Model);
        assert_eq!(entity.draw_order, 107 + index as i64);
    }
    for (text, position, _) in &texts {
        assert!(!text.is_empty());
        assert_eq!(position.z, 0.0);
    }
    for (start, end) in &lines {
        assert_eq!(start.z, 0.0);
        assert_eq!(end.z, 0.0);
    }

    // One `schedule` BIM element on the title TEXT only.
    let element = h.drawing().bim_element(ids[0]).expect("schedule identity");
    assert_eq!(element.category.as_deref(), Some("schedule"));
    assert_eq!(element.name.as_deref(), Some("Schedule 1"));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("schedule")
    );
    assert_eq!(
        element.pset_text("Identity Data", "Name"),
        Some("Schedule 1")
    );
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
    assert_eq!(element.pset_real("Dimensions", "TableWidth"), Some(12.0));
    let height = element
        .pset_real("Dimensions", "TableHeight")
        .expect("TableHeight");
    assert_close(height, 6.3);
    // The pset list is exact: the identity, dimensions and the entity record.
    assert_eq!(
        element
            .psets
            .iter()
            .map(|set| set.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Identity Data", "Dimensions", "Schedule Data"]
    );
    assert_eq!(
        element.pset_value("Schedule Data", "EntityCount"),
        Some(&BimValue::Integer(18))
    );
    let recorded = ids
        .iter()
        .map(|id| id.0.to_string())
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        element.pset_text("Schedule Data", "Entities"),
        Some(recorded.as_str())
    );
    for other in &ids[1..] {
        assert!(h.drawing().bim_element(*other).is_none());
    }

    // Diagnostic carries name, title, category/row counts, origin and skipped.
    assert_eq!(outcome.diagnostics.len(), 1);
    let created = &outcome.diagnostics[0];
    assert_eq!(created.code, "schedule.created");
    assert_eq!(created.object, outcome.objects.first().copied());
    assert!(created.message.contains("Schedule 1"));
    assert!(created.message.contains("Room Summary"));
    assert!(created.message.contains("3 category(ies)"));
    assert!(created.message.contains("5 row(s)"));
    assert!(created.message.contains("(20, 10)"));
    assert!(created
        .message
        .contains("1 unclassified element(s) skipped"));

    // One undo removes every table row and the BIM element; redo restores both.
    h.step(CommandId::Undo);
    assert_eq!(h.drawing().entities().count(), rows_before);
    assert_eq!(h.drawing().bim_elements().len(), 6);
    for id in &ids {
        assert!(h.drawing().entity(*id).is_none());
        assert!(h.drawing().bim_element(*id).is_none());
    }
    h.step(CommandId::Redo);
    assert_eq!(h.drawing().entities().count(), rows_before + 18);
    let redone = h
        .drawing()
        .bim_element(ids[0])
        .expect("redone schedule identity");
    assert_eq!(redone.name.as_deref(), Some("Schedule 1"));
    assert_eq!(
        redone.pset_text("Identity Data", "Title"),
        Some("Room Summary")
    );
    assert_eq!(h.text(ids[0]).0, "Room Summary");
}

#[test]
fn schedule_default_title_uses_lowercase_sorted_rows_and_deterministic_texts() {
    let make = |bims: Vec<(u128, BimElement)>| {
        let entities: Vec<DbEntity> = bims.iter().map(|(id, _)| line_entity(*id)).collect();
        Harness::with(entities, bims)
    };
    let mut first = make(vec![
        (201, bim_element(Some("zeta"), None, None)),
        (202, bim_element(Some("Alpha"), None, None)),
        (203, bim_element(Some("beta"), None, None)),
        (204, bim_element(Some("ALPHA"), None, None)),
    ]);
    let mut second = make(vec![
        (301, bim_element(Some("ALPHA"), None, None)),
        (302, bim_element(Some("beta"), None, None)),
        (303, bim_element(Some("alpha"), None, None)),
        (304, bim_element(Some("zeta"), None, None)),
    ]);
    let first_outcome = first
        .run(CommandId::Schedule, schedule(0.0, 0.0, None))
        .expect("SCHEDULE default title");
    let second_outcome = second
        .run(CommandId::Schedule, schedule(0.0, 0.0, None))
        .expect("SCHEDULE reversed insertion");
    let first_ids = ids_of(&first_outcome);
    let second_ids = ids_of(&second_outcome);
    assert_eq!(first_ids.len(), 18, "3 categories => 9 + 3*3 rows");
    assert_eq!(second_ids.len(), 18);
    let first_texts = text_rows(&first, &first_ids);
    let second_texts = text_rows(&second, &second_ids);
    let first_sequence: Vec<(String, Point3)> = first_texts
        .iter()
        .map(|(text, position, _)| (text.clone(), *position))
        .collect();
    let second_sequence: Vec<(String, Point3)> = second_texts
        .iter()
        .map(|(text, position, _)| (text.clone(), *position))
        .collect();
    assert_eq!(
        first_sequence, second_sequence,
        "category order does not depend on insertion order"
    );
    assert_eq!(
        first_texts
            .iter()
            .map(|row| row.0.as_str())
            .collect::<Vec<_>>(),
        vec!["Schedule", "Category", "Count", "alpha", "2", "beta", "1", "zeta", "1"]
    );
    assert_point(first_texts[0].1, p3(0.0, -0.8, 0.0));
    // Default title and auto name.
    let element = first
        .drawing()
        .bim_element(first_ids[0])
        .expect("schedule identity");
    assert_eq!(element.category.as_deref(), Some("schedule"));
    assert_eq!(element.name.as_deref(), Some("Schedule 1"));
    assert_eq!(
        element.pset_text("Identity Data", "Title"),
        Some("Schedule")
    );
    assert_eq!(
        element.pset_value("Dimensions", "RowCount"),
        Some(&BimValue::Integer(5))
    );
    assert_eq!(
        element.pset_value("Dimensions", "CategoryCount"),
        Some(&BimValue::Integer(3))
    );
    assert_eq!(first_outcome.diagnostics[0].code, "schedule.created");
    assert!(first_outcome.diagnostics[0]
        .message
        .contains("titled `Schedule`"));
}

#[test]
fn schedule_second_table_auto_names_and_counts_the_prior_schedule_element() {
    let mut h = Harness::with(
        vec![line_entity(401)],
        vec![(401, bim_element(Some("wall"), None, None))],
    );
    let first = h
        .run(CommandId::Schedule, schedule(0.0, 0.0, Some("One")))
        .expect("first schedule");
    let first_ids = ids_of(&first);
    let first_element = h
        .drawing()
        .bim_element(first_ids[0])
        .expect("first identity");
    assert_eq!(first_element.name.as_deref(), Some("Schedule 1"));
    let second = h
        .run(CommandId::Schedule, schedule(40.0, 0.0, Some("Second")))
        .expect("second schedule");
    let second_ids = ids_of(&second);
    // Categories: schedule (the first table's own BIM element), wall.
    assert_eq!(second_ids.len(), 15, "2 categories => 9 + 3*2 rows");
    let second_texts = text_rows(&h, &second_ids);
    assert_eq!(
        second_texts
            .iter()
            .map(|row| row.0.as_str())
            .collect::<Vec<_>>(),
        vec!["Second", "Category", "Count", "schedule", "1", "wall", "1"]
    );
    let second_element = h
        .drawing()
        .bim_element(second_ids[0])
        .expect("second identity");
    assert_eq!(second_element.name.as_deref(), Some("Schedule 2"));
    assert_eq!(
        second_element.pset_text("Identity Data", "Title"),
        Some("Second")
    );
    assert_eq!(
        second_element.pset_value("Dimensions", "CategoryCount"),
        Some(&BimValue::Integer(2))
    );
    // The first table is still the same 12 rows at its own origin.
    assert_eq!(first_ids.len(), 12);
    assert_eq!(h.text(first_ids[0]).0, "One");
}

#[test]
fn schedule_is_static_and_does_not_follow_later_bim_elements() {
    let mut h = Harness::with(
        vec![line_entity(501)],
        vec![(501, bim_element(Some("wall"), None, None))],
    );
    let outcome = h
        .run(CommandId::Schedule, schedule(0.0, 0.0, Some("Initial")))
        .expect("schedule");
    let ids = ids_of(&outcome);
    assert_eq!(ids.len(), 12, "1 category => 9 + 3*1 rows");
    let before_texts = text_rows(&h, &ids);
    assert_eq!(
        before_texts
            .iter()
            .map(|row| row.0.as_str())
            .collect::<Vec<_>>(),
        vec!["Initial", "Category", "Count", "wall", "1"]
    );
    let before_count = h.drawing().entities().count();

    // A later LEVEL adds two entities and one new `level` BIM element without
    // a modeler. The existing schedule table must not change.
    h.run(
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: Some("L1".to_string()),
        })),
    )
    .expect("LEVEL");
    assert_eq!(h.drawing().entities().count(), before_count + 2);
    assert_eq!(text_rows(&h, &ids), before_texts);
    for (text, position, height) in &before_texts {
        assert!(!text.is_empty());
        assert_eq!(position.z, 0.0);
        assert!(*height == 0.8 || *height == 0.6);
    }
    let element = h.drawing().bim_element(ids[0]).expect("schedule identity");
    assert_eq!(
        element.pset_value("Dimensions", "CategoryCount"),
        Some(&BimValue::Integer(1))
    );
    assert_eq!(
        element.pset_value("Dimensions", "RowCount"),
        Some(&BimValue::Integer(3))
    );

    // A fresh SCHEDULE sees the new elements: level + schedule + wall, while
    // the original table still lists only wall.
    let fresh_outcome = h
        .run(CommandId::Schedule, schedule(20.0, 0.0, None))
        .expect("fresh schedule");
    let fresh_ids = ids_of(&fresh_outcome);
    let fresh_texts = text_rows(&h, &fresh_ids);
    assert_eq!(
        fresh_texts
            .iter()
            .map(|row| row.0.as_str())
            .collect::<Vec<_>>(),
        vec!["Schedule", "Category", "Count", "level", "1", "schedule", "1", "wall", "1"]
    );
    assert_eq!(text_rows(&h, &ids), before_texts);
}

#[test]
fn schedule_refuses_empty_unclassified_and_bad_origins_without_writing() {
    let mut empty = Harness::new();
    let cases = [
        (schedule(0.0, 0.0, None), "schedule.empty"),
        (schedule(f64::NAN, 0.0, None), "schedule.origin"),
        (schedule(0.0, f64::INFINITY, None), "schedule.origin"),
        (schedule(1.0e7, 0.0, None), "schedule.origin"),
        (schedule(0.0, -1.0e7, None), "schedule.origin"),
        (CommandPayload::None, "schedule.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Room(RoomInput {
                name: "Room".into(),
            })),
            "schedule.payload",
        ),
    ];
    for (payload, marker) in cases {
        empty.refuse(CommandId::Schedule, payload, marker);
    }

    // Only unclassified BIM elements (absent category; the database rejects
    // blank category strings): an empty schedule is refused, not written.
    let mut unclassified = Harness::with(
        vec![line_entity(601), line_entity(602)],
        vec![
            (601, bim_element(None, Some("No Category"), None)),
            (602, bim_element(None, Some("Unclassified"), None)),
        ],
    );
    unclassified.refuse(
        CommandId::Schedule,
        schedule(0.0, 0.0, None),
        "schedule.empty",
    );
}

#[test]
fn schedule_refuses_blank_long_and_control_character_titles_without_writing() {
    let mut h = Harness::with(
        vec![line_entity(701)],
        vec![(701, bim_element(Some("wall"), None, None))],
    );
    let long_title = "x".repeat(65);
    let cases = [
        (schedule(0.0, 0.0, Some("")), "schedule.title"),
        (schedule(0.0, 0.0, Some("   ")), "schedule.title"),
        (
            schedule(0.0, 0.0, Some(long_title.as_str())),
            "schedule.title",
        ),
        (schedule(0.0, 0.0, Some("Bad\nTitle")), "schedule.title"),
        (schedule(0.0, 0.0, Some("Bad\tTitle")), "schedule.title"),
        (schedule(0.0, 0.0, Some("Bad\u{7}Title")), "schedule.title"),
    ];
    for (payload, marker) in cases {
        h.refuse(CommandId::Schedule, payload, marker);
    }
    // A 64-character title is still accepted (boundary), and trims whitespace.
    let max_title = "y".repeat(64);
    let outcome = h
        .run(
            CommandId::Schedule,
            schedule(0.0, 0.0, Some(max_title.as_str())),
        )
        .expect("64-char title");
    let ids = ids_of(&outcome);
    assert_eq!(h.text(ids[0]).0, max_title);
    let element = h.drawing().bim_element(ids[0]).expect("schedule identity");
    assert_eq!(
        element.pset_text("Identity Data", "Title"),
        Some(max_title.as_str())
    );
}
