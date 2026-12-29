//! Contract for the generic host-read envelope (ADR-0042 D11).
//!
//! What must hold: the `kind` tag is the single documented spelling, a known
//! kind round-trips, a request that omits the page window gets the documented
//! default, an unknown kind is refused **by name** (never coerced into BIM), and
//! a carrier with no seam answers the kind's own refusal.

use super::*;

use cad_app::cad_query::bim::BimSummary;
use cad_app::cad_query::{QueryPage, QueryRequest};
use cad_domain::{DatabaseId, DocumentId, RequestId, Revision};

use crate::action_recorder::{
    ActionMacroSummary, ActionRecorderSnapshot, ACTION_RECORDER_UNSUPPORTED,
};
use crate::bim::{query_response, BimQueryResponse};
use crate::mechanical::{
    MechanicalTreeResponse, MechanicalTreeRow, MECHANICAL_TREE_KIND, MECHANICAL_TREE_UNSUPPORTED,
};
use crate::param::{ParamListResponse, ParamListRow, PARAM_LIST_KIND, PARAM_LIST_UNSUPPORTED};
include!("known_kind.rs");
include!("purge_candidates.rs");
