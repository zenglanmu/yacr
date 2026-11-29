//! IFC BIM semantics contract tests (ADR-0042 D7).
//!
//! Every assertion here is about the *contract*: which file fields reach
//! `cad_db::BimElement` / `cad_db::BimDefinitions`, and which unsupported shapes
//! are reported instead of fabricated. These are synthetic fixtures, not vendor
//! compatibility evidence.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;
use std::sync::Arc;

use crate::*;
use cad_connector_core::{ImportLimits, ImportRequest, ImportedDrawing};
use cad_db::{BimDefinition, BimElement, BimEvidence, BimKey, BimValue, BIM_MAX_PSETS_PER_ELEMENT};
use cad_domain::{Completeness, DatabaseId, DocumentId};

mod tests_semantics_ifc_space;
mod tests_semantics_request_bytes;
pub(crate) use tests_semantics_ifc_space::{
    an_ifc_space_is_an_ordinary_element_with_its_category,
    import_without_bim_relations_stays_unchanged, IFC_SPACE,
};
pub(crate) use tests_semantics_request_bytes::{
    a_product_without_relations_has_source_and_category_only,
    bim_budget_exceeded_keeps_no_dangling_reference, complex_property_is_reported_not_fabricated,
    diagnostic_codes, element_by_source_id, fixture,
    ifc_wall_globalid_storey_type_material_pset_are_stored, import_bytes, import_fixture,
    one_ifc_product_stays_one_bim_element, request_bytes, SPLIT_TEXTURED_WALL,
};
