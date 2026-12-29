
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
                    | "sweep_twist"
                    | "sweep_twist_law"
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
        let sweep_twist =
            match object.get("sweep_twist") {
                Some(value) => {
                    if operation != FeatureOperation::Sweep {
                        return Err(format!(
                            "feature_history.sweep_twist: row {index} names a sweep_twist on a {} \
                         row; only a sweep row can carry one",
                            operation.as_token()
                        ));
                    }
                    Some(value.as_f64().filter(|value| value.is_finite()).ok_or_else(|| {
                    format!("feature_history.sweep_twist: row {index} is not a finite number")
                })?)
                }
                None => None,
            };
        let sweep_twist_law = match object.get("sweep_twist_law") {
            Some(value) => {
                if operation != FeatureOperation::Sweep {
                    return Err(format!(
                        "feature_history.sweep_twist_law: row {index} names a sweep_twist_law on \
                         a {} row; only a sweep row can carry one",
                        operation.as_token()
                    ));
                }
                Some(
                    value
                        .as_f64()
                        .filter(|value| value.is_finite())
                        .ok_or_else(|| {
                            format!(
                        "feature_history.sweep_twist_law: row {index} is not a finite number"
                    )
                        })?,
                )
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
            sweep_twist,
            sweep_twist_law,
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
