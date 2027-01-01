#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// Apply parameter-row and binding patches as **one** revision (ADR-0043 D8).
    ///
    /// The commit is all-or-nothing in two tiers (D6):
    ///
    /// 1. **Static** failures refuse the whole batch before anything mutates: a
    ///    patch whose sides disagree about its `seq`, a duplicate sequence or
    ///    binding target, a binding target that does not exist
    ///    (`param.target_missing`), an element with bindings but no evaluator
    ///    (`param.no_evaluator`), an unknown slot (`param.unknown_slot`), a kind
    ///    mismatch (`param.unit_mismatch`), any `resolve` failure on an affected
    ///    element (dangling reference included), and any table-level failure from
    ///    [`cad_domain::param::evaluate_table`] (dangling reference, cycle,
    ///    budget). Nothing is partially written. This is what stops the public
    ///    path from persisting a document its own builder would refuse.
    /// 2. **Derived geometry** failures do not refuse the commit: only a
    ///    `param.geometry_failed` from
    ///    [`cad_domain::param::apply_slot`] keeps the element's last-good
    ///    geometry and publishes a [`ParamDiagnostic`] whose code is
    ///    `param.blocked`. Every other slot error (`param.unknown_slot`,
    ///    `param.no_evaluator`, `param.invalid_value`) is still a static refusal.
    ///
    /// # Locked layers
    ///
    /// A real geometry replacement is a row modification and goes through
    /// [`DrawingDatabase::ensure_change_allowed_on_locked_layer`]; a real binding
    /// change rewrites the row's `params` block and goes through
    /// [`DrawingDatabase::ensure_row_writable`]. Both run before phase 3 mutates
    /// anything, so a locked layer refuses the whole batch with `layer.locked`.
    /// A no-op patch (identical bindings and geometry) is not a modification and
    /// is allowed, mirroring the display path's "only effective changes" rule.
    ///
    /// # Derived geometry carried on the patch
    ///
    /// [`ParamBindingPatch::after_geometry`], when present, is installed verbatim
    /// (exact replay) instead of re-deriving. That is how undoing a bind restores
    /// the pre-bind geometry (`after: None` plus `after_geometry: Some(..)`), and
    /// why a history step no longer duplicates entity rows.
    ///
    /// Only the changed reference closure is re-evaluated
    /// ([`cad_domain::param::affected_params`] →
    /// [`cad_domain::param::affected_entities`]), in ascending `EntityId` order,
    /// so the result is deterministic.
    ///
    /// # Dependent HATCH rebuild (S5 P0)
    ///
    /// The parameter/binding write is a validated new write, so it reuses the
    /// same [`crate::drawing::hatch_rebind::append_hatch_updates`] hook as
    /// `apply_drawing_changes_combined`: the derived geometry updates are
    /// staged as boundary changes **before** the hook runs, every affected
    /// hatch is rebuilt or degraded from the post-write boundaries, and its row
    /// lands in this same revision / `ChangeSet` / undo step. The hook skips a
    /// hatch that is itself part of this batch and hatches on locked/frozen
    /// layers, so there is no duplicate write and no recursion. All static and
    /// lock refusals happen before the hook, so a refused batch writes nothing
    /// (hatch rows included).
    ///
    /// An empty batch is a no-op: same revision, no changes, an empty scope.
    /// Any content change raises the revision by exactly one.
    ///
    /// # Why the scope must be filled here
    ///
    /// Both halves of the edit are persisted rows: `tables/parameters.json` and
    /// the element shard rows carrying the `params` block **and** the rewritten
    /// `geometry`. `cad-store-zip`'s `copyable_shard` decides raw-copy purely
    /// from `scope.shards ∪ scope.prev_shards`. An unmarked shard is copied
    /// verbatim, so a missing `element()` makes the **first** save look correct
    /// (the writer rewrote the file for an unrelated reason) and the **second**
    /// save silently re-emit the old `params`/geometry bytes while reporting
    /// success. That is the exact failure mode `apply_bim_updates` documents.
    ///
    /// Every binding-patch target is marked even when its bindings did not
    /// change, and every replaced geometry is marked; the header is never marked
    /// because parameter identity is table-local (no `IdKind`, no counter — D12).
    pub fn apply_parametric_update(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        param_patches: &[ParamPatch],
        binding_patches: &[ParamBindingPatch],
    ) -> CadResult<ParametricOutcome> {
        let before = self.revision;
        let empty = |values: ParamValues| ParametricOutcome {
            changes: ChangeSet {
                database: self.id,
                before,
                after: before,
                transaction,
                reason: reason.to_string(),
                changes: Vec::new(),
                scope: ChangeScope::default(),
            },
            values,
            evaluated: BTreeSet::new(),
            updated: Vec::new(),
            diagnostics: Vec::new(),
        };
        if param_patches.is_empty() && binding_patches.is_empty() {
            return Ok(empty(self.param_values()?));
        }

        // ---- Phase 1: validate everything before mutating anything. -------------

        let mut next_table = self.parameters.clone();
        let mut changed_seqs: BTreeSet<ParamSeq> = BTreeSet::new();
        let mut seen_seqs: BTreeSet<ParamSeq> = BTreeSet::new();
        for patch in param_patches {
            if !seen_seqs.insert(patch.seq) {
                return Err(CadError::Invariant(format!(
                    "a parameter batch names sequence {} more than once",
                    patch.seq.0
                )));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(format!(
                    "param.invalid_value: parameter patch {} needs a before or after row",
                    patch.seq.0
                )));
            }
            for row in patch.before.iter().chain(patch.after.iter()) {
                if row.seq != patch.seq {
                    return Err(CadError::InvalidInput(format!(
                        "param.invalid_value: parameter patch {} carries a row with sequence {}",
                        patch.seq.0, row.seq.0
                    )));
                }
            }
            // A patch that repeats the stored row changes no table content; it
            // must not make dependents look affected.
            if patch.before == patch.after {
                continue;
            }
            changed_seqs.insert(patch.seq);
            match &patch.after {
                Some(row) => next_table.insert(row.clone()).map_err(to_cad)?,
                None => {
                    next_table.remove(patch.seq);
                }
            }
        }

        // Every configuration overlay (not only the active one) must still name
        // rows of the post-patch base table, and every feature slot map must
        // still resolve. Otherwise the edit would save a table the reader
        // refuses to open.
        self.param_configs.validate(&next_table).map_err(to_cad)?;
        crate::feature::validate_feature_bindings(self, &next_table)?;

        let mut seen_entities: BTreeSet<EntityId> = BTreeSet::new();
        let mut next_bindings: BTreeMap<EntityId, Option<ParamBindings>> = BTreeMap::new();
        let mut next_geometry: BTreeMap<EntityId, SemanticGeometry> = BTreeMap::new();
        for patch in binding_patches {
            if !seen_entities.insert(patch.id) {
                return Err(CadError::Invariant(format!(
                    "a parameter batch names entity {:?} more than once",
                    patch.id
                )));
            }
            if !self.entities.contains_key(&patch.id) {
                return Err(CadError::InvalidInput(format!(
                    "param.target_missing: entity {} does not exist in this drawing",
                    patch.id.0
                )));
            }
            // `Some(empty)` is not a stored block: normalize it to `None` so the
            // element row never gains `"params": {}` (minor tier 8 for nothing).
            next_bindings.insert(
                patch.id,
                patch.after.clone().filter(|bindings| !bindings.is_empty()),
            );
            if let Some(geometry) = &patch.after_geometry {
                next_geometry.insert(patch.id, (*geometry).clone());
            }
        }

        // The new base table must be a DAG, and the active overlay must still
        // resolve over it. All four tables (base/effective before and after) are
        // kept distinct: only the base is ever stored.
        let (before_effective, _) = self.effective_parameters()?;
        let (after_effective, after_status) = param::resolve_active(
            &next_table,
            &self.param_configs,
            self.active_configuration.as_deref(),
        )
        .map_err(to_cad)?;
        let values = param::evaluate_table(&after_effective).map_err(to_cad)?;

        for patch in binding_patches {
            let Some(after) = &patch.after else { continue };
            if after.is_empty() {
                continue;
            }
            let entity = match self.entities.get(&patch.id) {
                Some(entity) => entity,
                // The target existence check above already refused a missing
                // row; an orphaned binding can never be indexed into a panic.
                None => continue,
            };
            let type_key = param::geometry_type_key(&entity.geometry).ok_or_else(|| {
                to_cad(ParamError::new(
                    param::PARAM_NO_EVALUATOR,
                    format!(
                        "entity {} has parameter bindings but its geometry type has no evaluator",
                        patch.id.0
                    ),
                ))
            })?;
            if let Err(error) = after.resolve(type_key, &values) {
                // A binding that names a suppressed parameter is not a static
                // failure: the element is blocked and keeps last-good geometry.
                if error.code() == param::PARAM_UNKNOWN_REFERENCE
                    && references_suppressed(after, &after_status.suppressed)
                {
                    continue;
                }
                return Err(to_cad(error));
            }
        }

        // ---- Phase 2: re-evaluate the affected closure, ascending id order. -----

        let mut affected = param::affected_params(&before_effective, &changed_seqs);
        affected.extend(param::affected_params(&after_effective, &changed_seqs));
        let directly_changed: BTreeSet<EntityId> = binding_patches
            .iter()
            .filter(|patch| {
                patch
                    .after
                    .as_ref()
                    .is_some_and(|bindings| !bindings.is_empty())
                    || patch.after_geometry.is_some()
            })
            .map(|patch| patch.id)
            .collect();
        // The domain helper checks this while it grows the set; check it before
        // the loop so an over-budget batch cannot slip through when every entry
        // is already in `directly_changed` (the loop then never runs).
        if directly_changed.len() > param::PARAM_MAX_AFFECTED {
            return Err(to_cad(ParamError::new(
                param::PARAM_BUDGET_EXCEEDED,
                format!(
                    "{} binding targets exceed the {}-element budget",
                    directly_changed.len(),
                    param::PARAM_MAX_AFFECTED
                ),
            )));
        }
        let entities = param::affected_entities(&self.param_bindings, &affected, &directly_changed)
            .map_err(to_cad)?;

        let mut evaluated = BTreeSet::new();
        let mut updated = Vec::new();
        let mut diagnostics = Vec::new();
        let mut geometry_writes: Vec<(EntityId, SemanticGeometry)> = Vec::new();

        for id in &entities {
            let Some(entity) = self.entities.get(id) else {
                // Referential integrity is the builder's invariant; a binding to
                // a deleted row would be a bug outside this write path.
                continue;
            };
            // An explicit `after_geometry` is an exact replay (undo of a bind,
            // or a caller that already knows the derived value); otherwise the
            // bindings are re-derived as usual.
            let target = match next_geometry.get(id) {
                Some(geometry) => (*geometry).clone(),
                None => {
                    let bindings = match next_bindings.get(id) {
                        Some(Some(bindings)) => Some(bindings),
                        Some(None) => None,
                        None => self.param_bindings.get(id),
                    };
                    let Some(bindings) = bindings else { continue };
                    if bindings.is_empty() {
                        continue;
                    }
                    evaluated.insert(*id);
                    // A type with no evaluator is a static failure: the builder
                    // already refuses such a binding, and the public path must
                    // not persist a row its own reader would refuse.
                    let type_key = param::geometry_type_key(&entity.geometry).ok_or_else(|| {
                        to_cad(ParamError::new(
                            param::PARAM_NO_EVALUATOR,
                            format!(
                                "entity {} has parameter bindings but its geometry type has no \
                                 evaluator",
                                id.0
                            ),
                        ))
                    })?;
                    // Resolution failures are static (refuse) except a reference
                    // to a parameter the active configuration suppresses: that
                    // element is blocked and keeps its last-good geometry.
                    let resolved = match bindings.resolve(type_key, &values) {
                        Ok(resolved) => resolved,
                        Err(error)
                            if error.code() == param::PARAM_UNKNOWN_REFERENCE
                                && references_suppressed(bindings, &after_status.suppressed) =>
                        {
                            diagnostics.push(suppressed(*id, &error));
                            continue;
                        }
                        Err(error) => return Err(to_cad(error)),
                    };
                    let mut geometry = entity.geometry.clone();
                    let mut failure = None;
                    for (slot, value) in resolved {
                        match param::apply_slot(&geometry, &slot, value) {
                            Ok(next) => geometry = next,
                            Err(error) if error.code() == param::PARAM_GEOMETRY_FAILED => {
                                failure = Some(error);
                                break;
                            }
                            Err(error) => return Err(to_cad(error)),
                        }
                    }
                    if let Some(error) = failure {
                        diagnostics.push(blocked(*id, &error));
                        continue;
                    }
                    geometry
                }
            };
            if target == entity.geometry {
                continue;
            }
            // Geometry is a row write: a locked layer refuses it before anything
            // is mutated, exactly like every other drawing edit.
            let mut candidate = entity.clone();
            candidate.geometry = target.clone();
            self.ensure_change_allowed_on_locked_layer(*id, Some(&candidate))?;
            geometry_writes.push((*id, target));
            updated.push(*id);
        }

        // A real binding change rewrites the `params` block of the row, which is
        // a modification too. Checked before phase 3 mutates anything.
        for patch in binding_patches {
            let before = patch.before.clone().filter(|bindings| !bindings.is_empty());
            let after = patch.after.clone().filter(|bindings| !bindings.is_empty());
            if before != after {
                self.ensure_row_writable(
                    patch.id,
                    &format!(
                        "cannot modify parameter bindings of entity {} on",
                        patch.id.0
                    ),
                )?;
            }
        }

        // Dependent HATCH rebuild (S5 P0): stage the derived geometry writes as
        // boundary changes and let the one shared hook append rebuilt/degraded
        // hatch rows. It runs after every static/lock preflight above and before
        // phase 3 mutates anything, so a refused batch leaves the database
        // untouched. The staged list is local: the hook never mutates `self`.
        let mut staged: Vec<(EntityId, Option<crate::DbEntity>)> =
            Vec::with_capacity(geometry_writes.len());
        for (id, geometry) in &geometry_writes {
            if let Some(entity) = self.entities.get(id) {
                let mut after = entity.clone();
                after.geometry = geometry.clone();
                staged.push((*id, Some(after)));
            }
        }
        let geometry_len = staged.len();
        let gap_tolerance = self.hatch_gap_tolerance();
        crate::drawing::hatch_rebind::append_hatch_updates(self, &mut staged, gap_tolerance);
        crate::drawing::dimension_rebind::append_dimension_updates(self, &mut staged);
        let mut hatch_writes: Vec<(EntityId, crate::DbEntity)> = Vec::new();
        for (id, change) in staged.into_iter().skip(geometry_len) {
            if let Some(entity) = change {
                hatch_writes.push((id, entity));
            }
        }
        for (id, _) in &hatch_writes {
            if !updated.contains(id) {
                updated.push(*id);
            }
        }
        updated.sort();

        // ---- Phase 3: mutate, then publish one ChangeSet. -----------------------

        let table_changed = self.parameters != next_table;
        if table_changed {
            self.parameters = next_table;
        }
        for patch in binding_patches {
            match patch.after.clone().filter(|bindings| !bindings.is_empty()) {
                Some(bindings) => {
                    self.param_bindings.insert(patch.id, bindings);
                }
                None => {
                    self.param_bindings.remove(&patch.id);
                }
            }
        }
        for (id, geometry) in &geometry_writes {
            if let Some(entity) = self.entities.get_mut(id) {
                entity.geometry = geometry.clone();
            }
        }
        for (id, update) in &hatch_writes {
            if let Some(entity) = self.entities.get_mut(id) {
                *entity = update.clone();
            }
        }

        let mut scope = ChangeScope::default();
        if table_changed {
            scope.table(TableKind::Parameters);
        }
        // Every addressed element, even a no-op patch: the old `params` bytes are
        // not the new bytes, and a raw-copied shard would keep them.
        for patch in binding_patches {
            if let Some(entity) = self.entities.get(&patch.id) {
                scope.element(&entity.space, patch.id.0);
            }
        }
        for id in &entities {
            if let Some(entity) = self.entities.get(id) {
                scope.element(&entity.space, id.0);
            }
        }
        for id in &updated {
            if let Some(entity) = self.entities.get(id) {
                scope.element(&entity.space, id.0);
            }
        }

        let bindings_changed = binding_patches.iter().any(|patch| {
            patch.before.clone().filter(|bindings| !bindings.is_empty())
                != patch.after.clone().filter(|bindings| !bindings.is_empty())
        });
        // Carrying a derived geometry on the patch is itself a recorded change
        // (the undo/redo replay depends on it), so it counts for the bump even
        // when the applied geometry happens to equal the stored one.
        let geometry_patch_changed = binding_patches
            .iter()
            .any(|patch| patch.before_geometry != patch.after_geometry);
        let changed =
            table_changed || bindings_changed || geometry_patch_changed || !updated.is_empty();
        let after = if changed {
            Revision(before.0 + 1)
        } else {
            before
        };
        self.revision = after;

        Ok(ParametricOutcome {
            changes: ChangeSet {
                database: self.id,
                before,
                after,
                transaction,
                reason: reason.to_string(),
                changes: updated
                    .iter()
                    .map(|id| ObjectChange::Update(ObjectId(id.0), ChangeMask::GEOMETRY))
                    .collect(),
                scope,
            },
            values,
            evaluated,
            updated,
            diagnostics,
        })
    }
}
