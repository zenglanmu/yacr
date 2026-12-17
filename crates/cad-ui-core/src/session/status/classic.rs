//! The `blocks`, `groups` and `images` projections of the frozen wire.
//!
//! Three classic-UI panels read authoritative data only:
//!
//! * `blocks` is one row per drawing block definition (`BlockDefinition`), with
//!   the stored name/base-point metadata when the drawing has it. An unnamed
//!   definition keeps `name`/`basePoint` `None`; no zero base point is invented.
//! * `groups` is one row per persisted [`cad_db::GroupRow`] (`tables/groups.json`),
//!   with its ordered member entity ids. Groups are document data and are
//!   imported/exported as `AcDbGroup`; the wire keeps the historical member shape
//!   with an empty instance path, because a group stores directly addressable
//!   entity handles, not block-instance paths.
//! * `images` is one row per `SemanticGeometry::Image` entity in any space.
//!
//! Nothing here mutates the drawing, the session or a preference; every field is
//! copied from the authoritative record.

use cad_domain::{ImageClip, SpaceId};
use serde::Serialize;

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
    ) -> Self {
        Self {
            name: metadata.map(|row| row.name.clone()),
            member_count: definition.entities.len() as u64,
            base_point: metadata.map(|row| [row.base_point.x, row.base_point.y, row.base_point.z]),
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

/// One stored `DIMSTYLE` table row (`cad_status.dimStyles[]`).
///
/// The subset the Dimension Style Manager reads and edits: the display-driving
/// variables exposed in its modify form plus the current-style flag. Every
/// value is copied from `cad_db::DimStyle`; nothing is derived.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadDimStyleStatus {
    /// The stored style name.
    pub name: String,
    /// Whether the session's current dimension style resolves to this row.
    pub current: bool,
    /// `DIMTXT`: measurement text height.
    pub text_height: f64,
    /// `DIMASZ`: arrowhead size.
    pub arrow_size: f64,
    /// `DIMEXO`: extension-line offset from the origin.
    pub ext_offset: f64,
    /// `DIMEXE`: extension-line extension past the dimension line.
    pub ext_beyond: f64,
    /// `DIMGAP`: gap between dimension line and measurement text.
    pub text_gap: f64,
    /// `DIMSCALE`: overall size scale.
    pub scale: f64,
    /// `DIMDEC`: primary-unit decimal places.
    pub decimals: i16,
    /// `DIMCEN`: centre mark/line size.
    pub center_mark: f64,
    /// `DIMLFAC`: linear measurement scale factor.
    pub linear_factor: f64,
    /// `DIMRND`: distance rounding.
    pub rounding: f64,
    /// `DIMTXSTY`: resolved text-style name.
    pub text_style_name: String,
}

impl CadDimStyleStatus {
    /// Project one stored dimension style against the session's current name.
    pub(crate) fn from_style(style: &cad_db::DimStyle, current_name: &str) -> Self {
        Self {
            name: style.name.clone(),
            current: style.name.trim().eq_ignore_ascii_case(current_name.trim()),
            text_height: style.text_height,
            arrow_size: style.arrow_size,
            ext_offset: style.ext_offset,
            ext_beyond: style.ext_beyond,
            text_gap: style.text_gap,
            scale: style.scale,
            decimals: style.decimals,
            center_mark: style.center_mark,
            linear_factor: style.linear_factor,
            rounding: style.rounding,
            text_style_name: style.text_style_name.clone(),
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

/// One document named view (`cad_status.views[]`).
///
/// The rows come from the document's own `tables/views.json` table, in table
/// order. `is3d` is the stored 3D flag (an elevation view is a 3D observation
/// camera), and `space` names the drawing space the view was saved in (`model`
/// or `paper`). The project browser restores a row through the ordinary
/// `VIEW RESTORE <name>` command; nothing here invents a view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadViewStatus {
    pub name: String,
    #[serde(rename = "is3d")]
    pub is_3d: bool,
    pub space: String,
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
mod tests {
    use super::*;

    fn element(category: &str) -> cad_db::BimElement {
        use cad_db::{BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue};
        BimElement {
            category: Some(category.to_string()),
            name: Some("Level 1".into()),
            source: BimSource {
                connector: "native".into(),
                document_id: None,
                id: None,
                native_id: None,
            },
            level: None,
            element_type: None,
            material: None,
            psets: vec![BimPropertySet {
                name: "Level Data".into(),
                properties: vec![
                    BimProperty {
                        name: "Name".into(),
                        value: BimValue::Text("Level 1".into()),
                    },
                    BimProperty {
                        name: "Elevation".into(),
                        value: BimValue::Real {
                            value: 3.5,
                            ifc_type: None,
                            unit: None,
                        },
                    },
                ],
            }],
            evidence: BimEvidence::Declared,
        }
    }

    #[test]
    fn a_level_row_reads_the_level_data_pset() {
        let row = CadLevelStatus::from_element(&element("level")).expect("level row");
        assert_eq!(row.name, "Level 1");
        assert_eq!(row.elevation, 3.5);
        assert_eq!(row.source, "native");
        assert!(row.editable);
        assert!(CadLevelStatus::from_element(&element("wall")).is_none());
        let mut missing = element("level");
        missing.psets.clear();
        assert!(CadLevelStatus::from_element(&missing).is_none());
    }

    #[test]
    fn an_imported_level_definition_is_listed_read_only() {
        use cad_db::{BimDefinition, BimEvidence, BimSource};
        let definition = BimDefinition::Level {
            id: "level:rvt:doc:1".into(),
            name: "Level 1".into(),
            elevation: Some(3.5),
            source: BimSource {
                connector: "rvt".into(),
                document_id: Some("doc".into()),
                id: Some("1".into()),
                native_id: None,
            },
            evidence: BimEvidence::Declared,
        };
        let row = CadLevelStatus::from_definition(&definition).expect("definition row");
        assert_eq!(row.name, "Level 1");
        assert_eq!(row.elevation, 3.5);
        assert_eq!(row.source, "rvt");
        assert!(!row.editable);
        let no_elevation = BimDefinition::Level {
            id: "level:rvt:doc:2".into(),
            name: "Level 2".into(),
            elevation: None,
            source: BimSource {
                connector: "rvt".into(),
                document_id: None,
                id: None,
                native_id: None,
            },
            evidence: BimEvidence::Declared,
        };
        assert!(CadLevelStatus::from_definition(&no_elevation).is_none());
    }

    fn bim_source(connector: &str, id: &str) -> cad_db::BimSource {
        cad_db::BimSource {
            connector: connector.into(),
            document_id: Some("doc".into()),
            id: Some(id.into()),
            native_id: None,
        }
    }

    fn family_pset(name: &cad_db::BimValue) -> cad_db::BimPropertySet {
        cad_db::BimPropertySet {
            name: "Family".into(),
            properties: vec![
                cad_db::BimProperty {
                    name: "Name".into(),
                    value: name.clone(),
                },
                cad_db::BimProperty {
                    name: "HiddenProp".into(),
                    value: cad_db::BimValue::Text("ignored".into()),
                },
            ],
        }
    }

    fn type_definition(
        id: &str,
        name: &str,
        connector: &str,
        category: Option<&str>,
        class: Option<&str>,
        psets: Vec<cad_db::BimPropertySet>,
    ) -> cad_db::BimDefinition {
        cad_db::BimDefinition::Type {
            id: id.into(),
            name: name.into(),
            class: class.map(str::to_string),
            category: category.map(str::to_string),
            psets,
            source: bim_source(connector, id),
            evidence: cad_db::BimEvidence::Declared,
        }
    }

    fn bim_line(id: u128) -> cad_db::DbEntity {
        cad_db::DbEntity {
            object: cad_db::DbObject {
                id: cad_domain::ObjectId(id),
                type_key: "AcDbLine".into(),
                revision: cad_domain::Revision(0),
                source_handle: None,
            },
            id: cad_domain::EntityId(id),
            layer: cad_domain::LayerId(0),
            space: cad_domain::SpaceId::Model,
            geometry: cad_domain::SemanticGeometry::Line {
                start: cad_domain::Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                end: cad_domain::Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
            },
            draw_order: id as i64,
        }
    }

    fn family_database() -> cad_db::DrawingDatabase {
        use cad_db::{
            BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet,
            BimValue, DrawingDatabaseBuilder, Layer,
        };
        let mut builder = DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: cad_domain::LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .expect("layer");
        for id in [1u128, 2, 3] {
            builder.insert_entity(bim_line(id)).expect("entity");
        }
        let mut definitions = BimDefinitions::new();
        // Family "Doors" (`ifc`) with one rich type, one empty type, a cap type
        // and a non-family type that must be excluded.
        definitions
            .insert(type_definition(
                "type:ifc:doc:T1",
                "A Door",
                "ifc",
                None,
                Some("IfcDoorType"),
                vec![
                    family_pset(&BimValue::Text("Doors".into())),
                    BimPropertySet {
                        name: "Dimensions".into(),
                        properties: vec![
                            BimProperty {
                                name: "Width".into(),
                                value: BimValue::Real {
                                    value: 1.0,
                                    ifc_type: None,
                                    unit: Some("m".into()),
                                },
                            },
                            BimProperty {
                                name: "Height".into(),
                                value: BimValue::Real {
                                    value: 2.1,
                                    ifc_type: None,
                                    unit: None,
                                },
                            },
                            BimProperty {
                                name: "NullProp".into(),
                                value: BimValue::Null,
                            },
                            BimProperty {
                                name: "Count".into(),
                                value: BimValue::Integer(2),
                            },
                            BimProperty {
                                name: "External".into(),
                                value: BimValue::Bool(true),
                            },
                            BimProperty {
                                name: "Label".into(),
                                value: BimValue::Text("D-1".into()),
                            },
                        ],
                    },
                ],
            ))
            .expect("T1");
        definitions
            .insert(type_definition(
                "type:ifc:doc:T2",
                "B Door",
                "ifc",
                Some("IfcDoor"),
                None,
                vec![family_pset(&BimValue::Text("Doors".into()))],
            ))
            .expect("T2");
        let mut bulk_properties: Vec<BimProperty> = (1..=130)
            .map(|index| BimProperty {
                name: format!("P{index}"),
                value: BimValue::Text(format!("v{index}")),
            })
            .collect();
        bulk_properties.push(BimProperty {
            name: "P131".into(),
            value: BimValue::Null,
        });
        bulk_properties.push(BimProperty {
            name: "P132".into(),
            value: BimValue::Null,
        });
        definitions
            .insert(type_definition(
                "type:ifc:doc:T5",
                "C Bulk",
                "ifc",
                None,
                None,
                vec![
                    family_pset(&BimValue::Text("Doors".into())),
                    BimPropertySet {
                        name: "Bulk".into(),
                        properties: bulk_properties,
                    },
                ],
            ))
            .expect("T5");
        definitions
            .insert(type_definition(
                "type:ifc:doc:T3",
                "Not A Family",
                "ifc",
                Some("IfcWall"),
                None,
                vec![family_pset(&BimValue::Null)],
            ))
            .expect("T3");
        // Another connector with the same family name: a distinct family row.
        definitions
            .insert(type_definition(
                "type:rvt:doc:T4",
                "R Door",
                "rvt",
                Some("IfcDoor"),
                None,
                vec![family_pset(&BimValue::Text("Doors".into()))],
            ))
            .expect("T4");
        builder
            .set_bim_definitions(definitions)
            .expect("definitions");
        for entity in [1u128, 2] {
            builder
                .set_entity_bim(
                    cad_domain::EntityId(entity),
                    BimElement {
                        category: Some("IfcDoor".into()),
                        name: Some(format!("Door {entity}")),
                        source: bim_source("ifc", &format!("door-{entity}")),
                        level: None,
                        element_type: Some("type:ifc:doc:T2".into()),
                        material: None,
                        psets: Vec::new(),
                        evidence: BimEvidence::Declared,
                    },
                )
                .expect("element");
        }
        builder
            .set_entity_bim(
                cad_domain::EntityId(3),
                BimElement {
                    category: Some("IfcWall".into()),
                    name: Some("Wall".into()),
                    source: bim_source("ifc", "wall-3"),
                    level: None,
                    element_type: Some("type:ifc:doc:T3".into()),
                    material: None,
                    psets: Vec::new(),
                    evidence: BimEvidence::Declared,
                },
            )
            .expect("element");
        builder.finish().expect("database")
    }

    #[test]
    fn bim_families_group_sort_format_count_and_cap() {
        let families = CadBimFamilyStatus::from_database(&family_database());
        assert_eq!(families.len(), 2);
        let doors = &families[0];
        assert_eq!(doors.name, "Doors");
        assert_eq!(doors.source, "ifc");
        assert_eq!(doors.category.as_deref(), Some("IfcDoor"));
        assert_eq!(
            doors
                .types
                .iter()
                .map(|row| row.name.as_str())
                .collect::<Vec<_>>(),
            vec!["A Door", "B Door", "C Bulk"]
        );
        let rich = &doors.types[0];
        assert_eq!(rich.id, "type:ifc:doc:T1");
        assert_eq!(rich.category, None);
        assert_eq!(rich.class.as_deref(), Some("IfcDoorType"));
        assert_eq!(rich.source, "ifc");
        assert_eq!(rich.instance_count, 0);
        assert_eq!(rich.parameter_count, 5);
        assert_eq!(
            rich.parameters,
            vec![
                CadBimFamilyParameterStatus {
                    group: "Dimensions".into(),
                    name: "Width".into(),
                    value: "1 m".into(),
                },
                CadBimFamilyParameterStatus {
                    group: "Dimensions".into(),
                    name: "Height".into(),
                    value: "2.1".into(),
                },
                CadBimFamilyParameterStatus {
                    group: "Dimensions".into(),
                    name: "Count".into(),
                    value: "2".into(),
                },
                CadBimFamilyParameterStatus {
                    group: "Dimensions".into(),
                    name: "External".into(),
                    value: "true".into(),
                },
                CadBimFamilyParameterStatus {
                    group: "Dimensions".into(),
                    name: "Label".into(),
                    value: "D-1".into(),
                },
            ]
        );
        let counted = &doors.types[1];
        assert_eq!(counted.id, "type:ifc:doc:T2");
        assert_eq!(counted.instance_count, 2);
        assert_eq!(counted.parameter_count, 0);
        assert!(counted.parameters.is_empty());
        let bulk = &doors.types[2];
        assert_eq!(bulk.parameter_count, 130);
        assert_eq!(bulk.parameters.len(), 128);
        assert_eq!(bulk.parameters[0].name, "P1");
        assert_eq!(bulk.parameters[0].value, "v1");
        assert_eq!(bulk.parameters[127].name, "P128");
        assert!(bulk.parameters.iter().all(|row| row.name != "P129"));
        // Types without a non-empty Family/Name are not invented into a family.
        assert!(families
            .iter()
            .flat_map(|family| family.types.iter())
            .all(|row| row.id != "type:ifc:doc:T3"));
        let other = &families[1];
        assert_eq!(other.name, "Doors");
        assert_eq!(other.source, "rvt");
        assert_eq!(other.types.len(), 1);
        assert_eq!(other.types[0].source, "rvt");
    }
}
