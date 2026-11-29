#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_resource_table_is_a_plain_row_array() {
    use crate::snapshot::resources;
    use crate::TableSnapshot;

    let db = database_with_resources();
    let rows = resources::encode(&db).expect("encode");
    // Every table is a `Vec<Value>` of rows: no wrapper object, no `version`.
    assert_eq!(rows.len(), 3, "one row per resource");
    for row in &rows {
        let map = row.as_object().expect("a row object");
        assert_eq!(map.len(), 4, "key/kind/name/source only: {map:?}");
        for field in ["key", "kind", "name", "source"] {
            assert!(map.contains_key(field), "{field} is required: {map:?}");
        }
        assert!(map.get("version").is_none());
    }
    let font = rows
        .iter()
        .find(|row| row["kind"] == "font")
        .expect("the font row");
    assert_eq!(font["source"], serde_json::json!("C:/proj/fonts/arial.ttf"));
    // A row with no recorded path writes `null`, not an omitted key.
    let image = rows
        .iter()
        .find(|row| row["kind"] == "image")
        .expect("the image row");
    assert_eq!(image["source"], serde_json::Value::Null);

    let mut tables = TableSnapshot::default();
    tables.set(crate::TableKind::Resources, rows.clone());
    let (names, sources) = resources::decode(&tables).expect("decode");
    assert_eq!(
        names[&(BundledKind::Font, FONT_KEY.to_string())],
        "arial.ttf"
    );
    assert_eq!(
        names[&(BundledKind::Image, IMAGE_KEY.to_string())],
        "logo.png"
    );
    assert_eq!(
        sources[&(BundledKind::Font, FONT_KEY.to_string())],
        Some("C:/proj/fonts/arial.ttf".to_string())
    );
    assert_eq!(sources[&(BundledKind::Image, IMAGE_KEY.to_string())], None);

    // A reader also accepts `source` being absent entirely: both spellings mean
    // "no recorded path" (ADR-0040 D4).
    let mut without = rows.clone();
    for row in &mut without {
        row.as_object_mut().expect("row").remove("source");
    }
    tables.set(crate::TableKind::Resources, without);
    let (names, sources) = resources::decode(&tables).expect("decode without source");
    assert_eq!(names.len(), 3);
    assert!(sources.values().all(Option::is_none));
}
#[test]
pub(crate) fn a_duplicate_resource_name_or_key_is_refused() {
    use crate::snapshot::resources;
    use crate::TableSnapshot;

    fn row(key: &str, name: &str) -> serde_json::Value {
        serde_json::json!({ "key": key, "kind": "font", "name": name, "source": null })
    }
    let mut tables = TableSnapshot::default();

    // Two keys, one logical name: the name would resolve to two payloads.
    tables.set(
        crate::TableKind::Resources,
        vec![row(FONT_KEY, "arial.ttf"), row(OTHER_FONT_KEY, "arial.ttf")],
    );
    let error = resources::decode(&tables).expect_err("duplicate name");
    assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
    assert!(
        error.detail.contains("resource.name_conflict"),
        "{}",
        error.detail
    );
    assert!(
        error.detail.contains("tables/resources.json"),
        "{}",
        error.detail
    );

    // One key twice: the mapping is a map, not a list of claims.
    tables.set(
        crate::TableKind::Resources,
        vec![row(FONT_KEY, "arial.ttf"), row(FONT_KEY, "arial-bold.ttf")],
    );
    let error = resources::decode(&tables).expect_err("duplicate key");
    assert!(
        error.detail.contains("duplicate resource key"),
        "{}",
        error.detail
    );

    // A kind this build cannot model, and a key the format cannot name.
    tables.set(
        crate::TableKind::Resources,
        vec![serde_json::json!({
            "key": FONT_KEY, "kind": "texture", "name": "arial.ttf", "source": null })],
    );
    let error = resources::decode(&tables).expect_err("unknown kind");
    assert!(
        error.detail.contains("unknown resource kind"),
        "{}",
        error.detail
    );
    tables.set(
        crate::TableKind::Resources,
        vec![row("../escape.ttf", "arial.ttf")],
    );
    let error = resources::decode(&tables).expect_err("bad key");
    assert!(
        error.detail.contains("not a valid bundled-resource key"),
        "{}",
        error.detail
    );

    // A stray field is refused (the writer re-serializes whole rows, so an
    // unmodelled field would be dropped by the next save).
    tables.set(
        crate::TableKind::Resources,
        vec![serde_json::json!({
            "key": FONT_KEY, "kind": "font", "name": "arial.ttf",
            "source": null, "sha256": "00" })],
    );
    let error = resources::decode(&tables).expect_err("unknown field");
    assert!(error.detail.contains("unknown field"), "{}", error.detail);
}

// ---------------------------------------------------------------------------
// Load-time refusals.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_payload_without_a_table_row_or_a_row_without_bytes_refuses_the_load() {
    // (a) bytes with no logical name: nothing could reference them, and the next
    // save would drop them silently.
    let mut snapshot = snapshot_of(&database_with_resources());
    let rows = snapshot
        .tables
        .rows
        .get_mut(&crate::TableKind::Resources)
        .expect("the resource table is written");
    rows.retain(|row| row["key"] != FONT_KEY);
    let error = DrawingDatabase::from_snapshot(&snapshot).expect_err("orphan payload");
    assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
    assert!(error.detail.contains("not listed"), "{error}");

    // (b) a listed name with no payload entry: a dangling reference.
    let mut snapshot = snapshot_of(&database_with_resources());
    snapshot
        .resources
        .remove(&(BundledKind::Xref, XREF_KEY.to_string()));
    let error = DrawingDatabase::from_snapshot(&snapshot).expect_err("dangling name");
    assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
    assert!(error.detail.contains("no resources/xref"), "{error}");
}
#[test]
pub(crate) fn an_unusable_resource_in_a_snapshot_refuses_the_load() {
    // A store-side bug (or a hand-edited archive) must not put a resource the
    // format cannot name into memory: the table codec re-runs the key checks on
    // both sides (ADR-0040 D1/D12).
    let mut snapshot = snapshot_of(&database_with_resources());
    let rows = snapshot
        .tables
        .rows
        .get_mut(&crate::TableKind::Resources)
        .expect("the resource table is written");
    let image_row = rows
        .iter_mut()
        .find(|row| row["kind"] == "image")
        .expect("the image row");
    image_row["key"] = serde_json::Value::from("../escape.png");
    snapshot.resources.insert(
        (BundledKind::Image, "../escape.png".to_string()),
        Arc::from(vec![1u8]),
    );
    snapshot
        .resources
        .remove(&(BundledKind::Image, IMAGE_KEY.to_string()));

    let error = DrawingDatabase::from_snapshot(&snapshot).expect_err("refused");
    assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
    assert!(error.detail.contains("tables/resources.json"), "{error}");
    assert!(
        error.detail.contains("not a valid bundled-resource key"),
        "{error}"
    );
}
