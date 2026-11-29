//! BIM property-row contracts (ADR-0042 D4).
//!
//! The panel emits seven fixed `bim_*` keys, plus one dynamic row per stored,
//! non-null PSet property (`bim.pset.{set}.{property}`), capped per element.
//! These tests read the real `cad-app` projection over a real
//! `DrawingDatabase`, so a duplicate or unstable dynamic key fails here before
//! it could silently drop a row under the multi-selection `find` lookup.
//!
//! The dynamic key grammar has one implementation ([`BimPropertyKey`]): these
//! tests pin its canonical form, the strict parse and the `editable`/`kind`
//! rules the panel and the wire admission both rely on.
#![allow(unused_imports, unused_macros)]
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource,
    BimValue, DbEntity, DbObject, DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    DatabaseId, DocumentId, EntityId, InstancePath, LayerId, ObjectId, Revision, SelectionRef,
    SemanticGeometry, SubElementId,
};

use crate::selection::{
    model_ref, PropertyGroup, PropertyKind, PropertyRow, SelectionProperties, SelectionSet,
};
use crate::selection_bim::{is_bim_property_key, BimPropertyKey, MAX_DYNAMIC_BIM_ROWS};

mod selection_bim_tests_at_most_64_dynamic_rows_per_element;
mod selection_bim_tests_entity;
pub(crate) use selection_bim_tests_at_most_64_dynamic_rows_per_element::{
    a_bim_key_round_trips_through_key_and_parse, a_mismatched_label_makes_the_row_not_editable,
    a_non_bim_element_has_no_bim_rows, a_non_canonical_bim_key_is_not_a_bim_key,
    at_most_64_dynamic_rows_per_element, bim_evidence_is_localized_via_catalog,
    bim_rows_do_not_duplicate_keys_under_multi_select, catalog_entry,
    dynamic_rows_are_editable_only_for_addressable_scalar_values,
    dynamic_rows_never_offer_picker_options, mismatched_labels_across_a_multi_selection_show_mixed,
    unique_keys, EN_CATALOG, ZH_CATALOG,
};
pub(crate) use selection_bim_tests_entity::{
    a_null_property_has_no_row, a_real_property_with_a_unit_is_a_text_row,
    a_real_property_without_a_unit_is_a_number_row, bim_database,
    bim_panel_rows_keep_the_seven_static_keys_and_drop_the_pset_summary,
    bim_pset_properties_become_one_row_each, definitions, dynamic_rows,
    dynamic_rows_have_unique_keys_and_human_labels, extract, line, property, property_set, row,
    set, wall, wall_with, BIM_KEYS, ENTITY, OTHER,
};
