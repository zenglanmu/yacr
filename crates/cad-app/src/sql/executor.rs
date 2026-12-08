//! Query execution: scan, joins, grouping, projection, ordering and scalar
//! evaluation. Split out of `engine.rs` for the code-size gate.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use cad_db::{DbEntity, DrawingDatabase};

use crate::SessionState;
use cad_domain::CadResult;

use super::ast::{BinaryOp, JoinKind, Query, StatementKind, TypeName, UnaryOp};
use super::binder::{
    self, AggregateKind, BoundExpr, BoundOrder, BoundOrderExpr, BoundQuery, ParameterRef,
};
use super::catalog;
use super::engine::{SqlResult, SqlStatus, SQL_MAX_RESULT_ROWS};
use super::tables::{self, Table};
use super::{SqlError, SqlParams, SqlValue};

pub(super) fn select_on(
    drawing: &DrawingDatabase,
    session: &SessionState,
    query: &Query,
    params: &SqlParams,
) -> CadResult<SqlResult> {
    let bound = binder::bind_query(query)?;
    binder::validate_parameters(&bound.parameters, params)?;
    if bound.projection.is_empty() {
        return Err(SqlError::Syntax.refusal("SELECT needs at least one output column"));
    }
    let aggregates = bound
        .projection
        .iter()
        .any(|item| item.expr.contains_aggregate())
        || bound
            .having
            .as_ref()
            .is_some_and(BoundExpr::contains_aggregate);
    let grouped = !bound.group_by.is_empty() || aggregates || bound.having.is_some();
    let offset = match &bound.offset {
        Some(expr) => non_negative_usize(&eval(expr, &[], None, params)?, "OFFSET")?,
        None => 0,
    };
    let limit = match &bound.limit {
        Some(expr) => Some(non_negative_usize(
            &eval(expr, &[], None, params)?,
            "LIMIT",
        )?),
        None => None,
    };
    // A plain full-table entity scan with `LIMIT` and no filter/sort/group/join
    // can stop after `offset + limit` rows. The answer still reports the whole
    // document's row count (an O(1) read), so this does not change the status
    // line's total.
    let id_order = entity_id_order(&bound);
    let ordered_limit = id_order.is_some()
        && limit.is_some()
        && !grouped
        && !bound.distinct
        && bound.joins.is_empty();
    let mask = needed_columns(&bound);
    let mut scanned_total = None;
    let mut windowed = false;
    let mut rows = if let Some(streamed) = stream_entity_filter(
        &bound,
        drawing,
        params,
        mask.as_deref(),
        id_order,
        offset,
        limit,
    )? {
        if limit.is_none() {
            scanned_total = Some(streamed.matched);
        }
        windowed = true;
        streamed.rows
    } else {
        match entity_scan_cap(&bound, grouped, offset, limit, ordered_limit) {
            Some(cap) => {
                tables::entity_scan_rows(drawing, cap, mask.as_deref(), id_order == Some(true))
            }
            None => rows_for(&bound, drawing, session, params, mask.as_deref())?,
        }
    };
    if !windowed {
        if let Some(filter) = &bound.filter {
            rows = rows
                .into_iter()
                .filter_map(|row| match eval(filter, &row, None, params) {
                    Ok(value) if value.is_truthy() => Some(Ok(row)),
                    Ok(_) => None,
                    Err(error) => Some(Err(error)),
                })
                .collect::<CadResult<Vec<_>>>()?;
        }
    }
    let mut output = Vec::new();
    if grouped {
        let mut groups = group_rows(&rows, &bound.group_by, params)?;
        if groups.is_empty() && bound.group_by.is_empty() && aggregates {
            groups.push(Vec::new());
        }
        for group in groups {
            if let Some(having) = &bound.having {
                let representative = group.first().cloned().unwrap_or_default();
                if !eval(having, &representative, Some(&group), params)?.is_truthy() {
                    continue;
                }
            }
            let representative = group.first().cloned().unwrap_or_default();
            let values = bound
                .projection
                .iter()
                .map(|item| eval(&item.expr, &representative, Some(&group), params))
                .collect::<CadResult<Vec<_>>>()?;
            output.push(OutputRow {
                values,
                row: representative,
                group,
            });
        }
    } else {
        for row in rows {
            let values = bound
                .projection
                .iter()
                .map(|item| eval(&item.expr, &row, None, params))
                .collect::<CadResult<Vec<_>>>()?;
            output.push(OutputRow {
                values,
                row: row.clone(),
                group: vec![row],
            });
        }
    }
    if bound.distinct {
        let mut unique: Vec<OutputRow> = Vec::new();
        for row in output {
            if !unique
                .iter()
                .any(|existing| values_equal(&existing.values, &row.values))
            {
                unique.push(row);
            }
        }
        output = unique;
    }
    if !bound.order_by.is_empty() && !ordered_limit {
        output.sort_by(|left, right| compare_output(left, right, &bound.order_by, params));
    }
    let full_total = output.len();
    let rows: Vec<Vec<SqlValue>> = if windowed {
        output.into_iter().map(|row| row.values).collect()
    } else {
        output
            .into_iter()
            .skip(offset)
            .take(limit.unwrap_or(usize::MAX))
            .map(|row| row.values)
            .collect()
    };
    // A limited statement reports the rows it actually returned (SQLite-style);
    // an unlimited one still reports the full result count.
    let total = if limit.is_some() {
        rows.len()
    } else {
        scanned_total.unwrap_or(full_total)
    };
    if rows.len() > SQL_MAX_RESULT_ROWS {
        return Err(SqlError::OutputTooLarge.refusal(format!(
            "SELECT would return {} rows; add LIMIT (maximum {SQL_MAX_RESULT_ROWS})",
            rows.len()
        )));
    }
    let columns = bound
        .projection
        .iter()
        .map(|item| item.name.clone())
        .collect();
    Ok(SqlResult {
        sql: String::new(),
        status: SqlStatus::Read,
        columns,
        rows,
        rows_affected: 0,
        affected_ids: Vec::new(),
        revision: Some(drawing.revision().0),
        message: format!("{total} row(s)"),
    })
}

struct OutputRow {
    values: Vec<SqlValue>,
    row: Vec<SqlValue>,
    group: Vec<Vec<SqlValue>>,
}

fn rows_for(
    bound: &BoundQuery,
    drawing: &DrawingDatabase,
    session: &SessionState,
    params: &SqlParams,
    mask: Option<&[bool]>,
) -> CadResult<Vec<Vec<SqlValue>>> {
    let mut rows = match bound.sources.first() {
        Some(first) => scan_masked(drawing, session, first.schema, mask)?,
        None => vec![Vec::new()],
    };
    for join in &bound.joins {
        let right = scan(drawing, session, join.source.schema)?;
        let mut joined = Vec::new();
        for left in &rows {
            let mut matched = false;
            for candidate in &right {
                let mut combined = left.clone();
                combined.extend(candidate.iter().cloned());
                let keep = match &join.on {
                    Some(on) => eval(on, &combined, None, params)?.is_truthy(),
                    None => true,
                };
                if keep {
                    matched = true;
                    joined.push(combined);
                }
            }
            if !matched && join.kind == JoinKind::Left {
                let mut combined = left.clone();
                combined.extend(std::iter::repeat_n(SqlValue::Null, join.source.width));
                joined.push(combined);
            }
        }
        rows = joined;
    }
    Ok(rows)
}

pub(super) fn scan(
    drawing: &DrawingDatabase,
    session: &SessionState,
    schema: &'static catalog::TableSchema,
) -> CadResult<Vec<Vec<SqlValue>>> {
    scan_masked(drawing, session, schema, None)
}

/// Scan one source, projecting only the columns `mask` selects.
///
/// The `entities` table has its own position-aligned projection; every other
/// table keeps the name-keyed projection (those tables are small).
fn scan_masked(
    drawing: &DrawingDatabase,
    session: &SessionState,
    schema: &'static catalog::TableSchema,
    mask: Option<&[bool]>,
) -> CadResult<Vec<Vec<SqlValue>>> {
    if schema.name == "entities" {
        return Ok(tables::entity_scan_rows(drawing, usize::MAX, mask, false));
    }
    let table = Table::from_schema(schema)?;
    let rows = tables::rows(drawing, session, table)?;
    Ok(project_rows(schema, rows))
}

/// The source columns a single-source query actually reads.
///
/// `None` means "project every column": a join reads across sources, where
/// the mask would have to be tracked per source.
fn needed_columns(bound: &BoundQuery) -> Option<Vec<bool>> {
    if !bound.joins.is_empty() {
        return None;
    }
    let [source] = bound.sources.as_slice() else {
        return None;
    };
    let mut mask = vec![false; source.width];
    for item in &bound.projection {
        mark_columns(&item.expr, &mut mask);
    }
    if let Some(filter) = &bound.filter {
        mark_columns(filter, &mut mask);
    }
    for expr in &bound.group_by {
        mark_columns(expr, &mut mask);
    }
    if let Some(having) = &bound.having {
        mark_columns(having, &mut mask);
    }
    for order in &bound.order_by {
        if let BoundOrderExpr::Expr(expr) = &order.expr {
            mark_columns(expr, &mut mask);
        }
    }
    Some(mask)
}

fn mark_columns(expr: &BoundExpr, mask: &mut [bool]) {
    let mut columns = Vec::new();
    expr.columns(&mut columns);
    for column in columns {
        if let Some(slot) = mask.get_mut(column) {
            *slot = true;
        }
    }
}

/// Project name-keyed rows into the source schema's column order.
fn project_rows(
    schema: &'static catalog::TableSchema,
    rows: Vec<tables::Row>,
) -> Vec<Vec<SqlValue>> {
    rows.into_iter()
        .map(|row| {
            schema
                .columns
                .iter()
                .map(|column| row.get(column.name).cloned().unwrap_or(SqlValue::Null))
                .collect()
        })
        .collect()
}

/// `ORDER BY id [ASC|DESC]` as the only ordering term of an `entities` scan.
///
/// The database iterates entities in id order, so this order is free in both
/// directions. Returns the descending flag.
fn entity_id_order(bound: &BoundQuery) -> Option<bool> {
    if !bound.joins.is_empty() {
        return None;
    }
    let [source] = bound.sources.as_slice() else {
        return None;
    };
    if source.schema.name != "entities" {
        return None;
    }
    let [term] = bound.order_by.as_slice() else {
        return None;
    };
    let index = match &term.expr {
        BoundOrderExpr::Expr(BoundExpr::Column { index, .. }) => *index,
        BoundOrderExpr::Expr(_) => return None,
        BoundOrderExpr::Output(output) => match &bound.projection.get(*output)?.expr {
            BoundExpr::Column { index, .. } => *index,
            _ => return None,
        },
    };
    (index == 0).then_some(term.descending)
}

/// The row cap a plain `SELECT ... FROM entities LIMIT n` scan may stop at.
///
/// `LIMIT` is a cap on the rows the query must produce, so a single-source
/// scan with no filter, join, grouping, `DISTINCT` or `ORDER BY` can stop after
/// `OFFSET + LIMIT` projected rows. Any of those clauses may still need every
/// source row, so they return `None` and the executor scans normally.
fn entity_scan_cap(
    bound: &BoundQuery,
    grouped: bool,
    offset: usize,
    limit: Option<usize>,
    id_ordered: bool,
) -> Option<usize> {
    let limit = limit?;
    if grouped
        || bound.distinct
        || (!bound.order_by.is_empty() && !id_ordered)
        || !bound.joins.is_empty()
        || bound.filter.is_some()
    {
        return None;
    }
    let [source] = bound.sources.as_slice() else {
        return None;
    };
    if source.schema.name != "entities" {
        return None;
    }
    offset.checked_add(limit)
}

struct StreamedRows {
    rows: Vec<Vec<SqlValue>>,
    matched: usize,
}

/// Evaluate `WHERE` per entity and materialise only the rows in the
/// `LIMIT/OFFSET` window.
///
/// The filter reads a row projected from just the columns it references; the
/// output row is built only for a hit inside the window. With a `LIMIT` the
/// scan stops as soon as the window is full (SQLite-style); without one it
/// visits every entity so the result count is exact.
fn stream_entity_filter(
    bound: &BoundQuery,
    drawing: &DrawingDatabase,
    params: &SqlParams,
    mask: Option<&[bool]>,
    id_order: Option<bool>,
    offset: usize,
    limit: Option<usize>,
) -> CadResult<Option<StreamedRows>> {
    let Some(filter) = bound.filter.as_ref() else {
        return Ok(None);
    };
    if bound.distinct
        || (!bound.order_by.is_empty() && id_order.is_none())
        || !bound.group_by.is_empty()
        || bound.having.is_some()
        || !bound.joins.is_empty()
        || bound
            .projection
            .iter()
            .any(|item| item.expr.contains_aggregate())
    {
        return Ok(None);
    }
    let [source] = bound.sources.as_slice() else {
        return Ok(None);
    };
    if source.schema.name != "entities" {
        return Ok(None);
    }
    let Some(mask) = mask else {
        return Ok(None);
    };
    if limit == Some(0) {
        return Ok(Some(StreamedRows {
            rows: Vec::new(),
            matched: 0,
        }));
    }

    let mut filter_mask = vec![false; source.width];
    mark_columns(filter, &mut filter_mask);
    let mut matched = 0usize;
    let mut emitted = 0usize;
    let mut rows = Vec::new();
    let entities: Box<dyn Iterator<Item = &DbEntity>> = if id_order == Some(true) {
        Box::new(drawing.entities_rev())
    } else {
        Box::new(drawing.entities())
    };
    for entity in entities {
        let filter_row = tables::entity_projection(drawing, entity, Some(&filter_mask));
        if !eval(filter, &filter_row, None, params)?.is_truthy() {
            continue;
        }
        matched += 1;
        if matched > offset && limit.is_none_or(|limit| emitted < limit) {
            rows.push(tables::entity_projection(drawing, entity, Some(mask)));
            emitted += 1;
            if limit == Some(emitted) {
                break;
            }
        }
    }
    Ok(Some(StreamedRows { rows, matched }))
}

fn group_rows(
    rows: &[Vec<SqlValue>],
    group_by: &[BoundExpr],
    params: &SqlParams,
) -> CadResult<Vec<Vec<Vec<SqlValue>>>> {
    let mut groups: Vec<(Vec<SqlValue>, Vec<Vec<SqlValue>>)> = Vec::new();
    for row in rows {
        let key = group_by
            .iter()
            .map(|expr| eval(expr, row, None, params))
            .collect::<CadResult<Vec<_>>>()?;
        match groups
            .iter_mut()
            .find(|(existing, _)| values_equal(existing, &key))
        {
            Some((_, group)) => group.push(row.clone()),
            None => groups.push((key, vec![row.clone()])),
        }
    }
    Ok(groups.into_iter().map(|(_, group)| group).collect())
}

fn compare_output(
    left: &OutputRow,
    right: &OutputRow,
    order: &[binder::BoundOrder],
    params: &SqlParams,
) -> Ordering {
    for term in order {
        let left_value = match &term.expr {
            BoundOrderExpr::Output(index) => left.values.get(*index).cloned(),
            BoundOrderExpr::Expr(expr) => eval(expr, &left.row, Some(&left.group), params).ok(),
        };
        let right_value = match &term.expr {
            BoundOrderExpr::Output(index) => right.values.get(*index).cloned(),
            BoundOrderExpr::Expr(expr) => eval(expr, &right.row, Some(&right.group), params).ok(),
        };
        let ordering = compare_values(
            left_value.as_ref().unwrap_or(&SqlValue::Null),
            right_value.as_ref().unwrap_or(&SqlValue::Null),
        );
        let ordering = if term.descending {
            ordering.reverse()
        } else {
            ordering
        };
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    Ordering::Equal
}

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
