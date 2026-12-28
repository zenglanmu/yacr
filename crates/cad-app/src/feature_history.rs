//! Applied part-feature history (`tables/feature-history.json`, minor 38).
//!
//! `tables/features.json` attaches **one parametric definition per element**, so
//! it cannot express a chain such as extrude → cut on the same body. This module
//! records what the part actually ran instead: one row per successful
//! `EXTRUDE`/`EXTRUDECUT`/`SHELL` command with its evaluation order, target body
//! and input elements, plus the operation's scalar (extrusion distance, cut
//! depth or computed wall) when it has one.
//!
//! The rows are **history, not a parametric evaluator**: the geometry is already
//! committed, and the tree projects the rows without re-running them. Recording is
//! session metadata (like assembly mates); save writes it, and open installs it
//! back. Undo removes the target body but not the row, so projection and save both
//! filter rows whose target no longer exists — an undone feature disappears, and a
//! redo (which restores the same entity id) brings it back without a second row.

use cad_db::{DrawingDatabase, FeatureOperation};
use cad_domain::{EntityId, SemanticGeometry};
use serde_json::{json, Value};

/// Most history rows one document may carry.
pub const FEATURE_HISTORY_CAP: usize = 4096;

/// One applied part feature.
#[derive(Debug, Clone, PartialEq)]
pub struct FeatureHistoryRow {
    /// Evaluation order; unique and ascending across the history.
    pub order: u32,
    pub operation: FeatureOperation,
    /// The body element the operation wrote.
    pub target: EntityId,
    /// Profile/selection elements the operation read.
    pub inputs: Vec<EntityId>,
    /// Operation scalar: an extrusion distance, a shell wall, or a
    /// `BooleanSubtract` cut reach. For a cut, `Some(depth)` with
    /// `symmetric = false` is a blind cut, `Some(width)` with `symmetric = true`
    /// is a mid-plane cut of that total width, and `None` is through-all
    /// (recomputed on rebuild); `None` for operations without one.
    pub value: Option<f64>,
    /// Whether this feature is suppressed. Suppressed rows stay in the table
    /// with their target body made fully transparent; downstream rows on the
    /// same target are filtered from the tree (and the body is hidden).
    pub suppressed: bool,
    /// Whether this feature was built symmetrically about its profile plane
    /// (EXTRUDE/EXTRUDECUT `extrudeSymmetric = 1`). The writer emits the
    /// additive `symmetric: true` key only for a symmetric row (minor 85);
    /// absent means the one-sided form every earlier archive carried.
    pub symmetric: bool,
    /// The removed face of an applied SHELL row when it is not the default
    /// `+Z` top face, as one canonical label (`+X`/`-X`/`+Y`/`-Y`/`+Z`/`-Z`).
    /// The writer emits the additive `opening` key only for a shell row with a
    /// non-default opening (minor 98); absent means the default `+Z` opening
    /// for a shell row (the form every earlier archive carried) and is never
    /// set for a non-shell row.
    pub opening: Option<String>,
    /// Whether an applied LOFT row was built as a closed loft (the last section
    /// joined back to the first with no end caps), i.e. `LOFT CLOSED`. Only a
    /// loft row can carry it; the writer emits the additive `loft_closed` boolean
    /// key for a loft row with a recorded state (minor 100) and omits it for a
    /// legacy loft row (`None`) and for every non-loft row. A legacy loft row
    /// still opens, but the rebuild chain refuses it with
    /// `feature.loft_closed_missing` instead of guessing open or closed.
    pub loft_closed: Option<bool>,
}

/// Append one applied feature, assigning the next order after the current rows.
pub(crate) fn record(
    rows: &mut Vec<FeatureHistoryRow>,
    operation: FeatureOperation,
    target: EntityId,
    inputs: Vec<EntityId>,
    value: Option<f64>,
) {
    record_symmetric(rows, operation, target, inputs, value, false);
}

/// Append one applied feature with an explicit mid-plane flag.
///
/// Extra extrinsic features (REVOLVE/SWEEP) keep using [`record`], which
/// passes `false`; only EXTRUDE/EXTRUDECUT pass their session flag here. LOFT
/// uses [`record_loft`] so it can carry the closed-loft flag, and SHELL uses
/// [`record_shell`] so it can carry the opening face.
pub(crate) fn record_symmetric(
    rows: &mut Vec<FeatureHistoryRow>,
    operation: FeatureOperation,
    target: EntityId,
    inputs: Vec<EntityId>,
    value: Option<f64>,
    symmetric: bool,
) {
    let order = rows
        .iter()
        .map(|row| row.order)
        .max()
        .map(|order| order.saturating_add(1))
        .unwrap_or(0);
    let mut seen = std::collections::BTreeSet::new();
    let inputs: Vec<EntityId> = inputs
        .into_iter()
        .filter(|id| *id != target && seen.insert(*id))
        .collect();
    rows.push(FeatureHistoryRow {
        order,
        operation,
        target,
        inputs,
        value,
        suppressed: false,
        symmetric,
        opening: None,
        loft_closed: None,
    });
}

/// Append one applied LOFT feature with its closed-loft flag.
///
/// `closed` is the `LOFT CLOSED` mode: `true` joins the last section back to
/// the first with no end caps, `false` is the open loft between the sections.
/// It is stored verbatim (`Some(closed)`) so the rebuild chain replays exactly
/// the same geometry; a loft row never carries an operation scalar (`value` is
/// `None`) and never carries a shell opening.
pub(crate) fn record_loft(
    rows: &mut Vec<FeatureHistoryRow>,
    target: EntityId,
    inputs: Vec<EntityId>,
    closed: bool,
) {
    record(rows, FeatureOperation::Loft, target, inputs, None);
    if let Some(row) = rows.last_mut() {
        row.loft_closed = Some(closed);
    }
}

/// Append one applied shell feature with its removed opening face label.
///
/// `opening` is the canonical face label (`+X`/`-X`/`+Y`/`-Y`/`+Z`/`-Z`) when
/// the user removed a face other than the default top face; `None` means the
/// default `+Z` opening. The label is stored verbatim; [`from_json`] validates
/// the six canonical labels on load and the rebuild chain maps the label back
/// to a face axis.
pub(crate) fn record_shell(
    rows: &mut Vec<FeatureHistoryRow>,
    target: EntityId,
    wall: f64,
    opening: Option<&str>,
) {
    record_symmetric(
        rows,
        FeatureOperation::Shell,
        target,
        Vec::new(),
        Some(wall),
        false,
    );
    if let Some(row) = rows.last_mut() {
        row.opening = opening.map(str::to_owned);
    }
}

/// Drop rows whose target element no longer exists.
pub(crate) fn retain_existing(rows: &mut Vec<FeatureHistoryRow>, drawing: &DrawingDatabase) {
    rows.retain(|row| drawing.entity(row.target).is_some());
}

/// The rows that can be projected/saved, in order, with dead inputs removed.
///
/// A row is kept while its target exists; each input is kept only while it still
/// exists, so a deleted profile does not make the feature vanish or name a
/// dangling id. Dead targets are dropped (the undo-safe rule).
/// One per-target rollback marker (rows with a greater order are rolled back).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureRollbackMark {
    pub target: cad_domain::EntityId,
    pub order: u32,
}

impl FeatureRollbackMark {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({ "target": self.target.0, "order": self.order })
    }
}

/// The session's live applied history (dead targets/inputs dropped), as the
/// host tree and the save path both need it.
pub fn live_feature_history(
    session: &crate::SessionState,
    drawing: &DrawingDatabase,
) -> Vec<FeatureHistoryRow> {
    live_rows(&session.feature_history, drawing)
}

pub(crate) fn live_rows(
    rows: &[FeatureHistoryRow],
    drawing: &DrawingDatabase,
) -> Vec<FeatureHistoryRow> {
    let mut ordered: Vec<&FeatureHistoryRow> = rows
        .iter()
        .filter(|row| drawing.entity(row.target).is_some())
        .collect();
    ordered.sort_by_key(|row| row.order);
    let mut suppressed_targets = std::collections::BTreeSet::new();
    let mut live = Vec::new();
    for row in ordered {
        if suppressed_targets.contains(&row.target) {
            continue;
        }
        if row.suppressed {
            suppressed_targets.insert(row.target);
        }
        live.push(FeatureHistoryRow {
            order: row.order,
            operation: row.operation,
            target: row.target,
            inputs: row
                .inputs
                .iter()
                .copied()
                .filter(|id| drawing.entity(*id).is_some())
                .collect(),
            value: row.value,
            suppressed: row.suppressed,
            symmetric: row.symmetric,
            opening: row.opening.clone(),
            loft_closed: row.loft_closed,
        });
    }
    live.sort_by_key(|row| row.order);
    live
}

/// Encode the live rows as the persisted table.
pub(crate) fn to_json(rows: &[FeatureHistoryRow], drawing: &DrawingDatabase) -> Vec<Value> {
    let mut ordered: Vec<FeatureHistoryRow> = rows
        .iter()
        .filter(|row| drawing.entity(row.target).is_some())
        .map(|row| FeatureHistoryRow {
            order: row.order,
            operation: row.operation,
            target: row.target,
            inputs: row
                .inputs
                .iter()
                .copied()
                .filter(|id| drawing.entity(*id).is_some())
                .collect(),
            value: row.value,
            suppressed: row.suppressed,
            symmetric: row.symmetric,
            opening: row.opening.clone(),
            loft_closed: row.loft_closed,
        })
        .collect();
    ordered.sort_by_key(|row| row.order);
    ordered
        .into_iter()
        .map(|row| {
            let mut object = serde_json::Map::new();
            object.insert("order".into(), Value::from(row.order));
            object.insert("operation".into(), Value::from(row.operation.as_token()));
            object.insert("target".into(), json!(row.target.0));
            object.insert(
                "inputs".into(),
                json!(row.inputs.iter().map(|id| id.0).collect::<Vec<_>>()),
            );
            if let Some(value) = row.value {
                object.insert("value".into(), json!(value));
            }
            if row.suppressed {
                object.insert("suppressed".into(), serde_json::Value::Bool(true));
            }
            if row.symmetric {
                object.insert("symmetric".into(), serde_json::Value::Bool(true));
            }
            if let Some(opening) = row
                .opening
                .as_deref()
                .filter(|_| row.operation == FeatureOperation::Shell)
            {
                object.insert(
                    "opening".into(),
                    serde_json::Value::String(opening.to_owned()),
                );
            }
            if let Some(closed) = row
                .loft_closed
                .filter(|_| row.operation == FeatureOperation::Loft)
            {
                object.insert("loft_closed".into(), serde_json::Value::Bool(closed));
            }
            Value::Object(object)
        })
        .collect()
}

/// Decode the persisted table strictly; a malformed row refuses the open.
pub(crate) fn from_json(rows: &[Value]) -> Result<Vec<FeatureHistoryRow>, String> {
    if rows.len() > FEATURE_HISTORY_CAP {
        return Err(format!(
            "feature_history.cap: {} rows exceed the {FEATURE_HISTORY_CAP} budget",
            rows.len()
        ));
    }
    let mut decoded = Vec::with_capacity(rows.len());
    let mut orders = std::collections::BTreeSet::new();
    for (index, row) in rows.iter().enumerate() {
        let object = row
            .as_object()
            .ok_or_else(|| format!("feature_history.row: row {index} is not an object"))?;
        for key in object.keys() {
            if !matches!(
                key.as_str(),
                "order"
                    | "operation"
                    | "target"
                    | "inputs"
                    | "value"
                    | "suppressed"
                    | "symmetric"
                    | "opening"
                    | "loft_closed"
            ) {
                return Err(format!(
                    "feature_history.row: row {index} has unknown key {key:?}"
                ));
            }
        }
        let order = object
            .get("order")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| format!("feature_history.order: row {index} has no u32 order"))?;
        if !orders.insert(order) {
            return Err(format!(
                "feature_history.duplicate_order: order {order} is already used"
            ));
        }
        let token = object
            .get("operation")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("feature_history.operation: row {index} has no operation"))?;
        let operation = FeatureOperation::parse(token).ok_or_else(|| {
            format!("feature_history.operation: row {index} names unknown operation {token:?}")
        })?;
        let target = object
            .get("target")
            .and_then(Value::as_u64)
            .filter(|id| *id != 0)
            .map(|id| EntityId(id as u128))
            .ok_or_else(|| format!("feature_history.target: row {index} has no entity id"))?;
        let inputs = match object.get("inputs") {
            Some(Value::Array(values)) => values
                .iter()
                .map(|value| {
                    value
                        .as_u64()
                        .filter(|id| *id != 0)
                        .map(|id| EntityId(id as u128))
                        .ok_or_else(|| {
                            format!("feature_history.inputs: row {index} has a non-entity input")
                        })
                })
                .collect::<Result<Vec<EntityId>, String>>()?,
            Some(_) => {
                return Err(format!(
                    "feature_history.inputs: row {index} is not an array"
                ))
            }
            None => Vec::new(),
        };
        if inputs.contains(&target) {
            return Err(format!(
                "feature_history.self_input: row {index} names its target as an input"
            ));
        }
        let value = match object.get("value") {
            Some(value) => Some(
                value
                    .as_f64()
                    .filter(|value| value.is_finite())
                    .ok_or_else(|| {
                        format!("feature_history.value: row {index} has a non-finite value")
                    })?,
            ),
            None => None,
        };
        let suppressed = match object.get("suppressed") {
            Some(serde_json::Value::Bool(value)) => *value,
            Some(_) => {
                return Err(format!(
                    "feature_history.suppressed: row {index} is not a boolean"
                ))
            }
            None => false,
        };
        let symmetric = match object.get("symmetric") {
            Some(serde_json::Value::Bool(value)) => *value,
            Some(_) => {
                return Err(format!(
                    "feature_history.symmetric: row {index} is not a boolean"
                ))
            }
            None => false,
        };
        let opening = match object.get("opening") {
            Some(serde_json::Value::String(label)) => {
                if operation != FeatureOperation::Shell {
                    return Err(format!(
                        "feature_history.opening: row {index} names an opening on a {} row; \
                         only a shell row can carry one",
                        operation.as_token()
                    ));
                }
                let face = crate::app_shell::parse_opening_label(label).ok_or_else(|| {
                    format!(
                        "feature_history.opening: row {index} names unknown opening face \
                         {label:?}; expected one of +X, -X, +Y, -Y, +Z, -Z"
                    )
                })?;
                Some(face.label().to_owned())
            }
            Some(_) => {
                return Err(format!(
                    "feature_history.opening: row {index} is not a string"
                ))
            }
            None => None,
        };
        let loft_closed = match object.get("loft_closed") {
            Some(serde_json::Value::Bool(closed)) => {
                if operation != FeatureOperation::Loft {
                    return Err(format!(
                        "feature_history.loft_closed: row {index} names a loft_closed on a {} row; \
                         only a loft row can carry one",
                        operation.as_token()
                    ));
                }
                Some(*closed)
            }
            Some(_) => {
                return Err(format!(
                    "feature_history.loft_closed: row {index} is not a boolean"
                ))
            }
            None => None,
        };
        decoded.push(FeatureHistoryRow {
            order,
            operation,
            target,
            inputs,
            value,
            suppressed,
            symmetric,
            opening,
            loft_closed,
        });
    }
    decoded.sort_by_key(|row| row.order);
    Ok(decoded)
}

/// Sync each row's suppression flag with the target's persisted opacity.
///
/// Suppression is stored twice: the history row's flag drives the tree, and the
/// body's display transparency (fully transparent) drives rendering and undo.
/// Undo/redo restores the display state, so this keeps the flag aligned without
/// a second undo channel.
pub(crate) fn reconcile_suppression(rows: &mut [FeatureHistoryRow], drawing: &DrawingDatabase) {
    for row in rows {
        let Some(entity) = drawing.entity(row.target) else {
            continue;
        };
        if !matches!(entity.geometry, SemanticGeometry::Body3d(_)) {
            continue;
        }
        let state = drawing.entity_display_state(row.target);
        row.suppressed = matches!(
            state.attributes.transparency,
            cad_domain::EntityTransparency::Explicit(opacity) if opacity <= 0.001
        );
    }
}

/// Re-derive an extrude row's magnitude from its rebuilt body.
///
/// Undo/redo restores the body geometry but not this session-side record. The
/// stored body's display mesh z span is exactly the extrusion distance for the
/// XY-parallel profiles this command accepts, so re-reading it keeps the row
/// consistent with the geometry after an undo/redo. Non-extrude rows keep their
/// requested value (their distance is not a user parameter).
pub(crate) fn reconcile_extrude_values(rows: &mut [FeatureHistoryRow], drawing: &DrawingDatabase) {
    for row in rows {
        if row.operation != FeatureOperation::Extrude {
            continue;
        }
        let Some(entity) = drawing.entity(row.target) else {
            continue;
        };
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            continue;
        };
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for point in &body.display.mesh.vertices {
            if point.z.is_finite() {
                min = min.min(point.z);
                max = max.max(point.z);
            }
        }
        if (max - min).is_finite() && max - min > 1e-9 {
            row.value = Some(max - min);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
    use cad_domain::{
        Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, LayerId,
        Mesh, ObjectId, Point3, Precision, Revision, SpaceId,
    };

    fn body(id: u128, z: f64) -> DbEntity {
        DbEntity {
            object: DbObject {
                id: ObjectId(id),
                type_key: "AcDb3dSolid".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(id),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Body3d(Box::new(Body3d {
                kind: BodyKind::Solid,
                exact: BodyExact::Unavailable {
                    reason: "test".into(),
                },
                display: BodyDisplay {
                    mesh: Mesh {
                        vertices: vec![
                            Point3 {
                                x: 0.0,
                                y: 0.0,
                                z: 0.0,
                            },
                            Point3 { x: 1.0, y: 0.0, z },
                        ],
                        triangles: Vec::new(),
                        normals: Vec::new(),
                        face_sources: Vec::new(),
                        colors: Vec::new(),
                        uvs: Vec::new(),
                        texture: None,
                        pbr: None,
                    },
                    edges: Vec::new(),
                    tolerance: None,
                    precision: Precision::Unknown,
                    completeness: Completeness::Unverified,
                },
            })),
            draw_order: 0,
        }
    }

    #[test]
    fn an_undone_extrude_value_is_rederived_from_the_body() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .expect("layer");
        builder.insert_entity(body(9, 5.0)).expect("body");
        let drawing = builder.finish().expect("database");
        let mut rows = vec![FeatureHistoryRow {
            order: 0,
            operation: FeatureOperation::Extrude,
            target: EntityId(9),
            inputs: Vec::new(),
            value: Some(18.0),
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: None,
        }];
        reconcile_extrude_values(&mut rows, &drawing);
        assert_eq!(rows[0].value, Some(5.0));
    }

    fn drawing_with_body() -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .expect("layer");
        builder.insert_entity(body(9, 5.0)).expect("body");
        builder.finish().expect("database")
    }

    fn shell_row(target: u128, opening: Option<&str>) -> FeatureHistoryRow {
        FeatureHistoryRow {
            order: 0,
            operation: FeatureOperation::Shell,
            target: EntityId(target),
            inputs: Vec::new(),
            value: Some(2.0),
            suppressed: false,
            symmetric: false,
            opening: opening.map(str::to_owned),
            loft_closed: None,
        }
    }

    #[test]
    fn record_shell_stores_the_opening_label_and_leaves_the_default_empty() {
        let mut rows = Vec::new();
        record_shell(&mut rows, EntityId(9), 2.0, Some("+X"));
        record_shell(&mut rows, EntityId(9), 2.0, None);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].operation, FeatureOperation::Shell);
        assert_eq!(rows[0].value, Some(2.0));
        assert!(rows[0].inputs.is_empty());
        assert_eq!(rows[0].opening.as_deref(), Some("+X"));
        assert_eq!(rows[0].order, 0);
        assert_eq!(rows[1].order, 1);
        assert!(rows[1].opening.is_none());
    }

    #[test]
    fn an_opening_key_is_written_only_for_a_shell_row_that_carries_one() {
        let drawing = drawing_with_body();
        let with_opening = vec![shell_row(9, Some("+X"))];
        let encoded = to_json(&with_opening, &drawing);
        assert_eq!(encoded.len(), 1);
        assert_eq!(encoded[0]["operation"], "shell");
        assert_eq!(encoded[0]["opening"], "+X");
        let decoded = from_json(&encoded).expect("decode shell opening");
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].opening.as_deref(), Some("+X"));
        assert_eq!(decoded[0].value, Some(2.0));
        assert_eq!(decoded[0].operation, FeatureOperation::Shell);
        let live = live_rows(&with_opening, &drawing);
        assert_eq!(live[0].opening.as_deref(), Some("+X"));

        let default_opening = vec![shell_row(9, None)];
        let encoded = to_json(&default_opening, &drawing);
        assert!(
            encoded[0].get("opening").is_none(),
            "the default +Z opening is omitted"
        );
        let decoded = from_json(&encoded).expect("decode shell without opening");
        assert!(decoded[0].opening.is_none());

        let mut extrude = shell_row(9, Some("+X"));
        extrude.operation = FeatureOperation::Extrude;
        let encoded = to_json(&[extrude], &drawing);
        assert!(
            encoded[0].get("opening").is_none(),
            "a non-shell row never writes an opening"
        );
    }

    #[test]
    fn from_json_accepts_every_canonical_opening_label() {
        for label in ["+X", "-X", "+Y", "-Y", "+Z", "-Z"] {
            let encoded = vec![serde_json::json!({
                "order": 0,
                "operation": "shell",
                "target": 9,
                "inputs": [],
                "value": 2.0,
                "opening": label,
            })];
            let decoded = from_json(&encoded).unwrap_or_else(|error| panic!("{label}: {error}"));
            assert_eq!(decoded[0].opening.as_deref(), Some(label), "{label}");
        }
    }

    #[test]
    fn from_json_rejects_a_noncanonical_or_non_shell_opening() {
        for bad in ["+W", "+x", "x", "+Z ", "", "X+", "sideways"] {
            let encoded = vec![serde_json::json!({
                "order": 0,
                "operation": "shell",
                "target": 9,
                "inputs": [],
                "value": 2.0,
                "opening": bad,
            })];
            let error = from_json(&encoded).expect_err("a noncanonical label is refused");
            assert!(
                error.starts_with("feature_history.opening:"),
                "{bad}: {error}"
            );
        }
        let non_shell = vec![serde_json::json!({
            "order": 0,
            "operation": "extrude",
            "target": 9,
            "inputs": [1],
            "value": 5.0,
            "opening": "+X",
        })];
        let error = from_json(&non_shell).expect_err("a non-shell opening is refused");
        assert!(error.starts_with("feature_history.opening:"), "{error}");
        for bad in [
            serde_json::json!(1),
            serde_json::json!(true),
            serde_json::json!(null),
        ] {
            let encoded = vec![serde_json::json!({
                "order": 0,
                "operation": "shell",
                "target": 9,
                "inputs": [],
                "value": 2.0,
                "opening": bad,
            })];
            let error = from_json(&encoded).expect_err("a non-string opening is refused");
            assert!(
                error.starts_with("feature_history.opening:"),
                "{bad}: {error}"
            );
        }
    }

    #[test]
    fn an_old_shell_row_without_an_opening_decodes_as_the_default() {
        let encoded = vec![serde_json::json!({
            "order": 0,
            "operation": "shell",
            "target": 9,
            "inputs": [],
            "value": 2.0,
        })];
        let decoded = from_json(&encoded).expect("decode legacy shell row");
        assert_eq!(decoded.len(), 1);
        assert!(decoded[0].opening.is_none());
        assert_eq!(decoded[0].operation, FeatureOperation::Shell);
        assert_eq!(decoded[0].value, Some(2.0));
    }

    fn loft_row(target: u128, closed: Option<bool>) -> FeatureHistoryRow {
        FeatureHistoryRow {
            order: 0,
            operation: FeatureOperation::Loft,
            target: EntityId(target),
            inputs: Vec::new(),
            value: None,
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: closed,
        }
    }

    #[test]
    fn record_loft_stores_the_closed_flag_and_no_value() {
        let mut rows = Vec::new();
        record_loft(
            &mut rows,
            EntityId(9),
            vec![EntityId(1), EntityId(2)],
            false,
        );
        record_loft(&mut rows, EntityId(9), vec![EntityId(1), EntityId(2)], true);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].operation, FeatureOperation::Loft);
        assert!(rows[0].value.is_none());
        assert_eq!(rows[0].loft_closed, Some(false));
        assert_eq!(rows[1].loft_closed, Some(true));
        assert_eq!(rows[0].order, 0);
        assert_eq!(rows[1].order, 1);
    }

    #[test]
    fn a_loft_closed_key_is_written_only_for_a_loft_row_that_carries_one() {
        let drawing = drawing_with_body();
        for closed in [false, true] {
            let rows = vec![loft_row(9, Some(closed))];
            let encoded = to_json(&rows, &drawing);
            assert_eq!(encoded.len(), 1);
            assert_eq!(encoded[0]["operation"], "loft");
            assert_eq!(encoded[0]["loft_closed"], serde_json::json!(closed));
            assert!(encoded[0].get("value").is_none());
            let decoded = from_json(&encoded).expect("decode loft_closed");
            assert_eq!(decoded[0].loft_closed, Some(closed));
            assert_eq!(decoded[0].operation, FeatureOperation::Loft);
            let live = live_rows(&rows, &drawing);
            assert_eq!(live[0].loft_closed, Some(closed));
        }

        let legacy = vec![loft_row(9, None)];
        let encoded = to_json(&legacy, &drawing);
        assert!(
            encoded[0].get("loft_closed").is_none(),
            "a legacy loft row omits the key"
        );
        let decoded = from_json(&encoded).expect("decode legacy loft row");
        assert_eq!(decoded[0].loft_closed, None);

        let mut extrude = loft_row(9, Some(true));
        extrude.operation = FeatureOperation::Extrude;
        let encoded = to_json(&[extrude], &drawing);
        assert!(
            encoded[0].get("loft_closed").is_none(),
            "a non-loft row never writes loft_closed"
        );
    }

    #[test]
    fn from_json_rejects_a_non_loft_or_non_boolean_loft_closed() {
        let non_loft = vec![serde_json::json!({
            "order": 0,
            "operation": "extrude",
            "target": 9,
            "inputs": [1],
            "value": 5.0,
            "loft_closed": true,
        })];
        let error = from_json(&non_loft).expect_err("a non-loft loft_closed is refused");
        assert!(error.starts_with("feature_history.loft_closed:"), "{error}");
        for bad in [
            serde_json::json!(1),
            serde_json::json!("true"),
            serde_json::json!(null),
        ] {
            let encoded = vec![serde_json::json!({
                "order": 0,
                "operation": "loft",
                "target": 9,
                "inputs": [1, 2],
                "loft_closed": bad,
            })];
            let error = from_json(&encoded).expect_err("a non-boolean loft_closed is refused");
            assert!(
                error.starts_with("feature_history.loft_closed:"),
                "{bad}: {error}"
            );
        }
    }

    #[test]
    fn an_old_loft_row_without_loft_closed_decodes_as_none() {
        let encoded = vec![serde_json::json!({
            "order": 0,
            "operation": "loft",
            "target": 9,
            "inputs": [1, 2],
        })];
        let decoded = from_json(&encoded).expect("decode legacy loft row");
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].operation, FeatureOperation::Loft);
        assert_eq!(decoded[0].loft_closed, None);
        assert!(decoded[0].value.is_none());
    }
}
