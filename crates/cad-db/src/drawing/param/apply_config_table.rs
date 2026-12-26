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
    /// The returned [`ChangeSet`] has no object changes; its scope marks
    /// `tables/configurations.json` dirty and nothing else. The derived geometry
    /// is **not** touched: create (empty overlay), rename (same overlay under a
    /// new name) and deleting a non-active, childless row never change the
    /// effective table. Override edits (`CONFIGSET`/`CONFIGUNSET`) change the
    /// stored overlay; the bound geometry re-derives on the next
    /// [`DrawingDatabase::set_active_configuration`] that changes the selection
    /// (switching away and back re-applies the same name).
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
        self.param_configs = next;
        self.active_configuration = active;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Configurations);
        Ok(ChangeSet {
            database: self.id,
            before,
            after,
            transaction,
            reason: reason.to_string(),
            changes: Vec::new(),
            scope,
        })
    }
}
