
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
    /// The total twist in degrees an applied SWEEP base used (the session
    /// `sweepTwist`, default `0`). Only a sweep row can carry it; the writer
    /// emits the additive `sweep_twist` key for a sweep row with a recorded
    /// value (minor 101) and omits it for a legacy sweep row (`None`) and every
    /// non-sweep row. A legacy sweep row still opens, but the rebuild chain
    /// refuses it with `feature.sweep_settings_missing` instead of guessing.
    pub sweep_twist: Option<f64>,
    /// The twist distribution law an applied SWEEP base used (`0` linear,
    /// `1` per segment, `2` eased). Only a sweep row can carry it; the writer
    /// emits the additive `sweep_twist_law` key for a sweep row with a recorded
    /// value (minor 101) and omits it for a legacy sweep row (`None`) and every
    /// non-sweep row.
    pub sweep_twist_law: Option<f64>,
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
/// Extra extrinsic features (REVOLVE) keep using [`record`], which passes
/// `false`; only EXTRUDE/EXTRUDECUT pass their session flag here. LOFT uses
/// [`record_loft`] so it can carry the closed-loft flag, SWEEP uses
/// [`record_sweep`] so it can carry the twist settings, and SHELL uses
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
        sweep_twist: None,
        sweep_twist_law: None,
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

/// Append one applied SWEEP feature with its twist settings.
///
/// `value` keeps the historical operation scalar (the path length the command
/// reported). `twist_degrees` is the session `sweepTwist` in degrees and
/// `law_number` the session `sweepTwistLaw` number (`0` linear, `1` per
/// segment, `2` eased). Both are stored verbatim so the rebuild chain replays
/// exactly the same geometry; the command has already validated the finite
/// twist range and the law.
pub(crate) fn record_sweep(
    rows: &mut Vec<FeatureHistoryRow>,
    target: EntityId,
    inputs: Vec<EntityId>,
    value: Option<f64>,
    twist_degrees: f64,
    law_number: f64,
) {
    record(rows, FeatureOperation::Sweep, target, inputs, value);
    if let Some(row) = rows.last_mut() {
        row.sweep_twist = Some(twist_degrees);
        row.sweep_twist_law = Some(law_number);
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
            sweep_twist: row.sweep_twist,
            sweep_twist_law: row.sweep_twist_law,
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
            sweep_twist: row.sweep_twist,
            sweep_twist_law: row.sweep_twist_law,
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
            if let Some(twist) = row
                .sweep_twist
                .filter(|_| row.operation == FeatureOperation::Sweep)
            {
                object.insert("sweep_twist".into(), json!(twist));
            }
            if let Some(law) = row
                .sweep_twist_law
                .filter(|_| row.operation == FeatureOperation::Sweep)
            {
                object.insert("sweep_twist_law".into(), json!(law));
            }
            Value::Object(object)
        })
        .collect()
}
