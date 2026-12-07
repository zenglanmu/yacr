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

impl CadImageStatus {
    /// Project one image entity; the caller has already matched the geometry.
    pub(crate) fn from_entity(
        id: cad_domain::EntityId,
        space: &SpaceId,
        file: &Option<String>,
        pixels: [f64; 2],
        visible: bool,
        clip: Option<&ImageClip>,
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
}
