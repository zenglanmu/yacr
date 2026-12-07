//! `DatabaseServices.database.sql`: the SQL console and plugin entry point.
//!
//! The operation is a **mutating** submission (submit/poll lane) because one
//! script may contain `UPDATE`/`INSERT`/`DELETE`; a read-only script is still
//! answered on that lane so a plugin has one call shape. The engine lives in
//! `cad-app`'s [`cad_app::sql`] module; this file only decodes the request,
//! calls the controller, and maps the result to the frozen JSON.
//!
//! Request: `{ "database": "<id>", "sql": "<script>" }`. `database` is optional
//! for backward-compatible callers but, when present, must be the open
//! database's decimal id.
//!
//! Answer: `{ "results": [ <statement result>, … ] }`; each result carries
//! `sql`, `status`, `columns`, `rows`, `rowCount`, `rowsAffected`,
//! `affectedIds` and `revision` (the revision after that statement, or the
//! committed revision). `COMMIT` never writes a file.

use serde_json::{json, Value};

use super::api_call::{
    api_call_error, api_call_invalid_argument, CadApiOutcome, API_CALL_NO_DOCUMENT,
};
use cad_app::sql::{SqlParams, SqlResult, SqlValue};
use cad_domain::CadError;

/// The operation name inside [`super::api_call::API_CALL_DATABASE_NAMESPACE`].
pub const API_CALL_SQL: &str = "database.sql";

impl super::CadSession {
    /// Answer one `database.sql` submission.
    pub(super) fn sql_outcome(&self, parameters: Option<&Value>) -> CadApiOutcome {
        let Some(parameters) = parameters else {
            return CadApiOutcome::refusal(api_call_invalid_argument("parameters"));
        };
        let sql = match parameters.get("sql").and_then(Value::as_str) {
            Some(sql) if !sql.trim().is_empty() => sql,
            _ => return CadApiOutcome::refusal(api_call_invalid_argument("sql")),
        };
        let database = match parameters.get("database") {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) => match text.parse::<u128>() {
                Ok(value) => Some(value),
                Err(_) => return CadApiOutcome::refusal(api_call_invalid_argument("database")),
            },
            Some(Value::Number(number)) => match number.as_u64() {
                Some(value) => Some(u128::from(value)),
                None => return CadApiOutcome::refusal(api_call_invalid_argument("database")),
            },
            _ => return CadApiOutcome::refusal(api_call_invalid_argument("database")),
        };
        let mut controller = self.core.controller.borrow_mut();
        if controller.drawing().is_none() {
            return CadApiOutcome::refusal(API_CALL_NO_DOCUMENT);
        }
        let params = match parse_params(parameters.get("params")) {
            Ok(params) => params,
            Err(error) => return error,
        };
        match controller.plugin_sql(database, sql, &params) {
            Ok(execution) => CadApiOutcome::value(json!({
                "results": execution
                    .results
                    .iter()
                    .map(result_json)
                    .collect::<Vec<_>>(),
            })),
            Err(CadError::Unsupported(reason)) | Err(CadError::InvalidInput(reason)) => {
                CadApiOutcome::refusal(reason)
            }
            Err(CadError::NotImplemented(reason)) => CadApiOutcome::refusal(reason.to_string()),
            Err(CadError::StaleResult) => CadApiOutcome::refusal("sql.stale: the document changed"),
            Err(error) => CadApiOutcome::refusal(api_call_error(error)),
        }
    }
}

#[allow(clippy::result_large_err)]
fn parse_params(value: Option<&Value>) -> Result<SqlParams, CadApiOutcome> {
    let mut params = SqlParams::default();
    let Some(value) = value else {
        return Ok(params);
    };
    match value {
        Value::Null => Ok(params),
        Value::Array(values) => {
            for value in values {
                params.positional.push(
                    sql_value(value).ok_or_else(|| {
                        CadApiOutcome::refusal(api_call_invalid_argument("params"))
                    })?,
                );
            }
            Ok(params)
        }
        Value::Object(values) => {
            for (name, value) in values {
                params.named.insert(
                    name.to_ascii_lowercase(),
                    sql_value(value).ok_or_else(|| {
                        CadApiOutcome::refusal(api_call_invalid_argument("params"))
                    })?,
                );
            }
            Ok(params)
        }
        _ => Err(CadApiOutcome::refusal(api_call_invalid_argument("params"))),
    }
}

fn sql_value(value: &Value) -> Option<SqlValue> {
    match value {
        Value::Null => Some(SqlValue::Null),
        Value::Bool(value) => Some(SqlValue::Bool(*value)),
        Value::Number(number) => {
            if let Some(value) = number.as_i64() {
                Some(SqlValue::Integer(value))
            } else {
                number.as_f64().map(SqlValue::Real)
            }
        }
        Value::String(value) => Some(SqlValue::Text(value.clone())),
        _ => None,
    }
}

fn result_json(result: &SqlResult) -> Value {
    json!({
        "sql": result.sql,
        "status": result.status.wire(),
        "columns": result.columns,
        "rows": result
            .rows
            .iter()
            .map(|row| row.iter().map(value_json).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        "rowCount": result.rows.len(),
        "rowsAffected": result.rows_affected,
        "affectedIds": result.affected_ids,
        "revision": result.revision,
        "message": result.message,
    })
}

fn value_json(value: &SqlValue) -> Value {
    match value {
        SqlValue::Null => Value::Null,
        SqlValue::Integer(value) => json!(value),
        SqlValue::Real(value) => json!(value),
        SqlValue::Text(value) => json!(value),
        SqlValue::Bool(value) => json!(value),
    }
}
