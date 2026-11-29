//! BIM query contracts (ADR-0042 D11).
//!
//! What must hold for the feature to be honest:
//!
//! 1. one source element split into several geometry rows is one component;
//! 2. facets AND across, terms OR inside one facet;
//! 3. property matching handles real/integer, bool and text without guessing;
//! 4. statistics count components, not geometry rows;
//! 5. an empty document is an empty page, and a revision change rebuilds;
//! 6. an over-budget filter is an explicit error, and row order is stable.

#![allow(unused_imports, unused_macros)]
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource,
    BimValue, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use cad_domain::*;

use super::*;
use crate::QueryRequest;

mod a_real_is_compared_with_an_integer;
mod level_1;
pub(crate) use a_real_is_compared_with_an_integer::{
    a_filter_over_64_terms_is_an_explicit_error, a_real_is_compared_with_an_integer,
    an_empty_database_returns_an_empty_page, level_filter_accepts_definition_id_or_display_name,
    rows_are_deterministically_ordered, summary_counts_each_source_element_once,
    the_index_is_rebuilt_when_the_revision_changes,
};
pub(crate) use level_1::{
    database_with, definitions, element, filter_ands_across_facets_and_ors_inside_one,
    index_groups_one_source_key_across_several_entities, key, keys_of, line,
    property_filter_matches_numeric_bool_and_text_values, property_set, real, request, row_keys,
    source, wall, LEVEL_1, LEVEL_2, MATERIAL_1, TYPE_1,
};
