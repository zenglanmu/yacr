//! Mutation execution: `UPDATE`, `DELETE`, `INSERT` against the scratch
//! database. Split out of `engine.rs` for the code-size gate.

use std::collections::BTreeMap;

use cad_db::{DbEntity, DrawingDatabase, EntityDisplayState};

use crate::SessionState;
use cad_domain::{
    CadResult, EntityId, LayerId, Point3, Revision, SemanticGeometry, SpaceId, StyleId,
    TransactionId,
};

use super::ast::{Delete, Insert, Update};
use super::binder::{self, BoundDelete, BoundExpr, BoundInsert, BoundUpdate};
use super::engine::{SqlResult, SqlStatus};
use super::executor::{eval, scan};
use super::tables;
use super::{SqlError, SqlParams, SqlValue};

pub(super) fn update_on(
    drawing: &mut DrawingDatabase,
    session: &SessionState,
    update: &Update,
    params: &SqlParams,
) -> CadResult<SqlResult> {
    let bound = binder::bind_update(update)?;
    binder::validate_parameters(&bound.parameters, params)?;
    let rows = scan(drawing, session, bound.table)?;
    let mut planned = Vec::new();
    for row in rows {
        if let Some(filter) = &bound.filter {
            if !eval(filter, &row, None, params)?.is_truthy() {
                continue;
            }
        }
        let id = row
            .get(bound.table.primary_key)
            .and_then(SqlValue::as_integer)
            .filter(|id| *id >= 0)
            .map(|id| EntityId(id as u128))
            .ok_or_else(|| SqlError::Invariant.refusal("primary key is not an integer"))?;
        let Some(mut entity) = drawing.entity(id).cloned() else {
            continue;
        };
        let mut display = drawing.entity_display_state(id);
        for (index, value) in &bound.assignments {
            let value = eval(value, &row, None, params)?;
            tables::apply_assignment(
                drawing,
                &mut entity,
                &mut display,
                bound.table.columns[*index].name,
                &value,
                next_transaction_id(),
            )?;
        }
        planned.push((entity, display));
    }
    if planned.is_empty() {
        return Ok(mutation_result(
            SqlStatus::Staged,
            0,
            Vec::new(),
            "0 row(s) updated",
            drawing,
        ));
    }
    let ids = planned
        .iter()
        .map(|(entity, _)| entity.id.0 as u64)
        .collect::<Vec<_>>();
    let transaction = next_transaction_id();
    {
        let mut tx = drawing.begin_drawing_transaction("SQL UPDATE", transaction)?;
        for (entity, display) in &planned {
            tx.update_entity(entity.clone())?;
            tx.update_entity_display_state(entity.id, display)?;
        }
        tx.commit()?;
    }
    Ok(mutation_result(
        SqlStatus::Staged,
        planned.len(),
        ids,
        &format!("{} row(s) updated", planned.len()),
        drawing,
    ))
}

pub(super) fn delete_on(
    drawing: &mut DrawingDatabase,
    session: &SessionState,
    delete: &Delete,
    params: &SqlParams,
) -> CadResult<SqlResult> {
    let bound: BoundDelete = binder::bind_delete(delete)?;
    binder::validate_parameters(&bound.parameters, params)?;
    let rows = scan(drawing, session, bound.table)?;
    let mut ids = Vec::new();
    for row in rows {
        let keep = match &bound.filter {
            Some(filter) => eval(filter, &row, None, params)?.is_truthy(),
            None => true,
        };
        if !keep {
            continue;
        }
        if let Some(id) = row
            .get(bound.table.primary_key)
            .and_then(SqlValue::as_integer)
            .filter(|id| *id >= 0)
            .map(|id| EntityId(id as u128))
        {
            ids.push(id);
        }
    }
    if ids.is_empty() {
        return Ok(mutation_result(
            SqlStatus::Staged,
            0,
            Vec::new(),
            "0 row(s) deleted",
            drawing,
        ));
    }
    let transaction = next_transaction_id();
    {
        let mut tx = drawing.begin_drawing_transaction("SQL DELETE", transaction)?;
        for id in &ids {
            tx.delete_entity(*id)?;
        }
        tx.commit()?;
    }
    Ok(mutation_result(
        SqlStatus::Staged,
        ids.len(),
        ids.into_iter().map(|id| id.0 as u64).collect(),
        &format!("{} row(s) deleted", drawing.entity_count()),
        drawing,
    ))
}

pub(super) fn insert_on(
    drawing: &mut DrawingDatabase,
    _session: &SessionState,
    insert: &Insert,
    params: &SqlParams,
) -> CadResult<SqlResult> {
    let bound: BoundInsert = binder::bind_insert(insert, params)?;
    binder::validate_parameters(&bound.parameters, params)?;
    let allocated = (0..bound.rows.len())
        .map(|_| drawing.allocate_entity_id())
        .collect::<Vec<_>>();
    let mut planned = Vec::with_capacity(bound.rows.len());
    for (row, id) in bound.rows.iter().zip(allocated) {
        let mut values = BTreeMap::new();
        for (index, expr) in bound.columns.iter().zip(row) {
            let value = eval(expr, &[], None, params)?;
            values.insert(bound.table.columns[*index].name.to_string(), value);
        }
        let (entity, display) = build_inserted_entity(drawing, &values, id)?;
        planned.push((entity, display));
    }
    let mut ids = Vec::new();
    let transaction = next_transaction_id();
    {
        let mut tx = drawing.begin_drawing_transaction("SQL INSERT", transaction)?;
        for (entity, display) in planned {
            let id = entity.id;
            tx.insert_entity(entity)?;
            tx.update_entity_display_state(id, &display)?;
            ids.push(id.0 as u64);
        }
        tx.commit()?;
    }
    Ok(SqlResult {
        sql: String::new(),
        status: SqlStatus::Staged,
        columns: Vec::new(),
        rows: Vec::new(),
        rows_affected: ids.len(),
        affected_ids: ids,
        revision: Some(drawing.revision().0),
        message: format!("{} row(s) inserted", drawing.entity_count()),
    })
}

fn build_inserted_entity(
    drawing: &DrawingDatabase,
    values: &BTreeMap<String, SqlValue>,
    id: EntityId,
) -> CadResult<(DbEntity, EntityDisplayState)> {
    let kind = match values.get("type") {
        Some(SqlValue::Text(value)) => value.trim().to_ascii_lowercase(),
        Some(_) => return Err(SqlError::BadValue.refusal("INSERT 'type' must be text")),
        None => return Err(SqlError::BadValue.refusal("INSERT needs a 'type' column")),
    };
    let layer = match values.get("layer") {
        Some(SqlValue::Text(name)) => drawing
            .layers()
            .find(|layer| layer.name.eq_ignore_ascii_case(name.trim()))
            .map(|layer| layer.id)
            .ok_or_else(|| SqlError::BadValue.refusal(format!("unknown layer '{name}'")))?,
        Some(_) => return Err(SqlError::BadValue.refusal("layer must be a text name")),
        None => LayerId(0),
    };
    if drawing.layer(layer).is_none() {
        return Err(SqlError::BadValue.refusal("layer 0 is missing"));
    }
    let space = match values.get("space") {
        Some(SqlValue::Text(name)) => tables::resolution_space(drawing, name)
            .ok_or_else(|| SqlError::BadValue.refusal(format!("unknown space '{name}'")))?,
        Some(_) => return Err(SqlError::BadValue.refusal("space must be a text name")),
        None => SpaceId::Model,
    };
    let geometry = geometry_from_columns(&kind, values, drawing)?;
    let draw_order = values
        .get("draw_order")
        .and_then(SqlValue::as_integer)
        .unwrap_or_else(|| next_draw_order(drawing, &space));
    let mut entity = DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id.0),
            type_key: crate::app_drawing::class_name(&geometry).to_string(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space,
        geometry,
        draw_order,
    };
    let mut display = EntityDisplayState::default();
    for column in [
        "color",
        "linetype",
        "lineweight",
        "transparency",
        "draw_order",
    ] {
        if let Some(value) = values.get(column) {
            tables::apply_assignment(
                drawing,
                &mut entity,
                &mut display,
                column,
                value,
                next_transaction_id(),
            )?;
        }
    }
    Ok((entity, display))
}

fn next_draw_order(drawing: &DrawingDatabase, space: &SpaceId) -> i64 {
    drawing
        .entities()
        .filter(|entity| &entity.space == space)
        .map(|entity| entity.draw_order)
        .max()
        .map(|value| value.saturating_add(1))
        .unwrap_or(0)
}

fn mutation_result(
    status: SqlStatus,
    rows_affected: usize,
    affected_ids: Vec<u64>,
    message: &str,
    drawing: &DrawingDatabase,
) -> SqlResult {
    SqlResult {
        sql: String::new(),
        status,
        columns: Vec::new(),
        rows: Vec::new(),
        rows_affected,
        affected_ids,
        revision: Some(drawing.revision().0),
        message: message.to_string(),
    }
}

fn geometry_from_columns(
    kind: &str,
    values: &BTreeMap<String, SqlValue>,
    drawing: &DrawingDatabase,
) -> CadResult<SemanticGeometry> {
    let point = |x: &str, y: &str, z: &str| -> CadResult<Point3> {
        let read = |name: &str| -> CadResult<f64> {
            values
                .get(name)
                .and_then(SqlValue::as_number)
                .ok_or_else(|| SqlError::BadValue.refusal(format!("INSERT needs {name}")))
        };
        Ok(Point3 {
            x: read(x)?,
            y: read(y)?,
            z: values.get(z).and_then(SqlValue::as_number).unwrap_or(0.0),
        })
    };
    let number = |name: &str, fallback: Option<f64>| -> CadResult<f64> {
        match values.get(name).and_then(SqlValue::as_number) {
            Some(value) => Ok(value),
            None => {
                fallback.ok_or_else(|| SqlError::BadValue.refusal(format!("INSERT needs {name}")))
            }
        }
    };
    match kind {
        "line" => {
            let start = point("start_x", "start_y", "start_z")?;
            let end = point("end_x", "end_y", "end_z")?;
            Ok(SemanticGeometry::Line { start, end })
        }
        "circle" => {
            let center = if values.contains_key("center_x") {
                point("center_x", "center_y", "center_z")?
            } else {
                point("x", "y", "z")?
            };
            let radius = number("radius", None)?;
            if radius <= 0.0 {
                return Err(SqlError::BadValue.refusal("radius must be positive"));
            }
            Ok(SemanticGeometry::Circle {
                center,
                normal: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                radius,
            })
        }
        "point" => Ok(SemanticGeometry::Point(point("x", "y", "z")?)),
        "text" => {
            let text = match values.get("text") {
                Some(SqlValue::Text(text)) => text.clone(),
                Some(_) => return Err(SqlError::BadValue.refusal("text must be a string")),
                None => return Err(SqlError::BadValue.refusal("INSERT needs text")),
            };
            let position = point("x", "y", "z")?;
            let height = number("height", Some(2.5))?;
            if height <= 0.0 {
                return Err(SqlError::BadValue.refusal("height must be positive"));
            }
            let style = drawing
                .style_by_name("Standard")
                .or_else(|| drawing.style(StyleId(0)))
                .map(|style| style.id)
                .unwrap_or(StyleId(0));
            Ok(SemanticGeometry::Text {
                text,
                position,
                style,
                height,
                rotation: number("rotation", Some(0.0))?,
                font: None,
                h_align: cad_domain::TextAlignH::Left,
                v_align: cad_domain::TextAlignV::Baseline,
                wrap_width: None,
                width_factor: 1.0,
                line_spacing: cad_domain::TextLineSpacing::default(),
                mirrored: false,
            })
        }
        other => Err(SqlError::Unsupported.refusal(format!(
            "INSERT into entities supports line, circle, point and text, not '{other}'"
        ))),
    }
}

fn next_transaction_id() -> TransactionId {
    crate::app_drawing::next_transaction_id()
}
