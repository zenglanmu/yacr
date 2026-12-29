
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
