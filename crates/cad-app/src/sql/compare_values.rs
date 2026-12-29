
fn compare_values(left: &SqlValue, right: &SqlValue) -> Ordering {
    match (left.is_null(), right.is_null()) {
        (true, true) => Ordering::Equal,
        // SQLite's default: NULLs first ascending.
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => left.compare(right).unwrap_or(Ordering::Equal),
    }
}

pub(super) fn eval(
    expr: &BoundExpr,
    row: &[SqlValue],
    group: Option<&[Vec<SqlValue>]>,
    params: &SqlParams,
) -> CadResult<SqlValue> {
    match expr {
        BoundExpr::Literal(value) => Ok(value.clone()),
        BoundExpr::Column { index, .. } => Ok(row.get(*index).cloned().unwrap_or(SqlValue::Null)),
        BoundExpr::Parameter(parameter) => binder::parameter_value(params, parameter)
            .ok_or_else(|| SqlError::ParameterMissing.refusal(binder::parameter_name(parameter))),
        BoundExpr::Unary { op, operand } => {
            let value = eval(operand, row, group, params)?;
            match op {
                UnaryOp::Not => Ok(SqlValue::Bool(!value.is_truthy())),
                UnaryOp::Negate => {
                    match value {
                        SqlValue::Integer(value) => Ok(SqlValue::Integer(-value)),
                        SqlValue::Real(value) => Ok(SqlValue::Real(-value)),
                        other => Err(SqlError::BadValue
                            .refusal(format!("cannot negate {}", other.type_name()))),
                    }
                }
                UnaryOp::Positive => Ok(value),
            }
        }
        BoundExpr::Binary { op, left, right } => {
            if matches!(op, BinaryOp::And) {
                let left = eval(left, row, group, params)?;
                if !left.is_truthy() {
                    return Ok(SqlValue::Bool(false));
                }
                return Ok(SqlValue::Bool(eval(right, row, group, params)?.is_truthy()));
            }
            if matches!(op, BinaryOp::Or) {
                let left = eval(left, row, group, params)?;
                if left.is_truthy() {
                    return Ok(SqlValue::Bool(true));
                }
                return Ok(SqlValue::Bool(eval(right, row, group, params)?.is_truthy()));
            }
            let left = eval(left, row, group, params)?;
            let right = eval(right, row, group, params)?;
            binary(*op, &left, &right)
        }
        BoundExpr::IsNull { operand, negated } => {
            let is_null = eval(operand, row, group, params)?.is_null();
            Ok(SqlValue::Bool(if *negated { !is_null } else { is_null }))
        }
        BoundExpr::InList {
            operand,
            values,
            negated,
        } => {
            let value = eval(operand, row, group, params)?;
            let mut found = false;
            for candidate in values {
                if value.sql_eq(&eval(candidate, row, group, params)?) {
                    found = true;
                    break;
                }
            }
            Ok(SqlValue::Bool(if *negated { !found } else { found }))
        }
        BoundExpr::Between {
            operand,
            low,
            high,
            negated,
        } => {
            let value = eval(operand, row, group, params)?;
            let low = eval(low, row, group, params)?;
            let high = eval(high, row, group, params)?;
            let inside = value
                .compare(&low)
                .zip(value.compare(&high))
                .map(|(low, high)| low != Ordering::Less && high != Ordering::Greater)
                .unwrap_or(false);
            Ok(SqlValue::Bool(if *negated { !inside } else { inside }))
        }
        BoundExpr::Like {
            operand,
            pattern,
            negated,
        } => {
            let value = eval(operand, row, group, params)?
                .as_text()
                .unwrap_or_default();
            let pattern = eval(pattern, row, group, params)?
                .as_text()
                .unwrap_or_default();
            let matches = like(&value, &pattern);
            Ok(SqlValue::Bool(if *negated { !matches } else { matches }))
        }
        BoundExpr::Function { name, args } => {
            let args = args
                .iter()
                .map(|arg| eval(arg, row, group, params))
                .collect::<CadResult<Vec<_>>>()?;
            scalar_function(name, &args)
        }
        BoundExpr::Aggregate {
            kind,
            arg,
            distinct,
        } => {
            let group = group.ok_or_else(|| {
                SqlError::Invariant.refusal("aggregate evaluated outside a group")
            })?;
            aggregate(*kind, arg.as_deref(), *distinct, group, params)
        }
        BoundExpr::Cast { operand, ty } => {
            let value = eval(operand, row, group, params)?;
            cast(value, *ty)
        }
        BoundExpr::Case {
            operand,
            branches,
            otherwise,
        } => {
            let operand = match operand {
                Some(operand) => Some(eval(operand, row, group, params)?),
                None => None,
            };
            for (condition, value) in branches {
                let matched = match &operand {
                    Some(operand) => operand.sql_eq(&eval(condition, row, group, params)?),
                    None => eval(condition, row, group, params)?.is_truthy(),
                };
                if matched {
                    return eval(value, row, group, params);
                }
            }
            match otherwise {
                Some(value) => eval(value, row, group, params),
                None => Ok(SqlValue::Null),
            }
        }
    }
}

fn binary(op: BinaryOp, left: &SqlValue, right: &SqlValue) -> CadResult<SqlValue> {
    match op {
        BinaryOp::Equal => Ok(SqlValue::Bool(left.sql_eq(right))),
        BinaryOp::NotEqual => Ok(SqlValue::Bool(!left.sql_eq(right))),
        BinaryOp::Less => Ok(SqlValue::Bool(left.compare(right) == Some(Ordering::Less))),
        BinaryOp::LessOrEqual => Ok(SqlValue::Bool(matches!(
            left.compare(right),
            Some(Ordering::Less | Ordering::Equal)
        ))),
        BinaryOp::Greater => Ok(SqlValue::Bool(
            left.compare(right) == Some(Ordering::Greater),
        )),
        BinaryOp::GreaterOrEqual => Ok(SqlValue::Bool(matches!(
            left.compare(right),
            Some(Ordering::Greater | Ordering::Equal)
        ))),
        BinaryOp::And | BinaryOp::Or => Ok(SqlValue::Bool(false)),
        BinaryOp::Concat => Ok(SqlValue::Text(format!(
            "{}{}",
            left.as_text().unwrap_or_default(),
            right.as_text().unwrap_or_default()
        ))),
        BinaryOp::Add
        | BinaryOp::Subtract
        | BinaryOp::Multiply
        | BinaryOp::Divide
        | BinaryOp::Modulo => {
            let left_number = left
                .as_number()
                .ok_or_else(|| SqlError::BadValue.refusal("arithmetic needs numbers"))?;
            let right_number = right
                .as_number()
                .ok_or_else(|| SqlError::BadValue.refusal("arithmetic needs numbers"))?;
            let integer =
                matches!(left, SqlValue::Integer(_)) && matches!(right, SqlValue::Integer(_));
            let value = match op {
                BinaryOp::Add => left_number + right_number,
                BinaryOp::Subtract => left_number - right_number,
                BinaryOp::Multiply => left_number * right_number,
                BinaryOp::Divide => {
                    if right_number == 0.0 {
                        return Err(SqlError::BadValue.refusal("division by zero"));
                    }
                    left_number / right_number
                }
                BinaryOp::Modulo => {
                    if right_number == 0.0 {
                        return Err(SqlError::BadValue.refusal("division by zero"));
                    }
                    left_number % right_number
                }
                _ => unreachable!(),
            };
            if !value.is_finite() {
                return Err(SqlError::BadValue.refusal("non-finite arithmetic result"));
            }
            if integer && !matches!(op, BinaryOp::Divide) {
                Ok(SqlValue::Integer(value as i64))
            } else {
                Ok(SqlValue::Real(value))
            }
        }
    }
}

fn cast(value: SqlValue, ty: TypeName) -> CadResult<SqlValue> {
    match ty {
        TypeName::Integer => cast_number(&value)
            .map(|value| SqlValue::Integer(value as i64))
            .ok_or_else(|| SqlError::BadValue.refusal("CAST to INTEGER failed")),
        TypeName::Real => cast_number(&value)
            .map(SqlValue::Real)
            .ok_or_else(|| SqlError::BadValue.refusal("CAST to REAL failed")),
        TypeName::Text => Ok(SqlValue::Text(value.display())),
        TypeName::Boolean => value
            .as_bool()
            .map(SqlValue::Bool)
            .ok_or_else(|| SqlError::BadValue.refusal("CAST to BOOLEAN failed")),
        TypeName::Geometry | TypeName::Json => Ok(SqlValue::Text(value.display())),
    }
}

fn cast_number(value: &SqlValue) -> Option<f64> {
    value.as_number().or_else(|| match value {
        SqlValue::Text(text) => text.trim().parse::<f64>().ok(),
        _ => None,
    })
}

fn scalar_function(name: &str, args: &[SqlValue]) -> CadResult<SqlValue> {
    match name {
        "abs" => match &args[0] {
            SqlValue::Integer(value) => Ok(SqlValue::Integer(value.abs())),
            SqlValue::Real(value) => Ok(SqlValue::Real(value.abs())),
            _ => Err(SqlError::BadValue.refusal("abs() needs a number")),
        },
        "length" => Ok(SqlValue::Integer(
            args[0].as_text().unwrap_or_default().chars().count() as i64,
        )),
        "lower" => Ok(SqlValue::Text(
            args[0].as_text().unwrap_or_default().to_lowercase(),
        )),
        "upper" => Ok(SqlValue::Text(
            args[0].as_text().unwrap_or_default().to_uppercase(),
        )),
        "trim" => Ok(SqlValue::Text(
            args[0].as_text().unwrap_or_default().trim().to_string(),
        )),
        "coalesce" => Ok(args
            .iter()
            .find(|value| !value.is_null())
            .cloned()
            .unwrap_or(SqlValue::Null)),
        "round" => {
            let value = args[0]
                .as_number()
                .ok_or_else(|| SqlError::BadValue.refusal("round() needs a number"))?;
            let digits = args.get(1).and_then(SqlValue::as_integer).unwrap_or(0);
            let factor = 10f64.powi(digits.clamp(-15, 15) as i32);
            Ok(SqlValue::Real((value * factor).round() / factor))
        }
        "substr" => {
            let text = args[0].as_text().unwrap_or_default();
            let start = args[1]
                .as_integer()
                .ok_or_else(|| SqlError::BadValue.refusal("substr() start must be an integer"))?;
            let chars: Vec<char> = text.chars().collect();
            let start = start.max(1) as usize - 1;
            let length = args
                .get(2)
                .and_then(SqlValue::as_integer)
                .map(|value| value.max(0) as usize)
                .unwrap_or(chars.len());
            Ok(SqlValue::Text(
                chars.into_iter().skip(start).take(length).collect(),
            ))
        }
        "printf" => {
            let format = args[0].as_text().unwrap_or_default();
            Ok(SqlValue::Text(format))
        }
        "cad_distance" => {
            let numbers = args
                .iter()
                .map(SqlValue::as_number)
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| SqlError::BadValue.refusal("cad_distance() needs six numbers"))?;
            let dx = numbers[3] - numbers[0];
            let dy = numbers[4] - numbers[1];
            let dz = numbers[5] - numbers[2];
            Ok(SqlValue::Real((dx * dx + dy * dy + dz * dz).sqrt()))
        }
        _ => Err(SqlError::UnknownFunction.refusal(name)),
    }
}

fn aggregate(
    kind: AggregateKind,
    arg: Option<&BoundExpr>,
    distinct: bool,
    group: &[Vec<SqlValue>],
    params: &SqlParams,
) -> CadResult<SqlValue> {
    if kind == AggregateKind::CountStar {
        return Ok(SqlValue::Integer(group.len() as i64));
    }
    let mut values = Vec::new();
    if let Some(arg) = arg {
        for row in group {
            let value = eval(arg, row, None, params)?;
            if !value.is_null() {
                values.push(value);
            }
        }
    }
    if distinct {
        let mut unique = Vec::new();
        for value in values {
            if !unique.contains(&value) {
                unique.push(value);
            }
        }
        values = unique;
    }
    match kind {
        AggregateKind::CountStar => unreachable!(),
        AggregateKind::Count => Ok(SqlValue::Integer(values.len() as i64)),
        AggregateKind::Sum => {
            let numbers: Vec<f64> = values.iter().filter_map(SqlValue::as_number).collect();
            if numbers.is_empty() {
                Ok(SqlValue::Null)
            } else {
                Ok(SqlValue::Real(numbers.iter().sum()))
            }
        }
        AggregateKind::Avg => {
            let numbers: Vec<f64> = values.iter().filter_map(SqlValue::as_number).collect();
            if numbers.is_empty() {
                Ok(SqlValue::Null)
            } else {
                Ok(SqlValue::Real(
                    numbers.iter().sum::<f64>() / numbers.len() as f64,
                ))
            }
        }
        AggregateKind::Min => Ok(values
            .into_iter()
            .min_by(compare_values)
            .unwrap_or(SqlValue::Null)),
        AggregateKind::Max => Ok(values
            .into_iter()
            .max_by(compare_values)
            .unwrap_or(SqlValue::Null)),
    }
}

fn values_equal(left: &[SqlValue], right: &[SqlValue]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .all(|(left, right)| left.sql_eq(right))
}

fn non_negative_usize(value: &SqlValue, field: &str) -> CadResult<usize> {
    let value = value
        .as_integer()
        .filter(|value| *value >= 0)
        .ok_or_else(|| {
            SqlError::BadValue.refusal(format!("{field} must be a non-negative integer"))
        })?;
    usize::try_from(value).map_err(|_| SqlError::BadValue.refusal(format!("{field} is too large")))
}

fn like(value: &str, pattern: &str) -> bool {
    let value: Vec<char> = value.to_lowercase().chars().collect();
    let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
    let (mut value_index, mut pattern_index) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    while value_index < value.len() {
        if pattern_index < pattern.len()
            && (pattern[pattern_index] == '_' || pattern[pattern_index] == value[value_index])
        {
            value_index += 1;
            pattern_index += 1;
        } else if pattern_index < pattern.len() && pattern[pattern_index] == '%' {
            star = Some((pattern_index, value_index));
            pattern_index += 1;
        } else if let Some((pattern_at, value_at)) = star {
            pattern_index = pattern_at + 1;
            value_index = value_at + 1;
            star = Some((pattern_at, value_at + 1));
        } else {
            return false;
        }
    }
    while pattern_index < pattern.len() && pattern[pattern_index] == '%' {
        pattern_index += 1;
    }
    pattern_index == pattern.len()
}
