//! Persistence codec for the model-document source-view records
//! (`tables/drawing-view-records.json`, `.ymodel` minor 127).
//!
//! Each row is one recorded `VIEWBASE`/`VIEWPROJ` view:
//! `{ layout, layer, hidden_layer, direction, scale, hidden, sources, parent }`.
//! The live `Application::drawing_view_records` map is the runtime authority; a
//! save writes only the active records of the document being saved (a record
//! whose view layer no longer exists is stale session state and is never
//! written), sorted by `(layout, layer)`. Install decodes the rows back into
//! that map. Missing or unknown fields, non-finite numbers, an invalid
//! direction/scale, duplicate source ids, duplicate `(layout, layer)` keys and
//! duplicate layer ids between records are refused instead of silently
//! dropping a record.

use std::collections::BTreeSet;

use super::{geometry, layout, SourceViewRecord};
use crate::*;

fn u64_field(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Result<u64, String> {
    object
        .get(name)
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| format!("the row has no unsigned {name}"))
}

fn record_to_json(
    layout: LayoutId,
    layer: LayerId,
    record: &SourceViewRecord,
) -> Result<serde_json::Value, String> {
    if !geometry::is_view_direction(&record.direction) {
        return Err(format!(
            "view layer {} has an unknown direction {:?}",
            layer.0, record.direction
        ));
    }
    if !(record.scale.is_finite() && record.scale > 0.0 && record.scale <= 1000.0) {
        return Err(format!("view layer {} has an invalid scale", layer.0));
    }
    if record.sources.is_empty() || record.sources.len() > geometry::MAX_VIEW_SOURCE_ENTITIES {
        return Err(format!(
            "view layer {} must record 1..={} source entities",
            layer.0,
            geometry::MAX_VIEW_SOURCE_ENTITIES
        ));
    }
    let to_u64 = |value: u128, what: &str| {
        u64::try_from(value).map_err(|_| format!("{what} is too large for a table row"))
    };
    let hidden_layer = match (record.hidden, record.hidden_layer) {
        (true, Some(id)) => Some(to_u64(id.0, "hidden layer")?),
        (false, None) => None,
        _ => {
            return Err(format!(
                "view layer {} has an inconsistent hidden layer",
                layer.0
            ))
        }
    };
    let mut sources = Vec::with_capacity(record.sources.len());
    for id in &record.sources {
        sources.push(to_u64(id.0, "source entity")?);
    }
    let parent = match record.parent {
        Some(id) => Some(to_u64(id.0, "parent layer")?),
        None => None,
    };
    Ok(serde_json::json!({
        "layout": to_u64(layout.0, "layout")?,
        "layer": to_u64(layer.0, "layer")?,
        "hidden_layer": hidden_layer,
        "direction": record.direction,
        "scale": record.scale,
        "hidden": record.hidden,
        "sources": sources,
        "parent": parent,
    }))
}

/// Encode the active view records of `document`, sorted by `(layout, layer)`.
///
/// A record whose view layer no longer exists in the document's drawing is
/// stale (for example after undoing the command that created the view) and is
/// filtered out here, so a save never writes a dangling record.
pub(crate) fn rows_to_json(
    app: &Application,
    document: DocumentId,
) -> Result<Vec<serde_json::Value>, String> {
    let drawing = app
        .workspace
        .documents
        .get(&document)
        .map(|slot| slot.drawing.as_ref());
    let mut rows = Vec::new();
    for ((row_document, layout, layer), record) in &app.drawing_view_records {
        if *row_document != document {
            continue;
        }
        if drawing.is_some_and(|drawing| !layout::record_active(record, drawing)) {
            continue;
        }
        rows.push(record_to_json(*layout, *layer, record)?);
    }
    Ok(rows)
}

/// Decode the table rows into `(layout, layer, record)` triples. Duplicate
/// `(layout, layer)` keys and duplicate layer ids across records are refused.
pub(crate) fn rows_from_json(
    rows: &[serde_json::Value],
) -> Result<Vec<(LayoutId, LayerId, SourceViewRecord)>, String> {
    let mut parsed = Vec::with_capacity(rows.len());
    let mut seen_keys: BTreeSet<(LayoutId, LayerId)> = BTreeSet::new();
    let mut seen_layers: BTreeSet<LayerId> = BTreeSet::new();
    for row in rows {
        let object = row
            .as_object()
            .ok_or_else(|| "the row is not an object".to_string())?;
        for key in object.keys() {
            if !matches!(
                key.as_str(),
                "layout"
                    | "layer"
                    | "hidden_layer"
                    | "direction"
                    | "scale"
                    | "hidden"
                    | "sources"
                    | "parent"
            ) {
                return Err(format!("unknown key {key:?}"));
            }
        }
        let layout = LayoutId(u128::from(u64_field(object, "layout")?));
        let layer = LayerId(u128::from(u64_field(object, "layer")?));
        if !seen_keys.insert((layout, layer)) {
            return Err(format!(
                "duplicate view record row for layout {} layer {}",
                layout.0, layer.0
            ));
        }
        let direction = object
            .get("direction")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "the row has no direction".to_string())?
            .to_string();
        if !geometry::is_view_direction(&direction) {
            return Err(format!("unknown view direction {direction:?}"));
        }
        let scale = object
            .get("scale")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| "the row has no numeric scale".to_string())?;
        if !(scale.is_finite() && scale > 0.0 && scale <= 1000.0) {
            return Err("scale must be finite, greater than 0 and at most 1000".to_string());
        }
        let hidden = object
            .get("hidden")
            .and_then(serde_json::Value::as_bool)
            .ok_or_else(|| "the row has no boolean hidden flag".to_string())?;
        let hidden_layer = match object.get("hidden_layer") {
            Some(value) if value.is_null() => None,
            Some(value) => {
                Some(LayerId(u128::from(value.as_u64().ok_or_else(|| {
                    "hidden_layer is not an unsigned layer".to_string()
                })?)))
            }
            None => return Err("the row has no hidden_layer".to_string()),
        };
        match (hidden, hidden_layer) {
            (true, Some(_)) | (false, None) => {}
            _ => return Err("hidden_layer must be present exactly when hidden is true".to_string()),
        }
        let source_rows = object
            .get("sources")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| "the row has no sources array".to_string())?;
        if source_rows.is_empty() || source_rows.len() > geometry::MAX_VIEW_SOURCE_ENTITIES {
            return Err(format!(
                "sources must hold 1..={} entity ids",
                geometry::MAX_VIEW_SOURCE_ENTITIES
            ));
        }
        let mut sources = Vec::with_capacity(source_rows.len());
        let mut seen_sources: BTreeSet<EntityId> = BTreeSet::new();
        for value in source_rows {
            let id = value
                .as_u64()
                .ok_or_else(|| "a source entity id is not an unsigned integer".to_string())?;
            let id = EntityId(u128::from(id));
            if !seen_sources.insert(id) {
                return Err(format!("duplicate source entity {}", id.0));
            }
            sources.push(id);
        }
        let parent = match object.get("parent") {
            Some(value) if value.is_null() => None,
            Some(value) => {
                Some(LayerId(u128::from(value.as_u64().ok_or_else(|| {
                    "parent is not an unsigned layer".to_string()
                })?)))
            }
            None => return Err("the row has no parent".to_string()),
        };
        if parent == Some(layer) {
            return Err("a view cannot be its own parent".to_string());
        }
        for id in std::iter::once(layer).chain(hidden_layer) {
            if !seen_layers.insert(id) {
                return Err(format!("layer {} is used by two view records", id.0));
            }
        }
        parsed.push((
            layout,
            layer,
            SourceViewRecord {
                visible_layer: layer,
                hidden_layer,
                direction,
                scale,
                hidden,
                sources,
                parent,
            },
        ));
    }
    Ok(parsed)
}
