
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
