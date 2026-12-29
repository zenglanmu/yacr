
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
