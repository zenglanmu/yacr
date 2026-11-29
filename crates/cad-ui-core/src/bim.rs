//! The BIM query **wire** (ADR-0042 D11): request parsing and the camelCase
//! answer the one `cad_bim_query` command returns.
//!
//! The backend (`cad_query::bim`) owns every rule — the index, the filter
//! semantics, the ordering, the paging and the counters. This module owns only
//! the transport shape: it turns the wire filter into a [`BimFilter`], maps the
//! backend rows into JSON, and refuses what it cannot express instead of
//! guessing.
//!
//! # Named for what it is
//!
//! The command only **queries** (a filtered, paged read plus its facet summary);
//! it is not a general "BIM host" that owns editing, saving or selection.
//! `cad_select_entities` is a separate command and does not travel through this
//! request. The transport that carries the request is the generic host-read
//! seam ([`crate::host_read::HostReadHost`]): a BIM query is one
//! [`crate::host_read::HostReadRequest`] kind, not a seam of its own.
//!
//! # Why the mapping is explicit
//!
//! `cad_query`'s types deliberately carry no serde derive (they are backend
//! values, not wire values). Every field below is therefore written out once, by
//! hand, so a backend field rename cannot silently change the frontend contract:
//! the compiler catches it here.
//!
//! # No silent narrowing
//!
//! * An unknown `value.kind` is [`BIM_UNSUPPORTED_VALUE`], never coerced (a
//!   string that looks like a number stays a string).
//! * A non-finite `real` is [`BIM_REAL_NOT_FINITE`], never rounded or clamped.
//! * Ids travel as `u64` (the frontend's `number`); the database mints ids from a
//!   monotonic counter, far inside that range.
//! * A carrier that cannot serve the query answers [`BIM_UNSUPPORTED`] by name —
//!   never an empty page that would read as "this document has no BIM data".
//!
//! # Wire shape (frozen)
//!
//! ```jsonc
//! // args of cad_bim_query
//! { "filter": { "categories": [], "levels": [], "types": [], "materials": [],
//!               "property": { "pset": "Pset_WallCommon", "property": "IsExternal",
//!                             "op": "eq",
//!                             "value": { "kind": "bool", "value": true } },
//!               "evidence": "declared" },
//!   "offset": 0, "limit": 100 }
//!
//! // cad_bim_query — one round trip answers the page and the facet summary of
//! // the same filtered set (`summary.total == total`)
//! { "databaseId": 1, "revision": 42, "total": 12, "offset": 0, "limit": 100,
//!   "rows": [], "stale": false,
//!   "summary": { "total": 12, "byCategory": [], "byLevel": [], "byType": [],
//!                "byMaterial": [] } }
//! ```
//!
//! The summary block is the former `cad_bim_summary` answer, unchanged in shape;
//! it now rides the single query command instead of a second round trip. Every
//! facet bucket is `{ key, name, count }`.
//!
//! Both answers used to be separate commands (`cad_bim_query` and
//! `cad_bim_summary`); the summary command is gone. Callers that only want counts
//! send the same request with `limit: 0` and read `summary`.

#![allow(unused_imports, unused_macros)]
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use cad_app::cad_query::bim::{
    BimFacetCount, BimFilter, BimPropertyCount, BimPropertyFilter, BimPropertyOp, BimReal, BimRow,
    BimScalar, BimSummary,
};
use cad_app::cad_query::QueryPage;
use cad_db::{BimEvidence, BimKey, BimSource};
use cad_domain::DatabaseId;

// -------------------------------------------------------------------- markers ---

mod bim_query_response;
mod bim_unsupported;
#[cfg(test)]
mod tests;
pub use bim_query_response::{query_response, BimFacetCountWire, BimQueryResponse, BimSummaryWire};
pub(crate) use bim_query_response::{wire_database, wire_id};
pub(crate) use bim_unsupported::default_limit;
pub use bim_unsupported::{
    BimEvidenceWire, BimFilterWire, BimObjectWire, BimOpWire, BimPropertyCountWire,
    BimPropertyFilterWire, BimQueryRequest, BimRowWire, BimSourceWire, BimValueWire,
    BIM_DEFAULT_LIMIT, BIM_REAL_NOT_FINITE, BIM_STALE, BIM_UNSUPPORTED, BIM_UNSUPPORTED_VALUE,
};
