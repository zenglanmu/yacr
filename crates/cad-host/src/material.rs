//! The Materials tray's document-material read.
//!
//! Host content only: the projection reads `tables/materials.json` off the
//! current database and never mutates it. A document without materials answers
//! an empty list (the panel's empty state), never an error; a carrier with no
//! seam still answers the kind's own refusal at the wire layer.

use std::collections::BTreeMap;

use cad_domain::material::MaterialDocument;

use super::HostCore;

/// The maximum rows one read returns (the document table is capped at 256).
pub const MATERIAL_LIST_MAX_ROWS: usize = 256;

/// One face painted with a document material.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialFaceRow {
    /// The owning entity (`EntityId.0`).
    pub entity: u64,
    /// The `Mesh.face_sources` key the paint names.
    pub face: String,
}

/// One document material the panel can list and paint.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialListRow {
    /// Stored name (the key `PAINT` takes).
    pub name: String,
    /// sRGB colour, one byte per channel.
    pub color: [u8; 3],
    /// `0.0` opaque … `1.0` fully transparent.
    pub transparency: f64,
    /// Optional document texture key (`textures/<key>`).
    pub texture: Option<String>,
    /// Entity ids painted with this material, in id order.
    pub entities: Vec<u64>,
    /// Mesh faces painted with this material, in `(entity, face)` order.
    pub faces: Vec<MaterialFaceRow>,
}

/// The document-material list plus its table facts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialList {
    /// Rows in table order (material sequence).
    pub rows: Vec<MaterialListRow>,
    /// Total materials in the document table.
    pub total: usize,
    /// Whether `rows` was cut at [`MATERIAL_LIST_MAX_ROWS`].
    pub truncated: bool,
}

impl HostCore {
    /// The open document's materials, in table order.
    pub fn materials(&self) -> MaterialList {
        let controller = self.controller.borrow();
        let Some(database) = controller.drawing() else {
            return MaterialList::default();
        };
        let table: &MaterialDocument = database.materials();
        let total = table.len();
        // Both assignment maps are `BTreeMap`s, so the per-row lists come out in
        // `(entity, face)` order without a second sort.
        let mut entities: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for (entity, seq) in table.assignments() {
            entities.entry(seq.0).or_default().push(entity.0 as u64);
        }
        let mut faces: BTreeMap<u64, Vec<MaterialFaceRow>> = BTreeMap::new();
        for ((entity, face), seq) in table.face_assignments() {
            faces.entry(seq.0).or_default().push(MaterialFaceRow {
                entity: entity.0 as u64,
                face: face.clone(),
            });
        }
        let rows = table
            .materials()
            .iter()
            .take(MATERIAL_LIST_MAX_ROWS)
            .map(|material| MaterialListRow {
                name: material.name.clone(),
                color: material.color,
                transparency: material.transparency,
                texture: material.texture.clone(),
                entities: entities.remove(&material.seq.0).unwrap_or_default(),
                faces: faces.remove(&material.seq.0).unwrap_or_default(),
            })
            .collect::<Vec<_>>();
        MaterialList {
            truncated: total > rows.len(),
            total,
            rows,
        }
    }
}
