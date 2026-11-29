//! BIM query host reads (ADR-0042 D11).
//!
//! The host entry binds the backend index to the open document; these contracts
//! prove the binding and the pass-through, not the backend's filter algebra
//! (that is `cad-query`'s own `bim` tests):
//!
//! 1. a category/level filter and a property predicate reach the backend and
//!    select the expected components;
//! 2. paging is the `QueryPage` contract, `limit = 0` included;
//! 3. the one read answers the page **and** the summary of the same filtered set
//!    (`summary.total == total`), with the filter's own facet counts;
//! 4. one source element split into several geometry rows is **one** component;
//! 5. no document is an empty success with no database identity and an empty
//!    summary, never a panic.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::cad_query::bim::{BimFilter, BimPropertyFilter, BimPropertyOp, BimScalar, BimSummary};
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimKey, BimProperty, BimPropertySet,
    BimSource, BimValue, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use cad_domain::{DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId};

mod level_1;
mod the_one_read_answers_the_page_and_the_summary_of;
pub(crate) use level_1::{
    a_category_filter_selects_the_declared_components,
    a_level_filter_matches_the_definition_id_or_its_name,
    a_property_predicate_uses_the_backend_comparison, bim_core, bim_database, categories,
    definitions, element, facet, level_total, line,
    one_source_element_across_two_geometry_rows_is_one_component,
    paging_is_the_query_page_contract, property_set, source,
    the_row_carries_the_definition_display_names, LEVEL_1, LEVEL_2, MATERIAL_1, TYPE_1,
};
pub(crate) use the_one_read_answers_the_page_and_the_summary_of::{
    a_zero_window_still_answers_the_counts, an_over_budget_filter_is_the_backends_own_error,
    no_document_answers_an_empty_page, no_document_core,
    the_one_read_answers_the_page_and_the_summary_of_the_same_set,
    the_summary_counts_the_filtered_set,
};
