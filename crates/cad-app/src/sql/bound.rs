//! Bound (resolved) expressions and statement shapes.
//!
//! Split out of `binder.rs` for the code-size gate. Column references are global
//! indices into the concatenated source row; the executor never sees a name.

use super::ast::{BinaryOp, JoinKind, TypeName, UnaryOp};
use super::catalog::{SqlType, TableSchema};
use super::SqlValue;

#[derive(Debug, Clone, PartialEq)]
pub struct BoundSource {
    pub schema: &'static TableSchema,
    pub alias: String,
    pub offset: usize,
    pub width: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundJoin {
    pub kind: JoinKind,
    pub source: BoundSource,
    pub on: Option<BoundExpr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundSelectItem {
    pub expr: BoundExpr,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundOrder {
    pub expr: BoundOrderExpr,
    pub descending: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BoundOrderExpr {
    /// The output column at this projection index (`ORDER BY alias`).
    Output(usize),
    /// An expression evaluated against the source row/group.
    Expr(BoundExpr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundQuery {
    pub distinct: bool,
    pub sources: Vec<BoundSource>,
    pub joins: Vec<BoundJoin>,
    pub projection: Vec<BoundSelectItem>,
    pub filter: Option<BoundExpr>,
    pub group_by: Vec<BoundExpr>,
    pub having: Option<BoundExpr>,
    pub order_by: Vec<BoundOrder>,
    pub limit: Option<BoundExpr>,
    pub offset: Option<BoundExpr>,
    pub parameters: Vec<ParameterRef>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundUpdate {
    pub table: &'static TableSchema,
    pub parameters: Vec<ParameterRef>,
    /// `(column index, value)`; assignment order is preserved.
    pub assignments: Vec<(usize, BoundExpr)>,
    pub filter: Option<BoundExpr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundDelete {
    pub table: &'static TableSchema,
    pub parameters: Vec<ParameterRef>,
    pub filter: Option<BoundExpr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundInsert {
    pub table: &'static TableSchema,
    pub parameters: Vec<ParameterRef>,
    pub columns: Vec<usize>,
    pub rows: Vec<Vec<BoundExpr>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BoundExpr {
    Literal(SqlValue),
    Column {
        index: usize,
        ty: SqlType,
    },
    Parameter(ParameterRef),
    Unary {
        op: UnaryOp,
        operand: Box<BoundExpr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<BoundExpr>,
        right: Box<BoundExpr>,
    },
    IsNull {
        operand: Box<BoundExpr>,
        negated: bool,
    },
    InList {
        operand: Box<BoundExpr>,
        values: Vec<BoundExpr>,
        negated: bool,
    },
    Between {
        operand: Box<BoundExpr>,
        low: Box<BoundExpr>,
        high: Box<BoundExpr>,
        negated: bool,
    },
    Like {
        operand: Box<BoundExpr>,
        pattern: Box<BoundExpr>,
        negated: bool,
    },
    Function {
        name: String,
        args: Vec<BoundExpr>,
    },
    Aggregate {
        kind: AggregateKind,
        arg: Option<Box<BoundExpr>>,
        distinct: bool,
    },
    Cast {
        operand: Box<BoundExpr>,
        ty: TypeName,
    },
    Case {
        operand: Option<Box<BoundExpr>>,
        branches: Vec<(BoundExpr, BoundExpr)>,
        otherwise: Option<Box<BoundExpr>>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateKind {
    CountStar,
    Count,
    Sum,
    Avg,
    Min,
    Max,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParameterRef {
    Positional(u32),
    Named(String),
}

impl BoundExpr {
    pub fn ty(&self) -> SqlType {
        match self {
            BoundExpr::Literal(value) => match value {
                SqlValue::Null => SqlType::Null,
                SqlValue::Integer(_) => SqlType::Integer,
                SqlValue::Real(_) => SqlType::Real,
                SqlValue::Text(_) => SqlType::Text,
                SqlValue::Bool(_) => SqlType::Boolean,
            },
            BoundExpr::Column { ty, .. } => *ty,
            BoundExpr::Parameter(_) => SqlType::Null,
            BoundExpr::Unary { op, operand } => match op {
                UnaryOp::Not => SqlType::Boolean,
                UnaryOp::Negate | UnaryOp::Positive => operand.ty(),
            },
            BoundExpr::Binary { op, left, right } => match op {
                BinaryOp::Or
                | BinaryOp::And
                | BinaryOp::Equal
                | BinaryOp::NotEqual
                | BinaryOp::Less
                | BinaryOp::LessOrEqual
                | BinaryOp::Greater
                | BinaryOp::GreaterOrEqual => SqlType::Boolean,
                BinaryOp::Concat => SqlType::Text,
                BinaryOp::Add
                | BinaryOp::Subtract
                | BinaryOp::Multiply
                | BinaryOp::Divide
                | BinaryOp::Modulo => {
                    if left.ty() == SqlType::Integer && right.ty() == SqlType::Integer {
                        SqlType::Integer
                    } else {
                        SqlType::Real
                    }
                }
            },
            BoundExpr::IsNull { .. }
            | BoundExpr::InList { .. }
            | BoundExpr::Between { .. }
            | BoundExpr::Like { .. } => SqlType::Boolean,
            BoundExpr::Function { name, args } => function_type(name, args),
            BoundExpr::Aggregate { kind, arg, .. } => match kind {
                AggregateKind::CountStar | AggregateKind::Count => SqlType::Integer,
                AggregateKind::Sum | AggregateKind::Avg => SqlType::Real,
                AggregateKind::Min | AggregateKind::Max => {
                    arg.as_ref().map(|arg| arg.ty()).unwrap_or(SqlType::Null)
                }
            },
            BoundExpr::Cast { ty, .. } => match ty {
                TypeName::Integer => SqlType::Integer,
                TypeName::Real => SqlType::Real,
                TypeName::Text => SqlType::Text,
                TypeName::Boolean => SqlType::Boolean,
                TypeName::Geometry | TypeName::Json => SqlType::Text,
            },
            BoundExpr::Case {
                branches,
                otherwise,
                ..
            } => branches
                .first()
                .map(|(_, value)| value.ty())
                .or_else(|| otherwise.as_ref().map(|value| value.ty()))
                .unwrap_or(SqlType::Null),
        }
    }

    pub fn contains_aggregate(&self) -> bool {
        match self {
            BoundExpr::Aggregate { .. } => true,
            BoundExpr::Unary { operand, .. } => operand.contains_aggregate(),
            BoundExpr::Binary { left, right, .. } => {
                left.contains_aggregate() || right.contains_aggregate()
            }
            BoundExpr::IsNull { operand, .. } => operand.contains_aggregate(),
            BoundExpr::InList {
                operand, values, ..
            } => operand.contains_aggregate() || values.iter().any(BoundExpr::contains_aggregate),
            BoundExpr::Between {
                operand, low, high, ..
            } => {
                operand.contains_aggregate()
                    || low.contains_aggregate()
                    || high.contains_aggregate()
            }
            BoundExpr::Like {
                operand, pattern, ..
            } => operand.contains_aggregate() || pattern.contains_aggregate(),
            BoundExpr::Function { args, .. } => args.iter().any(BoundExpr::contains_aggregate),
            BoundExpr::Cast { operand, .. } => operand.contains_aggregate(),
            BoundExpr::Case {
                operand,
                branches,
                otherwise,
            } => {
                operand
                    .as_ref()
                    .is_some_and(|operand| operand.contains_aggregate())
                    || branches.iter().any(|(condition, value)| {
                        condition.contains_aggregate() || value.contains_aggregate()
                    })
                    || otherwise
                        .as_ref()
                        .is_some_and(|value| value.contains_aggregate())
            }
            BoundExpr::Literal(_) | BoundExpr::Column { .. } | BoundExpr::Parameter(_) => false,
        }
    }

    /// All column indices this expression reads (used to validate GROUP BY).
    pub fn columns(&self, out: &mut Vec<usize>) {
        match self {
            BoundExpr::Column { index, .. } => out.push(*index),
            BoundExpr::Unary { operand, .. } => operand.columns(out),
            BoundExpr::Binary { left, right, .. } => {
                left.columns(out);
                right.columns(out);
            }
            BoundExpr::IsNull { operand, .. } => operand.columns(out),
            BoundExpr::InList {
                operand, values, ..
            } => {
                operand.columns(out);
                for value in values {
                    value.columns(out);
                }
            }
            BoundExpr::Between {
                operand, low, high, ..
            } => {
                operand.columns(out);
                low.columns(out);
                high.columns(out);
            }
            BoundExpr::Like {
                operand, pattern, ..
            } => {
                operand.columns(out);
                pattern.columns(out);
            }
            BoundExpr::Function { args, .. } => {
                for arg in args {
                    arg.columns(out);
                }
            }
            BoundExpr::Aggregate { arg, .. } => {
                if let Some(arg) = arg {
                    arg.columns(out);
                }
            }
            BoundExpr::Cast { operand, .. } => operand.columns(out),
            BoundExpr::Case {
                operand,
                branches,
                otherwise,
            } => {
                if let Some(operand) = operand {
                    operand.columns(out);
                }
                for (condition, value) in branches {
                    condition.columns(out);
                    value.columns(out);
                }
                if let Some(otherwise) = otherwise {
                    otherwise.columns(out);
                }
            }
            BoundExpr::Literal(_) | BoundExpr::Parameter(_) => {}
        }
    }
}

fn function_type(name: &str, args: &[BoundExpr]) -> SqlType {
    match name {
        "length" => SqlType::Integer,
        "lower" | "upper" | "trim" | "substr" | "coalesce" | "printf" => {
            args.first().map(|arg| arg.ty()).unwrap_or(SqlType::Text)
        }
        "abs" | "round" => SqlType::Real,
        "cad_distance" => SqlType::Real,
        _ => SqlType::Null,
    }
}
