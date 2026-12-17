//! The table projection exposed to SQL.
//!
//! `entities` is the one writable table in this version. `layers`, `blocks` and
//! `layouts` are read-only views over the authoritative `cad-db` tables; a write
//! to one of them is refused by name rather than silently ignored.
//!
//! Every column name is lower-case. A row is a map so `SELECT`, `WHERE` and
//! `ORDER BY` share one representation; the projection is rebuilt per statement
//! from the current scratch database, so a staged `UPDATE` is visible to the
//! next `SELECT` in the same transaction.

use std::collections::BTreeMap;

use cad_db::{
    DbEntity, DrawingDatabase, EntityColor, EntityDisplayState, EntityLineType, EntityLineWeight,
    EntityRenderAttributes, EntityTransparency, LayerColor, LayerLineWeight,
};
use cad_domain::{CadResult, EntityId, Point3, SemanticGeometry, SpaceId, TransactionId};

use super::catalog::{self, TableSchema};
use super::{SqlError, SqlValue};
use crate::SessionState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Table {
    Entities,
    Layers,
    Blocks,
    Layouts,
    BimElements,
    BimDefinitions,
    BimRelations,
    Params,
    Materials,
    Scenes,
    Groups,
    NamedViews,
    Guides,
    Sections,
    Constraints,
    Mates,
    Features,
    DrawingBom,
    WeldmentMembers,
    WeldmentCaps,
    WeldmentGussets,
    WeldmentWelds,
    WeldProfiles,
    WeldSymbols,
    SqlTables,
    SqlColumns,
    EntityBounds,
    DrawingBounds,
}

impl Table {
    pub fn from_schema(schema: &'static TableSchema) -> CadResult<Table> {
        match schema.name {
            "entities" => Ok(Table::Entities),
            "layers" => Ok(Table::Layers),
            "blocks" => Ok(Table::Blocks),
            "layouts" => Ok(Table::Layouts),
            "bim_elements" => Ok(Table::BimElements),
            "bim_definitions" => Ok(Table::BimDefinitions),
            "bim_relations" => Ok(Table::BimRelations),
            "params" => Ok(Table::Params),
            "materials" => Ok(Table::Materials),
            "scenes" => Ok(Table::Scenes),
            "groups" => Ok(Table::Groups),
            "named_views" => Ok(Table::NamedViews),
            "guides" => Ok(Table::Guides),
            "sections" => Ok(Table::Sections),
            "constraints" => Ok(Table::Constraints),
            "mates" => Ok(Table::Mates),
            "features" => Ok(Table::Features),
            "drawing_bom" => Ok(Table::DrawingBom),
            "weldment_members" => Ok(Table::WeldmentMembers),
            "weldment_caps" => Ok(Table::WeldmentCaps),
            "weldment_gussets" => Ok(Table::WeldmentGussets),
            "weldment_welds" => Ok(Table::WeldmentWelds),
            "weld_profiles" => Ok(Table::WeldProfiles),
            "weld_symbols" => Ok(Table::WeldSymbols),
            "sql_tables" => Ok(Table::SqlTables),
            "sql_columns" => Ok(Table::SqlColumns),
            "entity_bounds" => Ok(Table::EntityBounds),
            "drawing_bounds" => Ok(Table::DrawingBounds),
            other => Err(SqlError::UnknownTable.refusal(other)),
        }
    }
}

/// One projected row.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub values: BTreeMap<String, SqlValue>,
}

impl Row {
    pub fn get(&self, column: &str) -> Option<&SqlValue> {
        self.values.get(column)
    }
}

/// Project every row of `table` from `drawing`.
pub fn rows(
    drawing: &DrawingDatabase,
    session: &SessionState,
    table: Table,
) -> CadResult<Vec<Row>> {
    match table {
        Table::Entities => entity_rows(drawing),
        Table::Layers => Ok(layer_rows(drawing)),
        Table::Blocks => Ok(block_rows(drawing)),
        Table::Layouts => Ok(layout_rows(drawing)),
        other => super::domain_tables::rows(drawing, session, other),
    }
}

fn text(value: impl Into<String>) -> SqlValue {
    SqlValue::Text(value.into())
}

fn int(value: i64) -> SqlValue {
    SqlValue::Integer(value)
}

fn real(value: f64) -> SqlValue {
    SqlValue::Real(value)
}

fn boolean(value: bool) -> SqlValue {
    SqlValue::Bool(value)
}

fn entity_rows(drawing: &DrawingDatabase) -> CadResult<Vec<Row>> {
    Ok(drawing
        .entities()
        .map(|entity| {
            let attributes = drawing.entity_render_attributes(entity.id);
            entity_row(drawing, entity, &attributes)
        })
        .collect())
}

pub fn entity_row(
    drawing: &DrawingDatabase,
    entity: &DbEntity,
    attributes: &EntityRenderAttributes,
) -> Row {
    let values = entity_values(
        drawing,
        entity,
        Some(attributes),
        None,
        catalog::ENTITIES.columns.len(),
    );
    debug_assert_eq!(values.len(), catalog::ENTITIES.columns.len());
    Row {
        values: catalog::ENTITIES
            .columns
            .iter()
            .zip(values)
            .map(|(column, value)| (column.name.to_string(), value))
            .collect(),
    }
}

/// Compile-time `entities` column index, tied to the catalog order.
macro_rules! entity_column {
    ($name:expr) => {
        catalog::ENTITIES.column_index_const($name)
    };
}

/// Project at most `cap` entity rows into catalog column order.
///
/// `mask` selects the columns the statement actually reads. A row only grows
/// to the highest selected column; every unselected or trailing slot reads as
/// [`SqlValue::Null`] through the executor (`COUNT(*)` therefore allocates
/// empty rows). `None` means "all columns". This is the executor's hot path:
/// it writes values straight into a column vector instead of allocating a
/// name-keyed map per row.
pub fn entity_scan_rows(
    drawing: &DrawingDatabase,
    cap: usize,
    mask: Option<&[bool]>,
    descending: bool,
) -> Vec<Vec<SqlValue>> {
    let attributes = needs_render_attributes(mask);
    let width = projection_width(mask);
    let project = |entity| project_entity(drawing, entity, mask, width, attributes);
    if descending {
        drawing.entities_rev().take(cap).map(project).collect()
    } else {
        drawing.entities().take(cap).map(project).collect()
    }
}

/// Project one entity row with the same mask rules as [`entity_scan_rows`].
///
/// The executor's streaming filter builds this only for rows that survive
/// `WHERE`, so a non-matching entity never pays for the output columns.
pub fn entity_projection(
    drawing: &DrawingDatabase,
    entity: &DbEntity,
    mask: Option<&[bool]>,
) -> Vec<SqlValue> {
    project_entity(
        drawing,
        entity,
        mask,
        projection_width(mask),
        needs_render_attributes(mask),
    )
}

fn needs_render_attributes(mask: Option<&[bool]>) -> bool {
    mask.is_none_or(|mask| {
        [
            entity_column!("color"),
            entity_column!("linetype"),
            entity_column!("lineweight"),
            entity_column!("transparency"),
        ]
        .into_iter()
        .any(|index| mask.get(index).copied().unwrap_or(false))
    })
}

fn projection_width(mask: Option<&[bool]>) -> usize {
    mask.map_or(catalog::ENTITIES.columns.len(), |mask| {
        mask.iter()
            .rposition(|selected| *selected)
            .map_or(0, |index| index + 1)
    })
}

fn project_entity(
    drawing: &DrawingDatabase,
    entity: &DbEntity,
    mask: Option<&[bool]>,
    width: usize,
    attributes: bool,
) -> Vec<SqlValue> {
    let attributes = attributes.then(|| drawing.entity_render_attributes(entity.id));
    entity_values(drawing, entity, attributes.as_ref(), mask, width)
}

fn entity_values(
    drawing: &DrawingDatabase,
    entity: &DbEntity,
    attributes: Option<&EntityRenderAttributes>,
    mask: Option<&[bool]>,
    width: usize,
) -> Vec<SqlValue> {
    let mut values = vec![SqlValue::Null; width];
    macro_rules! set {
        ($name:expr, $value:expr) => {{
            let column = entity_column!($name);
            if mask.is_none_or(|mask| mask.get(column).copied().unwrap_or(false)) {
                values[column] = $value;
            }
        }};
    }
    macro_rules! set_point {
        ($prefix:expr, $point:expr) => {{
            let point = $point;
            set!(concat!($prefix, "_x"), real(point.x));
            set!(concat!($prefix, "_y"), real(point.y));
            set!(concat!($prefix, "_z"), real(point.z));
        }};
    }

    set!("id", int(entity.id.0 as i64));
    set!("type", text(geometry_kind(&entity.geometry)));
    set!("class", text(entity.object.type_key.clone()));
    set!(
        "layer",
        text(
            drawing
                .layer(entity.layer)
                .map(|layer| layer.name.clone())
                .unwrap_or_default(),
        )
    );
    set!("layer_id", int(entity.layer.0 as i64));
    set!("space", text(space_name(drawing, &entity.space)));
    set!("draw_order", int(entity.draw_order));
    set!(
        "handle",
        entity
            .object
            .source_handle
            .as_ref()
            .map(|handle| text(handle.clone()))
            .unwrap_or(SqlValue::Null)
    );
    if let Some(attributes) = attributes {
        set!("color", text(color_value(attributes.color)));
        set!("linetype", text(linetype_value(&attributes.linetype)));
        set!("lineweight", text(lineweight_value(attributes.lineweight)));
        set!(
            "transparency",
            text(transparency_value(attributes.transparency))
        );
    }

    match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            set_point!("start", *start);
            set_point!("end", *end);
            // `x`/`y`/`z` alias the main anchor so hand-written queries can use
            // the natural spelling.
            set!("x", real(start.x));
            set!("y", real(start.y));
            set!("z", real(start.z));
        }
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            set_point!("center", *center);
            set_point!("normal", *normal);
            set!("radius", real(*radius));
            set!("x", real(center.x));
            set!("y", real(center.y));
            set!("z", real(center.z));
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            set_point!("center", *center);
            set_point!("normal", *normal);
            set!("radius", real(*radius));
            set!("arc_start", real(*start));
            set!("arc_sweep", real(*sweep));
            set!("x", real(center.x));
            set!("y", real(center.y));
            set!("z", real(center.z));
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            set_point!("center", *center);
            set_point!("normal", *normal);
            set_point!("end", *major_axis);
            set!("ellipse_ratio", real(*ratio));
            set!("arc_start", real(*start));
            set!("arc_sweep", real(*sweep));
            set!("x", real(center.x));
            set!("y", real(center.y));
            set!("z", real(center.z));
        }
        SemanticGeometry::Point(point) => {
            set_point!("center", *point);
            set!("x", real(point.x));
            set!("y", real(point.y));
            set!("z", real(point.z));
        }
        SemanticGeometry::Text {
            text: value,
            position,
            height,
            rotation,
            ..
        } => {
            set!("x", real(position.x));
            set!("y", real(position.y));
            set!("z", real(position.z));
            set!("text", text(value.clone()));
            set!("height", real(*height));
            set!("rotation", real(*rotation));
        }
        SemanticGeometry::Insert { block, .. } => {
            set!(
                "block",
                drawing
                    .block_name(*block)
                    .map(|name| text(name.to_string()))
                    .unwrap_or(SqlValue::Null)
            );
        }
        SemanticGeometry::Polyline { closed, .. } => {
            set!("closed", boolean(*closed));
        }
        SemanticGeometry::Spline { closed, .. } => {
            set!("closed", boolean(*closed));
        }
        _ => {}
    }
    values
}

fn layer_rows(drawing: &DrawingDatabase) -> Vec<Row> {
    let mut rows = Vec::new();
    for layer in drawing.layers() {
        let attributes = drawing.layer_attributes(layer.id);
        let mut row = BTreeMap::new();
        row.insert("id".to_string(), int(layer.id.0 as i64));
        row.insert("name".to_string(), text(layer.name.clone()));
        row.insert("visible".to_string(), boolean(layer.visible));
        row.insert("off".to_string(), boolean(attributes.off));
        row.insert("frozen".to_string(), boolean(attributes.frozen));
        row.insert(
            "frozen_in_new_viewport".to_string(),
            boolean(attributes.frozen_in_new_viewport),
        );
        row.insert("locked".to_string(), boolean(attributes.locked));
        row.insert("plottable".to_string(), boolean(attributes.plottable));
        row.insert("opacity".to_string(), real(attributes.opacity as f64));
        row.insert(
            "color".to_string(),
            text(layer_color_value(&attributes.color)),
        );
        row.insert("linetype".to_string(), text(attributes.linetype.clone()));
        row.insert(
            "lineweight".to_string(),
            text(layer_lineweight_value(attributes.lineweight)),
        );
        row.insert(
            "plot_style".to_string(),
            attributes
                .plot_style
                .clone()
                .map(text)
                .unwrap_or(SqlValue::Null),
        );
        rows.push(Row { values: row });
    }
    rows
}

fn block_rows(drawing: &DrawingDatabase) -> Vec<Row> {
    let mut rows = Vec::new();
    for block in drawing.blocks() {
        let mut row = BTreeMap::new();
        row.insert("id".to_string(), int(block.id.0 as i64));
        row.insert(
            "name".to_string(),
            drawing
                .block_name(block.id)
                .map(|name| text(name.to_string()))
                .unwrap_or(SqlValue::Null),
        );
        row.insert("members".to_string(), int(block.entities.len() as i64));
        row.insert("is_layout".to_string(), boolean(false));
        row.insert(
            "dynamic_visibility".to_string(),
            boolean(block.dynamic_visibility.is_some()),
        );
        rows.push(Row { values: row });
    }
    rows
}

fn layout_rows(drawing: &DrawingDatabase) -> Vec<Row> {
    let mut rows = Vec::new();
    for layout in drawing.layouts() {
        let mut row = BTreeMap::new();
        row.insert("id".to_string(), int(layout.id.0 as i64));
        row.insert("name".to_string(), text(layout.name.clone()));
        row.insert("viewports".to_string(), int(layout.viewports.len() as i64));
        let count = drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(layout.id))
            .count();
        row.insert("entities".to_string(), int(count as i64));
        rows.push(Row { values: row });
    }
    rows
}

pub fn geometry_kind(geometry: &SemanticGeometry) -> &'static str {
    match geometry {
        SemanticGeometry::Line { .. } => "line",
        SemanticGeometry::Polyline { .. } => "polyline",
        SemanticGeometry::Circle { .. } => "circle",
        SemanticGeometry::Arc { .. } => "arc",
        SemanticGeometry::Ellipse { .. } => "ellipse",
        SemanticGeometry::Spline { .. } => "spline",
        SemanticGeometry::Point(_) => "point",
        SemanticGeometry::Mesh(_) => "mesh",
        SemanticGeometry::Body3d(_) => "body3d",
        SemanticGeometry::Insert { .. } => "insert",
        SemanticGeometry::Text { .. } => "text",
        SemanticGeometry::Shape { .. } => "shape",
        SemanticGeometry::Opaque { .. } => "opaque",
        SemanticGeometry::Compound(_) => "compound",
        SemanticGeometry::Dimension(_) => "dimension",
        SemanticGeometry::Hatch(_) => "hatch",
        SemanticGeometry::MultiLeader(_) => "multileader",
        SemanticGeometry::Table(_) => "table",
        SemanticGeometry::Image { .. } => "image",
        SemanticGeometry::Mask { .. } => "mask",
        SemanticGeometry::AttributeDefinition(_) => "attributedefinition",
        SemanticGeometry::PointCloud { .. } => "pointcloud",
    }
}

pub fn space_name(drawing: &DrawingDatabase, space: &SpaceId) -> String {
    match space {
        SpaceId::Model => "model".to_string(),
        SpaceId::Paper(layout) => drawing
            .layout(*layout)
            .map(|layout| layout.name.clone())
            .unwrap_or_default(),
        SpaceId::Block(block) => format!("block:{}", block.0),
    }
}

pub fn resolution_space(drawing: &DrawingDatabase, space_name: &str) -> Option<SpaceId> {
    if space_name.trim().eq_ignore_ascii_case("model") {
        return Some(SpaceId::Model);
    }
    drawing
        .layouts()
        .find(|layout| layout.name.eq_ignore_ascii_case(space_name.trim()))
        .map(|layout| SpaceId::Paper(layout.id))
}

pub fn color_value(color: EntityColor) -> String {
    match color {
        EntityColor::Explicit([r, g, b]) => format!("#{r:02x}{g:02x}{b:02x}"),
        EntityColor::ByBlock => "byblock".to_string(),
        EntityColor::ByLayer => "bylayer".to_string(),
    }
}

fn layer_color_value(color: &LayerColor) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        color.rgb[0], color.rgb[1], color.rgb[2]
    )
}

pub fn linetype_value(linetype: &EntityLineType) -> String {
    match linetype {
        EntityLineType::Explicit { name, .. } => name.clone(),
        EntityLineType::ByBlock => "byblock".to_string(),
        EntityLineType::ByLayer => "bylayer".to_string(),
    }
}

pub fn lineweight_value(weight: EntityLineWeight) -> String {
    match weight {
        EntityLineWeight::Explicit(value) => format!("{value}"),
        EntityLineWeight::Default => "default".to_string(),
        EntityLineWeight::ByBlock => "byblock".to_string(),
        EntityLineWeight::ByLayer => "bylayer".to_string(),
    }
}

fn layer_lineweight_value(weight: LayerLineWeight) -> String {
    match weight {
        LayerLineWeight::Hundredths(value) => format!("{}", f64::from(value) / 100.0),
        LayerLineWeight::Default => "default".to_string(),
        LayerLineWeight::ByLayer => "bylayer".to_string(),
    }
}

pub fn transparency_value(transparency: EntityTransparency) -> String {
    match transparency {
        EntityTransparency::Explicit(value) => format!("{value}"),
        EntityTransparency::ByBlock => "byblock".to_string(),
        EntityTransparency::ByLayer => "bylayer".to_string(),
    }
}

/// Apply one `UPDATE entities` assignment to a row's target.
///
/// The caller builds a fresh entity + display state from the current row, so an
/// assignment is one typed write and an unknown column is refused before any
/// mutation is staged.
pub fn apply_assignment(
    drawing: &DrawingDatabase,
    entity: &mut DbEntity,
    display: &mut EntityDisplayState,
    column: &str,
    value: &SqlValue,
    transaction: TransactionId,
) -> CadResult<()> {
    let marker = SqlError::BadColumn.marker();
    match column {
        "layer" => {
            let SqlValue::Text(name) = value else {
                return Err(SqlError::BadValue.refusal("layer must be a text name"));
            };
            let layer = drawing
                .layers()
                .find(|layer| layer.name.eq_ignore_ascii_case(name))
                .ok_or_else(|| SqlError::BadValue.refusal(format!("unknown layer '{name}'")))?;
            entity.layer = layer.id;
        }
        "space" => {
            let SqlValue::Text(name) = value else {
                return Err(SqlError::BadValue.refusal("space must be a text name"));
            };
            entity.space = resolution_space(drawing, name)
                .ok_or_else(|| SqlError::BadValue.refusal(format!("unknown space '{name}'")))?;
        }
        "draw_order" => {
            entity.draw_order = value
                .as_integer()
                .ok_or_else(|| SqlError::BadValue.refusal("draw_order must be an integer"))?;
        }
        "color" => display.attributes.color = parse_color(value)?,
        "linetype" => display.attributes.linetype = parse_linetype(drawing, value)?,
        "lineweight" => display.attributes.lineweight = parse_lineweight(value)?,
        "transparency" => display.attributes.transparency = parse_transparency(value)?,
        "start_x" | "start_y" | "start_z" | "end_x" | "end_y" | "end_z" => {
            let (point, axis) = match column.as_bytes()[0] {
                b's' => (start_point_mut(&mut entity.geometry), &column[6..]),
                _ => (end_point_mut(&mut entity.geometry), &column[4..]),
            };
            let point = point.ok_or_else(|| {
                SqlError::BadColumn.refusal(format!("{column} is not a LINE field"))
            })?;
            set_axis(point, axis, value)?;
        }
        "center_x" | "center_y" | "center_z" => {
            let point = center_point_mut(&mut entity.geometry).ok_or_else(|| {
                SqlError::BadColumn.refusal(format!("{column} is not a circle/arc field"))
            })?;
            set_axis(point, &column[7..], value)?;
        }
        "x" | "y" | "z" => {
            let point = anchor_point_mut(&mut entity.geometry).ok_or_else(|| {
                SqlError::BadColumn.refusal(format!("{column} is not a point field"))
            })?;
            set_axis(point, column, value)?;
        }
        "normal_x" | "normal_y" | "normal_z" => {
            let point = normal_point_mut(&mut entity.geometry).ok_or_else(|| {
                SqlError::BadColumn.refusal(format!("{column} is not an arc/circle field"))
            })?;
            set_axis(point, &column[7..], value)?;
        }
        "radius" => {
            let radius = number(value, "radius")?;
            if radius <= 0.0 {
                return Err(SqlError::BadValue.refusal("radius must be positive"));
            }
            match &mut entity.geometry {
                SemanticGeometry::Circle { radius: slot, .. }
                | SemanticGeometry::Arc { radius: slot, .. } => *slot = radius,
                _ => return Err(SqlError::BadColumn.refusal("radius is not a circle/arc field")),
            }
        }
        "arc_start" => {
            let angle = number(value, "arc_start")?;
            match &mut entity.geometry {
                SemanticGeometry::Arc { start, .. } | SemanticGeometry::Ellipse { start, .. } => {
                    *start = angle
                }
                _ => {
                    return Err(SqlError::BadColumn.refusal("arc_start is not an arc/ellipse field"))
                }
            }
        }
        "arc_sweep" => {
            let angle = number(value, "arc_sweep")?;
            match &mut entity.geometry {
                SemanticGeometry::Arc { sweep, .. } | SemanticGeometry::Ellipse { sweep, .. } => {
                    *sweep = angle
                }
                _ => {
                    return Err(SqlError::BadColumn.refusal("arc_sweep is not an arc/ellipse field"))
                }
            }
        }
        "ellipse_ratio" => {
            let ratio = number(value, "ellipse_ratio")?;
            if !(0.0..=1.0).contains(&ratio) {
                return Err(SqlError::BadValue.refusal("ellipse_ratio must be between 0 and 1"));
            }
            match &mut entity.geometry {
                SemanticGeometry::Ellipse { ratio: slot, .. } => *slot = ratio,
                _ => {
                    return Err(SqlError::BadColumn.refusal("ellipse_ratio is not an ellipse field"))
                }
            }
        }
        "text" => {
            let SqlValue::Text(value) = value else {
                return Err(SqlError::BadValue.refusal("text must be a string"));
            };
            match &mut entity.geometry {
                SemanticGeometry::Text { text, .. } => *text = value.clone(),
                _ => return Err(SqlError::BadColumn.refusal("text is not a text field")),
            }
        }
        "height" => {
            let height = number(value, "height")?;
            if height <= 0.0 {
                return Err(SqlError::BadValue.refusal("height must be positive"));
            }
            match &mut entity.geometry {
                SemanticGeometry::Text { height: slot, .. } => *slot = height,
                _ => return Err(SqlError::BadColumn.refusal("height is not a text field")),
            }
        }
        "rotation" => {
            let rotation = number(value, "rotation")?;
            match &mut entity.geometry {
                SemanticGeometry::Text { rotation: slot, .. } => *slot = rotation,
                _ => return Err(SqlError::BadColumn.refusal("rotation is not a text field")),
            }
        }
        "closed" => {
            let closed = value
                .as_bool()
                .ok_or_else(|| SqlError::BadValue.refusal("closed must be a boolean"))?;
            match &mut entity.geometry {
                SemanticGeometry::Polyline { closed: slot, .. }
                | SemanticGeometry::Spline { closed: slot, .. } => *slot = closed,
                _ => {
                    return Err(SqlError::BadColumn.refusal("closed is not a polyline/spline field"))
                }
            }
        }
        "id" | "type" | "class" | "handle" | "block" | "layer_id" => {
            let _ = (marker, transaction);
            return Err(SqlError::ReadOnlyColumn.refusal(column));
        }
        other => return Err(SqlError::BadColumn.refusal(other)),
    }
    Ok(())
}

fn number(value: &SqlValue, field: &str) -> CadResult<f64> {
    value
        .as_number()
        .ok_or_else(|| SqlError::BadValue.refusal(format!("{field} must be a finite number")))
}

fn set_axis(point: &mut Point3, axis: &str, value: &SqlValue) -> CadResult<()> {
    let value = number(value, axis)?;
    match axis {
        "x" => point.x = value,
        "y" => point.y = value,
        "z" => point.z = value,
        _ => return Err(SqlError::BadColumn.refusal(axis)),
    }
    Ok(())
}

pub fn start_point_mut(geometry: &mut SemanticGeometry) -> Option<&mut Point3> {
    match geometry {
        SemanticGeometry::Line { start, .. } => Some(start),
        _ => None,
    }
}

pub fn end_point_mut(geometry: &mut SemanticGeometry) -> Option<&mut Point3> {
    match geometry {
        SemanticGeometry::Line { end, .. } => Some(end),
        _ => None,
    }
}

pub fn center_point_mut(geometry: &mut SemanticGeometry) -> Option<&mut Point3> {
    match geometry {
        SemanticGeometry::Circle { center, .. }
        | SemanticGeometry::Arc { center, .. }
        | SemanticGeometry::Ellipse { center, .. } => Some(center),
        SemanticGeometry::Point(point) => Some(point),
        _ => None,
    }
}

pub fn normal_point_mut(geometry: &mut SemanticGeometry) -> Option<&mut Point3> {
    match geometry {
        SemanticGeometry::Circle { normal, .. }
        | SemanticGeometry::Arc { normal, .. }
        | SemanticGeometry::Ellipse { normal, .. } => Some(normal),
        _ => None,
    }
}

pub fn anchor_point_mut(geometry: &mut SemanticGeometry) -> Option<&mut Point3> {
    match geometry {
        SemanticGeometry::Point(point) => Some(point),
        SemanticGeometry::Text { position, .. } => Some(position),
        _ => None,
    }
}

fn parse_color(value: &SqlValue) -> CadResult<EntityColor> {
    let SqlValue::Text(text) = value else {
        return Err(SqlError::BadValue.refusal("color must be text"));
    };
    let text = text.trim();
    if text.eq_ignore_ascii_case("bylayer") {
        return Ok(EntityColor::ByLayer);
    }
    if text.eq_ignore_ascii_case("byblock") {
        return Ok(EntityColor::ByBlock);
    }
    if let Some(rgb) = parse_hex(text) {
        return Ok(EntityColor::Explicit(rgb));
    }
    let rgb = match text.to_ascii_lowercase().as_str() {
        "red" => [255, 0, 0],
        "green" => [0, 255, 0],
        "blue" => [0, 0, 255],
        "yellow" => [255, 255, 0],
        "cyan" => [0, 255, 255],
        "magenta" => [255, 0, 255],
        "white" => [255, 255, 255],
        "black" => [0, 0, 0],
        "gray" | "grey" => [128, 128, 128],
        _ => {
            return Err(SqlError::BadValue.refusal(format!(
                "unknown color '{text}' (use byLayer, byBlock, #rrggbb or a name)"
            )))
        }
    };
    Ok(EntityColor::Explicit(rgb))
}

fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let hex = text.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    Some([
        ((value >> 16) & 0xff) as u8,
        ((value >> 8) & 0xff) as u8,
        (value & 0xff) as u8,
    ])
}

fn parse_linetype(drawing: &DrawingDatabase, value: &SqlValue) -> CadResult<EntityLineType> {
    let SqlValue::Text(text) = value else {
        return Err(SqlError::BadValue.refusal("linetype must be text"));
    };
    if text.eq_ignore_ascii_case("bylayer") {
        return Ok(EntityLineType::ByLayer);
    }
    if text.eq_ignore_ascii_case("byblock") {
        return Ok(EntityLineType::ByBlock);
    }
    let row = drawing
        .linetypes()
        .find(|row| row.name.eq_ignore_ascii_case(text.trim()))
        .ok_or_else(|| SqlError::BadValue.refusal(format!("unknown linetype '{text}'")))?;
    Ok(EntityLineType::Explicit {
        name: row.name.clone(),
        pattern: row.pattern.clone(),
        scale: 1.0,
    })
}

fn parse_lineweight(value: &SqlValue) -> CadResult<EntityLineWeight> {
    let text = value
        .as_text()
        .ok_or_else(|| SqlError::BadValue.refusal("lineweight must be text or a number"))?;
    if text.eq_ignore_ascii_case("bylayer") {
        return Ok(EntityLineWeight::ByLayer);
    }
    if text.eq_ignore_ascii_case("byblock") {
        return Ok(EntityLineWeight::ByBlock);
    }
    if text.eq_ignore_ascii_case("default") {
        return Ok(EntityLineWeight::Default);
    }
    let weight = text
        .parse::<f32>()
        .ok()
        .filter(|value| value.is_finite() && *value >= 0.0)
        .ok_or_else(|| SqlError::BadValue.refusal("lineweight must be >= 0 mm"))?;
    Ok(EntityLineWeight::Explicit(weight))
}

fn parse_transparency(value: &SqlValue) -> CadResult<EntityTransparency> {
    if let Some(text) = value.as_text() {
        if text.eq_ignore_ascii_case("bylayer") {
            return Ok(EntityTransparency::ByLayer);
        }
        if text.eq_ignore_ascii_case("byblock") {
            return Ok(EntityTransparency::ByBlock);
        }
    }
    let opacity = value
        .as_number()
        .ok_or_else(|| SqlError::BadValue.refusal("transparency must be 0..1 or byLayer"))?;
    if !(0.0..=1.0).contains(&opacity) {
        return Err(SqlError::BadValue.refusal("transparency must be between 0 and 1"));
    }
    Ok(EntityTransparency::Explicit(opacity as f32))
}
