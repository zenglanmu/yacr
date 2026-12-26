//! `DESIGNTABLEIMPORT <path.csv>`: apply one parsed design-table CSV to the
//! open document's configuration table.
//!
//! The session parsed the RFC 4180 CSV into [`DesignTableImportCommand`] (header
//! configuration names, per-row parameter name, cells and base value). This
//! handler owns every document-semantic check and the atomic write:
//!
//! * every parameter row must name a base row of the document
//!   (`design-table-import.unknown_parameter`), and a parameter may appear only
//!   once (`design-table-import.duplicate_parameter`);
//! * every row's `BASE` cell must equal the document's current base value
//!   (`|csv - current| <= 1e-9`), otherwise `design-table-import.base`; the base
//!   table is never written;
//! * a header configuration already in the table is reused unchanged (position,
//!   parent, description, suppression); an unknown name creates one empty
//!   configuration, validated exactly like `CONFIGNEW` (`ParamConfig::new`) and
//!   counted against the `PARAM_MAX_CONFIGS` budget — refusals use
//!   `design-table-import.config_name` / `design-table-import.config_cap`;
//! * a cell equal to the base value (within `1e-9`) clears the
//!   `(configuration, parameter)` override when present; any other value stores
//!   `Expr::Num(value)` as that override. Suppressions and every other
//!   configuration field are untouched.
//!
//! All checks and mutations run on a cloned configuration table. A refusal
//! drops the clone: zero writes, no revision, no transaction, no `ChangeSet`
//! and no history. Success publishes the candidate directly (no undo step — the
//! same policy as `CONFIGNEW`/`CONFIGSET`, since no configuration-table history
//! patch type exists), through the database's
//! `apply_param_config_table_with_rederive` so an active configuration whose
//! effective table changed re-derives its bound geometry in the same revision.
//! The outcome carries the derived-geometry `objects`/diagnostics and one
//! `design-table-import.applied` diagnostic with the row/configuration/created/
//! override-change counts. A table that already matches the CSV is a no-op: no
//! revision, no `ChangeSet`.

use std::collections::BTreeSet;
use std::sync::Arc;

use cad_db::{ParametricOutcome, PARAM_MAX_CONFIGS};
use cad_domain::param::{self, Expr, ParamConfig};

use super::*;
use crate::app_drawing::next_transaction_id;

fn param_error(error: param::ParamError) -> CadError {
    CadError::InvalidInput(format!("{}: {}", error.code(), error.detail()))
}

fn applied_outcome(
    changes: Option<Arc<ChangeSet>>,
    objects: Vec<ObjectId>,
    diagnostics: Vec<Diagnostic>,
) -> CommandOutcome {
    CommandOutcome {
        objects,
        changes,
        diagnostics,
        measurement: None,
        point_report: None,
    }
}

impl Application {
    /// Apply one parsed `DESIGNTABLEIMPORT` payload atomically.
    pub(crate) fn design_table_import(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::DesignTableImport(payload) = &command.payload else {
            return Err(CadError::InvalidInput(
                "design-table-import.payload: DESIGNTABLEIMPORT needs a DesignTableImport payload"
                    .into(),
            ));
        };
        let drawing = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();

        // Duplicate parameter rows refuse before any semantic check, so a
        // repeated row cannot mask itself as a base mismatch or unknown row.
        let mut seen_parameters = BTreeSet::new();
        for row in &payload.rows {
            if !seen_parameters.insert(row.parameter.as_str()) {
                return Err(CadError::InvalidInput(format!(
                    "design-table-import.duplicate_parameter: parameter {:?} appears more than once \
                     in the CSV",
                    row.parameter
                )));
            }
        }

        let base_values = param::evaluate_table(drawing.parameters()).map_err(param_error)?;
        let current_active = drawing.active_configuration().map(str::to_string);
        let mut next = drawing.param_configs().clone();
        let mut created = 0usize;
        let mut seen_configs = BTreeSet::new();
        for name in &payload.configs {
            if !seen_configs.insert(name.as_str()) {
                return Err(CadError::InvalidInput(format!(
                    "design-table-import.header: configuration {name:?} appears more than once"
                )));
            }
            if next.get(name).is_some() {
                continue;
            }
            let config = ParamConfig::new(name.clone()).map_err(|error| {
                CadError::InvalidInput(format!(
                    "design-table-import.config_name: configuration {name:?} is invalid: {}",
                    error.detail()
                ))
            })?;
            if next.len() + 1 > PARAM_MAX_CONFIGS {
                return Err(CadError::InvalidInput(format!(
                    "design-table-import.config_cap: {} configurations would exceed the \
                     {PARAM_MAX_CONFIGS}-row budget",
                    next.len() + 1
                )));
            }
            next.insert(config).map_err(|error| {
                CadError::InvalidInput(format!(
                    "design-table-import.config_name: configuration {name:?} is invalid: {}",
                    error.detail()
                ))
            })?;
            created += 1;
        }

        let mut overrides_changed = 0usize;
        for row in &payload.rows {
            let Some(param_row) = drawing
                .parameters()
                .rows()
                .find(|candidate| candidate.name == row.parameter)
            else {
                return Err(CadError::InvalidInput(format!(
                    "design-table-import.unknown_parameter: the document has no parameter named \
                     {:?}",
                    row.parameter
                )));
            };
            let Some(base) = base_values.get(param_row.seq).map(|value| value.value) else {
                return Err(CadError::InvalidInput(format!(
                    "design-table-import.base: parameter {:?} has no evaluable base value",
                    row.parameter
                )));
            };
            if (row.base - base).abs() > 1e-9 {
                return Err(CadError::InvalidInput(format!(
                    "design-table-import.base: parameter {:?} has base value {base}, but the CSV \
                     says {}",
                    row.parameter, row.base
                )));
            }
            if row.cells.len() != payload.configs.len() {
                return Err(CadError::InvalidInput(format!(
                    "design-table-import.csv: parameter {:?} has {} cell(s) for {} configuration \
                     column(s)",
                    row.parameter,
                    row.cells.len(),
                    payload.configs.len()
                )));
            }
            for (config_name, &value) in payload.configs.iter().zip(&row.cells) {
                let config = next.get_mut(config_name).ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "design-table-import.unknown_config: configuration {config_name:?} does \
                         not exist"
                    ))
                })?;
                if (value - base).abs() <= 1e-9 {
                    if config.clear_override(param_row.seq) {
                        overrides_changed += 1;
                    }
                } else {
                    let expr = Expr::Num(value);
                    if config.overrides.get(&param_row.seq) != Some(&expr) {
                        config
                            .set_override(param_row.seq, expr)
                            .map_err(param_error)?;
                        overrides_changed += 1;
                    }
                }
            }
        }

        let message = |changes: &str| {
            format!(
                "DESIGNTABLEIMPORT: {} parameter row(s), {} configuration column(s), {created} new \
                 configuration(s), {overrides_changed} override change(s) {changes}",
                payload.rows.len(),
                payload.configs.len()
            )
        };
        let applied_diagnostic = |detail: String| Diagnostic {
            object: None,
            code: "design-table-import.applied".into(),
            message: detail,
        };

        if next == *drawing.param_configs() && created == 0 && overrides_changed == 0 {
            return Ok(applied_outcome(
                None,
                Vec::new(),
                vec![applied_diagnostic(message("changed nothing"))],
            ));
        }

        let transaction = next_transaction_id();
        let mut candidate = drawing.as_ref().clone();
        let outcome = candidate.apply_param_config_table_with_rederive(
            next,
            current_active,
            transaction,
            "design table import",
        )?;
        let ParametricOutcome {
            changes,
            updated,
            diagnostics,
            ..
        } = outcome;
        let objects: Vec<ObjectId> = updated.iter().map(|id| ObjectId(id.0)).collect();
        let mut out_diagnostics: Vec<Diagnostic> = diagnostics
            .into_iter()
            .map(|diagnostic| Diagnostic {
                object: diagnostic.entity.map(|id| ObjectId(id.0)),
                code: diagnostic.code.into(),
                message: diagnostic.detail,
            })
            .collect();
        out_diagnostics.push(applied_diagnostic(message("applied")));
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing = Arc::new(candidate);
        Ok(applied_outcome(
            Some(Arc::new(changes)),
            objects,
            out_diagnostics,
        ))
    }
}
