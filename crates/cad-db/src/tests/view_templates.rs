//! Document-level view templates (`tables/view-templates.json`, minor 106).
//!
//! One whole-slot write is one revision with only `TableKind::ViewTemplates`
//! dirty; an identical write is refused as `viewtemplates.no_change`; the
//! snapshot writes the table only when a table exists; and the strict row-array
//! codec refuses malformed, extra, unsorted, duplicate or empty rows instead of
//! dropping the templates.

use cad_domain::{
    DatabaseId, DocumentIdentity, Revision, TransactionId, UnitContext, ViewCrop, ViewRange,
};

use super::*;

fn empty_db() -> DrawingDatabase {
    DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("an empty database")
}

fn range() -> ViewRange {
    ViewRange {
        top: 2400.0,
        cut: 1200.0,
        bottom: 0.0,
        depth: -1200.0,
        crop: Some(ViewCrop {
            min_x: -500.0,
            min_y: -500.0,
            max_x: 500.0,
            max_y: 500.0,
        }),
    }
}

fn template(name: &str) -> ViewTemplate {
    ViewTemplate::new(
        name,
        "SHADED",
        true,
        false,
        Some("1:100".into()),
        Some(range()),
    )
    .expect("valid template")
}

fn detail_template(name: &str, detail_level: &str) -> ViewTemplate {
    ViewTemplate::new_with_detail_level(
        name,
        "SHADED",
        true,
        false,
        Some("1:100".into()),
        Some(range()),
        Some(detail_level.into()),
    )
    .expect("valid template")
}

fn table(templates: Vec<ViewTemplate>) -> ViewTemplates {
    ViewTemplates::new(templates).expect("valid table")
}

fn snapshot(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}

#[test]
fn an_empty_document_has_no_view_template_table() {
    let db = empty_db();
    assert_eq!(db.view_templates(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_view_templates());
    assert!(snapshot.tables.get(TableKind::ViewTemplates).is_none());
}

#[test]
fn a_view_template_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let next = table(vec![template("Plan 1:100")]);
    let changes = db
        .apply_view_templates(next.clone(), TransactionId(1), "VIEWTEMPLATE SAVE")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::ViewTemplates));
    assert!(!changes.scope.header);
    assert_eq!(db.view_templates(), Some(next));
}

#[test]
fn a_view_template_table_round_trips_through_the_snapshot() {
    let mut db = empty_db();
    let next = table(vec![
        template("Plan 1:100"),
        ViewTemplate::new("Model", "WIREFRAME", false, true, None, None).expect("valid template"),
    ]);
    db.apply_view_templates(next.clone(), TransactionId(1), "VIEWTEMPLATE SAVE")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_view_templates());
    let rows = snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .expect("table entry");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        serde_json::json!({
            "name": "Model",
            "visual_style": "WIREFRAME",
            "shadows_enabled": false,
            "shadows_cast": true,
            "scale": null,
            "view_range": null
        })
    );
    assert_eq!(
        rows[1],
        serde_json::json!({
            "name": "Plan 1:100",
            "visual_style": "SHADED",
            "shadows_enabled": true,
            "shadows_cast": false,
            "scale": "1:100",
            "view_range": {
                "top": 2400.0,
                "cut": 1200.0,
                "bottom": 0.0,
                "depth": -1200.0,
                "crop": { "min_x": -500.0, "min_y": -500.0, "max_x": 500.0, "max_y": 500.0 }
            }
        })
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.view_templates(), Some(next));
}

#[test]
fn a_view_template_table_is_sorted_by_name() {
    let table = table(vec![template("Zeta"), template("Alpha")]);
    let names: Vec<&str> = table.templates.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["Alpha", "Zeta"]);
}

#[test]
fn an_identical_write_is_refused_and_writes_nothing() {
    let mut db = empty_db();
    let next = table(vec![template("Plan")]);
    db.apply_view_templates(next.clone(), TransactionId(1), "VIEWTEMPLATE SAVE")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_view_templates(next, TransactionId(2), "same")
        .expect_err("the table is already this table");
    assert!(
        format!("{error:?}").contains("viewtemplates.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn a_patch_replays_the_whole_slot_with_its_sides_swapped() {
    let mut db = empty_db();
    let next = table(vec![template("Plan")]);
    let patch = ViewTemplatesPatch {
        before: None,
        after: Some(next.clone()),
    };
    db.apply_view_templates_patches(
        std::slice::from_ref(&patch),
        TransactionId(1),
        "VIEWTEMPLATE SAVE",
    )
    .expect("forward");
    assert_eq!(db.view_templates(), Some(next.clone()));
    db.apply_view_templates_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .expect("inverse");
    assert_eq!(db.view_templates(), None);
    // Redo is the ordinary forward replay: before (None) is the current slot.
    db.apply_view_templates_patches(std::slice::from_ref(&patch), TransactionId(3), "redo")
        .expect("redo");
    assert_eq!(db.view_templates(), Some(next.clone()));
    // Replaying the same forward patch now that the slot already holds its
    // after side is stale: before (None) no longer matches the table.
    let revision = db.revision();
    let stale = db
        .apply_view_templates_patches(
            std::slice::from_ref(&patch),
            TransactionId(4),
            "already applied",
        )
        .expect_err("stale before slot");
    assert!(
        format!("{stale:?}").contains("viewtemplates.stale_patch"),
        "{stale:?}"
    );
    assert_eq!(db.revision(), revision);
    assert_eq!(db.view_templates(), Some(next.clone()));
}

#[test]
fn the_builder_installs_a_decoded_table() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let next = table(vec![template("Plan")]);
    builder
        .set_view_templates(Some(next.clone()))
        .expect("builder setter");
    let db = builder.finish().expect("finish");
    assert_eq!(db.view_templates(), Some(next));
}

#[test]
fn malformed_view_template_rows_are_refused() {
    let mut db = empty_db();
    let next = table(vec![template("Plan")]);
    db.apply_view_templates(next, TransactionId(1), "seed")
        .unwrap();
    let db_snapshot = snapshot(&db);
    let row = db_snapshot.tables.get(TableKind::ViewTemplates).unwrap()[0].clone();

    let mut empty_table = snapshot(&db);
    empty_table.tables.set(TableKind::ViewTemplates, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/view-templates.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&db);
    let mut bad_row = row.clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::ViewTemplates, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(
        format!("{error:?}").contains("tables/view-templates.json"),
        "{error:?}"
    );

    let good = serde_json::json!({
        "name": "Plan",
        "visual_style": "SHADED",
        "shadows_enabled": true,
        "shadows_cast": false,
        "scale": null,
        "view_range": null
    });
    for (label, bad) in [
        (
            "missing key",
            serde_json::json!({
                "name": "Plan",
                "visual_style": "SHADED",
                "shadows_enabled": true,
                "shadows_cast": false,
                "scale": null
            }),
        ),
        (
            "bad visual style",
            serde_json::json!({
                "name": "Plan",
                "visual_style": "shaded",
                "shadows_enabled": true,
                "shadows_cast": false,
                "scale": null,
                "view_range": null
            }),
        ),
        (
            "bad name",
            serde_json::json!({
                "name": " bad",
                "visual_style": "SHADED",
                "shadows_enabled": true,
                "shadows_cast": false,
                "scale": null,
                "view_range": null
            }),
        ),
        (
            "bad shadows type",
            serde_json::json!({
                "name": "Plan",
                "visual_style": "SHADED",
                "shadows_enabled": 1,
                "shadows_cast": false,
                "scale": null,
                "view_range": null
            }),
        ),
        (
            "bad scale type",
            serde_json::json!({
                "name": "Plan",
                "visual_style": "SHADED",
                "shadows_enabled": true,
                "shadows_cast": false,
                "scale": 100,
                "view_range": null
            }),
        ),
        (
            "bad range order",
            serde_json::json!({
                "name": "Plan",
                "visual_style": "SHADED",
                "shadows_enabled": true,
                "shadows_cast": false,
                "scale": null,
                "view_range": { "top": 0.0, "cut": 10.0, "bottom": 0.0, "depth": 0.0, "crop": null }
            }),
        ),
        (
            "bad crop extent",
            serde_json::json!({
                "name": "Plan",
                "visual_style": "SHADED",
                "shadows_enabled": true,
                "shadows_cast": false,
                "scale": null,
                "view_range": {
                    "top": 10.0, "cut": 5.0, "bottom": 0.0, "depth": 0.0,
                    "crop": { "min_x": 0.0, "min_y": 0.0, "max_x": 0.0, "max_y": 1.0 }
                }
            }),
        ),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot.tables.set(TableKind::ViewTemplates, vec![bad]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/view-templates.json"),
            "{label}: {error:?}"
        );
    }

    for (label, rows) in [
        ("duplicate names", vec![good.clone(), good.clone()]),
        (
            "unsorted names",
            vec![
                serde_json::json!({
                    "name": "Zeta",
                    "visual_style": "SHADED",
                    "shadows_enabled": true,
                    "shadows_cast": false,
                    "scale": null,
                    "view_range": null
                }),
                good.clone(),
            ],
        ),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot.tables.set(TableKind::ViewTemplates, rows);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/view-templates.json"),
            "{label}: {error:?}"
        );
    }
}

#[test]
fn detail_level_round_trips_and_old_rows_omit_the_key() {
    let mut db = empty_db();
    let old = template("Old");
    let old_row = old.to_json();
    assert!(
        old_row.get("detail_level").is_none(),
        "an old row never writes detail_level: {old_row}"
    );
    assert_eq!(
        ViewTemplate::from_json(&old_row).expect("old row"),
        old,
        "a row without detail_level decodes as None"
    );
    for level in ["coarse", "medium", "fine"] {
        let template = detail_template("Plan", level);
        let row = template.to_json();
        assert_eq!(row["detail_level"], serde_json::json!(level));
        assert_eq!(
            ViewTemplate::from_json(&row).expect("detail row round-trip"),
            template
        );
    }

    let with_detail = table(vec![old.clone(), detail_template("Plan", "fine")]);
    assert!(with_detail.has_detail_level());
    db.apply_view_templates(with_detail.clone(), TransactionId(1), "detail")
        .expect("apply");
    let snapshot = snapshot(&db);
    assert!(snapshot.has_view_template_detail_level());
    let rows = snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .expect("table entry");
    assert!(rows[0].get("detail_level").is_none(), "{:?}", rows[0]);
    assert_eq!(rows[1]["detail_level"], serde_json::json!("fine"));
    let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("load");
    assert_eq!(loaded.view_templates(), Some(with_detail.clone()));

    let plain = table(vec![old]);
    assert!(!plain.has_detail_level());
    let mut plain_db = empty_db();
    plain_db
        .apply_view_templates(plain, TransactionId(1), "old rows")
        .expect("apply old rows");
    let plain_snapshot = snapshot(&plain_db);
    assert!(plain_snapshot.has_view_templates());
    assert!(!plain_snapshot.has_view_template_detail_level());
}

#[test]
fn invalid_detail_level_tokens_are_refused_by_the_codec() {
    let good = serde_json::json!({
        "name": "Plan",
        "visual_style": "SHADED",
        "shadows_enabled": true,
        "shadows_cast": false,
        "scale": null,
        "view_range": null
    });
    for bad in [
        serde_json::json!("FINE"),
        serde_json::json!("high"),
        serde_json::json!(""),
        serde_json::Value::Null,
        serde_json::json!(1),
        serde_json::json!(["fine"]),
        serde_json::json!({ "token": "fine" }),
    ] {
        let mut row = good.clone();
        row.as_object_mut()
            .unwrap()
            .insert("detail_level".into(), bad.clone());
        let error =
            ViewTemplate::from_json(&row).expect_err(&format!("{bad} is not a valid detail_level"));
        let text = format!("{error:?}");
        assert!(
            text.contains("viewtemplates.invalid") && text.contains("detail_level"),
            "{bad}: {text}"
        );
    }

    let mut db = empty_db();
    db.apply_view_templates(
        table(vec![detail_template("Plan", "medium")]),
        TransactionId(1),
        "seed",
    )
    .unwrap();
    let mut bad_row = snapshot(&db).tables.get(TableKind::ViewTemplates).unwrap()[0].clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("detail_level".into(), serde_json::json!("FINE"));
    let mut bad_snapshot = snapshot(&db);
    bad_snapshot
        .tables
        .set(TableKind::ViewTemplates, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&bad_snapshot).expect_err("bad detail token");
    assert!(
        format!("{error:?}").contains("tables/view-templates.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&db);
    let mut row = extra.tables.get(TableKind::ViewTemplates).unwrap()[0].clone();
    row.as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::ViewTemplates, vec![row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown key still refused");
    assert!(
        format!("{error:?}").contains("tables/view-templates.json"),
        "{error:?}"
    );
}

#[test]
fn detail_level_participates_in_noop_and_patch_inverse() {
    let mut db = empty_db();
    let coarse = table(vec![detail_template("Plan", "coarse")]);
    db.apply_view_templates(coarse.clone(), TransactionId(1), "first")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_view_templates(coarse, TransactionId(2), "same")
        .expect_err("identical detail content is a no-op");
    assert!(
        format!("{error:?}").contains("viewtemplates.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);

    let before = db.view_templates();
    let fine = table(vec![detail_template("Plan", "fine")]);
    let patch = ViewTemplatesPatch {
        before: before.clone(),
        after: Some(fine.clone()),
    };
    db.apply_view_templates_patches(
        std::slice::from_ref(&patch),
        TransactionId(3),
        "detail change",
    )
    .expect("forward");
    assert_eq!(db.view_templates(), Some(fine.clone()));
    assert_eq!(
        db.view_templates()
            .unwrap()
            .get("Plan")
            .unwrap()
            .detail_level
            .as_deref(),
        Some("fine")
    );
    db.apply_view_templates_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(4),
        "undo",
    )
    .expect("inverse");
    assert_eq!(db.view_templates(), before);
    assert_eq!(
        db.view_templates()
            .unwrap()
            .get("Plan")
            .unwrap()
            .detail_level
            .as_deref(),
        Some("coarse")
    );
}
