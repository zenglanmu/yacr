//! SQL scalar values and their total ordering/comparison rules.
//!
//! The engine is intentionally small: one value type covers the columns the
//! document projection exposes, and every comparison returns `false` when
//! either side is `NULL` (SQL's three-valued logic collapsed to "does not
//! match", which is what a `WHERE` filter needs).

use std::cmp::Ordering;

use cad_domain::CadError;
use cad_domain::CadResult;

/// One SQL scalar.
#[derive(Debug, Clone, PartialEq)]
pub enum SqlValue {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Bool(bool),
}

/// The engine's text ordering: case-folded first, original spelling as the
/// tie-break. ASCII folds byte-wise without allocating; other scripts fall back
/// to `str::to_lowercase`.
fn cmp_text(left: &str, right: &str) -> Ordering {
    if left == right {
        return Ordering::Equal;
    }
    if left.is_ascii() && right.is_ascii() {
        let folded = left
            .bytes()
            .map(|byte| byte.to_ascii_lowercase())
            .cmp(right.bytes().map(|byte| byte.to_ascii_lowercase()));
        return if folded == Ordering::Equal {
            left.cmp(right)
        } else {
            folded
        };
    }
    let folded = left.to_lowercase().cmp(&right.to_lowercase());
    if folded == Ordering::Equal {
        left.cmp(right)
    } else {
        folded
    }
}

impl SqlValue {
    /// The stable SQL type name, used in diagnostics.
    pub fn type_name(&self) -> &'static str {
        match self {
            SqlValue::Null => "null",
            SqlValue::Integer(_) => "integer",
            SqlValue::Real(_) => "real",
            SqlValue::Text(_) => "text",
            SqlValue::Bool(_) => "boolean",
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, SqlValue::Null)
    }

    /// Read the value as text. Numbers use their shortest decimal spelling.
    pub fn as_text(&self) -> Option<String> {
        match self {
            SqlValue::Null => None,
            SqlValue::Text(value) => Some(value.clone()),
            SqlValue::Integer(value) => Some(value.to_string()),
            SqlValue::Real(value) => Some(format!("{value}")),
            SqlValue::Bool(value) => Some(if *value { "true" } else { "false" }.to_string()),
        }
    }

    /// Read the value as a finite number. A text value is not coerced.
    pub fn as_number(&self) -> Option<f64> {
        match self {
            SqlValue::Integer(value) => Some(*value as f64),
            SqlValue::Real(value) if value.is_finite() => Some(*value),
            _ => None,
        }
    }

    /// Read the value as an integer, truncating a finite real.
    pub fn as_integer(&self) -> Option<i64> {
        match self {
            SqlValue::Integer(value) => Some(*value),
            SqlValue::Real(value) if value.is_finite() => Some(*value as i64),
            _ => None,
        }
    }

    /// Read the value as a boolean. `Integer(0)` is false, everything else true.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            SqlValue::Bool(value) => Some(*value),
            SqlValue::Integer(value) => Some(*value != 0),
            SqlValue::Real(value) => Some(*value != 0.0),
            SqlValue::Text(value) => match value.trim().to_ascii_lowercase().as_str() {
                "true" | "yes" | "on" | "1" => Some(true),
                "false" | "no" | "off" | "0" => Some(false),
                _ => None,
            },
            SqlValue::Null => None,
        }
    }

    /// `true` when the scalar would satisfy a `WHERE` expression.
    pub fn is_truthy(&self) -> bool {
        self.as_bool().unwrap_or(false)
    }

    /// The engine's comparison. Numbers compare numerically; strings compare
    /// case-insensitively for equality and lexicographically for ordering (the
    /// same rule SQLite uses for `TEXT` with its default collation).
    pub fn compare(&self, other: &SqlValue) -> Option<Ordering> {
        if self.is_null() || other.is_null() {
            return None;
        }
        // SQLite affinity: a numeric value compared with a numeric-looking text
        // value compares numerically (`id = '1'` matches `1`). Two text values
        // keep text comparison (`'01' != '1'`), and a text value that does not
        // parse as a number stays text.
        let numeric = |value: &SqlValue| -> Option<f64> {
            value.as_number().or_else(|| match value {
                SqlValue::Text(text) => text.trim().parse::<f64>().ok(),
                _ => None,
            })
        };
        let left_numeric = matches!(self, SqlValue::Integer(_) | SqlValue::Real(_));
        let right_numeric = matches!(other, SqlValue::Integer(_) | SqlValue::Real(_));
        if left_numeric && right_numeric {
            return self.as_number()?.partial_cmp(&other.as_number()?);
        }
        if left_numeric != right_numeric {
            if let (Some(left), Some(right)) = (numeric(self), numeric(other)) {
                return left.partial_cmp(&right);
            }
        }
        if let (SqlValue::Text(left), SqlValue::Text(right)) = (self, other) {
            return Some(cmp_text(left, right));
        }
        let left = self.as_text()?;
        let right = other.as_text()?;
        Some(cmp_text(&left, &right))
    }

    /// Equality under [`Self::compare`] (NULL never equals anything).
    pub fn sql_eq(&self, other: &SqlValue) -> bool {
        self.compare(other) == Some(Ordering::Equal)
    }

    /// A display spelling for the console's status line.
    pub fn display(&self) -> String {
        match self {
            SqlValue::Null => "NULL".to_string(),
            SqlValue::Text(value) => value.clone(),
            other => other.as_text().unwrap_or_default(),
        }
    }
}

/// Values bound to a parsed statement's parameters.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SqlParams {
    /// `?`/`?1` values, in index order (index 1 is slot 0).
    pub positional: Vec<SqlValue>,
    /// `:name` / `@name` / `$name` values.
    pub named: std::collections::BTreeMap<String, SqlValue>,
}

impl SqlParams {
    pub fn new(
        positional: Vec<SqlValue>,
        named: std::collections::BTreeMap<String, SqlValue>,
    ) -> Self {
        SqlParams { positional, named }
    }

    pub fn empty() -> Self {
        SqlParams::default()
    }
}
