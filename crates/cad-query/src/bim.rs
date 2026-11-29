//! BIM indexing, filtering and statistics over a [`DrawingDatabase`]
//! (ADR-0042 D11).
//!
//! The projection is deliberately read-only and derived: the database stays the
//! only authority, and nothing here writes back. [`BimIndex`] groups the BIM
//! rows by logical component ([`BimKey`], ADR-0042 D5) so one source element
//! split into several geometry rows counts once in
//! [`BimSummary`], while [`BimRow::entity_ids`] still lists every geometry row.
//!
//! # Lifecycle
//!
//! An index is built lazily per `(DatabaseId, Revision)` and cached on
//! [`QueryService`](crate::QueryService) — the same identity the existing
//! `last` binding uses. A document switch is still [`CadError::StaleResult`]
//! ([`QueryService::bim_query`] checks freshness before touching the index); a
//! revision change rebuilds the index, because a cached index from another
//! revision is never reused.
//!
//! # No silent narrowing
//!
//! A filter with more than [`BIM_MAX_FILTER_TERMS`] terms is refused with an
//! explicit [`CadError::InvalidInput`], never truncated. Unknown categories,
//! definition ids or property names are not errors: they simply select nothing.
//! A property filter only ever sees elements that actually declare that
//! `(pset, property)` pair, so `Ne` cannot be satisfied by a missing property.

#![allow(unused_imports, unused_macros)]
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

use cad_db::{
    BimDefinition, BimElement, BimEvidence, BimKey, BimPropertySet, BimSource, BimValue,
    DrawingDatabase,
};
use cad_domain::{CadError, CadResult, DatabaseId, EntityId, Revision};

use crate::{QueryPage, QueryRequest, QueryService};

mod bim_max_filter_terms;
mod build;
#[cfg(test)]
mod tests;
pub(crate) use bim_max_filter_terms::{fold, scalar_eq, BimGroup, Facet, EMPTY_ENTITIES};
pub use bim_max_filter_terms::{
    BimFacetCount, BimFilter, BimIndex, BimPropertyCount, BimPropertyFilter, BimPropertyOp,
    BimReal, BimRow, BimScalar, BimSummary, BIM_FILTER_TOO_MANY_TERMS, BIM_MAX_FILTER_TERMS,
};
pub(crate) use build::{apply_facet, facet_counts, intersect, row_sort_key};
