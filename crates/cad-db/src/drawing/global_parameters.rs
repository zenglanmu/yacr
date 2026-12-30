//! Document-level global parameters (`tables/global-parameters.json`, `.ymodel`
//! minor 109).
//!
//! The table is one row array of named global parameters, strictly sorted by
//! `name`:
//!
//! ```json
//! [
//!   { "name": "Width", "formula": "2 + 3", "value": 5.0 },
//!   { "name": "Height", "formula": "Width * 2", "value": 10.0 }
//! ]
//! ```
//!
//! * `name` is the parameter key: it must match `[A-Za-z_][A-Za-z0-9_]*` and
//!   be `1..=64` characters. Names are compared byte-wise (case-sensitive) and
//!   must be strictly sorted, so duplicates are refused.
//! * `formula` is a small arithmetic expression: decimal numbers (no scientific
//!   notation), the binary operators `+ - * /`, parentheses, unary `+`/`-` and
//!   references to other stored global parameters by exact name. Whitespace is
//!   ignored; after trimming the formula must be `1..=256` characters and carry
//!   no control characters. Functions, units and string literals are syntax
//!   errors.
//! * `value` is the finite `f64` result of evaluating `formula` with the other
//!   parameters' values. Every parameter is evaluated in name order; the final
//!   value of every parameter must be finite with `abs <= 1e12`. Division by
//!   zero, an unknown reference, a reference cycle (a self-reference is a
//!   cycle) and an out-of-range/non-finite result are all refused.
//! * The table holds `1..=128` rows; an absent table is the "no global
//!   parameters" state (`None`).
//!
//! The codec is strict: a present table must hold at least one row, every row
//! object must carry exactly the three keys (`name`, `formula`, `value`), the
//! values must have the documented JSON types, the rows must be strictly sorted
//! by name, and every stored `value` must match the recomputed value of its
//! formula within the tolerance below. Unknown/missing keys and malformed values
//! are refused instead of defaulted.
//!
//! # Value tolerance and formatting
//!
//! A stored `value` is accepted when
//! `abs(stored - computed) <= GLOBAL_PARAMETERS_VALUE_TOLERANCE * max(1.0, abs(computed))`
//! (that is, an absolute tolerance of `1e-9` near zero and a relative tolerance
//! of `1e-9` for larger magnitudes). The same tolerance is used on load and on
//! every command write.
//!
//! The read-only listing (`GLOBALPARAM LIST` and `cad_status.globalParameters`)
//! formats each value with Rust's shortest round-trip decimal `Display` for
//! `f64`, with `-0.0` normalized to `0`; integral values therefore have no
//! extra `.0` (`5.0` lists as `5`).
//!
//! # Undo
//!
//! The global-parameter table is document settings held in the same `cad-db`
//! side-table family as the phasing, color-scheme, worksets and view-template
//! tables, and this slice adds no undo-history lane for it (`cad-history` owns
//! the per-table patch lanes). A write replaces the whole slot as **one**
//! revision and one `TableKind::GlobalParameters` dirty mark; an identical
//! write is refused as `globalparams.no_change`. The `GLOBALPARAM` commands
//! treat identical content as a no-op before reaching this path, so no
//! revision is recorded for them. The database exposes
//! [`GlobalParametersPatch`] / [`DrawingDatabase::apply_global_parameters_patches`]
//! for future history wiring.

use std::collections::BTreeMap;
use std::fmt;

use cad_domain::{CadError, CadResult, Revision, TransactionId};
use serde_json::{Map, Value};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// Longest accepted global-parameter name, in characters.
pub const GLOBAL_PARAMETERS_NAME_MAX_CHARS: usize = 64;
/// Longest accepted formula (after trimming), in characters.
pub const GLOBAL_PARAMETERS_FORMULA_MAX_CHARS: usize = 256;
/// Largest accepted number of global parameters in one document.
pub const GLOBAL_PARAMETERS_MAX_PARAMETERS: usize = 128;
/// Largest accepted absolute final value (`1e12`).
pub const GLOBAL_PARAMETERS_VALUE_LIMIT: f64 = 1e12;
/// Relative/absolute tolerance for a stored value against its recomputed value.
pub const GLOBAL_PARAMETERS_VALUE_TOLERANCE: f64 = 1e-9;

/// Whether `name` is a valid global-parameter identifier:
/// `[A-Za-z_][A-Za-z0-9_]*` with `1..=64` characters.
pub fn is_global_parameter_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if name.chars().count() > GLOBAL_PARAMETERS_NAME_MAX_CHARS {
        return false;
    }
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// Format one global-parameter value for the read-only listing
/// (`GLOBALPARAM LIST` and `cad_status.globalParameters`).
///
/// Uses Rust's shortest round-trip decimal `Display`, with `-0.0` normalized
/// to `0`. Integral values carry no trailing `.0` (`5.0` renders `5`).
pub fn format_global_parameter_value(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else {
        format!("{value}")
    }
}

/// The reason a formula evaluation was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalParameterEvalErrorKind {
    /// A syntax error (including malformed numbers and empty formulas).
    Formula,
    /// A reference to a name that is not stored in the table.
    UnknownRef,
    /// A reference cycle (a self-reference is a cycle).
    Cycle,
    /// Division by zero.
    Divide,
    /// A non-finite or out-of-range (`abs > 1e12`) result.
    Value,
}

impl GlobalParameterEvalErrorKind {
    /// The stable marker suffix used by the `GLOBALPARAM` command layer
    /// (`globalparam.<marker>`).
    pub fn marker(self) -> &'static str {
        match self {
            GlobalParameterEvalErrorKind::Formula => "formula",
            GlobalParameterEvalErrorKind::UnknownRef => "unknown_ref",
            GlobalParameterEvalErrorKind::Cycle => "cycle",
            GlobalParameterEvalErrorKind::Divide => "divide",
            GlobalParameterEvalErrorKind::Value => "value",
        }
    }
}

/// One refused formula evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalParameterEvalError {
    /// The failure class.
    pub kind: GlobalParameterEvalErrorKind,
    /// The parameter whose evaluation failed.
    pub parameter: String,
    /// A human-readable detail (never empty).
    pub message: String,
}

impl fmt::Display for GlobalParameterEvalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnaryOp {
    Plus,
    Minus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone, PartialEq)]
enum FormulaExpr {
    Number(f64),
    Reference(String),
    Unary(UnaryOp, Box<FormulaExpr>),
    Binary(BinaryOp, Box<FormulaExpr>, Box<FormulaExpr>),
}

/// A small recursive-descent parser for the global-parameter formula
/// language.
struct FormulaParser {
    chars: Vec<char>,
    position: usize,
}

impl FormulaParser {
    fn new(text: &str) -> Self {
        FormulaParser {
            chars: text.chars().collect(),
            position: 0,
        }
    }

    fn parse(mut self) -> Result<FormulaExpr, String> {
        self.skip_whitespace();
        if self.peek().is_none() {
            return Err("the formula is empty".into());
        }
        let expr = self.parse_expr()?;
        self.skip_whitespace();
        if let Some(character) = self.peek() {
            return Err(format!(
                "unexpected {character:?} at character {}",
                self.position + 1
            ));
        }
        Ok(expr)
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.position += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn parse_expr(&mut self) -> Result<FormulaExpr, String> {
        let mut left = self.parse_term()?;
        loop {
            self.skip_whitespace();
            let op = match self.peek() {
                Some('+') => BinaryOp::Add,
                Some('-') => BinaryOp::Subtract,
                _ => break,
            };
            self.position += 1;
            let right = self.parse_term()?;
            left = FormulaExpr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<FormulaExpr, String> {
        let mut left = self.parse_unary()?;
        loop {
            self.skip_whitespace();
            let op = match self.peek() {
                Some('*') => BinaryOp::Multiply,
                Some('/') => BinaryOp::Divide,
                _ => break,
            };
            self.position += 1;
            let right = self.parse_unary()?;
            left = FormulaExpr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<FormulaExpr, String> {
        self.skip_whitespace();
        let op = match self.peek() {
            Some('+') => {
                self.position += 1;
                Some(UnaryOp::Plus)
            }
            Some('-') => {
                self.position += 1;
                Some(UnaryOp::Minus)
            }
            _ => None,
        };
        let operand = match op {
            Some(_) => self.parse_unary()?,
            None => self.parse_primary()?,
        };
        Ok(match op {
            Some(op) => FormulaExpr::Unary(op, Box::new(operand)),
            None => operand,
        })
    }

    fn parse_primary(&mut self) -> Result<FormulaExpr, String> {
        self.skip_whitespace();
        match self.peek() {
            Some(character) if character.is_ascii_digit() || character == '.' => {
                self.parse_number()
            }
            Some(character) if character.is_ascii_alphabetic() || character == '_' => {
                let start = self.position;
                while self
                    .peek()
                    .is_some_and(|next| next.is_ascii_alphanumeric() || next == '_')
                {
                    self.position += 1;
                }
                let name: String = self.chars[start..self.position].iter().collect();
                Ok(FormulaExpr::Reference(name))
            }
            Some('(') => {
                self.position += 1;
                let expr = self.parse_expr()?;
                self.skip_whitespace();
                if self.peek() != Some(')') {
                    return Err(format!("expected `)` at character {}", self.position + 1));
                }
                self.position += 1;
                Ok(expr)
            }
            Some(character) => Err(format!(
                "unexpected {character:?} at character {}",
                self.position + 1
            )),
            None => Err("expected a number, a parameter name or `(`".into()),
        }
    }

    fn parse_number(&mut self) -> Result<FormulaExpr, String> {
        let start = self.position;
        let mut saw_digit = false;
        while self
            .peek()
            .is_some_and(|character| character.is_ascii_digit())
        {
            self.position += 1;
            saw_digit = true;
        }
        if self.peek() == Some('.') {
            self.position += 1;
            while self
                .peek()
                .is_some_and(|character| character.is_ascii_digit())
            {
                self.position += 1;
                saw_digit = true;
            }
        }
        if !saw_digit {
            return Err(format!(
                "invalid number starting at character {}",
                start + 1
            ));
        }
        // A number must not run straight into an identifier, another decimal
        // point or an exponent marker: `1e3`, `2mm`, `1.2.3` are refused.
        if let Some(next) = self.peek() {
            if next.is_ascii_alphabetic() || next == '_' || next == '.' {
                return Err(format!(
                    "unexpected {next:?} after a number at character {}",
                    self.position + 1
                ));
            }
        }
        let text: String = self.chars[start..self.position].iter().collect();
        let value: f64 = text
            .parse()
            .map_err(|_| format!("invalid number {text:?} at character {}", start + 1))?;
        Ok(FormulaExpr::Number(value))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum EvalState {
    Visiting,
    Done(f64),
}

struct EvalContext<'a> {
    formulas: &'a BTreeMap<String, String>,
    states: BTreeMap<String, EvalState>,
}

impl<'a> EvalContext<'a> {
    fn evaluate(&mut self, name: &str) -> Result<f64, GlobalParameterEvalError> {
        match self.states.get(name) {
            Some(EvalState::Done(value)) => return Ok(*value),
            Some(EvalState::Visiting) => return Err(self.cycle_error(name)),
            None => {}
        }
        let Some(formula) = self.formulas.get(name) else {
            return Err(GlobalParameterEvalError {
                kind: GlobalParameterEvalErrorKind::UnknownRef,
                parameter: name.to_string(),
                message: format!("unknown global parameter reference {name:?}"),
            });
        };
        self.states.insert(name.to_string(), EvalState::Visiting);
        let expr =
            FormulaParser::new(formula)
                .parse()
                .map_err(|message| GlobalParameterEvalError {
                    kind: GlobalParameterEvalErrorKind::Formula,
                    parameter: name.to_string(),
                    message: format!("parameter {name:?}: {message}"),
                })?;
        let value = self.eval_expr(name, &expr)?;
        if !value.is_finite() || value.abs() > GLOBAL_PARAMETERS_VALUE_LIMIT {
            return Err(GlobalParameterEvalError {
                kind: GlobalParameterEvalErrorKind::Value,
                parameter: name.to_string(),
                message: format!(
                    "parameter {name:?} evaluates to {value}, which is outside the finite \
                     ±{GLOBAL_PARAMETERS_VALUE_LIMIT:e} range"
                ),
            });
        }
        self.states.insert(name.to_string(), EvalState::Done(value));
        Ok(value)
    }

    fn cycle_error(&self, name: &str) -> GlobalParameterEvalError {
        GlobalParameterEvalError {
            kind: GlobalParameterEvalErrorKind::Cycle,
            parameter: name.to_string(),
            message: format!("global parameter {name:?} is part of a reference cycle"),
        }
    }

    fn eval_expr(
        &mut self,
        current: &str,
        expr: &FormulaExpr,
    ) -> Result<f64, GlobalParameterEvalError> {
        match expr {
            FormulaExpr::Number(value) => {
                if !value.is_finite() {
                    return Err(GlobalParameterEvalError {
                        kind: GlobalParameterEvalErrorKind::Value,
                        parameter: current.to_string(),
                        message: format!("parameter {current:?} contains a non-finite number"),
                    });
                }
                Ok(*value)
            }
            FormulaExpr::Reference(name) => {
                if !self.formulas.contains_key(name) {
                    return Err(GlobalParameterEvalError {
                        kind: GlobalParameterEvalErrorKind::UnknownRef,
                        parameter: current.to_string(),
                        message: format!(
                            "parameter {current:?} references unknown global parameter {name:?}"
                        ),
                    });
                }
                match self.states.get(name) {
                    Some(EvalState::Visiting) => Err(GlobalParameterEvalError {
                        kind: GlobalParameterEvalErrorKind::Cycle,
                        parameter: current.to_string(),
                        message: format!(
                            "parameter {current:?} references {name:?}, which is already \
                                 being evaluated (reference cycle)"
                        ),
                    }),
                    Some(EvalState::Done(value)) => Ok(*value),
                    None => self.evaluate(name),
                }
            }
            FormulaExpr::Unary(op, operand) => {
                let value = self.eval_expr(current, operand)?;
                Ok(match op {
                    UnaryOp::Plus => value,
                    UnaryOp::Minus => -value,
                })
            }
            FormulaExpr::Binary(op, left, right) => {
                let left = self.eval_expr(current, left)?;
                let right = self.eval_expr(current, right)?;
                let value = match op {
                    BinaryOp::Add => left + right,
                    BinaryOp::Subtract => left - right,
                    BinaryOp::Multiply => left * right,
                    BinaryOp::Divide => {
                        if right == 0.0 {
                            return Err(GlobalParameterEvalError {
                                kind: GlobalParameterEvalErrorKind::Divide,
                                parameter: current.to_string(),
                                message: format!("parameter {current:?} divides by zero"),
                            });
                        }
                        left / right
                    }
                };
                if !value.is_finite() {
                    return Err(GlobalParameterEvalError {
                        kind: GlobalParameterEvalErrorKind::Value,
                        parameter: current.to_string(),
                        message: format!(
                            "parameter {current:?} produced a non-finite intermediate value"
                        ),
                    });
                }
                Ok(value)
            }
        }
    }
}

/// Evaluate every formula in `formulas` (name → formula) and return the
/// computed value for each name.
///
/// Parameters are evaluated in name order with memoization; references are
/// resolved against the same map and every cycle, unknown reference, division
/// by zero, syntax error and non-finite/out-of-range final value is reported as
/// a typed error.
pub fn evaluate_global_parameters(
    formulas: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, f64>, GlobalParameterEvalError> {
    let mut context = EvalContext {
        formulas,
        states: BTreeMap::new(),
    };
    for name in formulas.keys() {
        context.evaluate(name)?;
    }
    let mut values = BTreeMap::new();
    for name in formulas.keys() {
        if let Some(EvalState::Done(value)) = context.states.get(name) {
            values.insert(name.clone(), *value);
        }
    }
    Ok(values)
}

/// One persisted global parameter (`tables/global-parameters.json` row).
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalParameter {
    /// Parameter name (an identifier, unique in the table).
    pub name: String,
    /// Formula text (trimmed, `1..=256` characters, no control characters).
    pub formula: String,
    /// Stored value: the finite result of evaluating `formula`.
    pub value: f64,
}

impl GlobalParameter {
    /// Validate the stored row shape (name, formula text and finite value).
    pub fn validate(&self) -> CadResult<()> {
        if !is_global_parameter_identifier(&self.name) {
            return Err(invalid(format!(
                "a global parameter name must match [A-Za-z_][A-Za-z0-9_]* and be \
                 1..={GLOBAL_PARAMETERS_NAME_MAX_CHARS} characters, got {:?}",
                self.name
            )));
        }
        validate_formula_text(&self.formula)?;
        if !self.value.is_finite() {
            return Err(invalid(format!(
                "parameter {:?} has a non-finite value",
                self.name
            )));
        }
        Ok(())
    }

    /// Encode one row: exactly `name`, `formula` and `value`.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("name".into(), Value::from(self.name.clone()));
        row.insert("formula".into(), Value::from(self.formula.clone()));
        row.insert("value".into(), Value::from(self.value));
        Value::Object(row)
    }

    /// Decode one row strictly; unknown, missing or malformed fields are
    /// refused rather than defaulted.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("a global parameter row must be a JSON object"));
        };
        if let Some(key) = row
            .keys()
            .find(|key| !matches!(key.as_str(), "name" | "formula" | "value"))
        {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let name = row
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("name: expected a string"))?;
        let formula = row
            .get("formula")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("formula: expected a string"))?;
        let value = match row.get("value") {
            Some(Value::Number(number)) => number
                .as_f64()
                .filter(|value| value.is_finite())
                .ok_or_else(|| invalid("value: expected a finite number"))?,
            Some(_) => return Err(invalid("value: expected a finite number")),
            None => return Err(invalid("value: expected a finite number")),
        };
        let parameter = GlobalParameter {
            name: name.to_string(),
            formula: formula.to_string(),
            value,
        };
        parameter.validate()?;
        Ok(parameter)
    }
}

/// The persisted global-parameter table (`tables/global-parameters.json`).
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalParameters {
    /// Parameters strictly sorted by name.
    pub parameters: Vec<GlobalParameter>,
}

impl GlobalParameters {
    /// Build a validated table, sorting the rows by name.
    pub fn new(mut parameters: Vec<GlobalParameter>) -> CadResult<Self> {
        parameters.sort_by(|a, b| a.name.cmp(&b.name));
        let table = GlobalParameters { parameters };
        table.validate()?;
        Ok(table)
    }

    /// Validate the stored table: non-empty, bounded, valid rows, strictly
    /// sorted by name, every formula evaluates, and every stored value matches
    /// its recomputed value within the documented tolerance.
    pub fn validate(&self) -> CadResult<()> {
        if self.parameters.is_empty() {
            return Err(invalid(
                "the global parameter table must contain at least one parameter",
            ));
        }
        if self.parameters.len() > GLOBAL_PARAMETERS_MAX_PARAMETERS {
            return Err(invalid(format!(
                "the global parameter table holds {} entries, more than the \
                 {GLOBAL_PARAMETERS_MAX_PARAMETERS} allowed",
                self.parameters.len()
            )));
        }
        for parameter in &self.parameters {
            parameter.validate()?;
        }
        for pair in self.parameters.windows(2) {
            if pair[0].name.cmp(&pair[1].name).is_ge() {
                return Err(invalid(format!(
                    "the global parameters are not strictly sorted by name: {:?} precedes {:?}",
                    pair[0].name, pair[1].name
                )));
            }
        }
        let mut formulas = BTreeMap::new();
        for parameter in &self.parameters {
            formulas.insert(parameter.name.clone(), parameter.formula.clone());
        }
        let values =
            evaluate_global_parameters(&formulas).map_err(|error| invalid(format!("{error}")))?;
        for parameter in &self.parameters {
            let computed = values.get(&parameter.name).copied().ok_or_else(|| {
                invalid(format!(
                    "parameter {:?} has no evaluated value",
                    parameter.name
                ))
            })?;
            let difference = (parameter.value - computed).abs();
            let scale = computed.abs().max(1.0);
            if difference > GLOBAL_PARAMETERS_VALUE_TOLERANCE * scale {
                return Err(invalid(format!(
                    "parameter {:?} stores value {} but formula {:?} evaluates to {}; the \
                     stored value must match the formula within the {GLOBAL_PARAMETERS_VALUE_TOLERANCE:e} \
                     relative/absolute tolerance",
                    parameter.name, parameter.value, parameter.formula, computed
                )));
            }
        }
        Ok(())
    }

    /// Find one parameter by its exact stored name.
    pub fn get(&self, name: &str) -> Option<&GlobalParameter> {
        self.parameters
            .iter()
            .find(|parameter| parameter.name == name)
    }

    /// The stored parameter names in table order (sorted by name).
    pub fn names(&self) -> Vec<String> {
        self.parameters
            .iter()
            .map(|parameter| parameter.name.clone())
            .collect()
    }

    /// The read-only listing rows (`name = value`) in table order (sorted by
    /// name), using [`format_global_parameter_value`].
    pub fn listed_rows(&self) -> Vec<String> {
        self.parameters
            .iter()
            .map(|parameter| {
                format!(
                    "{} = {}",
                    parameter.name,
                    format_global_parameter_value(parameter.value)
                )
            })
            .collect()
    }

    /// Encode the row array.
    pub fn to_json(&self) -> Vec<Value> {
        self.parameters
            .iter()
            .map(GlobalParameter::to_json)
            .collect()
    }

    /// Decode the row array strictly; rows must already be strictly sorted by
    /// name and an empty array is refused.
    pub fn from_json(rows: &[Value]) -> CadResult<Self> {
        if rows.is_empty() {
            return Err(invalid(
                "the global parameter table must contain at least one parameter",
            ));
        }
        if rows.len() > GLOBAL_PARAMETERS_MAX_PARAMETERS {
            return Err(invalid(format!(
                "the global parameter table holds {} entries, more than the \
                 {GLOBAL_PARAMETERS_MAX_PARAMETERS} allowed",
                rows.len()
            )));
        }
        let mut parameters = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            let parameter = GlobalParameter::from_json(row)
                .map_err(|error| invalid(format!("rows[{index}]: {error}")))?;
            parameters.push(parameter);
        }
        let table = GlobalParameters { parameters };
        table.validate()?;
        Ok(table)
    }
}

/// A reversible global-parameter write (whole slot before/after).
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalParametersPatch {
    /// The slot before the write.
    pub before: Option<GlobalParameters>,
    /// The slot after the write.
    pub after: Option<GlobalParameters>,
}

impl GlobalParametersPatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> GlobalParametersPatch {
        GlobalParametersPatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("globalparams.invalid: {}", detail.into()))
}

fn validate_formula_text(formula: &str) -> CadResult<()> {
    let trimmed = formula.trim();
    if trimmed.is_empty()
        || trimmed.chars().count() > GLOBAL_PARAMETERS_FORMULA_MAX_CHARS
        || formula.chars().any(char::is_control)
    {
        return Err(invalid(format!(
            "a global parameter formula must be 1..={GLOBAL_PARAMETERS_FORMULA_MAX_CHARS} \
             characters after trimming without control characters, got {formula:?}"
        )));
    }
    Ok(())
}

impl DrawingDatabase {
    /// The document's global parameters, or `None` when no table is stored.
    pub fn global_parameters(&self) -> Option<GlobalParameters> {
        self.global_parameters.clone()
    }

    /// Validate and apply a whole global-parameter table as one revision.
    pub fn apply_global_parameters(
        &mut self,
        next: GlobalParameters,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_global_parameters_slot(Some(next), transaction, reason)
    }

    /// Apply one whole-slot global-parameter patch (a replay path).
    pub fn apply_global_parameters_patches(
        &mut self,
        patches: &[GlobalParametersPatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "globalparams.invalid_patch: a global parameter step carries exactly one \
                 whole-slot patch"
                    .into(),
            ));
        };
        if patch.before != self.global_parameters {
            return Err(CadError::InvalidInput(
                "globalparams.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_global_parameters_slot(patch.after.clone(), transaction, reason)
    }

    fn apply_global_parameters_slot(
        &mut self,
        next: Option<GlobalParameters>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(table) = &next {
            table.validate()?;
        }
        if next == self.global_parameters {
            return Err(CadError::InvalidInput(
                "globalparams.no_change: the write would not change the global parameters".into(),
            ));
        }
        let before = self.revision;
        self.global_parameters = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::GlobalParameters);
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

impl crate::DrawingDatabaseBuilder {
    /// Install the decoded global-parameter table (a load path).
    pub fn set_global_parameters(&mut self, parameters: Option<GlobalParameters>) -> CadResult<()> {
        if let Some(table) = &parameters {
            table.validate()?;
        }
        self.database.global_parameters = parameters;
        Ok(())
    }
}
