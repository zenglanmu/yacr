#![allow(unused_imports, unused_macros)]
use super::*;

/// Encode the header variables, overriding the persisted save instants.
///
/// The save path supplies the one clock read of a durable write here so the
/// encoded bytes and the in-memory record agree, without mutating the database
/// before the write succeeds. `times` already carries the effective values (see
/// [`crate::DocumentTimes::with_saved_at`]).
pub(crate) fn encode_with_times(
    db: &DrawingDatabase,
    times: crate::DocumentTimes,
) -> Result<Value, SnapshotError> {
    let mut map = Map::new();
    map.insert("linetype_scale".to_string(), encode_f64(db.linetype_scale));
    map.insert(
        "point_display_mode".to_string(),
        Value::from(db.point_display_mode),
    );
    map.insert(
        "point_display_size".to_string(),
        encode_f64(db.point_display_size),
    );
    map.insert(
        "insertion_base".to_string(),
        db.insertion_base.map_or(Value::Null, encode_point3),
    );
    map.insert(
        "limits_min".to_string(),
        db.limits_min.map_or(Value::Null, encode_f64x2),
    );
    map.insert(
        "limits_max".to_string(),
        db.limits_max.map_or(Value::Null, encode_f64x2),
    );
    map.insert(
        "code_page".to_string(),
        db.code_page.as_deref().map_or(Value::Null, Value::from),
    );
    map.insert(
        "active_annotation_scale".to_string(),
        db.active_annotation_scale
            .as_ref()
            .map_or(Value::Null, |active| encode_active(db, active)),
    );
    // DWGPROPS metadata: only a document that stores some writes the key, so
    // every other archive stays byte-identical to a pre-metadata header.
    if !db.document_metadata.is_empty() {
        map.insert("metadata".to_string(), encode_metadata(db));
    }
    // Same opt-in rule for the Units-dialog settings: a default block is not
    // written at all.
    if db.units_display != crate::UnitsDisplay::default() {
        map.insert(
            "units_display".to_string(),
            encode_units_display(&db.units_display),
        );
    }
    // `LAYERPMODE` is On by default; only Off is stored, so a default document
    // keeps the pre-gate header bytes.
    if !db.layer_pmode {
        map.insert("layer_pmode".to_string(), Value::Bool(false));
    }
    // The save instants are written only once a real durable save has stamped
    // them. An old archive therefore has no key at all.
    if let Some(value) = times.to_json_value() {
        map.insert("document_times".to_string(), value);
    }
    Ok(Value::Object(map))
}
/// The `UNITS` dialog's non-unit-context settings.
pub(crate) fn encode_units_display(units: &crate::UnitsDisplay) -> Value {
    let mut map = Map::new();
    map.insert(
        "length_format".to_string(),
        Value::from(units.length_format.as_token()),
    );
    map.insert(
        "angle_format".to_string(),
        Value::from(units.angle_format.as_token()),
    );
    map.insert(
        "angle_precision".to_string(),
        Value::from(units.angle_precision),
    );
    map.insert(
        "angle_base_degrees".to_string(),
        encode_f64(units.angle_base_degrees),
    );
    map.insert(
        "angle_clockwise".to_string(),
        Value::Bool(units.angle_clockwise),
    );
    Value::Object(map)
}
/// The `DWGPROPS` summary/metadata block.
pub(crate) fn encode_metadata(db: &DrawingDatabase) -> Value {
    let metadata = &db.document_metadata;
    let mut map = Map::new();
    for (key, value) in [
        ("title", &metadata.title),
        ("author", &metadata.author),
        ("subject", &metadata.subject),
        ("keywords", &metadata.keywords),
        ("comments", &metadata.comments),
    ] {
        if let Some(value) = value {
            map.insert(key.to_string(), Value::from(value.as_str()));
        }
    }
    if !metadata.custom.is_empty() {
        let custom = metadata
            .custom
            .iter()
            .map(|(name, value)| (name.clone(), Value::from(value.as_str())))
            .collect();
        map.insert("custom".to_string(), Value::Object(custom));
    }
    Value::Object(map)
}
/// One active annotation scale plus the Scale row its name resolves to.
pub(crate) fn encode_active(db: &DrawingDatabase, active: &ActiveAnnotationScale) -> Value {
    let mut map = Map::new();
    map.insert("name".to_string(), Value::from(active.name.as_str()));
    map.insert("value".to_string(), encode_f64(active.value));
    // `named` is stored state, not a derived value: it records whether the name
    // resolved when the importer set it, and a later table edit does not rewrite
    // it. Deriving it from the table on load would change the value.
    map.insert("named".to_string(), Value::Bool(active.named));
    map.insert(
        "scale".to_string(),
        db.scale_by_name(&active.name)
            .map_or(Value::Null, encode_scale),
    );
    Value::Object(map)
}
/// The Scale row the active name resolves to, as a header-owned copy.
pub(crate) fn encode_scale(scale: &Scale) -> Value {
    let mut map = Map::new();
    map.insert("id".to_string(), Value::from(scale.id.persistent().raw()));
    map.insert("name".to_string(), Value::from(scale.name.as_str()));
    map.insert("paper_units".to_string(), encode_f64(scale.paper_units));
    map.insert("drawing_units".to_string(), encode_f64(scale.drawing_units));
    Value::Object(map)
}
/// Write the header variables into a freshly hydrated database.
///
/// Called after `DrawingDatabaseBuilder::finish` (the database is not shared
/// yet), but the revision-tagged bounds memo is still cleared: a caller can
/// compute bounds, apply variables through a database it kept alive, and would
/// otherwise serve an extent tagged with the same revision.
pub(crate) fn apply_to(
    db: &mut DrawingDatabase,
    value: &serde_json::Value,
) -> Result<(), SnapshotError> {
    let mut reader = Reader::new(value, ROOT)?;
    let linetype_scale = reader.f64("linetype_scale")?;
    let point_display_mode = reader.i16("point_display_mode")?;
    let point_display_size = reader.f64("point_display_size")?;
    let insertion_base = reader.opt_point3("insertion_base")?;
    let limits_min = reader.opt_f64x2("limits_min")?;
    let limits_max = reader.opt_f64x2("limits_max")?;
    let code_page = reader.opt_string("code_page")?;
    let active = reader.take_active_annotation_scale("active_annotation_scale", db)?;
    let metadata = reader.take_document_metadata("metadata")?;
    let units_display = reader.take_units_display("units_display")?;
    let layer_pmode = reader.take_bool_or("layer_pmode", true)?;
    let document_times = reader.take_document_times("document_times")?;
    reader.finish()?;

    db.linetype_scale = linetype_scale;
    db.point_display_mode = point_display_mode;
    db.point_display_size = point_display_size;
    db.insertion_base = insertion_base;
    db.limits_min = limits_min;
    db.limits_max = limits_max;
    db.code_page = code_page;
    db.active_annotation_scale = active;
    db.document_metadata = metadata;
    db.units_display = units_display;
    db.layer_pmode = layer_pmode;
    db.document_times = document_times;

    // `DrawingDatabase::invalidate_bounds_cache` is `pub(super)` to the
    // `drawing` module, so a sibling module cannot call it. Replacing the memo
    // with the default is the same effect (`revision` and `bounds` both cleared)
    // and does not need access to the private field.
    *db.bounds_cache
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = Default::default();
    Ok(())
}
pub(crate) const ROOT: &str = "document.json variables";
/// A strict reader for one header-variable object.
pub(crate) struct Reader {
    pub(crate) map: Map<String, Value>,
    pub(crate) context: String,
}
