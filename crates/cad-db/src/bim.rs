//! BIM semantics attached to elements (ADR-0042 D2/D3/D5/D6).
//!
//! Three pieces of document state live here, all of them **optional**: a
//! document with no BIM data is byte-identical to a minor-4/5 archive.
//!
//! * [`BimElement`] — one element's placement in the BIM world: its source
//!   identity, category, name, the level/type/material definition it points at,
//!   its property sets and how the data was obtained ([`BimEvidence`]). It is
//!   stored *beside* the entity row (a side table, like render attributes) and
//!   written as the optional `bim` block of that element's shard row, so a save
//!   that touches no element still raw-copies the shard (D2).
//! * [`BimDefinitions`] — the shared definition rows (`level`/`type`/`material`)
//!   whose ids are **readable composite strings**, not [`PersistentId`]s: they
//!   are document-local keys like `textures/<key>`, so they never touch
//!   [`cad_domain::ymodel::IdKind`] or `document.json` (D3/D12).
//! * [`BimKey`] — the logical-component equivalence class
//!   `(connector, document_id, id)`, falling back to the element id when the
//!   source gave no identifier (D5). Counting and matching go through it so one
//!   source element split into several geometry rows counts once.
//!
//! # No silent truncation
//!
//! Every limit below is a **refusal**, never a truncation: an importer that
//! exceeds one gets a [`BimError`] it must report, and the reader refuses an
//! archive whose rows exceed them (`ymodel.bim.budget_exceeded`). A value that
//! cannot be represented is not written as a lossy string (D2: complex /
//! enumerated / bounded IFC values are counted and reported by the importer, not
//! flattened here).

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeMap;
use std::fmt;

use cad_domain::EntityId;

pub(crate) mod relations;

pub use relations::{
    validate_relation, validate_relations, BimRelation, BimRelationKind, BimRelations,
    BIM_MAX_RELATIONS, BIM_MAX_RELATION_BYTES,
};

mod bim_max_definitions;
mod check_value;
#[cfg(test)]
mod tests;
pub(crate) use bim_max_definitions::{check_opt_text, check_psets, check_source, check_text};
pub use bim_max_definitions::{
    BimDefinition, BimDefinitionKind, BimDefinitions, BimElement, BimError, BimEvidence, BimKey,
    BimProperty, BimPropertySet, BimSource, BimValue, BIM_BUDGET_EXCEEDED, BIM_DANGLING_REFERENCE,
    BIM_INVALID, BIM_MAX_DEFINITIONS, BIM_MAX_DEFINITION_BYTES, BIM_MAX_PROPERTIES_PER_SET,
    BIM_MAX_PSETS_PER_ELEMENT, BIM_MAX_STRING_BYTES,
};
pub(crate) use check_value::{check_value, to_cad_error};
pub use check_value::{validate, validate_all, validate_definition, validate_element};
