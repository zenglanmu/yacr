#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// Replace the whole configuration table and the active selection as **one**
    /// revision (ADR-0043 P1; the `CONFIGNEW`/`CONFIGRENAME`/`CONFIGDELETE`/
    /// `CONFIGDESC`/`CONFIGSET`/`CONFIGUNSET` command forms).
    ///
    /// The caller builds the next table from the current one (create, rename or
    /// delete) and passes the selection that must apply afterwards. Validation
    /// runs before anything mutates:
    ///
    /// * an over-budget table refuses with `param.budget_exceeded`;
    /// * [`cad_domain::param::ParamConfigTable::validate`] refuses an unknown
    ///   parent, a parent cycle and an override/suppression of a missing base
    ///   sequence (`param.unknown_config` / `param.config_cycle` /
    ///   `param.unknown_reference`);
    /// * a non-`None` selection that names no row of `next` refuses with
    ///   `param.unknown_config`.
    ///
    /// The returned [`ChangeSet`] always marks `tables/configurations.json`
    /// dirty. When the active selection is set, the stored edit is also applied
    /// to the effective table and every bound element is re-derived **in the
    /// same revision** through the shared
    /// [`DrawingDatabase::plan_bound_rederive`] path (locked layers refuse the
    /// whole call before anything mutates; a construction failure or a
    /// suppressed binding keeps last-good and reports `param.blocked` /
    /// `param.suppressed`). Its scope then also marks every rewritten shard and
    /// its `changes` carry the geometry [`ObjectChange`]s.
    ///
    /// Edits that leave the active effective table unchanged — creating or
    /// describing a row, renaming a row (the effective expressions do not
    /// move), deleting an unrelated non-active row, setting an override on a
    /// non-active configuration, or any edit while no configuration is active —
    /// do **not** re-derive geometry: no extra revision is bumped, no shard is
    /// marked, and the [`ChangeSet`] stays `TableKind::Configurations`-only with
    /// no object changes. A rename of the active row moves the selection to the
    /// new name and resolves the same effective table, so geometry does not
    /// move either.
    ///
    /// # Not undoable
    ///
    /// There is no configuration-table history patch type yet. This call is the
    /// data half of `PARAM CONFIG*`; the selection half (`PARAM CONFIG`) is
    /// runtime-only. `cad-app` publishes the candidate directly and must not push
    /// a history step, exactly like [`DrawingDatabase::set_active_configuration`].
    /// Pretending otherwise would record a step no replay path can apply.
    pub fn apply_param_config_table(
        &mut self,
        next: param::ParamConfigTable,
        active: Option<String>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_param_config_table_with_rederive(next, active, transaction, reason)
            .map(|outcome| outcome.changes)
    }

    /// The full configuration-table write, returning the derived geometry ids
    /// and diagnostics along with the single merged [`ChangeSet`].
    ///
    /// This is the form `cad-app` uses so the command outcome reports
    /// `objects`/`diagnostics` exactly like
    /// [`DrawingDatabase::set_active_configuration`] does. Validation
    /// (row budget, table validity, selection exists, active effective table
    /// resolves and evaluates) and the derived-geometry preflight (binding
    /// budget, slot resolution, locked layers, HATCH staging) all run before
    /// any mutation, so a refusal writes nothing.
    ///
    /// The configuration table and the derived geometry share one revision:
    /// `before` is the revision at entry and `after` is `before + 1`.
    /// `scope` is the union of `TableKind::Configurations` and the shards of
    /// every rewritten element; `changes` are the geometry
    /// [`ObjectChange::Update`] rows in ascending [`EntityId`] order.
    ///
    /// # Not undoable
    ///
    /// There is no configuration-table history patch type yet, so neither the
    /// table edit nor the derived geometry it drives lands in the undo journal.
    /// `cad-app` publishes the candidate directly and must not push a history
    /// step, exactly like [`DrawingDatabase::set_active_configuration`].
    pub fn apply_param_config_table_with_rederive(
        &mut self,
        next: param::ParamConfigTable,
        active: Option<String>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ParametricOutcome> {
        if next.len() > PARAM_MAX_CONFIGS {
            return Err(to_cad(ParamError::new(
                param::PARAM_BUDGET_EXCEEDED,
                format!(
                    "{} configurations, over the {PARAM_MAX_CONFIGS}-row budget",
                    next.len()
                ),
            )));
        }
        next.validate(&self.parameters).map_err(to_cad)?;
        if let Some(name) = active.as_deref() {
            if next.get(name).is_none() {
                return Err(to_cad(ParamError::new(
                    param::PARAM_UNKNOWN_CONFIG,
                    format!("configuration {name:?} does not exist"),
                )));
            }
        }

        let before = self.revision;

        // Resolve and evaluate the next active overlay before mutating: an
        // invalid chain or evaluation refusal must leave the database as it was.
        let next_active = match active.as_deref() {
            Some(name) => {
                let (effective, status) =
                    param::resolve_active(&self.parameters, &next, Some(name)).map_err(to_cad)?;
                let values = param::evaluate_table(&effective).map_err(to_cad)?;
                Some((effective, status, values))
            }
            None => None,
        };
        let values = match &next_active {
            Some((_, _, values)) => values.clone(),
            None => param::evaluate_table(&self.parameters).map_err(to_cad)?,
        };

        // Only an edit that changes the active **effective** table re-derives
        // geometry. Create/description/rename and non-active edits keep the
        // ChangeSet configurations-only with no extra revision.
        let rederive = if let Some((effective, _, _)) = &next_active {
            match param::resolve_active(
                &self.parameters,
                &self.param_configs,
                self.active_configuration.as_deref(),
            ) {
                Ok((previous, _)) => previous != *effective,
                Err(_) => true,
            }
        } else {
            false
        };
        let plan = match (&next_active, rederive) {
            (Some((_, status, next_values)), true) => {
                Some(self.plan_bound_rederive(next_values, status)?)
            }
            _ => None,
        };

        // ---- commit: configuration table + derived geometry, one revision. -----
        self.param_configs = next;
        self.active_configuration = active;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Configurations);
        let mut changes = Vec::new();
        let mut evaluated = BTreeSet::new();
        let mut updated = Vec::new();
        let mut diagnostics = Vec::new();
        if let Some(plan) = plan {
            let committed = self.commit_bound_rederive(plan);
            scope.merge(&committed.scope);
            changes = committed.geometry_changes;
            evaluated = committed.evaluated;
            updated = committed.updated;
            diagnostics = committed.diagnostics;
        }
        let after = Revision(before.0 + 1);
        self.revision = after;
        Ok(ParametricOutcome {
            changes: ChangeSet {
                database: self.id,
                before,
                after,
                transaction,
                reason: reason.to_string(),
                changes,
                scope,
            },
            values,
            evaluated,
            updated,
            diagnostics,
        })
    }
}
