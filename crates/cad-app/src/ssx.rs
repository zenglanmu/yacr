//! `SSX` — the AutoCAD Express Tool selection-set builder.
//!
//! `SSX` is **not** `SELECTSIMILAR`: it builds an `ssget`-style filter list from
//! explicit criteria and returns the matching objects. This module owns the
//! typed criteria, the session-held filter being edited and the apply step. The
//! current-space matching engine lives here; the command contract is documented
//! in [`crate::command_id::select_filter`].
//!
//! ## Criteria
//!
//! The documented criteria are `Block`, `Color`, `Entity`, `Flag`, `LAyer`,
//! `LType`, `Style`, `Thickness` and `Vector`, plus the `Pick` template seed.
//! Each criterion holds **one value**: setting an existing criterion overwrites
//! it, and `Clear` removes it. The filter is **session state**
//! ([`SessionState::ssx_filter`]): it is not a drawing write, a revision bump or
//! an undo entry.
//!
//! Matching uses only **modelled** properties. `Flag` is the DXF
//! attributes-follow toggle (group 66): it matches an `INSERT` that carries at
//! least one attribute value, including a reference nested in a
//! [`cad_domain::SemanticGeometry::Compound`] cell. `Thickness` and `Vector`
//! (extrusion) still have no `cad-db` field, so setting one is recorded but
//! applying the filter is the named `ssx.thickness_not_modelled` /
//! `ssx.vector_not_modelled` refusal, never a silently weaker match. `Style` is
//! the resolved text-style name of TEXT/MTEXT, a MULTILEADER's annotation text
//! style or a DIMENSION's text style.
//!
//! ## Result
//!
//! The match set **replaces** the session selection. AutoCAD places the old
//! selection in its `Previous` selection set; this build has no `Previous` set,
//! so the pre-command selection is only read by `Pick` (the template) and is
//! then replaced — the documented mapping of the two models.
//!
//! One `ssx.result` diagnostic reports the new selection size and one
//! `ssx.criteria` diagnostic echoes the active filter, so a caller can see what
//! an overwrite or a clear actually left active. A filter with no criterion is
//! refused (`ssx.empty_filter`) rather than defaulting to "select all".

#![allow(unused_imports, unused_macros)]
use cad_db::DrawingDatabase;
use cad_domain::{
    CadError, CadResult, Diagnostic, DocumentId, EntityId, InstancePath, SelectionRef, SpaceId,
};

use crate::property_value::property_value;
use crate::select_filter::type_matches;
use crate::{
    Application, Command, CommandOutcome, CommandPayload, SelectionSet, SelectionToolPayload,
    SessionState,
};

mod filter_matches;
mod ssx_criterion;
pub(crate) use filter_matches::{
    attributes_follow, block_name, color_matches, filter_matches, model_ref, space_label,
    style_name,
};
pub(crate) use ssx_criterion::{current_space_entities, seed_filter, ssx_request};
pub use ssx_criterion::{SsxCriterion, SsxCriterionKind, SsxFilter, SsxRequest};
