#![allow(unused_imports, unused_macros)]
use super::*;

/// Two rows (or a rename target) share one name.
pub const PARAM_DUPLICATE_NAME: &str = "param.duplicate_name";
/// A `ref` names a sequence that does not exist.
pub const PARAM_UNKNOWN_REFERENCE: &str = "param.unknown_reference";
/// The reference graph is not a DAG, or a self-reference was written.
pub const PARAM_CYCLE: &str = "param.cycle";
/// A length/number/angle was used in a position of the wrong dimension.
pub const PARAM_UNIT_MISMATCH: &str = "param.unit_mismatch";
/// A binding names a slot its type does not register.
pub const PARAM_UNKNOWN_SLOT: &str = "param.unknown_slot";
/// The element's type has no evaluator at all (P0 refuses instead of guessing).
pub const PARAM_NO_EVALUATOR: &str = "param.no_evaluator";
/// A table/expression/closure exceeded its declared budget; the whole commit is
/// refused, never partially evaluated.
pub const PARAM_BUDGET_EXCEEDED: &str = "param.budget_exceeded";
/// A row, expression or computed value is structurally invalid (empty name,
/// zero sequence, non-finite literal, division by zero, non-finite result).
pub const PARAM_INVALID_VALUE: &str = "param.invalid_value";
/// A parameter is legal but the derived geometry cannot be constructed
/// (degenerate radius/height). The parameters commit and the element keeps its
/// last-good geometry (D6 second tier).
pub const PARAM_GEOMETRY_FAILED: &str = "param.geometry_failed";
/// The write side refuses a mixed multi-selection (D9). Defined here so the
/// vocabulary has one home; produced by `cad-app`.
pub const PARAM_MIXED: &str = "param.mixed";
/// A downstream element whose input failed; it keeps last-good geometry (D6).
pub const PARAM_BLOCKED: &str = "param.blocked";
/// An opened document's stored geometry disagreed with the pure evaluation and
/// was recomputed (D7). A diagnostic, never a refusal: the document still opens.
pub const PARAM_RECOMPUTED: &str = "param.recomputed";
/// A delete/rename target is still referenced where the command cannot rewrite
/// it (e.g. deleting a parameter a binding or another expression still uses).
pub const PARAM_REFERENCED: &str = "param.referenced";
/// A property write named a parameter that does not exist in this document.
pub const PARAM_UNKNOWN_NAME: &str = "param.unknown_name";

// ---------------------------------------------------------------------------
// Budgets (ADR-0043 D5).
// ---------------------------------------------------------------------------
/// Maximum parameter rows a document may hold.
pub const PARAM_MAX_ROWS: usize = 4096;
/// Maximum nesting depth of one expression tree.
pub const PARAM_MAX_EXPR_DEPTH: usize = 32;
/// Maximum node count of one expression tree.
pub const PARAM_MAX_EXPR_NODES: usize = 256;
/// Maximum length of one chain of parameter references.
pub const PARAM_MAX_REF_CHAIN: usize = 256;
/// Maximum number of slots one element may bind.
pub const PARAM_MAX_BINDINGS: usize = 64;
/// Maximum number of elements one commit may re-evaluate.
pub const PARAM_MAX_AFFECTED: usize = 10_000;
/// Maximum length of a parameter name, in bytes.
pub const PARAM_MAX_NAME_BYTES: usize = 128;

// ---------------------------------------------------------------------------
// Errors.
// ---------------------------------------------------------------------------
/// A rejection carrying one stable `param.*` marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamError {
    code: &'static str,
    detail: String,
}
impl ParamError {
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }

    /// The stable marker, e.g. [`PARAM_CYCLE`].
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Human-readable context. Not part of the contract.
    pub fn detail(&self) -> &str {
        &self.detail
    }
}
impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}
impl std::error::Error for ParamError {}
pub(crate) fn invalid(detail: impl Into<String>) -> ParamError {
    ParamError::new(PARAM_INVALID_VALUE, detail)
}

// ---------------------------------------------------------------------------
// Kind, unit, sequence.
// ---------------------------------------------------------------------------
/// The quantity class of a parameter or slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ParamKind {
    /// Canonical unit: millimetres.
    Length,
    /// Dimensionless.
    Number,
    /// Canonical unit: radians.
    Angle,
}
impl ParamKind {
    pub fn token(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Number => "number",
            Self::Angle => "angle",
        }
    }

    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "length" => Some(Self::Length),
            "number" => Some(Self::Number),
            "angle" => Some(Self::Angle),
            _ => None,
        }
    }

    /// The canonical unit token, or `None` for a dimensionless kind.
    pub fn canonical_unit(self) -> Option<ParamUnit> {
        match self {
            Self::Length => Some(ParamUnit::Millimetre),
            Self::Number => None,
            Self::Angle => Some(ParamUnit::Radian),
        }
    }
}
/// The only units this format accepts. Values are canonical; no conversion is
/// ever performed (ADR-0043 §2 and D14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamUnit {
    Millimetre,
    Radian,
}
impl ParamUnit {
    pub fn token(self) -> &'static str {
        match self {
            Self::Millimetre => "mm",
            Self::Radian => "rad",
        }
    }

    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "mm" => Some(Self::Millimetre),
            "rad" => Some(Self::Radian),
            _ => None,
        }
    }
}
/// A parameter's document-local sequence. Not a `PersistentId` (D4/D12): the
/// table owns identity, and renames never change it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ParamSeq(pub u64);

// ---------------------------------------------------------------------------
// Table.
// ---------------------------------------------------------------------------
/// One document parameter row.
///
/// `unit` is optional on the wire. When present it must be the kind's canonical
/// unit; the reader refuses anything else instead of converting.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamRow {
    pub seq: ParamSeq,
    pub name: String,
    pub kind: ParamKind,
    pub unit: Option<ParamUnit>,
    pub expr: Expr,
}
impl ParamRow {
    pub fn new(
        seq: ParamSeq,
        name: impl Into<String>,
        kind: ParamKind,
        expr: Expr,
    ) -> Result<Self, ParamError> {
        let row = Self {
            seq,
            name: name.into(),
            kind,
            unit: None,
            expr,
        };
        row.validate()?;
        Ok(row)
    }

    pub fn with_unit(mut self, unit: ParamUnit) -> Self {
        self.unit = Some(unit);
        self
    }

    /// Structural validation, independent of the rest of the table.
    pub fn validate(&self) -> Result<(), ParamError> {
        if self.seq.0 == 0 {
            return Err(invalid("a parameter sequence must be at least 1"));
        }
        if self.name.trim().is_empty() {
            return Err(invalid(format!(
                "parameter {} has an empty name",
                self.seq.0
            )));
        }
        if self.name.len() > PARAM_MAX_NAME_BYTES {
            return Err(invalid(format!(
                "parameter {:?} is {} bytes, over the {PARAM_MAX_NAME_BYTES}-byte budget",
                self.name,
                self.name.len()
            )));
        }
        if let Some(unit) = self.unit {
            if Some(unit) != self.kind.canonical_unit() {
                return Err(ParamError::new(
                    PARAM_UNIT_MISMATCH,
                    format!(
                        "parameter {:?} is {} but declares unit {:?}; only {:?} is accepted",
                        self.name,
                        self.kind.token(),
                        unit.token(),
                        self.kind.canonical_unit().map(ParamUnit::token)
                    ),
                ));
            }
        }
        self.expr.validate_shape()
    }
}
/// The document's parameter rows, unique by sequence **and** by name.
///
/// Names are compared exactly (no case folding, no trimming): a rename is an
/// explicit command and two spellings are two names. The index is derived from
/// the rows, so it cannot drift.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParamTable {
    rows: BTreeMap<ParamSeq, ParamRow>,
    names: BTreeMap<String, ParamSeq>,
}
impl ParamTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: impl IntoIterator<Item = ParamRow>) -> Result<Self, ParamError> {
        let mut table = Self::new();
        for row in rows {
            table.insert(row)?;
        }
        Ok(table)
    }

    /// Insert or replace the row at its sequence.
    ///
    /// Replacing the row at `seq` keeps its identity; the name may change as
    /// long as it is not already taken by another sequence.
    pub fn insert(&mut self, row: ParamRow) -> Result<(), ParamError> {
        row.validate()?;
        if let Some(previous) = self.rows.get(&row.seq) {
            if previous.name != row.name {
                if let Some(owner) = self.names.get(&row.name) {
                    return Err(ParamError::new(
                        PARAM_DUPLICATE_NAME,
                        format!(
                            "parameter name {:?} already belongs to sequence {} (rename of {})",
                            row.name, owner.0, row.seq.0
                        ),
                    ));
                }
                self.names.remove(&previous.name);
            }
        } else {
            if self.rows.len() >= PARAM_MAX_ROWS {
                return Err(ParamError::new(
                    PARAM_BUDGET_EXCEEDED,
                    format!("a document may hold at most {PARAM_MAX_ROWS} parameters"),
                ));
            }
            if let Some(owner) = self.names.get(&row.name) {
                return Err(ParamError::new(
                    PARAM_DUPLICATE_NAME,
                    format!(
                        "parameter name {:?} already belongs to sequence {}",
                        row.name, owner.0
                    ),
                ));
            }
        }
        self.names.insert(row.name.clone(), row.seq);
        self.rows.insert(row.seq, row);
        Ok(())
    }

    pub fn remove(&mut self, seq: ParamSeq) -> Option<ParamRow> {
        let row = self.rows.remove(&seq)?;
        self.names.remove(&row.name);
        Some(row)
    }

    pub fn get(&self, seq: ParamSeq) -> Option<&ParamRow> {
        self.rows.get(&seq)
    }

    pub fn get_by_name(&self, name: &str) -> Option<&ParamRow> {
        self.names.get(name).and_then(|seq| self.rows.get(seq))
    }

    pub fn rows(&self) -> impl Iterator<Item = &ParamRow> {
        self.rows.values()
    }

    pub fn seqs(&self) -> impl Iterator<Item = ParamSeq> + '_ {
        self.rows.keys().copied()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

// ---------------------------------------------------------------------------
// Values.
// ---------------------------------------------------------------------------
/// One evaluated parameter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamValue {
    pub value: f64,
    pub kind: ParamKind,
}
/// Every parameter of one document, evaluated once.
///
/// Never persisted (D3): a value is a function of the rows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParamValues {
    pub(crate) entries: BTreeMap<ParamSeq, ParamValue>,
}
impl ParamValues {
    pub fn get(&self, seq: ParamSeq) -> Option<ParamValue> {
        self.entries.get(&seq).copied()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (ParamSeq, ParamValue)> + '_ {
        self.entries.iter().map(|(seq, value)| (*seq, *value))
    }
}

// ---------------------------------------------------------------------------
// Bindings.
// ---------------------------------------------------------------------------
/// The slot → expression map attached to one element row (D3).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParamBindings {
    pub(crate) entries: BTreeMap<String, Expr>,
}
