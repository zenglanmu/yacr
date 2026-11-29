//! Second-pass IFC BIM semantics scan (ADR-0042 D1/D3/D5/D7).
//!
//! The geometry path is unchanged: [`crate::IfcImporter`] still schedules one
//! job per geometry-bearing product and meshes it with `ifc-lite-geometry`. This
//! module runs **after** that schedule exists and reads only what the geometry
//! path ignores — `IfcRoot` identity, the spatial/type/material relations and the
//! property sets — into [`cad_db::BimElement`] and
//! [`cad_db::BimDefinitions`].
//!
//! # What is read
//!
//! | IFC records | Stored as |
//! |---|---|
//! | `IfcRoot.GlobalId` / `Name`, `IfcElement.Tag` | `bim.source.id` / `bim.name` / `bim.source.native_id` |
//! | `IfcBuildingStorey` + `IfcRelAggregates` / `IfcRelContainedInSpatialStructure` | `level` definition + `bim.level` |
//! | `IfcTypeObject` family + `IfcRelDefinesByType` | `type` definition + `bim.element_type` |
//! | `IfcPropertySet` + `IfcRelDefinesByProperties` + `IfcPropertySingleValue` | `bim.psets` / type `psets` |
//! | `IfcElementQuantity` + `IfcRelDefinesByProperties` | `bim.psets` under the source's own `Qto_*` name |
//! | `IfcMaterial` + `IfcRelAssociatesMaterial` | `material` definition + `bim.material` |
//! | `IfcRelAggregates` / `IfcRelNests` / `IfcRelContainedInSpatialStructure` / `IfcRelAssignsToGroup` / `IfcRelConnectsElements` | `tables/bim-relations.json` via [`cad_db::BimRelations`] |
//!
//! # What is deliberately **not** read
//!
//! Complex, enumerated, bounded and table property values have no
//! [`cad_db::BimValue`] form (ADR-0042 D2). They are counted under stable
//! diagnostics and left out; nothing is flattened into a string that looks like
//! the source's value. The same holds for an aggregate
//! `IfcPhysicalComplexQuantity`: it is reported, not flattened into a number.
//! `evidence` is always [`cad_db::BimEvidence::Declared`]: every stored field is
//! spelled in the file. There is no heuristic path here.
//!
//! # Budgets
//!
//! Every `cad_db::BIM_*` budget is a **drop with a report**, never a silent
//! truncation and never a dangling reference: a definition that does not fit is
//! not stored, and every element field that would have pointed at it is left
//! `None`. The shared table's encoded-size ceiling is enforced by
//! `cad_db` at `DrawingDatabaseBuilder::finish` (a refusal, not a truncation).

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use cad_connector_core::MeshImport;
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimRelations, BimSource,
    BIM_MAX_DEFINITIONS, BIM_MAX_STRING_BYTES,
};
use cad_domain::Diagnostic;
use ifc_lite_core::{slot, DecodedEntity, EntityDecoder, EntityScanner, IfcType, ProjectUnits};

use crate::{
    DIAG_BIM_BUDGET_EXCEEDED, DIAG_BIM_ELEVATION_UNRESOLVED, DIAG_BIM_MATERIAL_UNRESOLVED,
    DIAG_BIM_PROPERTY_SET_UNSUPPORTED, DIAG_BIM_PROPERTY_VALUE_UNSUPPORTED,
    DIAG_BIM_QUANTITY_SET_NOT_STORED, DIAG_BIM_QUANTITY_SET_STORED,
    DIAG_BIM_RELATION_BUDGET_EXCEEDED, DIAG_BIM_RELATION_ENDPOINT_MISSING,
    DIAG_BIM_SOURCE_ID_MISSING, DIAG_BIM_STOREY_UNRESOLVED, DIAG_BIM_TYPE_UNRESOLVED,
};

mod property;
mod quantity;
mod relations;
use property::{collect_element_psets, collect_psets};

#[cfg(test)]
#[path = "tests_semantics.rs"]
mod tests_semantics;

mod connector;
mod scan_relations;
mod source_key;
#[cfg(test)]
#[path = "tests_semantics_quantity.rs"]
mod tests_semantics_quantity;
pub use connector::CONNECTOR;
pub(crate) use connector::{IfcSemantics, Relations, Stats, MAX_STOREY_WALK_DEPTH};
pub(crate) use scan_relations::{
    build_element, definition_id, is_wanted_relation, project_global_id, resolve_level,
    resolve_material, resolve_type, scan_relations, storey_definition,
};
pub(crate) use source_key::{
    bounded_string, bounded_text, definition_source, insert_definition, non_empty, source_key,
};
