//! Name resolution, type assignment and parameter numbering (ADR 0117).
//!
//! The binder turns the schema-free AST into a plan-shaped [`BoundQuery`] whose
//! column references are global indices into the concatenated source row. It is
//! the only place that knows the catalog, so the parser and executor stay free
//! of table names.

use std::collections::{BTreeMap, BTreeSet};

use cad_domain::CadResult;

use super::ast::*;
pub(crate) use super::bound::*;
use super::catalog::{self, SqlType, TableSchema};
use super::{SqlError, SqlParams, SqlValue};

#[derive(Debug, Clone, PartialEq)]
struct Binder {
    sources: Vec<BoundSource>,
    next_positional: u32,
    parameters: Vec<ParameterRef>,
    aliases: BTreeMap<String, BoundExpr>,
}

impl Binder {
    fn new() -> Binder {
        Binder {
            sources: Vec::new(),
            next_positional: 1,
            parameters: Vec::new(),
            aliases: BTreeMap::new(),
        }
    }

    fn source(&mut self, table: &TableRef) -> CadResult<BoundSource> {
        let schema = resolve_table(&table.name)?;
        let alias = if let Some(alias) = &table.alias {
            alias.lower()
        } else {
            schema.name.to_string()
        };
        let offset = self.sources.iter().map(|source| source.width).sum();
        let source = BoundSource {
            schema,
            alias,
            offset,
            width: schema.columns.len(),
        };
        Ok(source)
    }

    fn push_source(&mut self, source: BoundSource) {
        self.sources.push(source);
    }

    fn parameter(&mut self, parameter: &Parameter) -> ParameterRef {
        match parameter {
            Parameter::Positional { index, .. } => {
                let index = index.unwrap_or_else(|| {
                    let index = self.next_positional;
                    self.next_positional = self.next_positional.saturating_add(1);
                    index
                });
                self.next_positional = self.next_positional.max(index.saturating_add(1));
                ParameterRef::Positional(index)
            }
            Parameter::Named { name, .. } => ParameterRef::Named(name.clone()),
        }
    }

    fn resolve_column(&self, column: &ColumnRef) -> CadResult<(usize, SqlType)> {
        let name = column.name.lower();
        let mut matches = Vec::new();
        for source in &self.sources {
            if let Some(qualifier) = &column.qualifier {
                let wanted = qualifier.lower();
                if !(source.alias == wanted || source.schema.name.eq_ignore_ascii_case(&wanted)) {
                    continue;
                }
            }
            if let Some(index) = source.schema.column_index(&name) {
                let global = source.offset + index;
                if !matches.contains(&global) {
                    matches.push(global);
                }
            }
        }
        match matches.as_slice() {
            [] => Err(SqlError::UnknownColumn
                .refusal(format!("no source column named '{}'", column.name.name))),
            [index] => {
                let source = self
                    .sources
                    .iter()
                    .find(|source| *index >= source.offset && *index < source.offset + source.width)
                    .ok_or_else(|| SqlError::Invariant.refusal("column index outside sources"))?;
                let column = &source.schema.columns[*index - source.offset];
                Ok((*index, column.ty))
            }
            _ => Err(SqlError::AmbiguousColumn.refusal(format!(
                "column '{}' is ambiguous; qualify it with a table or alias",
                column.name.name
            ))),
        }
    }

    fn expr(&mut self, expr: &Expr) -> CadResult<BoundExpr> {
        match &expr.kind {
            ExprKind::Literal(literal) => Ok(BoundExpr::Literal(literal_value(literal))),
            ExprKind::Column(column) => {
                if column.qualifier.is_none() {
                    if let Some(alias) = self.aliases.get(&column.name.lower()) {
                        return Ok(alias.clone());
                    }
                }
                let (index, ty) = self.resolve_column(column)?;
                Ok(BoundExpr::Column { index, ty })
            }
            ExprKind::Parameter(parameter) => {
                let parameter = self.parameter(parameter);
                self.parameters.push(parameter.clone());
                Ok(BoundExpr::Parameter(parameter))
            }
            ExprKind::Unary { op, operand } => Ok(BoundExpr::Unary {
                op: *op,
                operand: Box::new(self.expr(operand)?),
            }),
            ExprKind::Binary { op, left, right } => Ok(BoundExpr::Binary {
                op: *op,
                left: Box::new(self.expr(left)?),
                right: Box::new(self.expr(right)?),
            }),
            ExprKind::IsNull { operand, negated } => Ok(BoundExpr::IsNull {
                operand: Box::new(self.expr(operand)?),
                negated: *negated,
            }),
            ExprKind::InList {
                operand,
                values,
                negated,
            } => Ok(BoundExpr::InList {
                operand: Box::new(self.expr(operand)?),
                values: values
                    .iter()
                    .map(|value| self.expr(value))
                    .collect::<CadResult<_>>()?,
                negated: *negated,
            }),
            ExprKind::Between {
                operand,
                low,
                high,
                negated,
            } => Ok(BoundExpr::Between {
                operand: Box::new(self.expr(operand)?),
                low: Box::new(self.expr(low)?),
                high: Box::new(self.expr(high)?),
                negated: *negated,
            }),
            ExprKind::Like {
                operand,
                pattern,
                negated,
            } => Ok(BoundExpr::Like {
                operand: Box::new(self.expr(operand)?),
                pattern: Box::new(self.expr(pattern)?),
                negated: *negated,
            }),
            ExprKind::Function {
                name,
                args,
                distinct,
            } => self.function(name, args, *distinct),
            ExprKind::Cast { operand, ty } => Ok(BoundExpr::Cast {
                operand: Box::new(self.expr(operand)?),
                ty: *ty,
            }),
            ExprKind::Case {
                operand,
                branches,
                otherwise,
            } => Ok(BoundExpr::Case {
                operand: match operand {
                    Some(operand) => Some(Box::new(self.expr(operand)?)),
                    None => None,
                },
                branches: branches
                    .iter()
                    .map(|(condition, value)| Ok((self.expr(condition)?, self.expr(value)?)))
                    .collect::<CadResult<_>>()?,
                otherwise: match otherwise {
                    Some(value) => Some(Box::new(self.expr(value)?)),
                    None => None,
                },
            }),
            ExprKind::Wildcard => {
                Err(SqlError::Syntax.refusal("'*' is only valid in SELECT or COUNT(*)"))
            }
            ExprKind::Subquery(_) => {
                Err(SqlError::Unsupported.refusal("subqueries are not implemented"))
            }
        }
    }

    fn function(&mut self, name: &Ident, args: &[Expr], distinct: bool) -> CadResult<BoundExpr> {
        let lower = name.lower();
        if let Some(kind) = aggregate_kind(&lower) {
            if args.len() > 1 {
                return Err(SqlError::Syntax.refusal(format!("{lower}() takes one argument")));
            }
            let arg = match args.first() {
                Some(Expr {
                    kind: ExprKind::Wildcard,
                    ..
                }) => {
                    if kind != AggregateKind::Count {
                        return Err(SqlError::Syntax.refusal("COUNT(*) is the only wildcard"));
                    }
                    None
                }
                Some(expr) => Some(Box::new(self.expr(expr)?)),
                None => {
                    if kind != AggregateKind::Count {
                        return Err(
                            SqlError::Syntax.refusal(format!("{lower}() takes one argument"))
                        );
                    }
                    None
                }
            };
            return Ok(BoundExpr::Aggregate {
                kind: if kind == AggregateKind::Count && arg.is_none() {
                    AggregateKind::CountStar
                } else {
                    kind
                },
                arg,
                distinct,
            });
        }
        if !is_scalar_function(&lower) {
            return Err(SqlError::UnknownFunction.refusal(name.name.clone()));
        }
        let args = args
            .iter()
            .map(|arg| self.expr(arg))
            .collect::<CadResult<Vec<_>>>()?;
        validate_scalar_arity(&lower, args.len(), name)?;
        Ok(BoundExpr::Function { name: lower, args })
    }
}

fn aggregate_kind(name: &str) -> Option<AggregateKind> {
    match name {
        "count" => Some(AggregateKind::Count),
        "sum" => Some(AggregateKind::Sum),
        "avg" => Some(AggregateKind::Avg),
        "min" => Some(AggregateKind::Min),
        "max" => Some(AggregateKind::Max),
        _ => None,
    }
}

fn is_scalar_function(name: &str) -> bool {
    matches!(
        name,
        "abs"
            | "length"
            | "lower"
            | "upper"
            | "trim"
            | "coalesce"
            | "round"
            | "substr"
            | "printf"
            | "cad_distance"
    )
}

fn validate_scalar_arity(name: &str, count: usize, ident: &Ident) -> CadResult<()> {
    let (min, max) = match name {
        "abs" | "length" | "lower" | "upper" | "trim" => (1, 1),
        "round" => (1, 2),
        "coalesce" => (1, usize::MAX),
        "substr" => (2, 3),
        "printf" => (1, usize::MAX),
        "cad_distance" => (6, 6),
        _ => (0, usize::MAX),
    };
    if count < min || count > max {
        return Err(SqlError::Syntax.refusal(format!(
            "{}() was called with {count} argument(s)",
            ident.name
        )));
    }
    Ok(())
}

fn resolve_table(table: &Ident) -> CadResult<&'static TableSchema> {
    if table.quoted {
        return catalog::TABLES
            .iter()
            .copied()
            .find(|schema| schema.name == table.name)
            .ok_or_else(|| SqlError::UnknownTable.refusal(table.name.clone()));
    }
    catalog::table(&table.name).ok_or_else(|| SqlError::UnknownTable.refusal(table.name.clone()))
}

fn literal_value(literal: &Literal) -> SqlValue {
    match literal {
        Literal::Null => SqlValue::Null,
        Literal::Integer(value) => SqlValue::Integer(*value),
        Literal::Real(value) => SqlValue::Real(*value),
        Literal::Text(value) => SqlValue::Text(value.clone()),
        Literal::Boolean(value) => SqlValue::Bool(*value),
        Literal::Blob(value) => SqlValue::Text(String::from_utf8_lossy(value).into_owned()),
    }
}

/// Bind one `SELECT`.
pub fn bind_query(query: &Query) -> CadResult<BoundQuery> {
    let mut binder = Binder::new();
    if let Some(from) = &query.from {
        let first = binder.source(from)?;
        binder.push_source(first);
    }
    let mut joins = Vec::new();
    for join in &query.joins {
        let mut source = binder.source(&join.table)?;
        source.offset = binder.sources.iter().map(|source| source.width).sum();
        binder.push_source(source.clone());
        let on = match &join.condition {
            Some(condition) => {
                let bound = binder.expr(condition)?;
                if bound.contains_aggregate() {
                    return Err(SqlError::Syntax.refusal("aggregates are not allowed in JOIN ON"));
                }
                Some(bound)
            }
            None => None,
        };
        joins.push(BoundJoin {
            kind: join.kind,
            source,
            on,
        });
    }
    let mut projection = Vec::new();
    for item in &query.projection {
        match &item.kind {
            SelectItemKind::Wildcard(qualifier) => {
                let mut matched = false;
                for source in &binder.sources {
                    if let Some(qualifier) = qualifier {
                        let wanted = qualifier.lower();
                        if source.alias != wanted
                            && !source.schema.name.eq_ignore_ascii_case(&wanted)
                        {
                            continue;
                        }
                    }
                    matched = true;
                    for (index, column) in source.schema.columns.iter().enumerate() {
                        projection.push(BoundSelectItem {
                            expr: BoundExpr::Column {
                                index: source.offset + index,
                                ty: column.ty,
                            },
                            name: column.name.to_string(),
                        });
                    }
                }
                if !matched {
                    return Err(SqlError::UnknownTable.refusal(format!(
                        "wildcard qualifier '{}'",
                        qualifier.as_ref().map(|q| q.name.as_str()).unwrap_or("")
                    )));
                }
            }
            SelectItemKind::Expr(expr) => {
                let bound = binder.expr(expr)?;
                let name = item
                    .alias
                    .as_ref()
                    .map(|alias| alias.name.clone())
                    .unwrap_or_else(|| default_output_name(expr));
                projection.push(BoundSelectItem { expr: bound, name });
            }
        }
    }
    let filter = match &query.filter {
        Some(expr) => {
            let bound = binder.expr(expr)?;
            if bound.contains_aggregate() {
                return Err(SqlError::Syntax.refusal("aggregates are not allowed in WHERE"));
            }
            Some(bound)
        }
        None => None,
    };
    let alias_map: BTreeMap<String, BoundExpr> = projection
        .iter()
        .map(|item| (item.name.to_ascii_lowercase(), item.expr.clone()))
        .collect();
    let saved_aliases = std::mem::replace(&mut binder.aliases, alias_map);
    let group_by = query
        .group_by
        .iter()
        .map(|expr| {
            let bound = binder.expr(expr)?;
            if bound.contains_aggregate() {
                return Err(SqlError::Syntax.refusal("aggregates are not allowed in GROUP BY"));
            }
            Ok(bound)
        })
        .collect::<CadResult<Vec<_>>>()?;
    let having = match &query.having {
        Some(expr) => Some(binder.expr(expr)?),
        None => None,
    };
    let mut order_by = Vec::new();
    for term in &query.order_by {
        // An alias / output column wins over a source column, like SQLite.
        if let ExprKind::Column(column) = &term.expr.kind {
            if column.qualifier.is_none() {
                let name = column.name.lower();
                if let Some(index) = projection
                    .iter()
                    .position(|item| item.name.eq_ignore_ascii_case(&name))
                {
                    order_by.push(BoundOrder {
                        expr: BoundOrderExpr::Output(index),
                        descending: term.descending,
                    });
                    continue;
                }
            }
        }
        order_by.push(BoundOrder {
            expr: BoundOrderExpr::Expr(binder.expr(&term.expr)?),
            descending: term.descending,
        });
    }
    binder.aliases = saved_aliases;
    let limit = match &query.limit {
        Some(expr) => Some(binder.expr(expr)?),
        None => None,
    };
    let offset = match &query.offset {
        Some(expr) => Some(binder.expr(expr)?),
        None => None,
    };
    let aggregates = projection.iter().any(|item| item.expr.contains_aggregate())
        || having.as_ref().is_some_and(BoundExpr::contains_aggregate);
    if !group_by.is_empty() || aggregates {
        let mut keys = BTreeSet::new();
        for expr in &group_by {
            expr.columns(&mut Vec::new());
            collect_columns(expr, &mut keys);
        }
        for item in &projection {
            let mut columns = BTreeSet::new();
            non_aggregate_columns(&item.expr, &mut columns);
            if let Some(stray) = columns.difference(&keys).next() {
                return Err(SqlError::Syntax.refusal(format!(
                    "column index {stray} is not in GROUP BY and is not aggregated"
                )));
            }
        }
        if let Some(having) = &having {
            let mut columns = BTreeSet::new();
            non_aggregate_columns(having, &mut columns);
            if let Some(stray) = columns.difference(&keys).next() {
                return Err(SqlError::Syntax.refusal(format!(
                    "HAVING column index {stray} is not in GROUP BY and is not aggregated"
                )));
            }
        }
    }
    Ok(BoundQuery {
        distinct: query.distinct,
        sources: binder.sources,
        joins,
        projection,
        filter,
        group_by,
        having,
        order_by,
        limit,
        offset,
        parameters: binder.parameters,
    })
}

fn collect_columns(expr: &BoundExpr, out: &mut BTreeSet<usize>) {
    let mut columns = Vec::new();
    expr.columns(&mut columns);
    out.extend(columns);
}

fn non_aggregate_columns(expr: &BoundExpr, out: &mut BTreeSet<usize>) {
    match expr {
        BoundExpr::Aggregate { .. } => {}
        BoundExpr::Column { index, .. } => {
            out.insert(*index);
        }
        BoundExpr::Unary { operand, .. } => non_aggregate_columns(operand, out),
        BoundExpr::Binary { left, right, .. } => {
            non_aggregate_columns(left, out);
            non_aggregate_columns(right, out);
        }
        BoundExpr::IsNull { operand, .. } => non_aggregate_columns(operand, out),
        BoundExpr::InList {
            operand, values, ..
        } => {
            non_aggregate_columns(operand, out);
            for value in values {
                non_aggregate_columns(value, out);
            }
        }
        BoundExpr::Between {
            operand, low, high, ..
        } => {
            non_aggregate_columns(operand, out);
            non_aggregate_columns(low, out);
            non_aggregate_columns(high, out);
        }
        BoundExpr::Like {
            operand, pattern, ..
        } => {
            non_aggregate_columns(operand, out);
            non_aggregate_columns(pattern, out);
        }
        BoundExpr::Function { args, .. } => {
            for arg in args {
                non_aggregate_columns(arg, out);
            }
        }
        BoundExpr::Cast { operand, .. } => non_aggregate_columns(operand, out),
        BoundExpr::Case {
            operand,
            branches,
            otherwise,
        } => {
            if let Some(operand) = operand {
                non_aggregate_columns(operand, out);
            }
            for (condition, value) in branches {
                non_aggregate_columns(condition, out);
                non_aggregate_columns(value, out);
            }
            if let Some(otherwise) = otherwise {
                non_aggregate_columns(otherwise, out);
            }
        }
        BoundExpr::Literal(_) | BoundExpr::Parameter(_) => {}
    }
}

fn default_output_name(expr: &Expr) -> String {
    match &expr.kind {
        ExprKind::Column(column) => column.name.name.clone(),
        ExprKind::Function { name, .. } => name.name.to_ascii_lowercase(),
        _ => "expression".to_string(),
    }
}

/// Bind one `UPDATE`.
pub fn bind_update(update: &Update) -> CadResult<BoundUpdate> {
    let table = resolve_table(&update.table)?;
    if !table.writable_table() {
        return Err(SqlError::ReadOnlyTable.refusal(table.name));
    }
    let mut binder = Binder::new();
    let source = BoundSource {
        schema: table,
        alias: table.name.to_string(),
        offset: 0,
        width: table.columns.len(),
    };
    binder.push_source(source);
    // Bind the SET values before the WHERE filter so an implicit positional
    // parameter (`?`) is numbered in the order it appears in the statement:
    // `UPDATE t SET c = ? WHERE id = ?` is value then key, not key then value.
    let mut assignments = Vec::new();
    for assignment in &update.assignments {
        let column = table
            .column_index(&assignment.column.lower())
            .ok_or_else(|| SqlError::UnknownColumn.refusal(assignment.column.name.clone()))?;
        let schema = table.columns[column];
        if !schema.update {
            return Err(SqlError::ReadOnlyColumn.refusal(schema.name));
        }
        let value = binder.expr(&assignment.value)?;
        if value.contains_aggregate() {
            return Err(SqlError::Syntax.refusal("aggregates are not allowed in UPDATE"));
        }
        assignments.push((column, value));
    }
    let filter = match &update.filter {
        Some(expr) => Some(binder.expr(expr)?),
        None => None,
    };
    Ok(BoundUpdate {
        table,
        parameters: binder.parameters,
        assignments,
        filter,
    })
}

/// Bind one `DELETE`.
pub fn bind_delete(delete: &Delete) -> CadResult<BoundDelete> {
    let table = resolve_table(&delete.table)?;
    if !table.writable_table() {
        return Err(SqlError::ReadOnlyTable.refusal(table.name));
    }
    let mut binder = Binder::new();
    binder.push_source(BoundSource {
        schema: table,
        alias: table.name.to_string(),
        offset: 0,
        width: table.columns.len(),
    });
    let filter = match &delete.filter {
        Some(expr) => Some(binder.expr(expr)?),
        None => None,
    };
    Ok(BoundDelete {
        table,
        parameters: binder.parameters,
        filter,
    })
}

/// Bind one `INSERT`.
pub fn bind_insert(insert: &Insert, params: &SqlParams) -> CadResult<BoundInsert> {
    let table = resolve_table(&insert.table)?;
    if !table.writable_table() {
        return Err(SqlError::ReadOnlyTable.refusal(table.name));
    }
    let mut seen = BTreeSet::new();
    let columns = insert
        .columns
        .iter()
        .map(|column| {
            let index = table
                .column_index(&column.lower())
                .ok_or_else(|| SqlError::UnknownColumn.refusal(column.name.clone()))?;
            if !table.columns[index].insert {
                return Err(SqlError::ReadOnlyColumn.refusal(table.columns[index].name));
            }
            if !seen.insert(index) {
                return Err(SqlError::Syntax.refusal(format!(
                    "INSERT assigns column '{}' more than once",
                    table.columns[index].name
                )));
            }
            Ok(index)
        })
        .collect::<CadResult<Vec<_>>>()?;
    let mut binder = Binder::new();
    let rows = match &insert.source {
        InsertSource::Values(rows) => rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|expr| binder.expr(expr))
                    .collect::<CadResult<Vec<_>>>()
            })
            .collect::<CadResult<Vec<_>>>()?,
        InsertSource::DefaultValues => vec![Vec::new()],
        InsertSource::Select(_) => {
            return Err(SqlError::Unsupported.refusal("INSERT ... SELECT is not implemented"))
        }
    };
    // A named parameter used only in an INSERT still has to be supplied; the
    // executor checks it. `params` is accepted here so the signature stays the
    // same for later default-value work.
    let _ = params;
    Ok(BoundInsert {
        table,
        parameters: binder.parameters,
        columns,
        rows,
    })
}

/// Normalize an output-name map for `DESCRIBE`.
pub fn describe(table: &'static TableSchema) -> Vec<Vec<SqlValue>> {
    table
        .columns
        .iter()
        .enumerate()
        .map(|(index, column)| {
            vec![
                SqlValue::Text(column.name.to_string()),
                SqlValue::Text(column.ty.wire().to_string()),
                SqlValue::Bool(column.nullable),
                SqlValue::Bool(column.update),
                SqlValue::Bool(column.insert),
                SqlValue::Bool(column.generated),
                SqlValue::Bool(index == table.primary_key),
            ]
        })
        .collect()
}

pub fn describe_columns() -> Vec<String> {
    [
        "name",
        "type",
        "nullable",
        "update",
        "insert",
        "generated",
        "primary_key",
    ]
    .iter()
    .map(|name| name.to_string())
    .collect()
}

pub fn parameter_value(params: &SqlParams, parameter: &ParameterRef) -> Option<SqlValue> {
    match parameter {
        ParameterRef::Positional(index) => params
            .positional
            .get((*index).saturating_sub(1) as usize)
            .cloned(),
        ParameterRef::Named(name) => params.named.get(name).cloned(),
    }
}

/// Numeric parameter map for a diagnostic.
pub fn parameter_name(parameter: &ParameterRef) -> String {
    match parameter {
        ParameterRef::Positional(index) => format!("?{index}"),
        ParameterRef::Named(name) => format!(":{name}"),
    }
}

/// Refuse a statement whose parameter has no bound value.
pub fn validate_parameters(parameters: &[ParameterRef], params: &SqlParams) -> CadResult<()> {
    for parameter in parameters {
        if parameter_value(params, parameter).is_none() {
            return Err(SqlError::ParameterMissing.refusal(parameter_name(parameter)));
        }
    }
    Ok(())
}
