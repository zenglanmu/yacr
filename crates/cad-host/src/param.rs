//! Document-level parameter list host read (ADR-0043 P1).
//!
//! The base table is the authority (`tables/parameters.json`); a configuration is
//! a runtime overlay. This module projects both into one read-only list:
//!
//! * every base row, in ascending sequence order;
//! * its status under the active configuration — `inherited`, `overridden` or
//!   `suppressed`;
//! * its **base value**: the evaluation of the base parameter table alone,
//!   independent of the active configuration and of every configuration overlay;
//! * the effective value where one exists, and the base value for a suppressed
//!   row (or `0.0` when the row has no evaluable base value);
//! * one **configuration cell** per named configuration, in the configuration
//!   table's name order: that configuration's own resolved effective value and
//!   status for the same base row. These columns are independent of the active
//!   selection — the Design Table's data source.
//!
//! No document is an explicit empty answer (`active: None`, `rows: []`,
//! `total: 0`), never an error: the caller asked a real question and "nothing is
//! open" is its real answer.
//!
//! The wire mapping lives in `cad-ui-core`; this module carries host values only
//! (the same split as [`crate::BimPage`] and the BIM query response).

use cad_domain::param;
use cad_domain::{CadError, CadResult};

use crate::HostCore;

/// One named configuration's effective cell for a base parameter row.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamConfigCell {
    /// The configuration's exact stored name.
    pub name: String,
    /// The effective value under this configuration; for a suppressed row, the
    /// base value (or `0.0` when the base table cannot evaluate).
    pub value: f64,
    /// `inherited` | `overridden` | `suppressed` under this configuration's own
    /// parent chain (the same `ConfigStatus` the active row reads).
    pub status: String,
}

/// One parameter row of the document-level list.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamListRow {
    /// The base table sequence (identity across renames).
    pub seq: u64,
    /// The base row's name.
    pub name: String,
    /// `length` | `number` | `angle`.
    pub kind: String,
    /// The canonical or declared unit token (`mm`, `rad`), or `None`.
    pub unit: Option<String>,
    /// The effective value; for a suppressed row, the base value (or `0.0`).
    pub value: f64,
    /// The base table's evaluated value for this row, independent of the active
    /// configuration and of every configuration overlay; for a suppressed row
    /// this is still the base value (or `0.0` when no base value exists).
    pub base: f64,
    /// `inherited` | `overridden` | `suppressed`.
    pub status: String,
    /// One cell per named configuration, in the configuration table's name
    /// order; empty when the document has no configurations.
    pub configs: Vec<ParamConfigCell>,
}

/// One named parameter configuration (the ConfigurationManager's rows).
#[derive(Debug, Clone, PartialEq)]
pub struct ParamConfigRow {
    /// The exact stored name.
    pub name: String,
    /// The parent configuration this overlay extends, if any.
    pub parent: Option<String>,
    /// The configuration's free-form description (empty when none was saved).
    pub description: String,
    /// Whether this configuration is the one currently applied.
    pub active: bool,
    /// How many parameter slots this row's own overlay replaces.
    pub overrides: usize,
    /// How many parameter slots this row's own overlay suppresses.
    pub suppressed: usize,
}

/// The whole base table plus the active configuration's status and every
/// named configuration.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParamList {
    /// The configuration currently applied, or `None` for the base table.
    pub active: Option<String>,
    /// Base rows in ascending sequence order.
    pub rows: Vec<ParamListRow>,
    /// `rows.len()`.
    pub total: usize,
    /// Every named configuration, in the table's name order.
    pub configurations: Vec<ParamConfigRow>,
}

impl HostCore {
    /// The document parameter list under the active configuration.
    ///
    /// Runtime state only: the selection is not persisted and a reopened document
    /// starts at the base table. A malformed table or active configuration is the
    /// backend's own `param.*` error and travels out verbatim.
    pub fn param_list(&self) -> CadResult<ParamList> {
        let controller = self.controller.borrow();
        let Some(database) = controller.drawing() else {
            return Ok(ParamList::default());
        };
        let status = database.param_config_status()?;
        let effective = database.param_values()?;
        let active = database.active_configuration();
        let config_table = database.param_configs();
        let base_parameters = database.parameters();
        // The base table is evaluated once, unconditionally: every row's `base`
        // column is this evaluation, never the active effective value. A
        // malformed base table is the same `param.*` error the active path
        // raises, not a silent zero.
        let base_values = param::evaluate_table(base_parameters).map_err(param_error)?;
        let configurations: Vec<ParamConfigRow> = config_table
            .rows()
            .map(|config| ParamConfigRow {
                name: config.name.clone(),
                parent: config.parent.clone(),
                description: config.description.clone(),
                active: active == Some(config.name.as_str()),
                overrides: config.overrides.len(),
                suppressed: config.suppressed.len(),
            })
            .collect();
        // Every named configuration resolves on its own chain; the caller's
        // active selection does not move these columns. A malformed chain or a
        // failed evaluation travels out as the same `param.*` error the active
        // path raises.
        let columns: Vec<ConfigColumn> = config_table
            .rows()
            .map(|config| {
                let (table, column_status) =
                    param::resolve_active(base_parameters, config_table, Some(&config.name))
                        .map_err(param_error)?;
                let values = param::evaluate_table(&table).map_err(param_error)?;
                let base_values = if column_status.suppressed.is_empty() {
                    None
                } else {
                    param::evaluate_table(base_parameters).ok()
                };
                Ok(ConfigColumn {
                    name: config.name.clone(),
                    status: column_status,
                    values,
                    base_values,
                })
            })
            .collect::<Result<_, CadError>>()?;
        let mut rows = Vec::with_capacity(
            status.inherited.len() + status.overridden.len() + status.suppressed.len(),
        );
        for row in database.parameters().rows() {
            let row_status = if status.suppressed.contains(&row.seq) {
                "suppressed"
            } else if status.overridden.contains(&row.seq) {
                "overridden"
            } else {
                "inherited"
            };
            let value = effective
                .get(row.seq)
                .map(|value| value.value)
                .or_else(|| base_values.get(row.seq).map(|value| value.value))
                .unwrap_or(0.0);
            let base = base_values
                .get(row.seq)
                .map(|value| value.value)
                .unwrap_or(0.0);
            let unit = row
                .unit
                .or_else(|| row.kind.canonical_unit())
                .map(|unit| unit.token().to_string());
            let configs = columns
                .iter()
                .map(|column| {
                    let column_status_word = if column.status.suppressed.contains(&row.seq) {
                        "suppressed"
                    } else if column.status.overridden.contains(&row.seq) {
                        "overridden"
                    } else {
                        "inherited"
                    };
                    let column_value = column
                        .values
                        .get(row.seq)
                        .map(|value| value.value)
                        .or_else(|| {
                            column
                                .base_values
                                .as_ref()
                                .and_then(|table| table.get(row.seq))
                                .map(|value| value.value)
                        })
                        .unwrap_or(0.0);
                    ParamConfigCell {
                        name: column.name.clone(),
                        value: column_value,
                        status: column_status_word.to_string(),
                    }
                })
                .collect();
            rows.push(ParamListRow {
                seq: row.seq.0,
                name: row.name.clone(),
                kind: row.kind.token().to_string(),
                unit,
                value,
                base,
                status: row_status.to_string(),
                configs,
            });
        }
        Ok(ParamList {
            active: status.name,
            total: rows.len(),
            rows,
            configurations,
        })
    }
}

/// One named configuration's resolved effective table, status and (when a
/// suppressed row needs it) base fallback values.
struct ConfigColumn {
    name: String,
    status: param::ConfigStatus,
    values: param::ParamValues,
    base_values: Option<param::ParamValues>,
}

/// Project a domain parameter error onto the stable `CadError` text shape the
/// database layer uses (`<code>: <detail>`).
fn param_error(error: param::ParamError) -> CadError {
    CadError::InvalidInput(format!("{}: {}", error.code(), error.detail()))
}
