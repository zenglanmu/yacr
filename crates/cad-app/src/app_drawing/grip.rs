//! `GRIPSTRETCH`: apply one grip drag to one handle, or (multi-hot `Stretch`)
//! to every hot handle by the same displacement.
//!
//! This is the command half of the grip model in [`crate::grips`]. The model
//! decides which handles an entity exposes, which handle a pick hits and what
//! geometry a drag of it produces ([`crate::grips::apply_grip`]); this module
//! re-reads the addressed entity from the authoritative drawing, hands its
//! **current** geometry to that drag rule and, only on `Ok`, stages exactly one
//! `update_entity` in one transaction / one undo step.
//!
//! ## Multi-hot `Stretch` (`others`)
//!
//! A multi-hot grip session (`Shift`-selected handles) moves every hot handle by
//! the same displacement as the dragged one. The payload's `others` lists the
//! extra hot handles; each is re-resolved by its [`crate::grips::GripId`]
//! (`entity`, `kind`, **`index`**) against the current geometry and receives
//! `original_handle_position + (to - dragged_handle_position)`. Index addressing
//! is what keeps a coincident vertex at another index untouched: no rule here
//! ever selects a vertex by comparing positions. Every affected entity is
//! preflighted in memory before the transaction; the transaction then stages one
//! `update_entity` per changed entity and still records **one** undo entry, so a
//! refusal at any handle writes nothing. An empty `others` is the existing
//! single-handle path.
//!
//! ## The payload is a gesture's data, not a gesture
//!
//! [`crate::CommandPayload::GripStretch`] carries `{ id, to }`: the handle id
//! resolved at pick time plus the world point the pointer resolved to. The
//! gesture that produces it lives in `cad-host` (`input/grip_drag.rs`): a press
//! on a handle arms a drag, the pointer moves the marker preview, and the
//! release commits exactly one command. Nothing in this module knows about a
//! pointer, a marker or a session; the command exists so the write path, its
//! refusals and its one-undo-entry guarantee are pinned independently of the
//! host that now feeds it.
//!
//! ## Nothing on refusal
//!
//! Every refusal happens **before** `begin_drawing_transaction`, so a refused
//! drag writes nothing: no entity update, no revision bump, no `ChangeSet` and —
//! the reason `grip.zero_displacement` is an error instead of an empty `Ok` — no
//! empty undo entry.
//!
//! * `grip.target_missing` — the id's entity does not resolve in this document;
//! * `property.not_addressable` — the addressed entity is **not** a model-space
//!   entity: a block-definition member (reachable only through an `INSERT`
//!   instance path) or a paper-space entity. This **reuses** the property-write
//!   reachability reason rather than inventing a second addressability model. A
//!   [`crate::grips::GripId`] carries no instance path and no sub-element field,
//!   so those two forms cannot even be expressed in the payload; the reachable
//!   case behind them ("this id does not name a directly editable model-space
//!   entity") is exactly what this check refuses;
//! * `grip.non_finite_target` — `to` has a `NaN`/infinite coordinate, refused
//!   before the drawing is read at all (the model would refuse it too, with the
//!   same code);
//! * `grip.stale_handle`, `grip.zero_displacement`, `grip.unsupported_kind` —
//!   surfaced verbatim from [`crate::grips::apply_grip`], which re-validates the
//!   handle against the **current** geometry (a stale id is never trusted);
//! * a missing `GripStretch` payload — the bare `GRIPSTRETCH` selector carries no
//!   handle, so it is refused by name here (the typed command line never
//!   fabricates a drag).
//!
//! ## Not `STRETCH`
//!
//! This never routes through [`CommandId::StretchEntities`] / the crossing-window
//! stretch: that command moves every vertex inside a rectangle (or whole
//! entities) and has its own refusal set. A grip drag moves only the addressed
//! handle(s), by index, and the model's `apply_grip` output is what gets stored.

use super::*;
use crate::grips::{
    apply_grip, finite_target, grips_for_entity, GripId, REASON_STALE_HANDLE, REASON_TARGET_MISSING,
};

impl Application {
    /// Apply one grip drag as one `update_entity` in one transaction.
    ///
    /// Refusals are listed in the module doc; each one leaves the drawing
    /// untouched (no revision bump, no `ChangeSet`, no undo entry) because none of
    /// them opens a transaction. On success the stored geometry is the model's
    /// drag output verbatim — for a `LINE` the untouched endpoint keeps its exact
    /// `f64` bits, because the rule returns the two stored points rather than
    /// recomputing a pair.
    pub(crate) fn grip_stretch(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let CommandPayload::GripStretch(grip) = &command.payload else {
            return Err(CadError::InvalidInput(
                "GRIPSTRETCH needs a GripStretch { id, to } payload; the bare selector \
                 carries no handle to drag"
                    .into(),
            ));
        };
        // Refuse a non-finite target before the drawing is even read: there is
        // nothing to validate it against and no transaction may be built.
        finite_target(grip.to)?;

        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();

        // The dragged handle first, then the extra hot handles of a multi-hot
        // Stretch (duplicates and the primary id itself are ignored).
        let mut handles: Vec<GripId> = Vec::with_capacity(1 + grip.others.len());
        handles.push(grip.id);
        for other in &grip.others {
            if *other != grip.id && !handles.contains(other) {
                handles.push(*other);
            }
        }

        // Preflight every addressed handle against the **current** geometry
        // before any transaction exists: a deleted/moved/non-model entity or a
        // stale kind/index is a named refusal and leaves the drawing untouched.
        // Each handle's original live position is read here (never inferred from
        // a position predicate) so the shared displacement is exact.
        let mut starts: Vec<(GripId, Point3)> = Vec::with_capacity(handles.len());
        let mut originals: Vec<(EntityId, DbEntity)> = Vec::new();
        for id in &handles {
            let entity = drawing.entity(id.entity).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "{REASON_TARGET_MISSING}: GRIPSTRETCH target {} does not exist",
                    id.entity.0
                ))
            })?;
            if entity.space != SpaceId::Model {
                return Err(CadError::Unsupported(format!(
                    "property.not_addressable: GRIPSTRETCH target {} is a {} entity; grip \
                     editing addresses model-space entities only",
                    entity.id.0,
                    space_kind(&entity.space)
                )));
            }
            let handle = match grips_for_entity(entity)
                .into_iter()
                .find(|handle| handle.id == *id)
            {
                Some(handle) => handle,
                None => {
                    // Let the drag rule itself name the refusal for a geometry
                    // with no grip model (`grip.unsupported_kind`,
                    // `grip.unsupported_table`, `grip.partial_ellipse`, …) or a
                    // handle id that no longer exists (`grip.stale_handle`), so
                    // the refusal set is exactly the single-handle one.
                    let _ = apply_grip(&entity.geometry, id, grip.to)?;
                    return Err(CadError::InvalidInput(format!(
                        "{REASON_STALE_HANDLE}: GRIPSTRETCH handle {id:?} no longer matches \
                         the current geometry"
                    )));
                }
            };
            starts.push((*id, handle.position));
            if !originals
                .iter()
                .any(|(existing, _)| existing.0 == id.entity.0)
            {
                originals.push((id.entity, entity.clone()));
            }
        }
        let from = starts[0].1;
        let delta = Point3 {
            x: grip.to.x - from.x,
            y: grip.to.y - from.y,
            z: grip.to.z - from.z,
        };

        // Apply each addressed handle to its entity's working geometry in id
        // order. `apply_grip` is index-addressed; a vertex coincident with a hot
        // one but at another index is never touched. Any `Err` here has staged
        // nothing, so the whole multi-handle command is refused atomically.
        let mut working: Vec<(EntityId, DbEntity, SemanticGeometry)> = originals
            .into_iter()
            .map(|(entity_id, entity)| {
                let geometry = entity.geometry.clone();
                (entity_id, entity, geometry)
            })
            .collect();
        for (index, (id, start)) in starts.iter().enumerate() {
            let target = if index == 0 {
                grip.to
            } else {
                Point3 {
                    x: start.x + delta.x,
                    y: start.y + delta.y,
                    z: start.z + delta.z,
                }
            };
            let entry = working
                .iter_mut()
                .find(|(entity_id, _, _)| entity_id.0 == id.entity.0)
                .ok_or_else(|| {
                    CadError::Invariant("grip entity vanished during preflight".into())
                })?;
            entry.2 = apply_grip(&entry.2, id, target)?;
        }

        let transaction = next_transaction_id();
        let mut candidate = drawing.as_ref().clone();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("stretch grip", transaction)?;
            for (_, before, geometry) in &working {
                let mut after = before.clone();
                after.geometry = geometry.clone();
                staged.update_entity(after)?;
            }
            staged.commit()?
        };
        // Read every committed entity back so each undo patch's `after` is the
        // exact stored value, never a re-derivation; one transaction covers the
        // whole hot set, so Undo restores all of it in one step.
        let mut patches = Vec::with_capacity(working.len());
        let mut objects = Vec::with_capacity(working.len());
        for (_, before, _) in &working {
            let after = candidate.entity(before.id).cloned().ok_or_else(|| {
                CadError::Invariant("grip-stretched entity vanished after commit".into())
            })?;
            patches.push(drawing_patch(before.id, Some(before.clone()), Some(after)));
            objects.push(ObjectId(before.id.0));
        }
        let diagnostic_object = objects.first().copied();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "stretch grip".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: diagnostic_object,
                code: "drawing.gripstretch".into(),
                message: "GRIPSTRETCH: moved one or more grip handles".into(),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

/// Name the space a refused grip target lives in (ASCII, for the reason text).
fn space_kind(space: &SpaceId) -> &'static str {
    match space {
        SpaceId::Model => "model-space",
        SpaceId::Paper(_) => "paper-space",
        SpaceId::Block(_) => "block-definition",
    }
}
