//! Round-8 BIM area color scheme: `COLORSCHEME <label> <min> <max> <color>`
//! and `COLORFILLLEGEND` scheme colors.
//!
//! The command upserts one rule in the document's `"Area"` scheme
//! (`tables/color-schemes.json`, `.ymodel` minor 104): replacing a rule with
//! the same label, inserting a new label, and keeping the list sorted by
//! `(min, label)`. The contracts cover the initial absent state, writing and
//! normalizing a rule, replacement, sorting, the identical-value no-op, the
//! snapshot save/reopen round trip, strict row decoding, every refusal (bad
//! payload/label/min/max/color) leaving the document, revision and undo depth
//! untouched, and the `COLORFILLLEGEND` swatch colors (scheme rule when one
//! matches, fixed palette otherwise). The lower-minor archive gate is covered at
//! the store layer (`crates/cad-store-zip/tests/color_scheme_minor.rs`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{entity_count, undo_depth};
use super::bim_r2_legend::{
    bim_element, legend, line_entity, real_area_pset, Harness, PALETTE_FIRST, PALETTE_SECOND,
};
use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    ColorScheme, ColorSchemeRule, DrawingDatabase, DrawingDatabaseBuilder, Layer, TableKind,
};
use std::sync::Arc;

fn scheme_payload(label: &str, min: f64, max: f64, color: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ColorScheme(ColorSchemeInput {
        label: label.to_string(),
        min,
        max,
        color: color.to_string(),
    }))
}

fn empty_fixture() -> (Application, SessionState) {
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

fn run(
    app: &mut Application,
    session: &mut SessionState,
    label: &str,
    min: f64,
    max: f64,
    color: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::ColorScheme,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: scheme_payload(label, min, max, color),
        },
    )
}

fn stored(app: &Application) -> Option<ColorScheme> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .color_schemes()
}

fn snapshot(app: &Application) -> cad_db::DocumentSnapshot {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .snapshot(
            cad_domain::UnitContext::drawing_units(),
            cad_domain::DocumentIdentity::Temporary(1),
            Vec::new(),
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
        )
        .expect("snapshot")
}

fn diagnostic_message(outcome: &CommandOutcome, code: &str) -> String {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic {code}"))
        .message
        .clone()
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn expected_scheme(rules: Vec<ColorSchemeRule>) -> ColorScheme {
    ColorScheme::new("Area", rules).expect("valid scheme")
}

fn rule(label: &str, min: f64, max: f64, color: &str) -> ColorSchemeRule {
    ColorSchemeRule::new(label, min, max, color).expect("valid rule")
}

#[test]
fn a_fresh_document_has_no_color_scheme_table() {
    let (app, _session) = empty_fixture();
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(!snapshot.has_color_scheme());
    assert!(snapshot.tables.get(TableKind::ColorScheme).is_none());
}

#[test]
fn setting_a_rule_writes_the_area_scheme_and_normalizes_values() {
    let (mut app, mut session) = empty_fixture();
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, " Small ", 0.0, 10.0, "3c6e9a").expect("COLORSCHEME");
    let message = diagnostic_message(&outcome, "colorscheme.applied");
    assert!(message.contains("Small"), "{message}");
    assert!(message.contains('0'), "{message}");
    assert!(message.contains("10"), "{message}");
    assert!(message.contains("#3C6E9A"), "{message}");
    assert!(message.contains("1 rule"), "{message}");
    let expected = expected_scheme(vec![rule("Small", 0.0, 10.0, "#3C6E9A")]);
    assert_eq!(stored(&app), Some(expected));
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let snapshot = snapshot(&app);
    assert!(snapshot.has_color_scheme());
    let rows = snapshot
        .tables
        .get(TableKind::ColorScheme)
        .expect("color scheme table");
    assert_eq!(rows.len(), 1, "the table is a singleton row");
    assert_eq!(rows[0]["name"], serde_json::json!("Area"));
    assert_eq!(
        rows[0]["rules"],
        serde_json::json!([
            { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" }
        ])
    );
    // The color scheme command does not record a drawing-undo step in this
    // slice; it changes one database revision only.
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn the_same_label_replaces_the_existing_rule() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, "Small", 0.0, 10.0, "#3C6E9A").expect("first");
    run(&mut app, &mut session, "Medium", 10.0, 20.0, "#00FF00").expect("second");
    let before = revision(&app);
    run(&mut app, &mut session, "Small", 2.0, 12.0, "#ff0000").expect("replace");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        stored(&app),
        Some(expected_scheme(vec![
            rule("Small", 2.0, 12.0, "#FF0000"),
            rule("Medium", 10.0, 20.0, "#00FF00"),
        ]))
    );
}

#[test]
fn rules_are_sorted_by_min_then_label() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, "Medium", 10.0, 20.0, "#0000FF").expect("medium");
    run(&mut app, &mut session, "Zeta", 0.0, 10.0, "#00FF00").expect("zeta");
    run(&mut app, &mut session, "Small", 0.0, 10.0, "#3C6E9A").expect("small");
    let scheme = stored(&app).expect("scheme");
    let labels: Vec<&str> = scheme.rules.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(labels, ["Small", "Zeta", "Medium"]);
}

#[test]
fn an_identical_rule_is_a_noop_that_does_not_raise_the_revision() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, "Small", 0.0, 10.0, "#3C6E9A").expect("first");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "Small", 0.0, 10.0, "#3c6e9a").expect("same");
    assert_eq!(
        revision(&app),
        before,
        "an identical color scheme writes nothing"
    );
    let message = diagnostic_message(&outcome, "colorscheme.applied");
    assert!(message.contains("nothing was written"), "{message}");
    assert!(message.contains("Small"), "{message}");
    assert!(message.contains("1 rule"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected_scheme(vec![rule("Small", 0.0, 10.0, "#3C6E9A")]))
    );
}

#[test]
fn the_color_scheme_round_trips_through_save_and_reopen() {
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
    for (label, min, max, color) in [
        ("Small", 0.0, 10.0, "#3C6E9A"),
        ("Large", 10.0, 100.0, "#FF0000"),
    ] {
        host.application
            .execute(
                &mut host.session,
                Command {
                    schema_version: 1,
                    id: CommandId::ColorScheme,
                    document,
                    viewport: host.viewport_id,
                    payload: scheme_payload(label, min, max, color),
                },
            )
            .expect("COLORSCHEME");
    }

    let snapshot = host.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::ColorScheme)
        .expect("color scheme table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], serde_json::json!("Area"));
    assert_eq!(
        rows[0]["rules"],
        serde_json::json!([
            { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" },
            { "label": "Large", "min": 10.0, "max": 100.0, "color": "#FF0000" }
        ])
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("colorscheme.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .color_schemes();
    assert_eq!(
        loaded,
        Some(expected_scheme(vec![
            rule("Small", 0.0, 10.0, "#3C6E9A"),
            rule("Large", 10.0, 100.0, "#FF0000"),
        ]))
    );
}

#[test]
fn a_snapshot_with_malformed_color_scheme_rows_is_refused() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, "Small", 0.0, 10.0, "#3C6E9A").expect("seed");
    let db = snapshot(&app);
    let row = db.tables.get(TableKind::ColorScheme).unwrap()[0].clone();

    let mut two_rows = snapshot(&app);
    two_rows
        .tables
        .set(TableKind::ColorScheme, vec![row.clone(), row.clone()]);
    let error = DrawingDatabase::from_snapshot(&two_rows).expect_err("two rows");
    assert!(
        format!("{error:?}").contains("tables/color-schemes.json"),
        "{error:?}"
    );

    let mut empty_table = snapshot(&app);
    empty_table.tables.set(TableKind::ColorScheme, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/color-schemes.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&app);
    let mut bad_row = row.clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::ColorScheme, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(
        format!("{error:?}").contains("tables/color-schemes.json"),
        "{error:?}"
    );

    for (label, bad) in [
        (
            "empty rules",
            serde_json::json!({ "name": "Area", "rules": [] }),
        ),
        (
            "wrong name",
            serde_json::json!({ "name": "Floor", "rules": [
                { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" }
            ] }),
        ),
        (
            "duplicate label",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" },
                { "label": "Small", "min": 10.0, "max": 20.0, "color": "#FF0000" }
            ] }),
        ),
        (
            "unsorted rules",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Large", "min": 10.0, "max": 100.0, "color": "#FF0000" },
                { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" }
            ] }),
        ),
        (
            "wrong color case",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3c6e9a" }
            ] }),
        ),
        (
            "bad range",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Small", "min": 10.0, "max": 10.0, "color": "#3C6E9A" }
            ] }),
        ),
    ] {
        let mut bad_snapshot = snapshot(&app);
        bad_snapshot.tables.set(TableKind::ColorScheme, vec![bad]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/color-schemes.json"),
            "{label}: {error:?}"
        );
    }
}

#[test]
fn invalid_payloads_and_values_are_refused_with_zero_writes() {
    let (mut app, mut session) = empty_fixture();
    // Seed one valid value so a refusal is checked against an existing scheme
    // as well as the absent state.
    run(&mut app, &mut session, "Small", 0.0, 10.0, "#3C6E9A").expect("seed");
    let before_revision = revision(&app);
    let entities = entity_count(&app);
    let undo = undo_depth(&app);
    let before = stored(&app);

    let too_long = "a".repeat(33);
    for label in ["   ", "bad\nname", too_long.as_str()] {
        let error = run(&mut app, &mut session, label, 0.0, 10.0, "#3C6E9A").expect_err("label");
        assert!(
            format!("{error:?}").contains("colorscheme.label"),
            "{label:?}: {error:?}"
        );
    }
    for min in [-1.0, f64::NAN, f64::INFINITY, 1_000_000_000.1] {
        let error = run(&mut app, &mut session, "Other", min, 10.0, "#3C6E9A").expect_err("min");
        assert!(
            format!("{error:?}").contains("colorscheme.min"),
            "{min}: {error:?}"
        );
    }
    for (min, max) in [(5.0, 5.0), (6.0, 5.0), (0.0, f64::NAN), (0.0, 20.0e9)] {
        let error = run(&mut app, &mut session, "Other", min, max, "#3C6E9A").expect_err("max");
        assert!(
            format!("{error:?}").contains("colorscheme.max"),
            "{min}..{max}: {error:?}"
        );
    }
    for color in ["blue", "#12345", "#GGGGGG", "1234567"] {
        let error = run(&mut app, &mut session, "Other", 0.0, 10.0, color).expect_err("color");
        assert!(
            format!("{error:?}").contains("colorscheme.color"),
            "{color:?}: {error:?}"
        );
    }
    // A payload of a different command shape is refused before any write.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::ColorScheme,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("wrong payload");
    assert!(
        format!("{error:?}").contains("colorscheme.payload"),
        "{error:?}"
    );

    assert_eq!(
        revision(&app),
        before_revision,
        "every refusal leaves the revision unchanged"
    );
    assert_eq!(entity_count(&app), entities);
    assert_eq!(undo_depth(&app), undo, "no undo step was recorded");
    assert_eq!(stored(&app), before, "the previous scheme is preserved");
    assert_eq!(
        snapshot(&app)
            .tables
            .get(TableKind::ColorScheme)
            .unwrap()
            .len(),
        1,
        "no extra row was written"
    );
}

#[test]
fn a_refusal_on_a_fresh_document_writes_no_table() {
    let (mut app, mut session) = empty_fixture();
    let error = run(&mut app, &mut session, "   ", 0.0, 10.0, "#3C6E9A").expect_err("blank label");
    assert!(format!("{error:?}").contains("colorscheme.label"));
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(snapshot.tables.get(TableKind::ColorScheme).is_none());
    assert_eq!(revision(&app), Revision(0));
}

fn room_harness(rooms: &[(&str, f64)]) -> Harness {
    let entities = vec![
        line_entity(101, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
        line_entity(102, p3(0.0, 0.0, 0.0), p3(4.0, 3.0, 0.0)),
        line_entity(103, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0)),
        line_entity(104, p3(0.0, 0.0, 0.0), p3(2.0, 3.0, 0.0)),
    ];
    let bims = rooms
        .iter()
        .enumerate()
        .map(|(index, (name, area))| {
            let id = 101 + index as u128;
            let mut element = bim_element(Some("room"), Some(name), None);
            element.psets = vec![real_area_pset(*area)];
            (id, element)
        })
        .collect();
    Harness::with(entities, bims)
}

fn swatch_colors(h: &Harness, outcome: &CommandOutcome) -> Vec<[u8; 3]> {
    // The first object is the title TEXT (there is a title in these fixtures);
    // each row then contributes swatch Mesh, name TEXT and area TEXT.
    let ids: Vec<EntityId> = outcome.objects.iter().map(|id| EntityId(id.0)).collect();
    let swatches = ids
        .iter()
        .filter(|id| {
            h.drawing()
                .entity(**id)
                .is_some_and(|entity| entity.object.type_key == crate::app_drawing::MESH_TYPE_KEY)
        })
        .copied()
        .collect::<Vec<_>>();
    swatches.iter().map(|id| h.mesh(*id).colors[0]).collect()
}

#[test]
fn colorfilllegend_uses_the_scheme_rule_color_when_one_matches() {
    let mut h = room_harness(&[("Boundary", 10.0), ("Small", 8.0)]);
    h.run(
        CommandId::ColorScheme,
        scheme_payload("Small", 0.0, 10.0, "#3c6e9a"),
    )
    .expect("Small rule");
    h.run(
        CommandId::ColorScheme,
        scheme_payload("Large", 10.0, 100.0, "#ff0000"),
    )
    .expect("Large rule");
    let outcome = h
        .run(
            CommandId::ColorFillLegend,
            legend(p3(20.0, 10.0, 0.0), Some("Room Legend")),
        )
        .expect("COLORFILLLEGEND");
    // Rows sort by name: "Boundary" (area 10 -> Large, half-open [10, 100))
    // then "Small" (area 8 -> Small, [0, 10)).
    assert_eq!(
        swatch_colors(&h, &outcome),
        vec![[0xFF, 0x00, 0x00], [0x3C, 0x6E, 0x9A]]
    );
}

#[test]
fn overlapping_scheme_rules_use_the_first_match_in_order() {
    let mut h = room_harness(&[("Room", 8.0)]);
    h.run(
        CommandId::ColorScheme,
        scheme_payload("Zeta", 0.0, 20.0, "#ff0000"),
    )
    .expect("first by label");
    h.run(
        CommandId::ColorScheme,
        scheme_payload("Alpha", 0.0, 10.0, "#00ff00"),
    )
    .expect("second by label");
    let outcome = h
        .run(
            CommandId::ColorFillLegend,
            legend(p3(20.0, 10.0, 0.0), Some("Room Legend")),
        )
        .expect("COLORFILLLEGEND");
    // Both rules have min 0; sorting by (min, label) puts Alpha first, so the
    // first matching rule is Alpha even though Zeta was written first.
    assert_eq!(swatch_colors(&h, &outcome), vec![[0x00, 0xFF, 0x00]]);
}

#[test]
fn colorfilllegend_without_a_scheme_keeps_the_fixed_palette() {
    let mut h = room_harness(&[("Lobby", 8.0), ("Office", 15.0)]);
    let outcome = h
        .run(
            CommandId::ColorFillLegend,
            legend(p3(20.0, 10.0, 0.0), Some("Room Legend")),
        )
        .expect("COLORFILLLEGEND");
    assert_eq!(
        swatch_colors(&h, &outcome),
        vec![PALETTE_FIRST, PALETTE_SECOND],
        "without a scheme the fixed palette is unchanged"
    );
}

#[test]
fn colorfilllegend_keeps_the_palette_for_an_unmatched_or_missing_scheme() {
    // No color scheme at all on a single room: palette index 0.
    let mut plain = room_harness(&[("Lobby", 8.0)]);
    let outcome = plain
        .run(
            CommandId::ColorFillLegend,
            legend(p3(20.0, 10.0, 0.0), Some("Room Legend")),
        )
        .expect("COLORFILLLEGEND");
    assert_eq!(swatch_colors(&plain, &outcome), vec![PALETTE_FIRST]);

    // A scheme whose only rule does not cover the room's area falls back to
    // the palette as well.
    let mut h = room_harness(&[("Lobby", 8.0)]);
    h.run(
        CommandId::ColorScheme,
        scheme_payload("Large", 100.0, 200.0, "#ff0000"),
    )
    .expect("Large rule");
    let outcome = h
        .run(
            CommandId::ColorFillLegend,
            legend(p3(20.0, 10.0, 0.0), Some("Room Legend")),
        )
        .expect("COLORFILLLEGEND");
    assert_eq!(swatch_colors(&h, &outcome), vec![PALETTE_FIRST]);
}
