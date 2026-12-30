//! `LEGENDREFRESH <name...>`: rebuild one static `LEGEND` table in place from
//! loaded `BimDefinition::Type` rows. Covers layout/colour/label/pset checks,
//! undo/redo, name-then-title lookup with lowest-id ties, identical rebuilds,
//! added/removed definitions, chunked entity ids over 4 KiB, every refusal,
//! and snapshot save/reopen (no `draw_order`). Wiring: declare this module
//! from `tests/drawing/mod.rs`, `mod legend_refresh;` in `app_arch.rs`, add
//! `CommandId::LegendRefresh`, `ArchCommand::LegendRefresh(LegendRefreshInput
//! { name })`, the re-export, dispatch calling `Application::legend_refresh`,
//! and the `LEGENDREFRESH <name...>` parser.

#![allow(unused_imports, unused_macros)]
use super::bim_r11_legend::{level_row, type_row};
use super::bim_r2_legend::{line_entity, Harness};
use super::*;
use crate::command_payload::{LegendInput, LegendRefreshInput};
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimValue, DbEntity,
    DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use std::sync::Arc;

/// The fixed eight-colour palette the legend contract expects, cycled by
/// sorted row index.
const PALETTE: [[u8; 3]; 8] = [
    [255, 99, 71],
    [60, 179, 113],
    [65, 105, 225],
    [255, 215, 0],
    [138, 43, 226],
    [0, 206, 209],
    [255, 140, 0],
    [112, 128, 144],
];

/// Declared layout constants (drawing units).
const TITLE_HEIGHT: f64 = 0.8;
const ROW_HEIGHT: f64 = 1.5;
const SWATCH_SIZE: f64 = 0.9;
const SWATCH_GAP: f64 = 0.3;
const ROW_TEXT_HEIGHT: f64 = 0.6;

fn defs(rows: &[(&str, &str, &str)]) -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    for &(id, name, family) in rows {
        definitions
            .insert(type_row(id, name, Some(family)))
            .expect("fixture type row");
    }
    definitions
}

fn legend_payload(x: f64, y: f64, title: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Legend(LegendInput {
        x,
        y,
        title: title.map(str::to_string),
    }))
}

fn refresh(name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::LegendRefresh(LegendRefreshInput {
        name: name.to_string(),
    }))
}

fn ids_of(outcome: &CommandOutcome) -> Vec<EntityId> {
    outcome.objects.iter().map(|id| EntityId(id.0)).collect()
}

fn assert_point(actual: Point3, expected: Point3) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "expected {expected:?}, got {actual:?}"
    );
}

fn text_rows(h: &Harness, ids: &[EntityId]) -> Vec<(String, Point3, f64)> {
    ids.iter()
        .filter_map(
            |id| match &h.drawing().entity(*id).expect("legend row").geometry {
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

fn text_values(h: &Harness, ids: &[EntityId]) -> Vec<String> {
    text_rows(h, ids)
        .into_iter()
        .map(|(text, _, _)| text)
        .collect()
}

/// Every table entity id recorded in `Legend Data` (all chunks), in order.
fn recorded_ids(element: &BimElement) -> Vec<EntityId> {
    let count = match element.pset_value("Legend Data", "EntityCount") {
        Some(BimValue::Integer(count)) => *count as usize,
        other => panic!("Legend Data.EntityCount: {other:?}"),
    };
    let mut ids = Vec::new();
    let mut index = 1usize;
    loop {
        let name = if index == 1 {
            "Entities".to_string()
        } else {
            format!("Entities {index}")
        };
        let Some(text) = element.pset_text("Legend Data", &name) else {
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

/// Replace the document's definition table through the validated whole-table
/// write path (the same one `LOADFAMILY`/`FAMILYTYPEEDIT` use), without
/// recording a command undo step.
fn set_definitions(h: &mut Harness, definitions: BimDefinitions) {
    let document = h
        .app
        .workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document");
    let drawing = Arc::make_mut(&mut document.drawing);
    drawing
        .apply_bim_definitions(definitions, cad_domain::TransactionId(9001), "fixture")
        .expect("valid definition table");
}

/// One fixture LINE at id 900 (draw order 900) and the given definition table.
fn legend_harness(definitions: BimDefinitions) -> Harness {
    let mut h = Harness::with(
        vec![line_entity(900, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))],
        Vec::new(),
    );
    set_definitions(&mut h, definitions);
    h
}

fn set_prop(element: &mut BimElement, pset_name: &str, property: &str, value: BimValue) {
    let set = element
        .psets
        .iter_mut()
        .find(|set| set.name == pset_name)
        .expect("pset");
    let property = set
        .properties
        .iter_mut()
        .find(|candidate| candidate.name == property)
        .expect("property");
    property.value = value;
}

fn legend_fixture_with(mut mutate: impl FnMut(&mut BimElement)) -> Harness {
    let mut h = legend_harness(defs(&[(
        "type:rvt-family:Family A:Type A",
        "Type A",
        "Family A",
    )]));
    h.run(CommandId::Legend, legend_payload(0.0, 0.0, Some("Fixture")))
        .expect("LEGEND");
    let entities = entities_of(&h);
    let mut bims = bims_of(&h);
    let mut mutated = false;
    for (_, element) in &mut bims {
        if element.category.as_deref() == Some("legend") {
            mutate(element);
            mutated = true;
        }
    }
    assert!(mutated, "the fixture legend identity must exist");
    Harness::with(entities, bims)
}

fn assert_removed(h: &Harness, ids: &[EntityId]) {
    for id in ids {
        assert!(h.drawing().entity(*id).is_none(), "row {id:?} removed");
        assert!(h.drawing().bim_element(*id).is_none());
    }
}

/// Replace the `Legend Data` id list with `transform`'s tokens and count.
fn replace_record_ids(
    element: &mut BimElement,
    transform: impl FnOnce(&[&str]) -> Vec<String>,
    count: i64,
) {
    let text = element
        .pset_text("Legend Data", "Entities")
        .expect("ids")
        .to_string();
    let ids: Vec<&str> = text.split(',').collect();
    let tokens = transform(&ids);
    set_prop(
        element,
        "Legend Data",
        "Entities",
        BimValue::Text(tokens.join(",")),
    );
    set_prop(
        element,
        "Legend Data",
        "EntityCount",
        BimValue::Integer(count),
    );
}

/// Assert every substring of `message` is present.
fn assert_message(message: &str, parts: &[&str]) {
    for part in parts {
        assert!(message.contains(part), "expected {part:?} in {message}");
    }
}

/// Assert the refreshed `legend` identity of `ids[0]` keeps `old`'s name,
/// title and origin, records `ids`, and reports `entries` rows.
fn assert_refreshed_identity(
    drawing: &DrawingDatabase,
    ids: &[EntityId],
    old: &BimElement,
    entries: i64,
) -> BimElement {
    let element = drawing
        .bim_element(ids[0])
        .expect("legend identity")
        .clone();
    assert_eq!(element.category.as_deref(), Some("legend"));
    assert_eq!(element.name, old.name);
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("legend")
    );
    assert_eq!(
        element.pset_text("Identity Data", "Name"),
        element.name.as_deref()
    );
    let title = old.pset_text("Identity Data", "Title");
    assert_eq!(element.pset_text("Identity Data", "Title"), title);
    let origin_x = old.pset_real("Dimensions", "OriginX");
    let origin_y = old.pset_real("Dimensions", "OriginY");
    assert_eq!(element.pset_real("Dimensions", "OriginX"), origin_x);
    assert_eq!(element.pset_real("Dimensions", "OriginY"), origin_y);
    assert_eq!(
        element.pset_value("Dimensions", "EntryCount"),
        Some(&BimValue::Integer(entries))
    );
    assert_eq!(
        element.pset_value("Legend Data", "EntityCount"),
        Some(&BimValue::Integer(ids.len() as i64))
    );
    assert_eq!(recorded_ids(&element), ids);
    for id in &ids[1..] {
        assert!(
            drawing.bim_element(*id).is_none(),
            "{id:?} carries no BIM block"
        );
    }
    element
}

#[test]
fn legendrefresh_rebuilds_in_place_preserves_name_title_origin_and_undoes_in_one_step() {
    let mut h = legend_harness(defs(&[
        ("type:rvt-family:Family A:Type B", "Type B", "Family A"),
        ("type:rvt-family:Family B:Type A", "Type A", "Family B"),
    ]));
    let created = h
        .run(
            CommandId::Legend,
            legend_payload(12.5, -7.25, Some("Room Types")),
        )
        .expect("LEGEND");
    let old_ids = ids_of(&created);
    assert_eq!(old_ids.len(), 5, "title + 2 rows x 2");
    let old_element = h
        .drawing()
        .bim_element(old_ids[0])
        .cloned()
        .expect("old identity");
    assert_eq!(recorded_ids(&old_element), old_ids);
    let old_texts = text_rows(&h, &old_ids);

    // A newly loaded `Alpha` family sorts before the old two rows, so every
    // row moves down one slot and its swatch colour changes.
    set_definitions(
        &mut h,
        defs(&[
            ("type:rvt-family:Alpha:Type Z", "Type Z", "Alpha"),
            ("type:rvt-family:Family A:Type B", "Type B", "Family A"),
            ("type:rvt-family:Family B:Type A", "Type A", "Family B"),
        ]),
    );
    let rows_before = h.drawing().entities().count();
    assert_eq!(rows_before, 6, "fixture LINE + old 5 rows");
    let revision_before = revision(&h.app);
    let undo_before = h.undo_depth();

    let outcome = h
        .run(CommandId::LegendRefresh, refresh("Legend 1"))
        .expect("LEGENDREFRESH");
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 1));
    assert_eq!(h.undo_depth(), undo_before + 1);
    assert_eq!(h.drawing().entities().count(), rows_before - 5 + 7);
    assert_eq!(h.drawing().bim_elements().len(), 1);
    let new_ids = ids_of(&outcome);
    assert_eq!(new_ids.len(), 7, "title + 3 rows x 2");
    assert_removed(&h, &old_ids);

    // Title TEXT: old title preserved at the old origin.
    let (title, title_position, title_height) = h.text(new_ids[0]);
    assert_eq!(title, "Room Types");
    assert_point(title_position, p3(12.5, -7.25 - TITLE_HEIGHT, 0.0));
    assert_eq!(title_height, TITLE_HEIGHT);

    // Sorted rows, layout, labels and the fixed palette cycled by new index.
    let expected_labels = ["Alpha: Type Z", "Family A: Type B", "Family B: Type A"];
    for (index, expected_label) in expected_labels.iter().enumerate() {
        let top = -7.25 - ROW_HEIGHT * (index as f64 + 1.0);
        let bottom = top - SWATCH_SIZE;
        let mesh = h.mesh(new_ids[1 + index * 2]);
        let expected_vertices = vec![
            p3(12.5, top, 0.0),
            p3(12.5 + SWATCH_SIZE, top, 0.0),
            p3(12.5 + SWATCH_SIZE, bottom, 0.0),
            p3(12.5, bottom, 0.0),
        ];
        assert_eq!(mesh.vertices, expected_vertices, "row {index} vertices");
        assert_eq!(
            mesh.colors,
            vec![PALETTE[index % PALETTE.len()]; 4],
            "row {index} cycles the fixed palette"
        );
        let (label, label_position, label_height) = h.text(new_ids[2 + index * 2]);
        assert_eq!(label, *expected_label, "row {index} label");
        assert_point(
            label_position,
            p3(12.5 + SWATCH_SIZE + SWATCH_GAP, top - ROW_HEIGHT * 0.5, 0.0),
        );
        assert_eq!(label_height, ROW_TEXT_HEIGHT);
    }
    // `Family A: Type B` moved from palette[0] to palette[1] (loop above).

    // BIM identity: preserved auto name, title, origin and recomputed counts.
    assert_refreshed_identity(h.drawing(), &new_ids, &old_element, 3);
    // The refresh keeps `Legend 1`; no `Legend 2` is created.
    let legend_count = h
        .drawing()
        .bim_elements()
        .values()
        .filter(|element| element.category.as_deref() == Some("legend"))
        .count();
    assert_eq!(legend_count, 1);

    // Diagnostic reports name, title, origin, counts, ids and match tier.
    assert_eq!(outcome.diagnostics.len(), 1);
    let applied = &outcome.diagnostics[0];
    assert_eq!(applied.code, "legendrefresh.applied");
    assert_eq!(applied.object, outcome.objects.first().copied());
    let message = &applied.message;
    let ids_text = new_ids
        .iter()
        .map(|id| id.0.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let ids_part = format!("new entity ids [{ids_text}]");
    assert_message(
        message,
        &[
            "refreshed `Legend 1` titled `Room Types`",
            "at (12.5, -7.25)",
            "old entries 2 -> new entries 3",
            "old entities 5 -> new entities 7",
            &ids_part,
            "matched by name",
        ],
    );
    assert!(!message.contains("candidates matched"), "{message}");

    // One undo restores every old row and the old BIM identity (name, psets
    // and record); the new rows and identity disappear.
    h.step(CommandId::Undo);
    assert_eq!(h.undo_depth(), undo_before);
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 2));
    assert_eq!(h.drawing().entities().count(), rows_before);
    assert_removed(&h, &new_ids);
    assert_eq!(text_rows(&h, &old_ids), old_texts);
    assert_eq!(h.drawing().bim_element(old_ids[0]), Some(&old_element));

    // Redo restores the new table.
    h.step(CommandId::Redo);
    assert_eq!(h.undo_depth(), undo_before + 1);
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 3));
    assert_removed(&h, &old_ids);
    for id in &new_ids {
        assert!(h.drawing().entity(*id).is_some());
    }
    assert_refreshed_identity(h.drawing(), &new_ids, &old_element, 3);
}

#[test]
fn legendrefresh_matches_name_then_title_lowest_id_spaces_and_64_char_boundary() {
    let mut h = legend_harness(defs(&[(
        "type:rvt-family:Family A:Type A",
        "Type A",
        "Family A",
    )]));
    let run_legend = |h: &mut Harness, x: f64, title: &str| {
        h.run(CommandId::Legend, legend_payload(x, 0.0, Some(title)))
            .expect("LEGEND")
    };
    let a_ids = ids_of(&run_legend(&mut h, 0.0, "Shared Title"));
    let b_ids = ids_of(&run_legend(&mut h, 40.0, "Shared Title"));
    let c_ids = ids_of(&run_legend(&mut h, 80.0, "Legend 1"));
    let a_old = h
        .drawing()
        .bim_element(a_ids[0])
        .expect("a identity")
        .clone();
    assert_eq!(
        h.drawing().bim_element(a_ids[0]).unwrap().name.as_deref(),
        Some("Legend 1")
    );
    assert_eq!(
        h.drawing().bim_element(b_ids[0]).unwrap().name.as_deref(),
        Some("Legend 2")
    );
    assert_eq!(
        h.drawing().bim_element(c_ids[0]).unwrap().name.as_deref(),
        Some("Legend 3")
    );
    let b_before = text_rows(&h, &b_ids);
    let c_before = text_rows(&h, &c_ids);

    // Two legends are titled `Shared Title`; the lowest entity id (A) wins.
    let revision_before = revision(&h.app);
    let outcome = h
        .run(CommandId::LegendRefresh, refresh("Shared Title"))
        .expect("refresh by title");
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 1));
    let new_a_ids = ids_of(&outcome);
    assert_eq!(new_a_ids.len(), 3, "title + 1 row x 2");
    assert_removed(&h, &a_ids);
    assert_eq!(
        text_values(&h, &new_a_ids),
        vec!["Shared Title", "Family A: Type A"]
    );
    assert_refreshed_identity(h.drawing(), &new_a_ids, &a_old, 1);
    let message = &outcome.diagnostics[0].message;
    assert_eq!(outcome.diagnostics[0].code, "legendrefresh.applied");
    let candidates = format!(
        "2 candidates matched, selected lowest entity id {}",
        a_ids[0].0
    );
    assert_message(
        message,
        &[
            "matched by title",
            &candidates,
            "old entries 1 -> new entries 1",
            "old entities 3 -> new entities 3",
        ],
    );
    // B and C are untouched.
    assert_eq!(text_rows(&h, &b_ids), b_before);
    assert_eq!(text_rows(&h, &c_ids), c_before);

    // `Legend 1` matches A by name; C's Title `Legend 1` is only in the
    // second tier, so the name match is unique and noted as such.
    let outcome = h
        .run(CommandId::LegendRefresh, refresh("Legend 1"))
        .expect("refresh by name over title tier");
    let second_a_ids = ids_of(&outcome);
    assert_eq!(second_a_ids.len(), 3);
    assert_removed(&h, &new_a_ids);
    assert_eq!(text_rows(&h, &b_ids), b_before);
    assert_eq!(text_rows(&h, &c_ids), c_before);
    assert_refreshed_identity(h.drawing(), &second_a_ids, &a_old, 1);
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("matched by name"), "{message}");
    assert!(!message.contains("candidates matched"), "{message}");

    // Leading/trailing whitespace in the name is trimmed before lookup.
    let outcome = h
        .run(CommandId::LegendRefresh, refresh("  Legend 1  "))
        .expect("padded name");
    let third_a_ids = ids_of(&outcome);
    assert_eq!(third_a_ids.len(), 3);
    assert_refreshed_identity(h.drawing(), &third_a_ids, &a_old, 1);
    assert!(outcome.diagnostics[0].message.contains("matched by name"));

    // A 64-character title is accepted as a refresh name (boundary), matched
    // through the Title pset and rebuilt with its auto name preserved.
    let max_name = "y".repeat(64);
    let d_ids = ids_of(&run_legend(&mut h, 120.0, max_name.as_str()));
    let d_old = h
        .drawing()
        .bim_element(d_ids[0])
        .expect("d identity")
        .clone();
    assert_eq!(d_old.name.as_deref(), Some("Legend 4"));
    let outcome = h
        .run(CommandId::LegendRefresh, refresh(max_name.as_str()))
        .expect("64-char name");
    let refreshed = ids_of(&outcome);
    assert_eq!(refreshed.len(), 3);
    assert_removed(&h, &d_ids);
    assert_refreshed_identity(h.drawing(), &refreshed, &d_old, 1);
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("matched by title"), "{message}");
    assert!(!message.contains("candidates matched"), "{message}");
}

#[test]
fn legendrefresh_rebuilds_when_entries_match_and_follows_added_and_removed_definitions() {
    let mut h = legend_harness(defs(&[
        ("type:rvt-family:Family A:Type A", "Type A", "Family A"),
        ("type:rvt-family:Family B:Type B", "Type B", "Family B"),
    ]));
    let created = h
        .run(
            CommandId::Legend,
            legend_payload(10.0, 20.0, Some("Counts")),
        )
        .expect("LEGEND");
    let old_ids = ids_of(&created);
    assert_eq!(old_ids.len(), 5, "title + 2 rows x 2");
    let old_texts = text_rows(&h, &old_ids);
    let old_element = h
        .drawing()
        .bim_element(old_ids[0])
        .expect("old identity")
        .clone();

    // No definition changed and the refreshed counts equal the old counts, yet
    // the table is rebuilt with fresh ids.
    let revision_before = revision(&h.app);
    let undo_before = h.undo_depth();
    let outcome = h
        .run(CommandId::LegendRefresh, refresh("Legend 1"))
        .expect("identical refresh");
    assert_eq!(revision(&h.app), Revision(revision_before.0 + 1));
    assert_eq!(h.undo_depth(), undo_before + 1);
    let first_ids = ids_of(&outcome);
    assert_eq!(first_ids.len(), 5);
    assert!(first_ids.iter().all(|id| !old_ids.contains(id)));
    assert_removed(&h, &old_ids);
    assert_eq!(text_rows(&h, &first_ids), old_texts);
    assert_refreshed_identity(h.drawing(), &first_ids, &old_element, 2);
    let message = &outcome.diagnostics[0].message;
    assert_message(
        message,
        &[
            "old entries 2 -> new entries 2",
            "old entities 5 -> new entities 5",
            "matched by name",
        ],
    );

    // Adding a third Type definition grows the table to 7 entities.
    set_definitions(
        &mut h,
        defs(&[
            ("type:rvt-family:Family A:Type A", "Type A", "Family A"),
            ("type:rvt-family:Family B:Type B", "Type B", "Family B"),
            ("type:rvt-family:Family C:Type C", "Type C", "Family C"),
        ]),
    );
    let outcome = h
        .run(CommandId::LegendRefresh, refresh("Legend 1"))
        .expect("refresh after adding a definition");
    let second_ids = ids_of(&outcome);
    assert_eq!(second_ids.len(), 7, "title + 3 rows x 2");
    assert_removed(&h, &first_ids);
    assert_eq!(
        text_values(&h, &second_ids),
        vec![
            "Counts",
            "Family A: Type A",
            "Family B: Type B",
            "Family C: Type C"
        ]
    );
    let message = &outcome.diagnostics[0].message;
    assert_message(
        message,
        &[
            "old entries 2 -> new entries 3",
            "old entities 5 -> new entities 7",
        ],
    );
    assert_refreshed_identity(h.drawing(), &second_ids, &old_element, 3);

    // Removing a Type definition shrinks the table back to 5 entities.
    set_definitions(
        &mut h,
        defs(&[
            ("type:rvt-family:Family A:Type A", "Type A", "Family A"),
            ("type:rvt-family:Family C:Type C", "Type C", "Family C"),
        ]),
    );
    let outcome = h
        .run(CommandId::LegendRefresh, refresh("Legend 1"))
        .expect("refresh after removing a definition");
    let third_ids = ids_of(&outcome);
    assert_eq!(third_ids.len(), 5, "title + 2 rows x 2");
    assert_removed(&h, &second_ids);
    assert_eq!(
        text_values(&h, &third_ids),
        vec!["Counts", "Family A: Type A", "Family C: Type C"]
    );
    let message = &outcome.diagnostics[0].message;
    assert_message(
        message,
        &[
            "old entries 3 -> new entries 2",
            "old entities 7 -> new entities 5",
        ],
    );
    assert_refreshed_identity(h.drawing(), &third_ids, &old_element, 2);
}

#[test]
fn legendrefresh_refuses_bad_names_payload_target_records_and_empty_definitions() {
    let mut h = legend_harness(defs(&[
        ("type:rvt-family:Family A:Type A", "Type A", "Family A"),
        ("type:rvt-family:Family B:Type B", "Type B", "Family B"),
    ]));
    h.run(
        CommandId::Legend,
        legend_payload(0.0, 0.0, Some("Room Types")),
    )
    .expect("LEGEND");

    let long_name = "x".repeat(65);
    let cases = [
        (CommandPayload::None, "legendrefresh.payload"),
        (legend_payload(5.0, 5.0, None), "legendrefresh.payload"),
        (refresh(""), "legendrefresh.name"),
        (refresh("   "), "legendrefresh.name"),
        (refresh(&long_name), "legendrefresh.name"),
        (refresh("Bad\nName"), "legendrefresh.name"),
        (refresh("Bad\u{7f}Name"), "legendrefresh.name"),
        (refresh("Bad\u{85}Name"), "legendrefresh.name"),
        (refresh("Legend 9"), "legendrefresh.not_found"),
        (refresh("No Such Title"), "legendrefresh.not_found"),
    ];
    for (payload, marker) in cases {
        h.refuse(CommandId::LegendRefresh, payload, marker);
    }

    // Legacy table: the `Legend Data` pset is absent.
    let mut legacy = legend_fixture_with(|element| {
        element.psets.retain(|set| set.name != "Legend Data");
    });
    legacy.refuse(
        CommandId::LegendRefresh,
        refresh("Legend 1"),
        "legendrefresh.legacy",
    );

    // Malformed `Legend Data` records and inconsistent stored counts: a bad
    // token, wrong EntityCount, wrong EntryCount, a duplicated id, a record
    // not starting with the target id, and a non-contiguous chunk list.
    let mutators: Vec<fn(&mut BimElement)> = vec![
        |e| {
            set_prop(
                e,
                "Legend Data",
                "Entities",
                BimValue::Text("not-an-id".into()),
            )
        },
        |e| set_prop(e, "Legend Data", "EntityCount", BimValue::Integer(99)),
        |e| set_prop(e, "Dimensions", "EntryCount", BimValue::Integer(99)),
        |e| {
            replace_record_ids(
                e,
                |ids| vec![ids[0].into(), ids[0].into(), ids[2].into()],
                3,
            )
        },
        |e| replace_record_ids(e, |ids| ids[1..].iter().map(|s| s.to_string()).collect(), 2),
        |e| {
            let set = e
                .psets
                .iter_mut()
                .find(|s| s.name == "Legend Data")
                .unwrap();
            set.properties.push(BimProperty {
                name: "Entities 3".into(),
                value: BimValue::Text("1".into()),
            });
        },
    ];
    for mutate in mutators {
        let mut bad = legend_fixture_with(mutate);
        bad.refuse(
            CommandId::LegendRefresh,
            refresh("Legend 1"),
            "legendrefresh.table",
        );
    }

    // A recorded entity that no longer exists in the drawing.
    let mut fixture = legend_harness(defs(&[(
        "type:rvt-family:Family A:Type A",
        "Type A",
        "Family A",
    )]));
    let created = fixture
        .run(CommandId::Legend, legend_payload(0.0, 0.0, Some("Missing")))
        .expect("LEGEND");
    let missing = *ids_of(&created).last().expect("last row");
    let entities = entities_of(&fixture)
        .into_iter()
        .filter(|entity| entity.id != missing)
        .collect();
    let mut broken = Harness::with(entities, bims_of(&fixture));
    broken.refuse(
        CommandId::LegendRefresh,
        refresh("Legend 1"),
        "legendrefresh.table",
    );

    // No loaded `Type` definition left (only a non-Type row, or no rows at
    // all): the same `legend.empty` refusal as `LEGEND`, zero writes.
    let mut only_level = BimDefinitions::new();
    only_level.insert(level_row()).expect("level row");
    set_definitions(&mut h, only_level);
    h.refuse(
        CommandId::LegendRefresh,
        refresh("Legend 1"),
        "legend.empty",
    );
    set_definitions(&mut h, BimDefinitions::new());
    h.refuse(
        CommandId::LegendRefresh,
        refresh("Room Types"),
        "legend.empty",
    );
}

#[test]
fn legend_records_chunked_entity_ids_over_the_string_budget_and_refresh_reads_them() {
    // 60 Type rows => 121 legend entities. With 39-digit entity ids the joined
    // id text is over 4 KiB, so `Legend Data` must spill into `Entities 2`
    // (and further chunks) at id boundaries.
    let mut definitions = BimDefinitions::new();
    for index in 0..60 {
        let id = format!("type:rvt-family:Family {index:02}:Type {index:02}");
        let name = format!("Type {index:02}");
        let family = format!("Family {index:02}");
        definitions
            .insert(type_row(id.as_str(), name.as_str(), Some(family.as_str())))
            .expect("fixture type row");
    }
    let base = u128::MAX - 10_000;
    let mut h = Harness::with(
        vec![line_entity(base, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))],
        Vec::new(),
    );
    set_definitions(&mut h, definitions);
    let created = h
        .run(CommandId::Legend, legend_payload(0.0, 0.0, Some("Big")))
        .expect("LEGEND");
    let ids = ids_of(&created);
    assert_eq!(ids.len(), 121, "title + 60 rows x 2");
    let element = h.drawing().bim_element(ids[0]).expect("identity").clone();
    assert_eq!(
        element.pset_value("Legend Data", "EntityCount"),
        Some(&BimValue::Integer(121))
    );
    let first = element
        .pset_text("Legend Data", "Entities")
        .expect("first chunk");
    let second = element
        .pset_text("Legend Data", "Entities 2")
        .expect("overflow chunk");
    assert!(first.len() <= cad_db::BIM_MAX_STRING_BYTES);
    assert!(second.len() <= cad_db::BIM_MAX_STRING_BYTES);
    assert!(element.pset_text("Legend Data", "Entities 3").is_none());
    // The split happens at an id boundary: every comma-separated token parses
    // as a whole decimal id, and joining the chunks restores the record.
    let joined = format!("{first},{second}");
    let recorded: Vec<EntityId> = joined
        .split(',')
        .map(|part| EntityId(part.parse::<u128>().expect("whole decimal id")))
        .collect();
    assert_eq!(recorded, ids);

    // The chunked record is read back by LEGENDREFRESH: the old 121 rows are
    // replaced by 121 fresh rows, still chunked.
    let outcome = h
        .run(CommandId::LegendRefresh, refresh("Legend 1"))
        .expect("refresh with a chunked record");
    let new_ids = ids_of(&outcome);
    assert_eq!(new_ids.len(), 121);
    assert!(new_ids.iter().all(|id| !ids.contains(id)));
    assert_removed(&h, &ids);
    let element = assert_refreshed_identity(h.drawing(), &new_ids, &element, 60);
    let refreshed_chunks = element
        .psets
        .iter()
        .find(|set| set.name == "Legend Data")
        .expect("Legend Data pset")
        .properties
        .iter()
        .filter(|property| property.name.starts_with("Entities"))
        .count();
    assert!(refreshed_chunks >= 2, "the refreshed record still spills");
    assert_eq!(outcome.diagnostics[0].code, "legendrefresh.applied");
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

fn add_definition(app: &mut Application, document: DocumentId, row: BimDefinition) {
    let document = app
        .workspace
        .documents
        .get_mut(&document)
        .expect("document");
    let drawing = Arc::make_mut(&mut document.drawing);
    let mut definitions = drawing.bim_definitions().clone();
    definitions.insert(row).expect("definition row");
    drawing
        .apply_bim_definitions(definitions, cad_domain::TransactionId(9002), "fixture")
        .expect("valid definition table");
}

#[test]
fn legendrefresh_round_trips_through_snapshot_and_reopen() {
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
    builder
        .set_bim_definitions(defs(&[
            ("type:rvt-family:Family A:Type A", "Type A", "Family A"),
            ("type:rvt-family:Family B:Type B", "Type B", "Family B"),
        ]))
        .unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());

    host_run(
        &mut host,
        CommandId::Legend,
        legend_payload(20.0, 10.0, Some("Round Trip")),
    )
    .expect("LEGEND");
    let (old_ids, old_element) = {
        let db = &host.application.workspace.documents[&document].drawing;
        let element = db
            .bim_elements()
            .values()
            .find(|element| element.category.as_deref() == Some("legend"))
            .expect("legend identity");
        assert_eq!(element.name.as_deref(), Some("Legend 1"));
        (recorded_ids(element), element.clone())
    };
    assert_eq!(old_ids.len(), 5, "title + 2 rows x 2");

    // Add one Type definition after the legend was created, then snapshot and
    // reopen before refreshing.
    add_definition(
        &mut host.application,
        document,
        type_row(
            "type:rvt-family:Family C:Type C",
            "Type C",
            Some("Family C"),
        ),
    );

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("legendrefresh.ymodel".into()),
        )
        .expect("install");

    let outcome = host_run(
        &mut reopened,
        CommandId::LegendRefresh,
        refresh("Round Trip"),
    )
    .expect("LEGENDREFRESH after reopen");
    let new_ids = ids_of(&outcome);
    assert_eq!(new_ids.len(), 7, "title + 3 rows x 2");
    let db = &reopened.application.workspace.documents[&reopened.document_id].drawing;
    for id in &old_ids {
        assert!(db.entity(*id).is_none());
        assert!(db.bim_element(*id).is_none());
    }
    for (index, id) in new_ids.iter().enumerate() {
        let entity = db.entity(*id).expect("new row");
        assert_eq!((entity.layer, entity.space), (LayerId(0), SpaceId::Model));
        assert_eq!(db.bim_element(*id).is_some(), index == 0);
    }
    assert_refreshed_identity(db, &new_ids, &old_element, 3);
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
            "Family A: Type A",
            "Family B: Type B",
            "Family C: Type C"
        ]
    );
    let applied = &outcome.diagnostics[0];
    assert_eq!(applied.code, "legendrefresh.applied");
    let message = &applied.message;
    assert_message(
        message,
        &[
            "refreshed `Legend 1` titled `Round Trip`",
            "matched by title",
        ],
    );
    assert_message(
        message,
        &[
            "old entries 2 -> new entries 3",
            "old entities 5 -> new entities 7",
        ],
    );
}
