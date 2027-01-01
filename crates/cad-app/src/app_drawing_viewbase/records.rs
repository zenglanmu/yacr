//! Persistence codec for the model-document source-view records
//! (`tables/drawing-view-records.json`, `.ymodel` minor 128; detail/section
//! rows add the minor-129 keys).
//!
//! Each row is one recorded view. A `VIEWBASE`/`VIEWPROJ` row keeps the
//! original eight keys:
//! `{ layout, layer, hidden_layer, direction, scale, hidden, sources, parent }`.
//! A `VIEWDETAIL` row adds `"kind": "detail"` and
//! `"detail": { center: [x, y], radius, letter }`; a `VIEWSECTION` row adds
//! `"kind": "section"` and
//! `"section": { start: [x1, y1], end: [x2, y2], angle, letter }`. A legacy
//! row without `kind` decodes as `Base` (no parent) or `Projected` (with a
//! parent), so minor-128 archives stay readable.
//!
//! The live `Application::drawing_view_records` map is the runtime authority; a
//! save writes only the active records of the document being saved (a record
//! whose view layer no longer exists is stale session state and is never
//! written), sorted by `(layout, layer)`. Install decodes the rows back into
//! that map. Missing or unknown fields, non-finite numbers, an invalid
//! direction/scale/radius/letter, duplicate source ids, duplicate
//! `(layout, layer)` keys and duplicate layer ids between records are refused
//! instead of silently dropping a record.

use std::collections::BTreeSet;

use super::{geometry, layout, SourceViewKind, SourceViewRecord};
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

/// One finite two-number point field (`center`, `start`, `end`).
fn point_field(value: &serde_json::Value, what: &str) -> Result<[f64; 2], String> {
    let array = value
        .as_array()
        .ok_or_else(|| format!("{what} is not an array"))?;
    if array.len() != 2 {
        return Err(format!("{what} must hold exactly two numbers"));
    }
    let mut point = [0.0; 2];
    for (slot, item) in point.iter_mut().zip(array) {
        let number = item
            .as_f64()
            .ok_or_else(|| format!("{what} has a non-numeric value"))?;
        if !number.is_finite() {
            return Err(format!("{what} must be finite"));
        }
        *slot = number;
    }
    Ok(point)
}

/// One `letter` field: exactly one uppercase ASCII letter `A`-`Z`.
fn letter_field(object: &serde_json::Map<String, serde_json::Value>) -> Result<char, String> {
    let text = object
        .get("letter")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "the row has no letter".to_string())?;
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(letter), None) if letter.is_ascii_uppercase() => Ok(letter),
        _ => Err(format!(
            "letter must be one uppercase ASCII letter A-Z; got {text:?}"
        )),
    }
}

fn validate_letter(letter: char, layer: LayerId) -> Result<(), String> {
    if letter.is_ascii_uppercase() {
        Ok(())
    } else {
        Err(format!(
            "view layer {} has an invalid letter {letter:?} (expected A-Z)",
            layer.0
        ))
    }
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
    match &record.kind {
        SourceViewKind::Base => {
            if parent.is_some() {
                return Err(format!(
                    "view layer {} is a base view with a parent layer",
                    layer.0
                ));
            }
        }
        SourceViewKind::Projected => {
            if parent.is_none() {
                return Err(format!(
                    "view layer {} is a projected view without a parent layer",
                    layer.0
                ));
            }
        }
        SourceViewKind::Detail {
            center,
            radius,
            letter,
        } => {
            if parent.is_none() {
                return Err(format!(
                    "view layer {} is a detail view without a parent layer",
                    layer.0
                ));
            }
            if !(center[0].is_finite() && center[1].is_finite()) {
                return Err(format!(
                    "view layer {} has a non-finite detail centre",
                    layer.0
                ));
            }
            if !(radius.is_finite() && *radius > 0.0 && *radius <= 10_000.0) {
                return Err(format!(
                    "view layer {} has an invalid detail radius",
                    layer.0
                ));
            }
            validate_letter(*letter, layer)?;
        }
        SourceViewKind::Section {
            start,
            end,
            angle,
            letter,
        } => {
            if parent.is_none() {
                return Err(format!(
                    "view layer {} is a section view without a parent layer",
                    layer.0
                ));
            }
            let finite = start[0].is_finite()
                && start[1].is_finite()
                && end[0].is_finite()
                && end[1].is_finite();
            if !finite || !((end[0] - start[0]).hypot(end[1] - start[1]) > 1e-9) {
                return Err(format!(
                    "view layer {} has an invalid section cut line",
                    layer.0
                ));
            }
            if !angle.is_finite() {
                return Err(format!(
                    "view layer {} has a non-finite section angle",
                    layer.0
                ));
            }
            validate_letter(*letter, layer)?;
        }
    }
    let mut row = serde_json::json!({
        "layout": to_u64(layout.0, "layout")?,
        "layer": to_u64(layer.0, "layer")?,
        "hidden_layer": hidden_layer,
        "direction": record.direction,
        "scale": record.scale,
        "hidden": record.hidden,
        "sources": sources,
        "parent": parent,
    });
    match &record.kind {
        SourceViewKind::Detail {
            center,
            radius,
            letter,
        } => {
            row["kind"] = serde_json::Value::String("detail".into());
            row["detail"] = serde_json::json!({
                "center": [center[0], center[1]],
                "radius": *radius,
                "letter": letter.to_string(),
            });
        }
        SourceViewKind::Section {
            start,
            end,
            angle,
            letter,
        } => {
            row["kind"] = serde_json::Value::String("section".into());
            row["section"] = serde_json::json!({
                "start": [start[0], start[1]],
                "end": [end[0], end[1]],
                "angle": *angle,
                "letter": letter.to_string(),
            });
        }
        SourceViewKind::Base | SourceViewKind::Projected => {}
    }
    Ok(row)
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

/// The parsed `kind`/`detail`/`section` part of one row.
fn row_kind(
    object: &serde_json::Map<String, serde_json::Value>,
    parent: Option<LayerId>,
) -> Result<SourceViewKind, String> {
    let Some(value) = object.get("kind") else {
        if object.contains_key("detail") || object.contains_key("section") {
            return Err("a detail/section object needs a kind".to_string());
        }
        return Ok(match parent {
            Some(_) => SourceViewKind::Projected,
            None => SourceViewKind::Base,
        });
    };
    let kind = value
        .as_str()
        .ok_or_else(|| "kind is not a string".to_string())?;
    match kind {
        "detail" => {
            if object.contains_key("section") {
                return Err("a detail row also carries a section object".to_string());
            }
            let detail = object
                .get("detail")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| "a detail row has no detail object".to_string())?;
            for key in detail.keys() {
                if !matches!(key.as_str(), "center" | "radius" | "letter") {
                    return Err(format!("unknown detail key {key:?}"));
                }
            }
            let center = point_field(
                detail
                    .get("center")
                    .ok_or_else(|| "detail has no center".to_string())?,
                "detail center",
            )?;
            let radius = detail
                .get("radius")
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(|| "detail has no numeric radius".to_string())?;
            if !(radius.is_finite() && radius > 0.0 && radius <= 10_000.0) {
                return Err(
                    "detail radius must be finite, greater than 0 and at most 10000".to_string(),
                );
            }
            let letter = letter_field(detail)?;
            if parent.is_none() {
                return Err("a detail view needs a parent layer".to_string());
            }
            Ok(SourceViewKind::Detail {
                center,
                radius,
                letter,
            })
        }
        "section" => {
            if object.contains_key("detail") {
                return Err("a section row also carries a detail object".to_string());
            }
            let section = object
                .get("section")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| "a section row has no section object".to_string())?;
            for key in section.keys() {
                if !matches!(key.as_str(), "start" | "end" | "angle" | "letter") {
                    return Err(format!("unknown section key {key:?}"));
                }
            }
            let start = point_field(
                section
                    .get("start")
                    .ok_or_else(|| "section has no start".to_string())?,
                "section start",
            )?;
            let end = point_field(
                section
                    .get("end")
                    .ok_or_else(|| "section has no end".to_string())?,
                "section end",
            )?;
            if !((end[0] - start[0]).hypot(end[1] - start[1]) > 1e-9) {
                return Err("section cut line must have distinct endpoints".to_string());
            }
            let angle = section
                .get("angle")
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(|| "section has no numeric angle".to_string())?;
            if !angle.is_finite() {
                return Err("section angle must be finite".to_string());
            }
            let letter = letter_field(section)?;
            if parent.is_none() {
                return Err("a section view needs a parent layer".to_string());
            }
            Ok(SourceViewKind::Section {
                start,
                end,
                angle,
                letter,
            })
        }
        other => Err(format!("unknown view kind {other:?}")),
    }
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
                    | "kind"
                    | "detail"
                    | "section"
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
        let kind = row_kind(object, parent)?;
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
                kind,
            },
        ));
    }
    Ok(parsed)
}
