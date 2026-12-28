//! Persistence codec for `DRAWVIEW ... ROTATE <deg>` records
//! (`tables/drawing-view-rotations.json`, `.ymodel` minor 99).
//!
//! Each row is one rotated projected-view copy layer:
//! `{ layout, layer, degrees, center: [x, y] }`. The live
//! `Application::drawing_view_rotations` map is the runtime authority; a save
//! writes only the records of the document being saved and only when at least
//! one exists, sorted by `(layout, layer)`. Install decodes the rows back into
//! that map. Missing or unknown fields, non-finite numbers and duplicate
//! `(layout, layer)` rows are refused instead of silently dropping a record.

use crate::*;
use cad_domain::{LayerId, LayoutId};
use std::collections::BTreeSet;

/// One decoded row: `(layout, layer, (degrees, (center_x, center_y)))`.
pub(crate) type ViewRotationRow = (LayoutId, LayerId, (f64, (f64, f64)));

/// Encode the rotation records of `document`, sorted by `(layout, layer)`.
///
/// A record with a non-finite angle or centre is refused rather than written
/// as an invalid JSON number; the writer only emits the table when the returned
/// rows are non-empty.
pub(crate) fn rows_to_json(
    app: &Application,
    document: DocumentId,
) -> Result<Vec<serde_json::Value>, String> {
    let mut rows = Vec::new();
    for ((row_document, layout, layer), (degrees, (center_x, center_y))) in
        &app.drawing_view_rotations
    {
        if *row_document != document {
            continue;
        }
        if !degrees.is_finite() || !center_x.is_finite() || !center_y.is_finite() {
            return Err(format!(
                "rotation for layout {} layer {} is not finite",
                layout.0, layer.0
            ));
        }
        let layout_id = u64::try_from(layout.0)
            .map_err(|_| format!("layout {} is too large for a table row", layout.0))?;
        let layer_id = u64::try_from(layer.0)
            .map_err(|_| format!("layer {} is too large for a table row", layer.0))?;
        rows.push(serde_json::json!({
            "layout": layout_id,
            "layer": layer_id,
            "degrees": degrees,
            "center": [center_x, center_y],
        }));
    }
    Ok(rows)
}

/// Decode one table row into `(layout, layer, degrees, center)`.
pub(crate) fn row_from_json(
    row: &serde_json::Value,
) -> Result<(LayoutId, LayerId, f64, (f64, f64)), String> {
    let object = row
        .as_object()
        .ok_or_else(|| "the row is not an object".to_string())?;
    for key in object.keys() {
        if !matches!(key.as_str(), "layout" | "layer" | "degrees" | "center") {
            return Err(format!("unknown key {key:?}"));
        }
    }
    let layout = object
        .get("layout")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| "the row has no unsigned layout".to_string())?;
    let layer = object
        .get("layer")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| "the row has no unsigned layer".to_string())?;
    let degrees = object
        .get("degrees")
        .and_then(serde_json::Value::as_f64)
        .ok_or_else(|| "the row has no numeric degrees".to_string())?;
    if !degrees.is_finite() {
        return Err("degrees must be finite".to_string());
    }
    let center = object
        .get("center")
        .and_then(serde_json::Value::as_array)
        .filter(|center| center.len() == 2)
        .ok_or_else(|| "center must be an array of two numbers".to_string())?;
    let center_x = center[0]
        .as_f64()
        .ok_or_else(|| "center x is not a number".to_string())?;
    let center_y = center[1]
        .as_f64()
        .ok_or_else(|| "center y is not a number".to_string())?;
    if !center_x.is_finite() || !center_y.is_finite() {
        return Err("center coordinates must be finite".to_string());
    }
    Ok((
        LayoutId(u128::from(layout)),
        LayerId(u128::from(layer)),
        degrees,
        (center_x, center_y),
    ))
}

/// Decode the whole table, refusing duplicate `(layout, layer)` keys.
pub(crate) fn rows_from_json(
    rows: &[serde_json::Value],
) -> Result<Vec<ViewRotationRow>, String> {
    let mut parsed = Vec::with_capacity(rows.len());
    let mut seen: BTreeSet<(LayoutId, LayerId)> = BTreeSet::new();
    for row in rows {
        let (layout, layer, degrees, center) = row_from_json(row)?;
        if !seen.insert((layout, layer)) {
            return Err(format!(
                "duplicate rotation row for layout {} layer {}",
                layout.0, layer.0
            ));
        }
        parsed.push((layout, layer, (degrees, center)));
    }
    Ok(parsed)
}
