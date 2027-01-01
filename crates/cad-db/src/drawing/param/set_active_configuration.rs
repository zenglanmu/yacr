#![allow(unused_imports, unused_macros)]
use super::*;

/// Derived geometry planned for one effective parameter table.
///
/// Planning is read-only: it checks the binding budget, resolves every bound
/// element against `values`, constructs candidate geometries (keeping last-good
/// when a construction fails or a referenced parameter is suppressed) and
/// preflights locked layers. A refusal therefore leaves the database untouched;
/// the caller commits the plan with [`DrawingDatabase::commit_bound_rederive`].
///
/// Shared by [`DrawingDatabase::set_active_configuration`] and
/// [`DrawingDatabase::apply_param_config_table_with_rederive`] so a selection
/// and a configuration-table edit derive geometry through exactly one path.
pub(crate) struct BoundRederive {
    pub(crate) evaluated: BTreeSet<EntityId>,
    pub(crate) updated: Vec<EntityId>,
    pub(crate) diagnostics: Vec<ParamDiagnostic>,
    geometry_writes: Vec<(EntityId, SemanticGeometry)>,
    hatch_writes: Vec<(EntityId, crate::DbEntity)>,
}

/// What [`DrawingDatabase::commit_bound_rederive`] changed.
pub(crate) struct BoundRederiveCommit {
    pub(crate) evaluated: BTreeSet<EntityId>,
    pub(crate) updated: Vec<EntityId>,
    pub(crate) diagnostics: Vec<ParamDiagnostic>,
    pub(crate) geometry_changes: Vec<ObjectChange>,
    pub(crate) scope: ChangeScope,
}

impl DrawingDatabase {
    /// Plan the derived geometry for every bound element under `values`.
    ///
    /// Elements are processed in ascending [`EntityId`] order. A geometry that
    /// fails to construct keeps last-good (`param.blocked`); a binding to a
    /// parameter the effective configuration suppresses keeps last-good
    /// (`param.suppressed`). Every rewritten element passes
    /// `ensure_change_allowed_on_locked_layer` before anything mutates, so a
    /// locked layer refuses the whole call. The dependent HATCH rebuild hook
    /// runs after every lock preflight, staging boundary changes without
    /// mutating `self`.
    pub(crate) fn plan_bound_rederive(
        &self,
        values: &ParamValues,
        status: &param::ConfigStatus,
    ) -> CadResult<BoundRederive> {
        if self.param_bindings.len() > param::PARAM_MAX_AFFECTED {
            return Err(to_cad(ParamError::new(
                param::PARAM_BUDGET_EXCEEDED,
                format!(
                    "{} elements carry parameter bindings, over the {}-element budget",
                    self.param_bindings.len(),
                    param::PARAM_MAX_AFFECTED
                ),
            )));
        }

        let mut evaluated = BTreeSet::new();
        let mut updated = Vec::new();
        let mut diagnostics = Vec::new();
        let mut geometry_writes: Vec<(EntityId, SemanticGeometry)> = Vec::new();
        for (id, bindings) in &self.param_bindings {
            if bindings.is_empty() {
                continue;
            }
            let Some(entity) = self.entities.get(id) else {
                return Err(CadError::Invariant(format!(
                    "param.target_missing: bindings for unknown entity {}",
                    id.0
                )));
            };
            let type_key = param::geometry_type_key(&entity.geometry).ok_or_else(|| {
                to_cad(ParamError::new(
                    param::PARAM_NO_EVALUATOR,
                    format!(
                        "entity {} has parameter bindings but its geometry type has no evaluator",
                        id.0
                    ),
                ))
            })?;
            let resolved = match bindings.resolve(type_key, values) {
                Ok(resolved) => resolved,
                Err(error)
                    if error.code() == param::PARAM_UNKNOWN_REFERENCE
                        && references_suppressed(bindings, &status.suppressed) =>
                {
                    diagnostics.push(suppressed(*id, &error));
                    continue;
                }
                Err(error) => return Err(to_cad(error)),
            };
            evaluated.insert(*id);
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
            if geometry == entity.geometry {
                continue;
            }
            let mut candidate = entity.clone();
            candidate.geometry = geometry.clone();
            self.ensure_change_allowed_on_locked_layer(*id, Some(&candidate))?;
            updated.push(*id);
            geometry_writes.push((*id, geometry));
        }

        // Dependent HATCH rebuild (S5 P0): the configuration overlay rewrites
        // bound geometry directly, so stage those writes as boundary changes
        // and reuse the shared hook. It runs after every lock preflight and
        // before the commit mutates anything, so a refused switch writes
        // nothing. The hook never mutates `self` and skips hatches on locked or
        // frozen layers and any hatch that is itself staged.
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

        Ok(BoundRederive {
            evaluated,
            updated,
            diagnostics,
            geometry_writes,
            hatch_writes,
        })
    }

    /// Install a planned re-derivation into `self` and report what changed.
    ///
    /// Moves geometry and staged dependency rows in place and returns the
    /// `ObjectChange` list plus the shard scope of every rewritten element. The
    /// caller owns the revision bump so the configuration table and the derived
    /// geometry land in the same revision.
    pub(crate) fn commit_bound_rederive(&mut self, plan: BoundRederive) -> BoundRederiveCommit {
        let BoundRederive {
            evaluated,
            updated,
            diagnostics,
            geometry_writes,
            hatch_writes,
        } = plan;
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
        for id in &updated {
            if let Some(entity) = self.entities.get(id) {
                scope.element(&entity.space, id.0);
            }
        }
        let geometry_changes = updated
            .iter()
            .map(|id| ObjectChange::Update(ObjectId(id.0), ChangeMask::GEOMETRY))
            .collect();
        BoundRederiveCommit {
            evaluated,
            updated,
            diagnostics,
            geometry_changes,
            scope,
        }
    }

    /// Select (or clear) the active parameter configuration (ADR-0043 P1).
    ///
    /// The name is validated with [`cad_domain::param::resolve_active`] before
    /// anything mutates, so an unknown name or a parent cycle refuses the whole
    /// call. Selecting the name already active is a no-op (no revision bump).
    ///
    /// A configuration change is **global**: every bound element is re-derived
    /// from the new effective table, in ascending [`EntityId`] order, as one
    /// revision and one [`ChangeSet`]. The scope marks exactly the shards whose
    /// `geometry` was rewritten; the configuration table and the header are
    /// **not** marked (the overlays did not change and the selection is runtime
    /// state, never persisted).
    ///
    /// # Not undoable
    ///
    /// No history patch type exists for a selection, so `PARAM CONFIG` is
    /// deliberately not recorded as a [`cad_db::ParamPatch`] step. The geometry
    /// it derives is re-derived from the current table on the next edit; undo
    /// cannot restore "the other configuration" without recording runtime state.
    /// `cad-app` must not push a history step for this call.
    ///
    /// Locked layers still apply: a rewritten geometry is a row modification and
    /// refuses with `layer.locked` before anything mutates. A geometry that fails
    /// to construct keeps last-good (`param.blocked`); a binding to a parameter
    /// the new configuration suppresses keeps last-good (`param.suppressed`).
    pub fn set_active_configuration(
        &mut self,
        name: Option<String>,
        reason: &str,
        transaction: TransactionId,
    ) -> CadResult<ParametricOutcome> {
        let before = self.revision;
        if self.active_configuration.as_deref() == name.as_deref() {
            return Ok(ParametricOutcome {
                changes: ChangeSet {
                    database: self.id,
                    before,
                    after: before,
                    transaction,
                    reason: reason.to_string(),
                    changes: Vec::new(),
                    scope: ChangeScope::default(),
                },
                values: self.param_values()?,
                evaluated: BTreeSet::new(),
                updated: Vec::new(),
                diagnostics: Vec::new(),
            });
        }

        // Validate the target overlay before touching any state.
        let (effective, status) =
            param::resolve_active(&self.parameters, &self.param_configs, name.as_deref())
                .map_err(to_cad)?;
        let values = param::evaluate_table(&effective).map_err(to_cad)?;
        let plan = self.plan_bound_rederive(&values, &status)?;

        // ---- commit: selection + derived geometry, one revision. -----------------
        self.active_configuration = name;
        let committed = self.commit_bound_rederive(plan);
        // The selection is runtime state: when no geometry was rewritten the
        // revision still advances (the command happened) but the scope stays
        // empty, so a saver has nothing to write.
        self.revision = Revision(before.0 + 1);
        Ok(ParametricOutcome {
            changes: ChangeSet {
                database: self.id,
                before,
                after: self.revision,
                transaction,
                reason: reason.to_string(),
                changes: committed.geometry_changes,
                scope: committed.scope,
            },
            values,
            evaluated: committed.evaluated,
            updated: committed.updated,
            diagnostics: committed.diagnostics,
        })
    }
}
/// Diagnose bound geometry after a load (ADR-0043 D7/D6 second tier).
///
/// The element row's `geometry` is the **last successful evaluation** (D7); the
/// table and bindings are the authority. Opening compares them without touching
/// the database:
///
/// * a stored geometry that disagrees with the pure evaluation is kept and
///   reported as [`cad_domain::param::PARAM_RECOMPUTED`] — the archive stays the
///   authority until an edit re-derives the value and marks the shard dirty;
/// * a construction failure keeps the stored geometry and reports
///   [`cad_domain::param::PARAM_BLOCKED`]. Reloading the same archive reproduces
///   the same diagnostic because evaluation is a pure function (D6).
///
/// # Why this must not mutate
///
/// There is no dirty scope at load. Replacing the stored geometry here would make
/// the in-memory row disagree with the archive, and the first save would
/// raw-copy the stale shard forever (`copyable_shard` only looks at
/// `ChangeScope`). A load is therefore a **diagnosis**, not an edit: no
/// mutation, no revision bump, no `ChangeSet`, no shard dirty.
///
/// # No lock rule here
///
/// Opening is not an edit, so a locked layer does not refuse anything here. The
/// lock rules live only on [`DrawingDatabase::apply_parametric_update`].
///
/// The binding count is bounded by [`cad_domain::param::PARAM_MAX_AFFECTED`], and
/// the list is assigned in ascending [`EntityId`] order so the result is
/// deterministic.
pub(crate) fn reconcile_loaded_parameters(database: &mut DrawingDatabase) -> CadResult<()> {
    if database.param_bindings.len() > param::PARAM_MAX_AFFECTED {
        return Err(to_cad(ParamError::new(
            param::PARAM_BUDGET_EXCEEDED,
            format!(
                "{} elements carry parameter bindings, over the {}-element budget",
                database.param_bindings.len(),
                param::PARAM_MAX_AFFECTED
            ),
        )));
    }
    let values = param::evaluate_table(&database.parameters).map_err(to_cad)?;
    let mut diagnostics = Vec::new();
    for (id, bindings) in &database.param_bindings {
        if bindings.is_empty() {
            continue;
        }
        let Some(entity) = database.entities.get(id) else {
            return Err(CadError::Invariant(format!(
                "param.target_missing: bindings for unknown entity {}",
                id.0
            )));
        };
        let Some(type_key) = param::geometry_type_key(&entity.geometry) else {
            diagnostics.push(ParamDiagnostic {
                entity: Some(*id),
                code: param::PARAM_BLOCKED,
                detail: format!(
                    "{}: entity {} has bindings but its geometry type has no evaluator",
                    param::PARAM_NO_EVALUATOR,
                    id.0
                ),
            });
            continue;
        };
        let resolved = match bindings.resolve(type_key, &values) {
            Ok(resolved) => resolved,
            Err(error) => {
                diagnostics.push(blocked(*id, &error));
                continue;
            }
        };
        let mut derived = entity.geometry.clone();
        let mut failure = None;
        for (slot, value) in resolved {
            match param::apply_slot(&derived, &slot, value) {
                Ok(next) => derived = next,
                Err(error) => {
                    failure = Some(error);
                    break;
                }
            }
        }
        if let Some(error) = failure {
            diagnostics.push(blocked(*id, &error));
            continue;
        }
        if derived != entity.geometry {
            diagnostics.push(ParamDiagnostic {
                entity: Some(*id),
                code: param::PARAM_RECOMPUTED,
                detail: format!(
                    "entity {}: stored geometry disagrees with the parameter table \
                     (stored {:?}, derived {:?}); kept as stored until an edit",
                    id.0, entity.geometry, derived
                ),
            });
        }
    }
    database.param_diagnostics = diagnostics;
    Ok(())
}
pub(crate) fn blocked(id: EntityId, error: &ParamError) -> ParamDiagnostic {
    ParamDiagnostic {
        entity: Some(id),
        code: param::PARAM_BLOCKED,
        detail: error.to_string(),
    }
}
/// Whether any binding expression references a parameter the active
/// configuration suppresses (ADR-0043 P1).
///
/// Only used to classify a `param.unknown_reference` refusal: a binding to a
/// suppressed parameter is the documented second-tier case, every other
/// resolution failure is static.
pub(crate) fn references_suppressed(
    bindings: &ParamBindings,
    suppressed: &BTreeSet<ParamSeq>,
) -> bool {
    if suppressed.is_empty() {
        return false;
    }
    bindings.entries().any(|(_, expr)| {
        let mut refs = BTreeSet::new();
        expr.references(&mut refs);
        refs.iter().any(|seq| suppressed.contains(seq))
    })
}
/// The second-tier diagnostic for an element bound to a suppressed parameter.
pub(crate) fn suppressed(id: EntityId, error: &ParamError) -> ParamDiagnostic {
    ParamDiagnostic {
        entity: Some(id),
        code: param::PARAM_SUPPRESSED,
        detail: error.to_string(),
    }
}
pub(crate) fn to_cad(error: ParamError) -> CadError {
    CadError::InvalidInput(format!("{}: {}", error.code(), error.detail()))
}
