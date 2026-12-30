//! `GLOBALPARAM ADD|SET|DELETE|LIST`: document-level global parameters
//! (`tables/global-parameters.json`, `.ymodel` minor 109).
//!
//! A global parameter is one named formula row `{ name, formula, value }`,
//! stored in the document's `tables/global-parameters.json` row array sorted by
//! name (the `cad-db` codec owns that shape, the formula language and the
//! stored-value validation).
//!
//! # Formula language
//!
//! Decimal numbers (no scientific notation), the binary operators `+ - * /`,
//! parentheses, unary `+`/`-` and references to other stored global parameters
//! by exact (case-sensitive) name. Whitespace is ignored. Functions, units and
//! string literals are syntax errors. Every calculation is `f64`; a final
//! value must be finite with `abs <= 1e12`. Division by zero refuses
//! `globalparam.divide`, an unknown reference `globalparam.unknown_ref`, a
//! reference cycle (including a self-reference) `globalparam.cycle`, a syntax
//! error `globalparam.formula` and a non-finite/out-of-range result
//! `globalparam.value`.
//!
//! After every `ADD`/`SET`/`DELETE` **all** parameters are re-evaluated in name
//! order; if any parameter fails, the whole command is refused with zero
//! writes (the old table and the old revision stay).
//!
//! # Actions
//!
//! * `ADD <name> <formula...>`: `name` must be a single identifier token
//!   (`[A-Za-z_][A-Za-z0-9_]*`, `1..=64` characters); the remaining tokens
//!   joined by one space form the formula (trimmed, `1..=256` characters, no
//!   control characters). An existing name refuses `globalparam.exists`. The
//!   new table is one revision with one `TableKind::GlobalParameters` dirty
//!   mark and no undo step. Answers `globalparam.added` (name, formula, value).
//! * `SET <name> <formula...>`: an absent name refuses
//!   `globalparam.not_found`. The new formula replaces the stored one and every
//!   parameter is re-evaluated. When the stored formula and the recomputed value
//!   are both unchanged the command is a no-op (no revision) and still answers
//!   `globalparam.updated` with "nothing was written". Otherwise it is one
//!   revision, no undo step. Answers `globalparam.updated`.
//! * `DELETE <name>`: an absent name (or absent table) refuses
//!   `globalparam.not_found`. Deleting a parameter that another parameter still
//!   references refuses `globalparam.unknown_ref` and writes nothing. Deleting
//!   the last parameter removes the table slot (`None`); otherwise one
//!   revision, no undo step. Answers `globalparam.deleted`.
//! * `LIST` (also the bare `GLOBALPARAM`): read-only report of the stored rows
//!   as `name = value`, in table order (sorted by name), formatted with
//!   [`format_global_parameter_value`]. Answers `globalparam.listed`; an absent
//!   table lists nothing. No table change and no revision.
//!
//! The action word is matched case-insensitively. A payload that is not this
//! command or whose action/name/formula shape does not match the action
//! refuses `globalparam.payload`; an unknown action refuses
//! `globalparam.action`.
//!
//! # Undo
//!
//! The global-parameter table is document settings in the same `cad-db`
//! side-table family as the phasing, color-scheme, worksets, view-template and
//! view-filter tables; ADD/SET/DELETE raise one revision and record no undo
//! step (`cad_history` owns the future per-table patch lane;
//! `GlobalParametersPatch` / `apply_global_parameters_patches` exist for it).
//! LIST touches nothing.

use std::collections::BTreeMap;
use std::sync::Arc;

use cad_db::{
    evaluate_global_parameters, format_global_parameter_value, is_global_parameter_identifier,
    GlobalParameter, GlobalParameterEvalError, GlobalParameters, GlobalParametersPatch,
    GLOBAL_PARAMETERS_FORMULA_MAX_CHARS, GLOBAL_PARAMETERS_MAX_PARAMETERS,
    GLOBAL_PARAMETERS_NAME_MAX_CHARS,
};

use super::*;

impl Application {
    /// Apply one `GLOBALPARAM ...` command.
    pub(crate) fn global_param(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::GlobalParam(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "globalparam.payload",
                    "GLOBALPARAM takes ADD <name> <formula>, SET <name> <formula>, DELETE \
                     <name> or LIST",
                ))
            }
        };
        let action = input.action.trim().to_ascii_uppercase();
        match action.as_str() {
            "ADD" | "SET" => {
                let raw_name = input.name.as_deref().ok_or_else(|| {
                    invalid(
                        "globalparam.payload",
                        format!("GLOBALPARAM {action} takes a parameter name and a formula"),
                    )
                })?;
                let raw_formula = input.formula.as_deref().ok_or_else(|| {
                    invalid(
                        "globalparam.payload",
                        format!("GLOBALPARAM {action} takes a parameter name and a formula"),
                    )
                })?;
                let name = validate_name(raw_name)?;
                let formula = validate_formula(raw_formula)?;
                if action == "ADD" {
                    self.add_global_param(command, &name, &formula)
                } else {
                    self.set_global_param(command, &name, &formula)
                }
            }
            "DELETE" => {
                if input.formula.is_some() {
                    return Err(invalid(
                        "globalparam.payload",
                        "GLOBALPARAM DELETE takes only a parameter name",
                    ));
                }
                let raw_name = input.name.as_deref().ok_or_else(|| {
                    invalid(
                        "globalparam.payload",
                        "GLOBALPARAM DELETE needs a parameter name",
                    )
                })?;
                let name = validate_name(raw_name)?;
                self.delete_global_param(command, &name)
            }
            "LIST" | "" => {
                if input.name.is_some() || input.formula.is_some() {
                    return Err(invalid(
                        "globalparam.payload",
                        "GLOBALPARAM LIST takes no arguments",
                    ));
                }
                self.list_global_params(command)
            }
            _ => Err(invalid(
                "globalparam.action",
                format!(
                    "unknown GLOBALPARAM action {:?}; expected ADD, SET, DELETE or LIST",
                    input.action
                ),
            )),
        }
    }

    /// `GLOBALPARAM ADD <name> <formula...>`: add one parameter row.
    fn add_global_param(
        &mut self,
        command: &Command,
        name: &str,
        formula: &str,
    ) -> CadResult<CommandOutcome> {
        let current = self.global_parameters_of(command)?;
        let mut formulas = formulas_of(current.as_ref());
        if formulas.contains_key(name) {
            return Err(invalid(
                "globalparam.exists",
                format!("global parameter {name:?} already exists"),
            ));
        }
        if formulas.len() >= GLOBAL_PARAMETERS_MAX_PARAMETERS {
            return Err(invalid(
                "globalparam.payload",
                format!(
                    "the document already holds the maximum of \
                     {GLOBAL_PARAMETERS_MAX_PARAMETERS} global parameters"
                ),
            ));
        }
        formulas.insert(name.to_string(), formula.to_string());
        let next = build_table(&formulas)?;
        let value = next
            .get(name)
            .map(|parameter| parameter.value)
            .ok_or_else(|| invalid("globalparam.value", "the new parameter has no value"))?;
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self.document_mut(command)?;
        Arc::make_mut(&mut document.drawing).apply_global_parameters(
            next,
            transaction,
            "GLOBALPARAM ADD",
        )?;
        Ok(global_param_outcome(
            "globalparam.added",
            format!(
                "GLOBALPARAM: added `{name}` with formula `{formula}`; value {}",
                format_global_parameter_value(value)
            ),
        ))
    }

    /// `GLOBALPARAM SET <name> <formula...>`: replace one parameter's formula.
    fn set_global_param(
        &mut self,
        command: &Command,
        name: &str,
        formula: &str,
    ) -> CadResult<CommandOutcome> {
        let current = self
            .global_parameters_of(command)?
            .ok_or_else(|| not_found(name))?;
        let existing = current.get(name).cloned().ok_or_else(|| not_found(name))?;
        let mut formulas = formulas_of(Some(&current));
        formulas.insert(name.to_string(), formula.to_string());
        let next = build_table(&formulas)?;
        let value = next
            .get(name)
            .map(|parameter| parameter.value)
            .ok_or_else(|| invalid("globalparam.value", "the updated parameter has no value"))?;
        if existing.formula == formula && existing.value == value {
            return Ok(global_param_outcome(
                "globalparam.updated",
                format!(
                    "GLOBALPARAM: `{name}` is already `{formula}` = {}; nothing was written",
                    format_global_parameter_value(value)
                ),
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self.document_mut(command)?;
        Arc::make_mut(&mut document.drawing).apply_global_parameters(
            next,
            transaction,
            "GLOBALPARAM SET",
        )?;
        Ok(global_param_outcome(
            "globalparam.updated",
            format!(
                "GLOBALPARAM: updated `{name}` to formula `{formula}`; value {}",
                format_global_parameter_value(value)
            ),
        ))
    }

    /// `GLOBALPARAM DELETE <name>`: remove one stored parameter row.
    fn delete_global_param(&mut self, command: &Command, name: &str) -> CadResult<CommandOutcome> {
        let current = self
            .global_parameters_of(command)?
            .ok_or_else(|| not_found(name))?;
        let mut formulas = formulas_of(Some(&current));
        if formulas.remove(name).is_none() {
            return Err(not_found(name));
        }
        let next = if formulas.is_empty() {
            None
        } else {
            Some(build_table(&formulas)?)
        };
        let remaining = next
            .as_ref()
            .map(|table| table.parameters.len())
            .unwrap_or(0);
        let patch = GlobalParametersPatch {
            before: Some(current),
            after: next,
        };
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self.document_mut(command)?;
        Arc::make_mut(&mut document.drawing).apply_global_parameters_patches(
            std::slice::from_ref(&patch),
            transaction,
            "GLOBALPARAM DELETE",
        )?;
        Ok(global_param_outcome(
            "globalparam.deleted",
            format!("GLOBALPARAM: deleted `{name}`; {remaining} parameter(s) remain"),
        ))
    }

    /// `GLOBALPARAM LIST`: read-only report of the stored parameters.
    fn list_global_params(&self, command: &Command) -> CadResult<CommandOutcome> {
        let rows = self
            .global_parameters_of(command)?
            .map(|table| table.listed_rows())
            .unwrap_or_default();
        let message = if rows.is_empty() {
            "GLOBALPARAM: no global parameters are stored in this document".to_string()
        } else {
            format!(
                "GLOBALPARAM: {} parameter(s): {}",
                rows.len(),
                rows.join(", ")
            )
        };
        Ok(global_param_outcome("globalparam.listed", message))
    }

    fn global_parameters_of(&self, command: &Command) -> CadResult<Option<GlobalParameters>> {
        Ok(self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .global_parameters())
    }

    fn document_mut(&mut self, command: &Command) -> CadResult<&mut Document> {
        self.workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))
    }
}

/// The stored formulas as a name → formula map.
fn formulas_of(table: Option<&GlobalParameters>) -> BTreeMap<String, String> {
    table
        .map(|table| {
            table
                .parameters
                .iter()
                .map(|parameter| (parameter.name.clone(), parameter.formula.clone()))
                .collect()
        })
        .unwrap_or_default()
}

/// Evaluate every formula and build the validated next table.
fn build_table(formulas: &BTreeMap<String, String>) -> CadResult<GlobalParameters> {
    let values = evaluate_global_parameters(formulas).map_err(eval_error)?;
    let parameters: Vec<GlobalParameter> = formulas
        .iter()
        .map(|(name, formula)| GlobalParameter {
            name: name.clone(),
            formula: formula.clone(),
            value: values.get(name).copied().unwrap_or(f64::NAN),
        })
        .collect();
    GlobalParameters::new(parameters)
        .map_err(|error| invalid("globalparam.value", error.to_string()))
}

fn eval_error(error: GlobalParameterEvalError) -> CadError {
    let marker = error.kind.marker();
    invalid(&format!("globalparam.{marker}"), error.to_string())
}

fn validate_name(raw: &str) -> CadResult<String> {
    if !is_global_parameter_identifier(raw) {
        return Err(invalid(
            "globalparam.name",
            format!(
                "a global parameter name must match [A-Za-z_][A-Za-z0-9_]* and be \
                 1..={GLOBAL_PARAMETERS_NAME_MAX_CHARS} characters, got {raw:?}"
            ),
        ));
    }
    Ok(raw.to_string())
}

fn validate_formula(raw: &str) -> CadResult<String> {
    let trimmed = raw.trim();
    if raw.chars().any(char::is_control)
        || trimmed.is_empty()
        || trimmed.chars().count() > GLOBAL_PARAMETERS_FORMULA_MAX_CHARS
    {
        return Err(invalid(
            "globalparam.formula",
            format!(
                "a global parameter formula must be 1..={GLOBAL_PARAMETERS_FORMULA_MAX_CHARS} \
                 characters after trimming without control characters, got {raw:?}"
            ),
        ));
    }
    Ok(trimmed.to_string())
}

fn not_found(name: &str) -> CadError {
    invalid(
        "globalparam.not_found",
        format!("global parameter {name:?} is not stored in this document"),
    )
}

fn invalid(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn global_param_outcome(code: &str, message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
