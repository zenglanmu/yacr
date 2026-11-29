#![allow(unused_imports, unused_macros)]
use super::*;

/// Most bytes the encoded `tables/parameters.json` may occupy (ADR-0043 D5).
///
/// Mirrors `BIM_MAX_RELATION_BYTES`: the same budget is enforced by the writer
/// (before a save) and by the reader (before an over-budget archive is decoded).
pub const PARAM_MAX_TABLE_BYTES: usize = 8 * 1024 * 1024;
/// Most configuration rows `tables/configurations.json` may hold (ADR-0043 P1).
pub const PARAM_MAX_CONFIGS: usize = 1024;
/// Most bytes the encoded configuration table may occupy (ADR-0043 P1).
pub const PARAM_MAX_CONFIG_BYTES: usize = 8 * 1024 * 1024;
/// A before/after record of one parameter row (ADR-0043 D8).
///
/// `None` on either side means the row did not exist (a create) / no longer
/// exists (a delete). The `seq` is carried separately so a patch is addressable
/// even when both sides are absent, and so a rename can never be mistaken for a
/// different identity.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamPatch {
    pub seq: ParamSeq,
    pub before: Option<ParamRow>,
    pub after: Option<ParamRow>,
}
/// A before/after record of one element's slot bindings and the geometry each
/// side applied (ADR-0043 D8).
///
/// `after: None` removes the element's `params` block. `after_geometry` is the
/// geometry the element had when `after` applied; when present the apply path
/// installs it **verbatim** (exact replay) instead of re-deriving, which is how
/// undoing a bind restores the pre-bind geometry and why the history step no
/// longer needs to duplicate entity rows.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamBindingPatch {
    pub id: EntityId,
    pub before: Option<ParamBindings>,
    pub after: Option<ParamBindings>,
    /// The geometry the element had when `before` applied.
    pub before_geometry: Option<SemanticGeometry>,
    /// The geometry the element had when `after` applied.
    pub after_geometry: Option<SemanticGeometry>,
}
/// One refusal to re-derive an element's geometry (ADR-0043 D6 second tier).
///
/// `code` is `param.blocked`: the parameters are legal and were committed, but
/// this element's geometry construction failed (the detail carries the
/// underlying `param.geometry_failed`/`param.unknown_reference` text) and the
/// element kept its last-good geometry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamDiagnostic {
    pub entity: Option<EntityId>,
    pub code: &'static str,
    pub detail: String,
}
/// Everything one [`DrawingDatabase::apply_parametric_update`] produced.
#[derive(Debug, Clone, PartialEq)]
pub struct ParametricOutcome {
    /// The single [`ChangeSet`] the commit published (empty on a no-op batch).
    pub changes: ChangeSet,
    /// The evaluated table after the commit. Never persisted (D3/D7).
    pub values: ParamValues,
    /// Elements whose bindings were actually resolved against `values`.
    pub evaluated: BTreeSet<EntityId>,
    /// Elements whose geometry was replaced, in ascending id order.
    pub updated: Vec<EntityId>,
    /// Elements that kept their last-good geometry, with the reason.
    pub diagnostics: Vec<ParamDiagnostic>,
}
impl DrawingDatabase {
    /// The document's parameter rows (empty when it has none).
    pub fn parameters(&self) -> &ParamTable {
        &self.parameters
    }

    /// The slot bindings of one element, if it has any.
    pub fn param_bindings(&self, id: EntityId) -> Option<&ParamBindings> {
        self.param_bindings.get(&id)
    }

    /// Evaluate the document's **effective** parameter table (D3/D7).
    ///
    /// The active configuration (if any) is resolved first: overrides replace
    /// base expressions and suppressed rows are absent. The stored base table is
    /// never modified by this.
    ///
    /// A dangling reference, a cycle, an unknown/misconfigured active
    /// configuration is surfaced as a stable `param.*` [`CadError::InvalidInput`]
    /// rather than an empty result.
    pub fn param_values(&self) -> CadResult<ParamValues> {
        let (effective, _) = self.effective_parameters()?;
        param::evaluate_table(&effective).map_err(to_cad)
    }

    /// The document's configuration overlays (empty when it has none).
    pub fn param_configs(&self) -> &param::ParamConfigTable {
        &self.param_configs
    }

    /// The configuration currently applied to derivations, if any.
    ///
    /// Runtime only: this is not persisted, so a reopened document starts with
    /// no configuration selected.
    pub fn active_configuration(&self) -> Option<&str> {
        self.active_configuration.as_deref()
    }

    /// How the active configuration relates to the base table.
    pub fn param_config_status(&self) -> CadResult<param::ConfigStatus> {
        self.effective_parameters().map(|(_, status)| status)
    }

    /// Resolve the effective table and its status for the current selection.
    pub(crate) fn effective_parameters(&self) -> CadResult<(ParamTable, param::ConfigStatus)> {
        param::resolve_active(
            &self.parameters,
            &self.param_configs,
            self.active_configuration.as_deref(),
        )
        .map_err(to_cad)
    }

    /// Diagnostics produced by the last load-time reconciliation (ADR-0043 D7).
    ///
    /// Empty for a freshly imported document and for a load whose stored
    /// geometry already agreed with the parameter table. The list is in memory
    /// only — `DocumentSnapshot` never carries it.
    pub fn param_diagnostics(&self) -> &[ParamDiagnostic] {
        &self.param_diagnostics
    }
}
