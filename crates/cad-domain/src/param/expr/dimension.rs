#![allow(unused_imports, unused_macros)]
use super::*;

/// The dimension of an expression (see [`Dimension`]).
///
/// `Add`/`Sub` require compatible dimensions (a free side adopts the fixed one).
/// `Mul` accepts one free side; `Div` accepts a free divisor and yields free only
/// for two fixed operands of the **same** kind (`length / length`), refusing
/// `length / angle` and `number / length`. Anything else is
/// [`PARAM_UNIT_MISMATCH`]; no conversion is attempted.
pub fn dimension(expr: &Expr, values: &ParamValues) -> Result<Dimension, ParamError> {
    match expr {
        Expr::Num(_) | Expr::Const(_) => Ok(Dimension::Free),
        // A `number`-kind parameter is dimensionless, exactly like a literal. It
        // can scale a length and combine with one, but it never *becomes* a
        // length through a reference.
        Expr::Ref(seq) => values
            .get(*seq)
            .map(|value| match value.kind {
                ParamKind::Number => Dimension::Free,
                kind => Dimension::Fixed(kind),
            })
            .ok_or_else(|| unknown_reference(*seq)),
        Expr::Op { op, lhs, rhs } => {
            let lhs = dimension(lhs, values)?;
            let rhs = dimension(rhs, values)?;
            match op {
                BinaryOp::Add | BinaryOp::Sub => match (lhs, rhs) {
                    (Dimension::Free, Dimension::Free) => Ok(Dimension::Free),
                    (Dimension::Fixed(kind), Dimension::Free)
                    | (Dimension::Free, Dimension::Fixed(kind)) => Ok(Dimension::Fixed(kind)),
                    (Dimension::Fixed(a), Dimension::Fixed(b)) if a == b => Ok(Dimension::Fixed(a)),
                    _ => Err(unit_mismatch(*op, lhs.kind(), rhs.kind())),
                },
                BinaryOp::Mul => match (lhs, rhs) {
                    (Dimension::Free, Dimension::Free) => Ok(Dimension::Free),
                    (Dimension::Fixed(kind), Dimension::Free)
                    | (Dimension::Free, Dimension::Fixed(kind)) => Ok(Dimension::Fixed(kind)),
                    (Dimension::Fixed(a), Dimension::Fixed(b)) => {
                        Err(unit_mismatch(*op, Some(a), Some(b)))
                    }
                },
                BinaryOp::Div => match (lhs, rhs) {
                    (Dimension::Free, Dimension::Free) => Ok(Dimension::Free),
                    (Dimension::Fixed(a), Dimension::Fixed(b)) if a == b => Ok(Dimension::Free),
                    (Dimension::Fixed(kind), Dimension::Free) => Ok(Dimension::Fixed(kind)),
                    (Dimension::Fixed(a), Dimension::Fixed(b)) => {
                        Err(unit_mismatch(*op, Some(a), Some(b)))
                    }
                    (Dimension::Free, Dimension::Fixed(kind)) => {
                        Err(unit_mismatch(*op, None, Some(kind)))
                    }
                },
            }
        }
        Expr::Neg(inner) => dimension(inner, values),
        // There is no area/volume kind: a power is dimensionless-only, so
        // `pow(length, 2)` is refused instead of silently producing a length.
        Expr::Pow { base, exp } => {
            for (operand, label) in [(base, "base"), (exp, "exponent")] {
                if dimension(operand, values)? != Dimension::Free {
                    return Err(ParamError::new(
                        PARAM_UNIT_MISMATCH,
                        format!("pow {label} must be dimensionless"),
                    ));
                }
            }
            Ok(Dimension::Free)
        }
        Expr::Unary { op, value } => {
            let inner = dimension(value, values)?;
            match op {
                UnaryOp::Abs | UnaryOp::Floor | UnaryOp::Ceil | UnaryOp::Round => Ok(inner),
                UnaryOp::Sqrt => {
                    if inner == Dimension::Free {
                        Ok(Dimension::Free)
                    } else {
                        Err(ParamError::new(
                            PARAM_UNIT_MISMATCH,
                            "sqrt takes a dimensionless argument".to_string(),
                        ))
                    }
                }
                UnaryOp::Sin | UnaryOp::Cos | UnaryOp::Tan => match inner {
                    Dimension::Free | Dimension::Fixed(ParamKind::Angle) => Ok(Dimension::Free),
                    _ => Err(ParamError::new(
                        PARAM_UNIT_MISMATCH,
                        format!("{:?} takes an angle or a number", op),
                    )),
                },
            }
        }
        Expr::If {
            cond, then_, else_, ..
        } => {
            if dimension(cond, values)? != Dimension::Free {
                return Err(ParamError::new(
                    PARAM_UNIT_MISMATCH,
                    "an if condition must be dimensionless".to_string(),
                ));
            }
            let a = dimension(then_, values)?;
            let b = dimension(else_, values)?;
            match (a, b) {
                (Dimension::Free, Dimension::Free) => Ok(Dimension::Free),
                (Dimension::Free, Dimension::Fixed(kind))
                | (Dimension::Fixed(kind), Dimension::Free) => Ok(Dimension::Fixed(kind)),
                (Dimension::Fixed(a), Dimension::Fixed(b)) if a == b => Ok(Dimension::Fixed(a)),
                _ => Err(ParamError::new(
                    PARAM_UNIT_MISMATCH,
                    "if branches have different dimensions".to_string(),
                )),
            }
        }
    }
}
pub(crate) fn unit_mismatch(
    op: BinaryOp,
    lhs: Option<ParamKind>,
    rhs: Option<ParamKind>,
) -> ParamError {
    ParamError::new(
        PARAM_UNIT_MISMATCH,
        format!(
            "{:?} cannot combine {} and {}",
            op,
            lhs.map_or("number", ParamKind::token),
            rhs.map_or("number", ParamKind::token)
        ),
    )
}
pub(crate) fn unknown_reference(seq: ParamSeq) -> ParamError {
    ParamError::new(
        PARAM_UNKNOWN_REFERENCE,
        format!(
            "the expression references parameter sequence {}, which does not exist",
            seq.0
        ),
    )
}
/// Evaluate one expression in the context of already-evaluated parameters.
///
/// `expected` is the declared kind of the row or slot. A dimensionless
/// expression is accepted and interpreted in `expected` (a bare `12.5` in a
/// length row means 12.5 mm, as in the ADR example); a dimensioned expression
/// must match exactly.
pub fn resolve(expr: &Expr, expected: ParamKind, values: &ParamValues) -> Result<f64, ParamError> {
    expr.validate_shape()?;
    if let Dimension::Fixed(found) = dimension(expr, values)? {
        if found != expected {
            return Err(ParamError::new(
                PARAM_UNIT_MISMATCH,
                format!(
                    "expression is {} but the target is {}",
                    found.token(),
                    expected.token()
                ),
            ));
        }
    }
    let value = eval(expr, values, 0)?;
    if !value.is_finite() {
        return Err(invalid(format!("the expression evaluated to {value}")));
    }
    Ok(value)
}
pub(crate) fn eval(expr: &Expr, values: &ParamValues, depth: usize) -> Result<f64, ParamError> {
    if depth > PARAM_MAX_EXPR_DEPTH {
        return Err(ParamError::new(
            PARAM_BUDGET_EXCEEDED,
            format!("expression evaluation exceeded {PARAM_MAX_EXPR_DEPTH} levels"),
        ));
    }
    match expr {
        Expr::Num(value) => Ok(*value),
        Expr::Const(constant) => Ok(constant.value()),
        Expr::Ref(seq) => values
            .get(*seq)
            .map(|value| value.value)
            .ok_or_else(|| unknown_reference(*seq)),
        Expr::Op { op, lhs, rhs } => {
            let lhs = eval(lhs, values, depth + 1)?;
            let rhs = eval(rhs, values, depth + 1)?;
            let value = match op {
                BinaryOp::Add => lhs + rhs,
                BinaryOp::Sub => lhs - rhs,
                BinaryOp::Mul => lhs * rhs,
                BinaryOp::Div => {
                    if rhs == 0.0 {
                        return Err(invalid("the expression divides by zero"));
                    }
                    lhs / rhs
                }
            };
            finite(value)
        }
        Expr::Neg(inner) => finite(-eval(inner, values, depth + 1)?),
        Expr::Pow { base, exp } => {
            let base = eval(base, values, depth + 1)?;
            let exp = eval(exp, values, depth + 1)?;
            finite(base.powf(exp))
        }
        Expr::Unary { op, value } => {
            let value = eval(value, values, depth + 1)?;
            let result = match op {
                UnaryOp::Abs => value.abs(),
                UnaryOp::Sqrt => {
                    if value < 0.0 {
                        return Err(invalid(format!("sqrt of the negative value {value}")));
                    }
                    value.sqrt()
                }
                UnaryOp::Sin => value.sin(),
                UnaryOp::Cos => value.cos(),
                UnaryOp::Tan => value.tan(),
                UnaryOp::Floor => value.floor(),
                UnaryOp::Ceil => value.ceil(),
                UnaryOp::Round => value.round(),
            };
            finite(result)
        }
        Expr::If {
            cond, then_, else_, ..
        } => {
            let cond = eval(cond, values, depth + 1)?;
            // Only the taken branch is evaluated: an unused `1/0` must not turn
            // a valid conditional into a failure.
            if cond != 0.0 {
                eval(then_, values, depth + 1)
            } else {
                eval(else_, values, depth + 1)
            }
        }
    }
}
pub(crate) fn finite(value: f64) -> Result<f64, ParamError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(invalid(format!("the expression evaluated to {value}")))
    }
}
