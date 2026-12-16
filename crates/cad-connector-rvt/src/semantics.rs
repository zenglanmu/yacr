//! Revit -> BIM semantics from the `IfcModel` the GLB is made from
//! (ADR-0042 D8).
//!
//! [`crate::decode`] already runs `rvt::ifc::run_export`, which produces an
//! [`rvt::ifc::IfcModel`]; before this module existed the model was dropped
//! after [`rvt::ifc::gltf::model_to_glb`] read it. The model is the only place
//! Revit's storeys, types, materials and property sets survive: the
//! intermediate GLB's node `extras` carry only `entityIndex`/`ifcType`
//! (`rvt` `src/ifc/gltf.rs`), and rebuilding the rest from them would be
//! a lossy guess (ADR-0042 D8).
//!
//! # What is read, and where it goes
//!
//! | `IfcModel` | Stored as |
//! |---|---|
//! | `IfcEntity::BuildingElement.ifc_type` | `bim.category`, normalized to IFC spelling |
//! | `IfcEntity::BuildingElement.name` | `bim.name` |
//! | `global_ids.elements[i]` | `bim.source.id` (`native_id` is the ElementId) |
//! | `building_storeys[storey_index]` | `level` definition (`elevation_feet * 0.3048`) + `bim.level` |
//! | `element_type_ids` + the element name's `Family:Type` tail | `type` definition + `bim.element_type` |
//! | `type_property_sets` | the type definition's `psets` |
//! | `materials[material_index]` | `material` definition + `bim.material` |
//! | `BuildingElement.property_set` + `ElementPropertySet` | `bim.psets` |
//!
//! `IfcEntity::Aggregate`'s `parts` are **not** grouped into their `whole`
//! (Phase 3, ADR-0042 D8); the number of aggregates and parts is counted so the
//! omission is reported rather than silent.
//!
//! # Identity is not ownership
//!
//! `RevitGlobalIds::document` is the file's `Unique Document GUID`, which the
//! upstream documentation says **changes on every save**. It is therefore never
//! used as `BimSource::document_id` (ADR-0042 D5): RVT stores
//! `document_id: None` and takes the element's own IFC GlobalId as `id`. A file
//! that yields no element GlobalId falls back to the ElementId as `native_id`
//! and reports [`crate::DIAG_BIM_SOURCE_ID_MISSING`].
//!
//! # Status ceiling
//!
//! Everything here is **declared by the file but unverified as a whole**: the
//! mapping is a code contract built on `rvt` 0.29.0's model, no real Revit
//! project has been validated, and `rvt` itself says its output must not be used
//! for measurement or coordination. The importer reports
//! [`crate::DIAG_BIM_UNVERIFIED`] once; `evidence` stays
//! [`cad_db::BimEvidence::Declared`] because each stored value is spelled in
//! the file.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeMap;

use cad_connector_core::MeshImport;
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource,
    BimValue, BIM_MAX_DEFINITIONS, BIM_MAX_PROPERTIES_PER_SET, BIM_MAX_PSETS_PER_ELEMENT,
    BIM_MAX_STRING_BYTES,
};
use cad_domain::Diagnostic;
use rvt::ifc::entities::{IfcEntity, PropertySet, PropertyValue};
use rvt::ifc::IfcModel;

use crate::{
    DIAG_BIM_AGGREGATE_PARTS_NOT_GROUPED, DIAG_BIM_BUDGET_EXCEEDED, DIAG_BIM_MATERIAL_UNRESOLVED,
    DIAG_BIM_PROPERTY_VALUE_UNSUPPORTED, DIAG_BIM_SOURCE_ID_MISSING, DIAG_BIM_STOREY_UNRESOLVED,
    DIAG_BIM_TYPE_NAME_MISSING, DIAG_BIM_UNVERIFIED,
};

mod connector;
mod family;
mod level_id;
#[cfg(test)]
#[path = "tests_semantics.rs"]
mod tests_semantics;
pub(crate) use connector::{map_entity, resolve_level, FEET_TO_METRES};
pub use connector::{map_model, RvtSemantics, SemanticsCounts, CONNECTOR};
pub(crate) use family::map_family;
pub use level_id::normalize_ifc_category;
pub(crate) use level_id::{
    bounded, bounded_opt, convert_pset, convert_psets, convert_value, finite, insert_definition,
    level_id, measure, resolve_material, resolve_type, CANONICAL_IFC_TYPES,
};
