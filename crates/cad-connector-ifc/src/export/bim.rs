//! BIM semantics → IFC4 (ADR-0042 Phase 2, D10).
//!
//! The plain writer (`super::plain_plan`) is untouched: a database with no
//! `bim_elements` still writes one `IfcBuildingElementProxy` per mesh and
//! produces **byte-identical** output. This module is used only when the
//! document actually carries BIM data, and then it maps that data one-way:
//!
//! | `cad-db` | IFC4 |
//! |---|---|
//! | every `BimDefinition::Level` | `IfcBuildingStorey` (`Elevation` in metres), sorted by `(elevation, name, id)` |
//! | `BimElement.level` | the element's container (a storey), else the building |
//! | `BimElement.category` | `IfcClass::Named(category)` when the token is a declared concrete product; else `IfcBuildingElementProxy` |
//! | `BimElement.element_type` | `TypeLink` to an `IfcTypeObject` (`<Category>Type` whitelist only) |
//! | `BimElement.material` | `MaterialLink::New` (one `IfcMaterial` per distinct name) |
//! | `BimElement.psets` | `IfcPropertySet` + `IfcRelDefinesByProperties` |
//! | `BimElement.source.id` | the element's `GlobalId` when it is a valid IFC id |
//! | `BimRelationKind::Contains` | the element's `IfcRelContainedInSpatialStructure` container (overrides its level) |
//! | `BimRelationKind::Nests` | `NewObject::with_nest_in` (`IfcRelNests`) |
//!
//! # Relations
//!
//! `tables/bim-relations.json` is read in `(kind, parent, child)` order and only
//! two families are writable with the pinned plan API
//! (`ifc-lite-export` 28.3.0): one spatial container and one nesting host per
//! written object. `aggregates`, `group`, `connects` and every `other:<token>`
//! edge have no plan-level expression (there is no way to relate two products),
//! so they are **reported per kind** (`export.ifc.bim.relation_not_written`) and
//! never faked into a container or a nest. An endpoint this export did not
//! write is reported (`export.ifc.bim.relation_endpoint_missing`), and the
//! relation is skipped — no panic, no invented object.
//!
//! # No guessing
//!
//! The writable categories are an explicit, finite table of **concrete IFC4
//! `IfcProduct` classes** ([`BIM_CATEGORIES`]); a token outside it is not
//! guessed into a nearby class, it is written as `IfcBuildingElementProxy` and
//! reported (`export.ifc.bim.category_not_written`). Types are only derived for
//! the categories in [`BIM_TYPE_CLASSES`]; a type whose category or declared
//! class is outside that table is skipped and reported
//! (`export.ifc.bim.type_not_written`), never given an invented class.
//!
//! # GlobalIds
//!
//! IFC's 22-character `IfcGloballyUniqueId` is not decoded by
//! `ifc-lite-core` 28.3.0's public surface (only the encoder is re-exported),
//! so [`decode_global_id`] is this crate's own inverse of
//! [`ifc_lite_export::plan::GlobalId::encode`], pinned by known vectors. A
//! decoded source id is reused **only** when it is valid and not already used
//! by the skeleton, a storey/type or another mesh; otherwise the deterministic
//! `stable_global_id`/`mesh_global_id` derivation is used and the fallback is
//! reported (`export.ifc.bim.global_id_invalid|global_id_collision`). An IFC
//! `IfcMaterial` is an unrooted entity (no `GlobalId` at all), so materials are
//! identified by name and de-duplicated by the executor.
//!
//! # Evidence
//!
//! A property set whose element/type is marked [`BimEvidence::Heuristic`] is
//! **not** written by default: an IFC file cannot express "this is a guess".
//! [`BimExportPolicy::include_unverified`] opts in explicitly; the skip is
//! always counted (`export.ifc.bim.unverified_skipped`).
//!
//! Every conversion loss below moves the report to `Partial` (the geometry is
//! still written) and never changes a failure into an empty success.

#![allow(unused_imports, unused_macros)]
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use cad_connector_core::{CompatEntry, FidelityLevel, ReportDirection};
use cad_db::{BimDefinition, BimEvidence, BimKey, BimPropertySet, BimSource, DrawingDatabase};
use cad_domain::{CadError, CadResult, ObjectId, SupportStatus};
use ifc_lite_export::plan::{
    Disposition, ExportPlan, GlobalId, IfcClass, MaterialLink, NewMaterial, NewObject,
    NewPlacement, NewPropertySet, NewType, ObjectRef, PlanContext, Representation, TriangleMesh,
    TypeLink, IDENTITY,
};

use super::{mesh_global_id, skeleton_roots, stable_global_id, CollectedMesh, PlannedExport};
use crate::export::bim_relations::{plan_relations, RelationInputs};
use crate::export::bim_value::{convert_psets, decode_global_id, hash_text};

#[cfg(test)]
#[path = "tests_bim.rs"]
mod tests;

mod plan;
#[cfg(test)]
#[path = "tests_relations.rs"]
mod relation_tests;
mod storey_not_written;
mod type_category;
pub(crate) use plan::{distinct, level_order, plan, source_key, storey_container};
pub(crate) use storey_not_written::{
    category_token, type_class_for, writable_type_class, Counts, LevelRow, Storeys, TypePlan,
    TypeRow, BIM_CATEGORIES, BIM_TYPE_CLASSES,
};
pub use storey_not_written::{
    BimExportPolicy, CATEGORY_NOT_WRITTEN, GLOBAL_ID_COLLISION, GLOBAL_ID_INVALID,
    MATERIAL_NOT_WRITTEN, PROPERTY_NOT_WRITTEN, RELATION_ENDPOINT_MISSING, RELATION_NOT_WRITTEN,
    STOREY_NOT_WRITTEN, TYPE_NOT_WRITTEN, UNVERIFIED_SKIPPED,
};
pub(crate) use type_category::{definition_id, element_id, type_category};
