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
    // `$MAXACTVP` is Saved in Drawing with initial value 64; only a non-default
    // value writes the key, so an ordinary document keeps its lower minor and
    // byte-identical header (the key is gated at minor 67).
    if db.max_act_viewports != crate::DEFAULT_MAX_ACT_VIEWPORTS {
        map.insert("maxactvp".to_string(), Value::from(db.max_act_viewports));
    }
    // File-level drawing settings and named UCS are opt-in too: a default
    // document writes neither key, so old archives stay byte-identical to the
    // pre-settings header and decode to the documented defaults.
    if !db.file_settings.is_default() {
        map.insert(
            "file_settings".to_string(),
            encode_file_settings(&db.file_settings),
        );
    }
    if !db.named_ucs.is_empty() {
        map.insert("named_ucs".to_string(), encode_named_ucs(&db.named_ucs)?);
    }
    // The `MLSTYLE` table is opt-in the same way: a document whose table is
    // only the default `STANDARD` style writes no key, so old archives stay
    // byte-identical and decode to that default.
    if !db.multiline_styles.is_default() {
        map.insert(
            "multiline_styles".to_string(),
            encode_multiline_styles(&db.multiline_styles),
        );
    }
    // Named layer states are opt-in too: a document that never saved one writes
    // no key, so old archives stay byte-identical and decode to an empty store.
    if !db.layer_states.is_empty() {
        map.insert(
            "layer_states".to_string(),
            encode_layer_states(&db.layer_states),
        );
    }
    // The named page-setup library is opt-in too: a document that never saved a
    // page setup writes no key, so old archives stay byte-identical and decode
    // to an empty library.
    if !db.page_setups.is_empty() {
        map.insert(
            "page_setups".to_string(),
            encode_page_setups(&db.page_setups),
        );
    }
    // The save instants are written only once a real durable save has stamped
    // them. An old archive therefore has no key at all.
    if let Some(value) = times.to_json_value() {
        map.insert("document_times".to_string(), value);
    }
    Ok(Value::Object(map))
}
/// The file-level drawing settings block (`SNAPUNIT`/`GRID`/.../`TEXTSTYLE`
/// plus the stored-only Layer Settings values `LAYEREVAL`/`LAYERNOTIFY`/
/// `VISRETAIN`/`XREFOVERRIDE`).
///
/// Only fields that differ from the documented default are written; an absent
/// field inside a present block is the default. `cvport` is an array of
/// per-layout markers (`{layout, index}`, zero-based `index`) and is written
/// only when at least one layout has an explicit marker.
pub(crate) fn encode_file_settings(settings: &DocumentFileSettings) -> Value {
    let default = DocumentFileSettings::default();
    let mut map = Map::new();
    if settings.snap_unit != default.snap_unit {
        map.insert("snap_unit".to_string(), encode_f64(settings.snap_unit));
    }
    if settings.grid != default.grid {
        map.insert("grid".to_string(), Value::Bool(settings.grid));
    }
    if settings.snap != default.snap {
        map.insert("snap".to_string(), Value::Bool(settings.snap));
    }
    if settings.ortho != default.ortho {
        map.insert("ortho".to_string(), Value::Bool(settings.ortho));
    }
    if settings.text_size != default.text_size {
        map.insert("text_size".to_string(), encode_f64(settings.text_size));
    }
    if settings.wipeout_frame != default.wipeout_frame {
        map.insert(
            "wipeout_frame".to_string(),
            Value::from(settings.wipeout_frame),
        );
    }
    if settings.cvport != default.cvport {
        let rows: Vec<Value> = settings
            .cvport
            .iter()
            .map(|(layout, index)| {
                let mut row = Map::new();
                row.insert("layout".to_string(), Value::from(layout.persistent().raw()));
                row.insert("index".to_string(), Value::from(*index as u64));
                Value::Object(row)
            })
            .collect();
        map.insert("cvport".to_string(), Value::Array(rows));
    }
    if settings.elev != default.elev {
        map.insert("elev".to_string(), encode_f64(settings.elev));
    }
    if settings.current_color != default.current_color {
        map.insert("cecolor".to_string(), Value::from(settings.current_color));
    }
    if settings.current_linetype != default.current_linetype {
        map.insert(
            "celtype".to_string(),
            Value::from(settings.current_linetype.as_str()),
        );
    }
    if settings.current_lineweight != default.current_lineweight {
        map.insert(
            "celweight".to_string(),
            Value::from(settings.current_lineweight.as_str()),
        );
    }
    if settings.current_transparency != default.current_transparency {
        map.insert(
            "cetransparency".to_string(),
            Value::from(settings.current_transparency.as_str()),
        );
    }
    if settings.current_text_style != default.current_text_style {
        map.insert(
            "textstyle".to_string(),
            Value::from(settings.current_text_style.as_str()),
        );
    }
    if settings.layereval != default.layereval {
        map.insert("layereval".to_string(), Value::from(settings.layereval));
    }
    if settings.layernotify != default.layernotify {
        map.insert("layernotify".to_string(), Value::from(settings.layernotify));
    }
    if settings.visretain != default.visretain {
        map.insert("visretain".to_string(), Value::Bool(settings.visretain));
    }
    if settings.xrefoverride != default.xrefoverride {
        map.insert(
            "xrefoverride".to_string(),
            Value::Bool(settings.xrefoverride),
        );
    }
    Value::Object(map)
}
/// The named-UCS block: one row per saved UCS with the frame vectors.
///
/// `origin`/`x_axis`/`y_axis` are the `WorkPlane` fields and `z_axis` is its
/// unit normal (`x_axis × y_axis`); the decoder proves they agree.
pub(crate) fn encode_named_ucs(rows: &[NamedUcsEntry]) -> Result<Value, SnapshotError> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let normal = row.plane.normal().ok_or_else(|| {
            SnapshotError::invalid(format!(
                "document.json variables.named_ucs: named UCS `{}` has no valid normal",
                row.name
            ))
        })?;
        let mut map = Map::new();
        map.insert("name".to_string(), Value::from(row.name.as_str()));
        map.insert("origin".to_string(), encode_point3(row.plane.origin));
        map.insert("x_axis".to_string(), encode_point3(row.plane.u));
        map.insert("y_axis".to_string(), encode_point3(row.plane.v));
        map.insert("z_axis".to_string(), encode_point3(normal));
        out.push(Value::Object(map));
    }
    Ok(Value::Array(out))
}
/// The `MLSTYLE` table block: every stored row in definition order plus the
/// current style's name.
///
/// `current` repeats the name of the row it indexes so the block is readable on
/// its own; the decoder proves it names a stored row (case-insensitively) and
/// refuses an unknown one instead of silently falling back to the first style.
pub(crate) fn encode_multiline_styles(styles: &crate::DocumentMultilineStyles) -> Value {
    let rows: Vec<Value> = styles
        .styles()
        .iter()
        .map(|style| {
            let mut map = Map::new();
            map.insert("name".to_string(), Value::from(style.name.as_str()));
            map.insert("spacing".to_string(), encode_f64(style.spacing));
            Value::Object(map)
        })
        .collect();
    let mut map = Map::new();
    map.insert(
        "current".to_string(),
        Value::from(styles.current().name.as_str()),
    );
    map.insert("styles".to_string(), Value::Array(rows));
    Value::Object(map)
}
/// The named layer-state block: one row per saved state, in save order.
///
/// Layer references are persistent layer ids and `attributes` is the exact
/// object `tables/layers.json` stores for a layer row, so a state's per-layer
/// values are the values the drawing itself round-trips. `overrides` is written
/// only when the state captured one.
pub(crate) fn encode_layer_states(states: &crate::DocumentLayerStates) -> Value {
    let rows: Vec<Value> = states
        .states()
        .iter()
        .map(|state| {
            let mut map = Map::new();
            map.insert("name".to_string(), Value::from(state.name.as_str()));
            if !state.description.is_empty() {
                map.insert(
                    "description".to_string(),
                    Value::from(state.description.as_str()),
                );
            }
            if state.restore_mask != crate::LAYER_STATE_RESTORE_MASK_ALL {
                map.insert(
                    "restore_mask".to_string(),
                    Value::from(i64::from(state.restore_mask)),
                );
            }
            if state.space_raw != crate::LAYER_STATE_SPACE_MODEL {
                map.insert(
                    "space_raw".to_string(),
                    Value::from(i64::from(state.space_raw)),
                );
            }
            map.insert(
                "active_layer".to_string(),
                crate::snapshot::tables::pid(&state.active_layer),
            );
            let layers: Vec<Value> = state
                .attributes
                .iter()
                .map(|(layer, attributes)| {
                    let mut row = Map::new();
                    row.insert("layer".to_string(), crate::snapshot::tables::pid(layer));
                    row.insert(
                        "attributes".to_string(),
                        crate::snapshot::tables::encode_layer_attributes(attributes),
                    );
                    Value::Object(row)
                })
                .collect();
            map.insert("layers".to_string(), Value::Array(layers));
            if !state.overrides.is_empty() {
                let overrides: Vec<Value> = state
                    .overrides
                    .iter()
                    .map(|(layer, visible)| {
                        let mut row = Map::new();
                        row.insert("layer".to_string(), crate::snapshot::tables::pid(layer));
                        row.insert("visible".to_string(), Value::Bool(*visible));
                        Value::Object(row)
                    })
                    .collect();
                map.insert("overrides".to_string(), Value::Array(overrides));
            }
            Value::Object(map)
        })
        .collect();
    Value::Array(rows)
}
/// The named page-setup library: one row per captured setup, in save order.
///
/// `margins`, `scale`, `plot_type` and `paper_units` are written only when they
/// differ from the documented default, so a compact row carries the values a
/// user actually chose. `paper` is the stored paper name verbatim (a printed
/// name may contain spaces) and `rotation` is the quarter turn in degrees.
/// `device_name`/`plot_style_sheet` are written only when the captured layout
/// carried one (`None` is omitted, keeping an ordinary row's bytes unchanged).
pub(crate) fn encode_page_setups(setups: &crate::DocumentPageSetups) -> Value {
    let rows: Vec<Value> = setups
        .setups()
        .iter()
        .map(|setup| {
            let mut map = Map::new();
            map.insert("name".to_string(), Value::from(setup.name.as_str()));
            map.insert(
                "paper".to_string(),
                Value::from(setup.paper_size_name.as_str()),
            );
            map.insert("width".to_string(), encode_f64(setup.paper_width));
            map.insert("height".to_string(), encode_f64(setup.paper_height));
            map.insert(
                "rotation".to_string(),
                Value::from(setup.rotation.to_degrees() as i64),
            );
            if !setup.margins.is_zero() {
                let mut margins = Map::new();
                margins.insert("left".to_string(), encode_f64(setup.margins.left));
                margins.insert("bottom".to_string(), encode_f64(setup.margins.bottom));
                margins.insert("right".to_string(), encode_f64(setup.margins.right));
                margins.insert("top".to_string(), encode_f64(setup.margins.top));
                map.insert("margins".to_string(), Value::Object(margins));
            }
            if setup.scale_numerator != 1.0 || setup.scale_denominator != 1.0 {
                map.insert(
                    "scale".to_string(),
                    Value::Array(vec![
                        encode_f64(setup.scale_numerator),
                        encode_f64(setup.scale_denominator),
                    ]),
                );
            }
            let plot_type = crate::drawing::plot_type_token(setup.plot_type);
            if setup.plot_type != crate::tables::PlotType::Layout {
                map.insert("plot_type".to_string(), Value::from(plot_type));
            }
            if setup.paper_units != crate::tables::PlotPaperUnits::Millimeters {
                map.insert(
                    "paper_units".to_string(),
                    Value::from(crate::drawing::paper_units_token(setup.paper_units)),
                );
            }
            if let Some(device) = &setup.device_name {
                map.insert("device_name".to_string(), Value::from(device.as_str()));
            }
            if let Some(style) = &setup.plot_style_sheet {
                map.insert("plot_style_sheet".to_string(), Value::from(style.as_str()));
            }
            Value::Object(map)
        })
        .collect();
    Value::Array(rows)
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
    let max_act_viewports = match reader.opt_integer_if_present("maxactvp")? {
        None => crate::DEFAULT_MAX_ACT_VIEWPORTS,
        Some(raw) => {
            let value = u16::try_from(raw).ok().filter(|value| {
                (crate::MIN_MAX_ACT_VIEWPORTS..=crate::MAX_MAX_ACT_VIEWPORTS).contains(value)
            });
            value.ok_or_else(|| {
                SnapshotError::invalid(format!(
                    "{ROOT} maxactvp: {raw} is outside the accepted range {}..={}",
                    crate::MIN_MAX_ACT_VIEWPORTS,
                    crate::MAX_MAX_ACT_VIEWPORTS
                ))
            })?
        }
    };
    let document_times = reader.take_document_times("document_times")?;
    let file_settings = reader.take_file_settings("file_settings")?;
    let named_ucs = reader.take_named_ucs("named_ucs")?;
    let multiline_styles = reader.take_multiline_styles("multiline_styles")?;
    let layer_states = reader.take_layer_states("layer_states")?;
    let page_setups = reader.take_page_setups("page_setups")?;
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
    db.max_act_viewports = max_act_viewports;
    db.document_times = document_times;
    db.file_settings = file_settings;
    db.named_ucs = named_ucs;
    db.multiline_styles = multiline_styles;
    db.layer_states = layer_states;
    db.page_setups = page_setups;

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
