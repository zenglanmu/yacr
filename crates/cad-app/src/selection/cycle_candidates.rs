//! Real labels for the selection-cycling candidate stack.
//!
//! `pick_candidates` already answers **which** objects overlap under one
//! pickbox (nearest first). The status bar's overlapping-object list needs
//! human-readable rows for that exact stack, and inventing names from a second
//! query would let the list disagree with what `Shift+Space` really steps
//! through. [`selection_cycle_candidate_rows`] therefore takes the candidate
//! refs the host resolved from the one multi-candidate pick and reads each
//! row's kind/layer/handle from the authoritative drawing:
//!
//! * `kind` is the stored entity type key (`AcDbLine`, `AcDbCircle`, …), the
//!   same value the properties panel's `type` row shows;
//! * `layer` is the ref's **effective** layer name (a block member on layer
//!   `0` belongs to its `INSERT`'s layer, the same rule visibility uses);
//! * `handle` is the stored source handle, omitted when the entity has none;
//! * `instance`/`subElement` distinguish block-instance members and
//!   sub-elements from a top-level entity with the same handle.
//!
//! The projection is all-or-nothing: if any ref no longer resolves (stale
//! stack after an edit) or the stack exceeds the pick bound, it returns `None`
//! instead of a shortened or fabricated list. An empty stack is `Some(vec![])`.

use cad_db::DrawingDatabase;
use cad_domain::SelectionRef;

use crate::picking::{ref_effective_layer, MAX_SELECTION_CYCLE_CANDIDATES};

/// One real row of the selection-cycling candidate list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionCycleCandidate {
    /// Position in the host's candidate stack (`0` is the click top hit).
    pub index: usize,
    /// Stored entity type key (`AcDbLine`, …).
    pub kind: String,
    /// Effective layer name (resolved through the `INSERT` chain).
    pub layer: String,
    /// Stored source handle, or `None` when the entity carries none.
    pub handle: Option<String>,
    /// Instance path (`a > b`) for a block-instance member, else `None`.
    pub instance: Option<String>,
    /// Sub-element key (for example a mesh face), else `None`.
    pub sub_element: Option<String>,
}

/// Project ordered candidate rows from the real candidate refs.
///
/// `candidates` must be the stack the multi-candidate pick returned (same
/// order). Returns `None` when the projection cannot be faithful — any ref
/// fails to resolve or the stack is larger than the pick bound — so a UI can
/// omit the list rather than show a truncated or invented one. An empty stack
/// is `Some(vec![])`.
pub fn selection_cycle_candidate_rows(
    database: &DrawingDatabase,
    candidates: &[SelectionRef],
) -> Option<Vec<SelectionCycleCandidate>> {
    if candidates.is_empty() {
        return Some(Vec::new());
    }
    if candidates.len() > MAX_SELECTION_CYCLE_CANDIDATES {
        return None;
    }
    let scope = database.root_layer_scope();
    let mut rows = Vec::with_capacity(candidates.len());
    for (index, reference) in candidates.iter().enumerate() {
        let entity = database.entity(reference.entity)?;
        let layer_id = ref_effective_layer(database, scope, reference)?;
        let layer = match database.layer(layer_id) {
            Some(layer) => layer.name.clone(),
            None => format!("unresolved ({})", layer_id.0),
        };
        let handle = entity
            .object
            .source_handle
            .clone()
            .filter(|handle| !handle.trim().is_empty());
        let instance = if reference.instance.0.is_empty() {
            None
        } else {
            Some(
                reference
                    .instance
                    .0
                    .iter()
                    .map(|id| id.0.to_string())
                    .collect::<Vec<_>>()
                    .join(" > "),
            )
        };
        let sub_element = reference
            .sub_element
            .as_ref()
            .map(|sub| sub.source_key.clone());
        rows.push(SelectionCycleCandidate {
            index,
            kind: entity.object.type_key.clone(),
            layer,
            handle,
            instance,
            sub_element,
        });
    }
    Some(rows)
}
