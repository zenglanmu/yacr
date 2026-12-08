//! Row projections for the read-only domain tables.

use std::collections::BTreeMap;

use cad_db::{
    BimDefinition, BimElement, BimEvidence, BimKey, BimRelation, BimValue, BoundsAccumulator,
    BoundsSource, DrawingDatabase, FeatureOperation,
};
use cad_domain::param::ParamKind;
use cad_domain::scene::SceneVisualStyle;
use cad_domain::{CadResult, EntityId, SpaceId};
use serde_json::{json, Value};

use super::catalog;
use super::tables::{space_name, Row, Table};
use super::SqlValue;
use crate::SessionState;

type Values = Vec<(&'static str, SqlValue)>;

fn row(values: Values) -> Row {
    Row {
        values: values
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect::<BTreeMap<_, _>>(),
    }
}

fn text(value: impl Into<String>) -> SqlValue {
    SqlValue::Text(value.into())
}

fn opt_text(value: Option<impl Into<String>>) -> SqlValue {
    value.map(|value| text(value)).unwrap_or(SqlValue::Null)
}

fn int(value: impl Into<i64>) -> SqlValue {
    SqlValue::Integer(value.into())
}

fn real(value: f64) -> SqlValue {
    SqlValue::Real(value)
}

fn opt_real(value: Option<f64>) -> SqlValue {
    value.map(real).unwrap_or(SqlValue::Null)
}

fn boolean(value: bool) -> SqlValue {
    SqlValue::Bool(value)
}

fn hex(color: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

fn ids_json(ids: &[EntityId]) -> String {
    json!(ids.iter().map(|id| id.0).collect::<Vec<_>>()).to_string()
}

fn bim_value_json(value: &BimValue) -> Value {
    match value {
        BimValue::Text(value) => json!(value),
        BimValue::Real {
            value,
            ifc_type,
            unit,
        } => json!({"value": value, "ifc_type": ifc_type, "unit": unit}),
        BimValue::Integer(value) => json!(value),
        BimValue::Bool(value) => json!(value),
        BimValue::Null => Value::Null,
    }
}

fn psets_json(psets: &[cad_db::BimPropertySet]) -> String {
    let rows = psets
        .iter()
        .map(|set| {
            let properties = set
                .properties
                .iter()
                .map(|property| (property.name.clone(), bim_value_json(&property.value)))
                .collect::<serde_json::Map<_, _>>();
            json!({"name": set.name, "properties": properties})
        })
        .collect::<Vec<_>>();
    json!(rows).to_string()
}

fn key_text(key: &BimKey) -> String {
    match key {
        BimKey::Source {
            connector,
            document_id,
            id,
        } => format!("source:{connector}:{document_id}:{id}"),
        BimKey::Entity(id) => format!("entity:{}", id.0),
    }
}

fn key_kind(key: &BimKey) -> &'static str {
    match key {
        BimKey::Source { .. } => "source",
        BimKey::Entity(_) => "entity",
    }
}

fn space(drawing: &DrawingDatabase, space: &SpaceId) -> SqlValue {
    text(space_name(drawing, space))
}

fn projection(camera: &cad_domain::view::ViewCamera) -> SqlValue {
    match camera.projection {
        cad_domain::view::ViewProjection::Orthographic { .. } => text("orthographic"),
        cad_domain::view::ViewProjection::Perspective { .. } => text("perspective"),
    }
}

fn scene_style(style: SceneVisualStyle) -> SqlValue {
    text(style.token())
}

fn param_kind(kind: ParamKind) -> SqlValue {
    text(kind.token())
}

pub fn rows(
    drawing: &DrawingDatabase,
    session: &SessionState,
    table: Table,
) -> CadResult<Vec<Row>> {
    match table {
        Table::BimElements => Ok(bim_elements(drawing)),
        Table::BimDefinitions => Ok(bim_definitions(drawing)),
        Table::BimRelations => Ok(bim_relations(drawing)),
        Table::Params => params(drawing),
        Table::Materials => Ok(materials(drawing)),
        Table::Scenes => Ok(scenes(drawing)),
        Table::Groups => Ok(groups(drawing)),
        Table::NamedViews => Ok(named_views(drawing)),
        Table::Guides => Ok(guides(drawing)),
        Table::Sections => Ok(sections(drawing)),
        Table::Constraints => Ok(constraints(session)),
        Table::Mates => Ok(mates(session)),
        Table::Features => Ok(features(session)),
        Table::DrawingBom => Ok(drawing_bom(session)),
        Table::WeldmentMembers => Ok(weldment_members(session)),
        Table::WeldmentCaps => Ok(weldment_caps(session)),
        Table::WeldmentGussets => Ok(weldment_gussets(session)),
        Table::WeldmentWelds => Ok(weldment_welds(session)),
        Table::WeldProfiles => Ok(weld_profiles(session)),
        Table::WeldSymbols => Ok(weld_symbols(session)),
        Table::SqlTables => Ok(sql_tables()),
        Table::SqlColumns => Ok(sql_columns()),
        Table::EntityBounds => Ok(entity_bounds(drawing)),
        Table::DrawingBounds => Ok(drawing_bounds(drawing)),
        other => {
            Err(super::SqlError::Invariant
                .refusal(format!("table {other:?} is not a domain table")))
        }
    }
}

fn bim_elements(drawing: &DrawingDatabase) -> Vec<Row> {
    drawing
        .bim_elements()
        .iter()
        .map(|(entity, element)| {
            row(vec![
                ("entity", int(entity.0 as i64)),
                ("category", opt_text(element.category.clone())),
                ("name", opt_text(element.name.clone())),
                ("connector", text(element.source.connector.clone())),
                (
                    "source_document",
                    opt_text(element.source.document_id.clone()),
                ),
                ("source_id", opt_text(element.source.id.clone())),
                ("native_id", opt_text(element.source.native_id.clone())),
                ("level", opt_text(element.level.clone())),
                ("element_type", opt_text(element.element_type.clone())),
                ("material", opt_text(element.material.clone())),
                ("evidence", text(element.evidence.as_str())),
                ("psets", text(psets_json(&element.psets))),
            ])
        })
        .collect()
}

fn bim_definitions(drawing: &DrawingDatabase) -> Vec<Row> {
    drawing
        .bim_definitions()
        .iter()
        .map(|definition| match definition {
            BimDefinition::Level {
                id,
                name,
                elevation,
                source,
                evidence,
            } => definition_row(
                id,
                "level",
                name,
                *elevation,
                None,
                None,
                source,
                *evidence,
                &[],
            ),
            BimDefinition::Type {
                id,
                name,
                class,
                category,
                psets,
                source,
                evidence,
            } => definition_row(
                id,
                "type",
                name,
                None,
                class.clone(),
                category.clone(),
                source,
                *evidence,
                psets,
            ),
            BimDefinition::Material {
                id,
                name,
                source,
                evidence,
            } => definition_row(
                id,
                "material",
                name,
                None,
                None,
                None,
                source,
                *evidence,
                &[],
            ),
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn definition_row(
    id: &str,
    kind: &str,
    name: &str,
    elevation: Option<f64>,
    class: Option<String>,
    category: Option<String>,
    source: &cad_db::BimSource,
    evidence: BimEvidence,
    psets: &[cad_db::BimPropertySet],
) -> Row {
    row(vec![
        ("id", text(id)),
        ("kind", text(kind)),
        ("name", text(name)),
        ("elevation", opt_real(elevation)),
        ("class", opt_text(class)),
        ("category", opt_text(category)),
        ("connector", text(source.connector.clone())),
        ("source_document", opt_text(source.document_id.clone())),
        ("source_id", opt_text(source.id.clone())),
        ("native_id", opt_text(source.native_id.clone())),
        ("evidence", text(evidence.as_str())),
        ("psets", text(psets_json(psets))),
    ])
}

fn bim_relations(drawing: &DrawingDatabase) -> Vec<Row> {
    drawing.bim_relations().iter().map(relation_row).collect()
}

fn relation_row(relation: &BimRelation) -> Row {
    row(vec![
        ("kind", text(relation.kind.as_token())),
        ("parent_kind", text(key_kind(&relation.parent))),
        ("parent", text(key_text(&relation.parent))),
        ("child_kind", text(key_kind(&relation.child))),
        ("child", text(key_text(&relation.child))),
        (
            "source_kind",
            relation
                .source
                .as_ref()
                .map(|source| text(key_kind(source)))
                .unwrap_or(SqlValue::Null),
        ),
        (
            "source",
            relation
                .source
                .as_ref()
                .map(|source| text(key_text(source)))
                .unwrap_or(SqlValue::Null),
        ),
        ("label", opt_text(relation.label.clone())),
    ])
}

fn params(drawing: &DrawingDatabase) -> CadResult<Vec<Row>> {
    let values = drawing.param_values()?;
    Ok(drawing
        .parameters()
        .rows()
        .map(|param| {
            let value = values.get(param.seq).map(|value| value.value);
            row(vec![
                ("seq", int(param.seq.0 as i64)),
                ("name", text(param.name.clone())),
                ("kind", param_kind(param.kind)),
                (
                    "unit",
                    param
                        .unit
                        .map(|unit| text(unit.token()))
                        .unwrap_or(SqlValue::Null),
                ),
                ("value", opt_real(value)),
            ])
        })
        .collect())
}

fn materials(drawing: &DrawingDatabase) -> Vec<Row> {
    drawing
        .materials()
        .iter()
        .map(|material| {
            row(vec![
                ("seq", int(material.seq.0 as i64)),
                ("name", text(material.name.clone())),
                ("color", text(hex(material.color))),
                ("transparency", real(material.transparency)),
                ("texture", opt_text(material.texture.clone())),
            ])
        })
        .collect()
}

fn scenes(drawing: &DrawingDatabase) -> Vec<Row> {
    drawing
        .scenes()
        .scenes()
        .map(|scene| {
            let section = scene.section.flatten();
            row(vec![
                ("name", text(scene.view.name.clone())),
                ("style", scene_style(scene.style)),
                ("space", space(drawing, &scene.view.space)),
                ("is_3d", boolean(scene.view.is_3d)),
                (
                    "tags",
                    int(scene.tags.as_ref().map_or(0, |tags| tags.len()) as i64),
                ),
                (
                    "hidden",
                    int(scene.hidden.as_ref().map_or(0, |hidden| hidden.len()) as i64),
                ),
                (
                    "soften",
                    int(scene.soften.as_ref().map_or(0, |soften| soften.len()) as i64),
                ),
                (
                    "section_active",
                    boolean(section.as_ref().is_some_and(|plane| plane.active)),
                ),
                (
                    "section_origin_x",
                    opt_real(section.as_ref().map(|plane| plane.origin.x)),
                ),
                (
                    "section_origin_y",
                    opt_real(section.as_ref().map(|plane| plane.origin.y)),
                ),
                (
                    "section_origin_z",
                    opt_real(section.as_ref().map(|plane| plane.origin.z)),
                ),
                (
                    "section_normal_x",
                    opt_real(section.as_ref().map(|plane| plane.normal.x)),
                ),
                (
                    "section_normal_y",
                    opt_real(section.as_ref().map(|plane| plane.normal.y)),
                ),
                (
                    "section_normal_z",
                    opt_real(section.as_ref().map(|plane| plane.normal.z)),
                ),
            ])
        })
        .collect()
}

fn groups(drawing: &DrawingDatabase) -> Vec<Row> {
    drawing
        .groups()
        .map(|group| {
            row(vec![
                ("seq", int(group.seq.0 as i64)),
                ("name", text(group.name.clone())),
                ("description", text(group.description.clone())),
                ("selectable", boolean(group.selectable)),
                ("members", text(ids_json(&group.members))),
            ])
        })
        .collect()
}

fn named_views(drawing: &DrawingDatabase) -> Vec<Row> {
    drawing
        .named_views()
        .views()
        .map(|view| {
            let camera = &view.camera;
            row(vec![
                ("name", text(view.name.clone())),
                ("space", space(drawing, &view.space)),
                ("is_3d", boolean(view.is_3d)),
                ("projection", projection(camera)),
                ("eye_x", real(camera.eye.x)),
                ("eye_y", real(camera.eye.y)),
                ("eye_z", real(camera.eye.z)),
                ("target_x", real(camera.target.x)),
                ("target_y", real(camera.target.y)),
                ("target_z", real(camera.target.z)),
                ("up_x", real(camera.up.x)),
                ("up_y", real(camera.up.y)),
                ("up_z", real(camera.up.z)),
            ])
        })
        .collect()
}

fn guides(drawing: &DrawingDatabase) -> Vec<Row> {
    let table = drawing.guides();
    let style = table.style();
    table
        .guides()
        .iter()
        .enumerate()
        .map(|(index, guide)| {
            let (kind, point, direction) = match guide {
                cad_domain::guide::Guide::Line(line) => ("line", line.point, Some(line.direction)),
                cad_domain::guide::Guide::Point(point) => ("point", point.point, None),
            };
            row(vec![
                ("index", int(index as i64)),
                ("kind", text(kind)),
                ("point_x", real(point.x)),
                ("point_y", real(point.y)),
                ("point_z", real(point.z)),
                (
                    "direction_x",
                    direction
                        .map(|direction| real(direction.x))
                        .unwrap_or(SqlValue::Null),
                ),
                (
                    "direction_y",
                    direction
                        .map(|direction| real(direction.y))
                        .unwrap_or(SqlValue::Null),
                ),
                (
                    "direction_z",
                    direction
                        .map(|direction| real(direction.z))
                        .unwrap_or(SqlValue::Null),
                ),
                ("color", text(hex(style.color))),
                ("dashed", boolean(style.dashed)),
            ])
        })
        .collect()
}

fn sections(drawing: &DrawingDatabase) -> Vec<Row> {
    drawing
        .section_plane()
        .map(|plane| {
            vec![row(vec![
                ("origin_x", real(plane.origin.x)),
                ("origin_y", real(plane.origin.y)),
                ("origin_z", real(plane.origin.z)),
                ("normal_x", real(plane.normal.x)),
                ("normal_y", real(plane.normal.y)),
                ("normal_z", real(plane.normal.z)),
                ("active", boolean(plane.active)),
            ])]
        })
        .unwrap_or_default()
}

fn constraints(session: &SessionState) -> Vec<Row> {
    session
        .constraint_relations
        .iter()
        .enumerate()
        .map(|(index, constraint)| {
            row(vec![
                ("index", int(index as i64)),
                ("kind", text(constraint.kind.token())),
                ("entities", text(ids_json(&constraint.entities))),
                ("value", opt_real(constraint.value)),
            ])
        })
        .collect()
}

fn mates(session: &SessionState) -> Vec<Row> {
    session
        .assembly_mates
        .iter()
        .enumerate()
        .map(|(index, mate)| {
            row(vec![
                ("index", int(index as i64)),
                ("kind", text(mate.kind.token())),
                ("components", text(ids_json(&mate.components))),
                ("value", opt_real(mate.value)),
                ("sub_elements", text(json!(mate.sub_elements).to_string())),
            ])
        })
        .collect()
}

fn features(session: &SessionState) -> Vec<Row> {
    session
        .feature_history
        .iter()
        .map(|feature| {
            row(vec![
                ("order", int(feature.order as i64)),
                ("operation", text(feature.operation.as_token())),
                ("target", int(feature.target.0 as i64)),
                ("inputs", text(ids_json(&feature.inputs))),
                ("value", opt_real(feature.value)),
                ("suppressed", boolean(feature.suppressed)),
            ])
        })
        .collect()
}

fn drawing_bom(session: &SessionState) -> Vec<Row> {
    let mut rows = Vec::new();
    for table in &session.drawing_bom {
        for bom in &table.rows {
            rows.push(row(vec![
                ("sheet", int(table.sheet.0 as i64)),
                ("rollup", boolean(table.rollup)),
                ("item", int(bom.item as i64)),
                ("part", text(bom.part.clone())),
                ("quantity", int(bom.quantity as i64)),
                ("values", text(json!(bom.values).to_string())),
            ]));
        }
    }
    rows
}

fn weldment_members(session: &SessionState) -> Vec<Row> {
    session
        .weldment_members
        .iter()
        .map(|member| {
            row(vec![
                ("entity", int(member.entity.0 as i64)),
                ("line", int(member.line.0 as i64)),
                ("size", real(member.size)),
                ("profile", opt_text(member.profile.clone())),
                ("end_trim", opt_real(member.end_trim)),
            ])
        })
        .collect()
}

fn weldment_caps(session: &SessionState) -> Vec<Row> {
    session
        .weldment_caps
        .iter()
        .map(|cap| {
            row(vec![
                ("entity", int(cap.entity.0 as i64)),
                ("member", int(cap.member.0 as i64)),
                ("thickness", real(cap.thickness)),
            ])
        })
        .collect()
}

fn weldment_gussets(session: &SessionState) -> Vec<Row> {
    session
        .weldment_gussets
        .iter()
        .map(|gusset| {
            row(vec![
                ("entity", int(gusset.entity.0 as i64)),
                ("member_a", int(gusset.member_a.0 as i64)),
                ("member_b", int(gusset.member_b.0 as i64)),
                ("height", real(gusset.height)),
                ("thickness", real(gusset.thickness)),
            ])
        })
        .collect()
}

fn weldment_welds(session: &SessionState) -> Vec<Row> {
    session
        .weldment_welds
        .iter()
        .map(|weld| {
            row(vec![
                ("entity", int(weld.entity.0 as i64)),
                ("member_a", int(weld.member_a.0 as i64)),
                ("member_b", int(weld.member_b.0 as i64)),
                ("leg", real(weld.leg)),
                ("length", real(weld.length)),
            ])
        })
        .collect()
}

fn weld_profiles(session: &SessionState) -> Vec<Row> {
    session
        .weld_profiles
        .iter()
        .map(|profile| {
            row(vec![
                ("name", text(profile.name.clone())),
                ("width", real(profile.width)),
                ("height", real(profile.height)),
                ("wall", opt_real(profile.wall)),
            ])
        })
        .collect()
}

fn weld_symbols(session: &SessionState) -> Vec<Row> {
    session
        .weld_symbols
        .iter()
        .map(|symbol| {
            row(vec![
                ("member", int(symbol.member.0 as i64)),
                ("kind", text(symbol.kind.clone())),
                ("length", real(symbol.length)),
                ("angle", real(symbol.angle)),
            ])
        })
        .collect()
}

fn entity_bounds(drawing: &DrawingDatabase) -> Vec<Row> {
    drawing
        .entities()
        .map(|entity| {
            let mut accumulator = BoundsAccumulator::new();
            accumulator.add_geometry(&entity.geometry);
            let bounds = accumulator.finish();
            let (bounded, min, max) = match bounds {
                Some((min, max)) => (true, Some(min), Some(max)),
                None => (false, None, None),
            };
            row(vec![
                ("entity", int(entity.id.0 as i64)),
                ("space", text(space_name(drawing, &entity.space))),
                ("bounded", boolean(bounded)),
                ("min_x", opt_real(min.map(|point| point.x))),
                ("min_y", opt_real(min.map(|point| point.y))),
                ("min_z", opt_real(min.map(|point| point.z))),
                ("max_x", opt_real(max.map(|point| point.x))),
                ("max_y", opt_real(max.map(|point| point.y))),
                ("max_z", opt_real(max.map(|point| point.z))),
            ])
        })
        .collect()
}

fn drawing_bounds(drawing: &DrawingDatabase) -> Vec<Row> {
    let (bounds, source) = drawing.bounds_with_source();
    let (bounded, min, max) = match bounds {
        Some((min, max)) => (true, Some(min), Some(max)),
        None => (false, None, None),
    };
    vec![row(vec![
        ("bounded", boolean(bounded)),
        ("cached", boolean(source == BoundsSource::Cached)),
        ("revision", int(drawing.revision().0 as i64)),
        ("min_x", opt_real(min.map(|point| point.x))),
        ("min_y", opt_real(min.map(|point| point.y))),
        ("min_z", opt_real(min.map(|point| point.z))),
        ("max_x", opt_real(max.map(|point| point.x))),
        ("max_y", opt_real(max.map(|point| point.y))),
        ("max_z", opt_real(max.map(|point| point.z))),
    ])]
}

fn sql_tables() -> Vec<Row> {
    catalog::TABLES
        .iter()
        .map(|table| {
            row(vec![
                ("name", text(table.name)),
                ("domain", text(table.domain)),
                (
                    "writable",
                    boolean(table.writability == catalog::Writability::InsertUpdateDelete),
                ),
                ("columns", int(table.columns.len() as i64)),
            ])
        })
        .collect()
}

fn sql_columns() -> Vec<Row> {
    let mut rows = Vec::new();
    for table in catalog::TABLES {
        for (index, column) in table.columns.iter().enumerate() {
            rows.push(row(vec![
                ("table_name", text(table.name)),
                ("column", text(column.name)),
                ("type", text(column.ty.wire())),
                ("nullable", boolean(column.nullable)),
                ("update", boolean(column.update)),
                ("insert", boolean(column.insert)),
                ("generated", boolean(column.generated)),
                ("primary_key", boolean(index == table.primary_key)),
            ]));
        }
    }
    rows
}
