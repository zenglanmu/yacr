/// One block definition (`cad_status.blocks[]`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBlockStatus {
    /// The stored table name, or `None` for a definition without metadata.
    pub name: Option<String>,
    /// The definition's real member count (`BlockDefinition::entities`).
    pub member_count: u64,
    /// The stored insertion base point, or `None` when the block has no metadata.
    pub base_point: Option<[f64; 3]>,
    /// Read-only dynamic-block parameter **definition** values in source order
    /// (no sample INSERT state is overlaid; per-reference values are projected
    /// on `blockAttributes.selectedInsert.dynamicParameters`). Omitted when
    /// empty so an ordinary block keeps the pre-existing wire shape.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dynamic_parameters: Vec<CadDynamicBlockParameterStatus>,
}

/// One scalar value of a dynamic-block property on the wire.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum CadDynamicBlockParameterValue {
    /// A finite real value (upstream type code 1).
    Real { value: f64 },
    /// A text value (upstream type code 5).
    Text { value: String },
    /// A signed integer value (upstream type codes 2 and 3).
    Integer { value: i64 },
    /// The source carried no scalar value this build can show.
    Empty,
}

/// One read-only dynamic-block property (`cad_status.blocks[].dynamicParameters[]`).
///
/// Projected at import time from acadrust 0.7.0's dynamic properties. The
/// values are informational: there is no action evaluation and no edit path.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadDynamicBlockParameterStatus {
    pub name: String,
    pub description: String,
    /// Source value type code: `1` real, `2` long, `3` short, `5` text.
    pub type_code: i16,
    /// Source unit code: `0` unitless, `1` angle (radians), `2` distance,
    /// `3` area.
    pub units: i16,
    pub value: CadDynamicBlockParameterValue,
    pub allowed_values: Vec<CadDynamicBlockParameterValue>,
    pub read_only: bool,
    pub show: bool,
    pub visible: bool,
    /// Source parameter object handle, when the source reported one.
    pub parameter_handle: Option<u64>,
    /// `true` when the source entry was only partly resolved (for example a
    /// declarative lookup with no action); the value is not guessed.
    pub source_unresolved: bool,
}

/// One member reference of a session group; ids stay strings so a `u128` entity
/// id never loses precision in JavaScript.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadGroupMember {
    /// The entity id as a decimal string.
    pub entity_id: String,
    /// The nested `INSERT` chain, root first; empty for a top-level entity.
    pub instance_path: Vec<String>,
}

/// One session-only entity group (`cad_status.groups[]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadGroupStatus {
    /// The stored group name.
    pub name: String,
    /// The captured member count (`members.len()`).
    pub member_count: u64,
    /// The captured references, in capture order and unique by `SelectionRef`.
    pub members: Vec<CadGroupMember>,
}

/// One image clip boundary summary (the full polygon is not needed to list it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadImageClipStatus {
    /// The stored vertex count (`2` is the rectangle form).
    pub vertex_count: u64,
    /// Whether the boundary keeps the inside (`true`) or the outside (`false`).
    pub inside: bool,
}

/// The stored display transfer of one raster `IMAGE` (`cad_status.images[].adjust`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadImageAdjustStatus {
    /// `0..=100`; `50` is neutral.
    pub brightness: u8,
    /// `0..=100`; `50` is neutral.
    pub contrast: u8,
    /// `0..=100`; `0` is opaque, `100` fades into the background.
    pub fade: u8,
    /// Whether the renderer converts the sampled colour to luma first.
    pub monochrome: bool,
}

/// One raster `IMAGE` entity (`cad_status.images[]`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadImageStatus {
    /// The entity id as a decimal string.
    pub id: String,
    /// Stable space key: `model`, `paper` or `block`.
    pub space: String,
    /// The layout/block id for `paper`/`block`, `None` for model space.
    pub space_id: Option<u128>,
    /// The logical resource key stored on the entity, if any.
    pub file: Option<String>,
    /// Pixel size (`(width, height)`) as stored.
    pub pixels: [f64; 2],
    /// The entity's stored visibility flag.
    pub visible: bool,
    /// The stored clip boundary summary, or `None` when the image is unclipped.
    pub clip: Option<CadImageClipStatus>,
    /// The stored display transfer (`IMAGEADJUST` writes these fields).
    pub adjust: CadImageAdjustStatus,
}

impl CadBlockStatus {
    /// Project one authoritative definition plus its optional metadata.
    pub(crate) fn from_definition(
        definition: &cad_db::BlockDefinition,
        metadata: Option<&cad_db::BlockMetadata>,
        parameters: &[cad_db::DynamicBlockParameter],
    ) -> Self {
        Self {
            name: metadata.map(|row| row.name.clone()),
            member_count: definition.entities.len() as u64,
            base_point: metadata.map(|row| [row.base_point.x, row.base_point.y, row.base_point.z]),
            dynamic_parameters: parameters
                .iter()
                .map(CadDynamicBlockParameterStatus::from_parameter)
                .collect(),
        }
    }
}

impl CadDynamicBlockParameterStatus {
    pub(crate) fn from_parameter(parameter: &cad_db::DynamicBlockParameter) -> Self {
        let value = |value: &cad_db::DynamicBlockParameterValue| match value {
            cad_db::DynamicBlockParameterValue::Real(value) => {
                CadDynamicBlockParameterValue::Real { value: *value }
            }
            cad_db::DynamicBlockParameterValue::Text(value) => {
                CadDynamicBlockParameterValue::Text {
                    value: value.clone(),
                }
            }
            cad_db::DynamicBlockParameterValue::Integer(value) => {
                CadDynamicBlockParameterValue::Integer { value: *value }
            }
            cad_db::DynamicBlockParameterValue::Empty => CadDynamicBlockParameterValue::Empty,
        };
        Self {
            name: parameter.name.clone(),
            description: parameter.description.clone(),
            type_code: parameter.type_code,
            units: parameter.units,
            value: value(&parameter.value),
            allowed_values: parameter.allowed_values.iter().map(value).collect(),
            read_only: parameter.read_only,
            show: parameter.show,
            visible: parameter.visible,
            parameter_handle: parameter.parameter_handle,
            source_unresolved: parameter.source_unresolved,
        }
    }
}

impl CadGroupStatus {
    /// Project one persisted group row verbatim.
    pub(crate) fn from_group(group: &cad_db::GroupRow) -> Self {
        Self {
            name: group.name.clone(),
            member_count: group.members.len() as u64,
            members: group
                .members
                .iter()
                .map(|member| CadGroupMember {
                    entity_id: member.0.to_string(),
                    // A persisted group stores an entity handle, not an instance
                    // path; the wire keeps the field for shape compatibility.
                    instance_path: Vec::new(),
                })
                .collect(),
        }
    }
}

impl CadImageStatus {
    /// Project one image entity; the caller has already matched the geometry.
    pub(crate) fn from_entity(
        id: cad_domain::EntityId,
        space: &SpaceId,
        file: &Option<String>,
        pixels: [f64; 2],
        visible: bool,
        clip: Option<&ImageClip>,
        adjust: cad_domain::ImageAdjust,
    ) -> Self {
        let (space_key, space_id) = match space {
            SpaceId::Model => ("model", None),
            SpaceId::Paper(layout) => ("paper", Some(layout.0)),
            SpaceId::Block(block) => ("block", Some(block.0)),
        };
        Self {
            id: id.0.to_string(),
            space: space_key.to_string(),
            space_id,
            file: file.clone(),
            pixels,
            visible,
            clip: clip.map(|clip| CadImageClipStatus {
                vertex_count: clip.vertices.len() as u64,
                inside: clip.inside,
            }),
            adjust: CadImageAdjustStatus {
                brightness: adjust.brightness,
                contrast: adjust.contrast,
                fade: adjust.fade,
                monochrome: adjust.monochrome,
            },
        }
    }
}

/// One imported source view/sheet/viewport (`cad_status.sourceSurfaces[]`).
///
/// These are **source facts**, not Yacr named views. A 3D camera-bearing row can
/// point at a named view through `restore`; a plan/section/drafting row can carry
/// a derived 2D camera and work plane (`hasView`, applied through `VIEWSOURCE`).
/// `kind` is `view`, `sheet` or `viewport`; `parent` is the owning sheet's source
/// id for a viewport. `hasCamera` only says the source record had a readable
/// camera; it is not by itself a restorable camera.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadSourceSurfaceStatus {
    pub id: u64,
    pub kind: String,
    pub name: String,
    pub number: Option<String>,
    pub parent: Option<u64>,
    pub class: Option<String>,
    #[serde(rename = "is3d")]
    pub is_3d: Option<bool>,
    pub has_camera: bool,
    pub source: String,
    /// The named view a camera-bearing source row can restore, when one was
    /// created. `null` means the row is informational only.
    pub restore: Option<String>,
    /// Whether the row carries a derived 2D camera/work plane restorable
    /// through `VIEWSOURCE` (plan/section/drafting views). `false` means the
    /// row has no camera to restore.
    pub has_view: bool,
}

/// One native level (`LEVEL`/`LEVELEDIT`), for the BIM level manager.
///
/// The rows are read from the document's own `level` BIM elements and their
/// `Level Data` psets; they are not a second level store. Sorted by elevation,
/// then name. An element without a readable `Name`/`Elevation` is skipped rather
/// than projected with a guessed value.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadLevelStatus {
    pub name: String,
    pub elevation: f64,
    /// The connector token: `native` for a `LEVEL` datum, or the source
    /// connector (`rvt`, `ifc`, …) for an imported level definition.
    pub source: String,
    /// `true` for a native level datum (the `LEVELEDIT` target); `false` for an
    /// imported definition row, which has no datum entity and is read-only here.
    pub editable: bool,
}

impl CadLevelStatus {
    /// One native `level` element, or `None` for a different category or a
    /// missing/malformed `Level Data` pset.
    pub(crate) fn from_element(element: &cad_db::BimElement) -> Option<Self> {
        if element.category.as_deref() != Some("level") {
            return None;
        }
        let name = pset_text(element, "Level Data", "Name")?;
        if name.trim().is_empty() {
            return None;
        }
        let elevation = pset_real(element, "Level Data", "Elevation")?;
        if !elevation.is_finite() {
            return None;
        }
        Some(Self {
            name: name.to_string(),
            elevation,
            source: "native".into(),
            editable: true,
        })
    }

    /// One imported level definition (`tables/bim-definitions.json`).
    ///
    /// Imported levels are shared definition rows referenced by BIM elements,
    /// not native datum entities. They are listed read-only: there is no LINE /
    /// TEXT to move, and the imported preview geometry carries no per-level
    /// transform, so an edit could only change metadata.
    pub(crate) fn from_definition(definition: &cad_db::BimDefinition) -> Option<Self> {
        let cad_db::BimDefinition::Level {
            name,
            elevation: Some(elevation),
            source,
            ..
        } = definition
        else {
            return None;
        };
        if name.trim().is_empty() || !elevation.is_finite() {
            return None;
        }
        let connector = source.connector.trim();
        Some(Self {
            name: name.clone(),
            elevation: *elevation,
            source: if connector.is_empty() {
                "imported".into()
            } else {
                connector.to_string()
            },
            editable: false,
        })
    }
}

/// One projected property of a BIM family type (`cad_status.bimFamilies[].types[].parameters[]`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBimFamilyParameterStatus {
    /// The property set name (everything except the synthetic `Family` set).
    pub group: String,
    /// The property name inside that set.
    pub name: String,
    /// The display string: text as stored, a real with its unit when declared,
    /// an integer, or `true`/`false`. Explicit nulls are omitted.
    pub value: String,
}

/// One type row of a BIM family (`cad_status.bimFamilies[].types[]`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBimFamilyTypeStatus {
    /// The `type:` definition id elements reference.
    pub id: String,
    /// The type display name.
    pub name: String,
    /// The element category the type applies to, when declared.
    pub category: Option<String>,
    /// The source class (`IfcWallType`, …), when declared.
    pub class: Option<String>,
    /// The connector token (or `"unknown"` when the source connector is empty).
    pub source: String,
    /// How many `bim_element` rows reference this type as their `element_type`.
    pub instance_count: u64,
    /// The total non-null property count across all psets except `Family`.
    pub parameter_count: u64,
    /// Non-null properties across all psets except `Family`, stored order,
    /// capped at 128 entries.
    pub parameters: Vec<CadBimFamilyParameterStatus>,
}

/// One BIM family row (`cad_status.bimFamilies[]`).
///
/// A family is the `Family/Name` text property of a `type:` definition, grouped
/// by `(source connector, family name)`. Types without a non-empty
/// `Family/Name` are excluded; nothing is invented.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBimFamilyStatus {
    pub name: String,
    /// The first non-empty type category in definition-id order.
    pub category: Option<String>,
    /// The grouping connector token (or `"unknown"` when empty).
    pub source: String,
    /// Types of this family, sorted by `(name, id)`.
    pub types: Vec<CadBimFamilyTypeStatus>,
}

/// Most parameters projected per BIM family type on the wire.
const BIM_FAMILY_PARAMETER_CAP: usize = 128;

impl CadBimFamilyStatus {
    /// Project every `type:` definition carrying a `Family/Name` text property.
    ///
    /// Pure read of the authoritative definition and element tables: sorted by
    /// `(name, source)`, types by `(name, id)`; no drawing is mutated.
    pub(crate) fn from_database(database: &cad_db::DrawingDatabase) -> Vec<CadBimFamilyStatus> {
        use std::collections::BTreeMap;
        let mut instance_counts: BTreeMap<&str, u64> = BTreeMap::new();
        for element in database.bim_elements().values() {
            if let Some(id) = element.element_type.as_deref() {
                *instance_counts.entry(id).or_default() += 1;
            }
        }
        struct FamilyGroup {
            name: String,
            source: String,
            category: Option<String>,
            types: Vec<CadBimFamilyTypeStatus>,
        }
        let mut groups: BTreeMap<(String, String), FamilyGroup> = BTreeMap::new();
        for definition in database.bim_definitions().iter() {
            let cad_db::BimDefinition::Type {
                id,
                name,
                class,
                category,
                psets,
                source,
                ..
            } = definition
            else {
                continue;
            };
            let Some(family_name) = family_name(psets) else {
                continue;
            };
            let connector = source.connector.trim();
            let source_token = if connector.is_empty() {
                "unknown"
            } else {
                connector
            };
            let mut parameters = Vec::new();
            let mut parameter_count = 0u64;
            for pset in psets {
                if pset.name == "Family" {
                    continue;
                }
                for property in &pset.properties {
                    let Some(value) = family_parameter_value(&property.value) else {
                        continue;
                    };
                    parameter_count += 1;
                    if parameters.len() < BIM_FAMILY_PARAMETER_CAP {
                        parameters.push(CadBimFamilyParameterStatus {
                            group: pset.name.clone(),
                            name: property.name.clone(),
                            value,
                        });
                    }
                }
            }
            let key = (source_token.to_string(), family_name.to_string());
            let group = groups.entry(key).or_insert_with(|| FamilyGroup {
                name: family_name.to_string(),
                source: source_token.to_string(),
                category: None,
                types: Vec::new(),
            });
            if group.category.is_none() {
                if let Some(category) = category.as_deref().filter(|value| !value.trim().is_empty())
                {
                    group.category = Some(category.to_string());
                }
            }
            group.types.push(CadBimFamilyTypeStatus {
                id: id.clone(),
                name: name.clone(),
                category: category.clone(),
                class: class.clone(),
                source: source_token.to_string(),
                instance_count: instance_counts.get(id.as_str()).copied().unwrap_or(0),
                parameter_count,
                parameters,
            });
        }
        let mut families: Vec<CadBimFamilyStatus> = groups
            .into_values()
            .map(|mut group| {
                group
                    .types
                    .sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
                CadBimFamilyStatus {
                    name: group.name,
                    category: group.category,
                    source: group.source,
                    types: group.types,
                }
            })
            .collect();
        families.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.source.cmp(&b.source)));
        families
    }
}

/// The `Family/Name` text value of a type definition, when non-empty.
fn family_name(psets: &[cad_db::BimPropertySet]) -> Option<&str> {
    for set in psets.iter().filter(|set| set.name == "Family") {
        for property in &set.properties {
            if property.name != "Name" {
                continue;
            }
            if let cad_db::BimValue::Text(text) = &property.value {
                if !text.trim().is_empty() {
                    return Some(text.as_str());
                }
            }
        }
    }
    None
}

/// Display string for one property value; `None` for an explicit null.
fn family_parameter_value(value: &cad_db::BimValue) -> Option<String> {
    match value {
        cad_db::BimValue::Text(text) => Some(text.clone()),
        cad_db::BimValue::Real { value, unit, .. } => {
            let mut text = format!("{value}");
            if let Some(unit) = unit.as_deref().filter(|unit| !unit.trim().is_empty()) {
                text.push(' ');
                text.push_str(unit);
            }
            Some(text)
        }
        cad_db::BimValue::Integer(value) => Some(value.to_string()),
        cad_db::BimValue::Bool(value) => Some(value.to_string()),
        cad_db::BimValue::Null => None,
    }
}

fn pset_text<'a>(element: &'a cad_db::BimElement, set: &str, name: &str) -> Option<&'a str> {
    element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)?
        .properties
        .iter()
        .find(|property| property.name == name)
        .and_then(|property| match &property.value {
            cad_db::BimValue::Text(text) => Some(text.as_str()),
            _ => None,
        })
}

fn pset_real(element: &cad_db::BimElement, set: &str, name: &str) -> Option<f64> {
    element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)?
        .properties
        .iter()
        .find(|property| property.name == name)
        .and_then(|property| match property.value {
            cad_db::BimValue::Real { value, .. } => Some(value),
            _ => None,
        })
}

#[cfg(test)]
mod dynamic_parameter_tests {
    use super::*;

    fn definition() -> cad_db::BlockDefinition {
        cad_db::BlockDefinition {
            id: cad_domain::BlockId(0),
            entities: vec![],
            dynamic_visibility: None,
        }
    }

    fn metadata() -> cad_db::BlockMetadata {
        cad_db::BlockMetadata {
            name: "DYN".into(),
            base_point: cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        }
    }

    #[test]
    fn dynamic_parameters_project_onto_the_block_status() {
        let parameters = vec![cad_db::DynamicBlockParameter {
            name: "Radial".into(),
            description: "radius".into(),
            type_code: 1,
            units: 2,
            value: cad_db::DynamicBlockParameterValue::Real(5.0),
            allowed_values: vec![cad_db::DynamicBlockParameterValue::Real(5.0)],
            show: true,
            visible: true,
            read_only: true,
            parameter_handle: Some(9001),
            source_unresolved: false,
        }];
        let status = CadBlockStatus::from_definition(&definition(), Some(&metadata()), &parameters);
        let value = serde_json::to_value(&status).expect("serialize the block status");
        assert_eq!(value["dynamicParameters"][0]["name"], "Radial");
        assert_eq!(value["dynamicParameters"][0]["typeCode"], 1);
        assert_eq!(value["dynamicParameters"][0]["units"], 2);
        assert_eq!(value["dynamicParameters"][0]["value"]["kind"], "real");
        assert_eq!(value["dynamicParameters"][0]["value"]["value"], 5.0);
        assert_eq!(value["dynamicParameters"][0]["readOnly"], true);
        assert_eq!(value["dynamicParameters"][0]["parameterHandle"], 9001);
        assert_eq!(value["dynamicParameters"][0]["sourceUnresolved"], false);
    }

    #[test]
    fn an_ordinary_block_omits_the_dynamic_parameter_field() {
        let status = CadBlockStatus::from_definition(&definition(), Some(&metadata()), &[]);
        let value = serde_json::to_value(&status).expect("serialize the block status");
        assert!(value.get("dynamicParameters").is_none());
    }
}
