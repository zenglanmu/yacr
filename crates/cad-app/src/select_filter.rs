//! The 2026-11-07 selection/filter/visibility batch (`QSELECT`, `FILTER`,
//! `GETSEL`, `SELECTCOUNT`, `HIDEOBJECTS`, `ISOLATEOBJECTS`,
//! `UNISOLATEOBJECTS`) plus the AutoCAD-2026 dialog semantics of `QSELECT` and
//! `FILTER`.
//!
//! `SSX` is dispatched by [`crate::Application::select_matching_properties`] but
//! implemented in [`crate::ssx`]: it is the Express-Tool criteria builder, not a
//! template-signature query, so it has its own module and contract.
//!
//! Every command here is a **selection or session** operation: it mutates
//! `SessionState::selection` / `SessionState::hidden_entities` and calls
//! [`SessionState::begin_selecting`] when it changes the selection. It never
//! opens a transaction, bumps a drawing revision, writes `cad-history` or
//! produces a `ChangeSet`. The full per-command contract is in
//! [`crate::command_id::select_filter`]; this module is its implementation.
//!
//! ## Candidate set
//!
//! The **entire-drawing** scope enumerates every **entity of the current
//! space** (model space or the active paper layout). AutoCAD's wording is
//! "entire drawing"; current-space semantics are a **declared Build choice**
//! (current-space scoping is not documented by Autodesk). A filter is a data
//! query, not a screen query, so layer off/frozen state does not exclude an
//! entity. The **current-selection** scope reads the existing selection refs;
//! member refs (non-empty instance path) are kept, sub-element refs are not.
//!
//! **Block-instance members are candidates**: a top-level `INSERT` contributes
//! *both* itself (so `TYPE = INSERT` still matches) and every member of its
//! block definition at every nested level. Each member is selected through its
//! `InstancePath`, so two placements of one block are distinct results; the
//! `Layer`, `Space` and `Name` predicates read the member's **effective**
//! layer, its root `INSERT`'s top-level space and that root block's name.
//! Members are read-only for edit commands, which still refuse a non-empty
//! instance path.
//!
//! Expansion is bounded: a cyclic or over-deep block chain is the named
//! `select_filter.block_expansion` refusal, and the total candidate count is
//! capped at [`MAX_QUERY_CANDIDATES`] (`select_filter.candidate_budget`). Both
//! refusals leave the session selection, revision and undo history untouched.
//! Zero matches is a named diagnostic, not an error.
//!
//! ## Structured dialog semantics
//!
//! The legacy `CommandPayload::SelectFilter` form is the one-shot
//! `PROPERTY VALUE` line. The structured
//! [`crate::SelectionToolPayload::QSelect`]/`Filter` form carries the rest of the
//! dialog without a dialog:
//!
//! * operators `Equals`, `Not Equal To`, `Greater Than`, `Less Than`,
//!   `Greater Than Or Equal`, `Less Than Or Equal`, `*Wildcard Match*` and
//!   `Select All`;
//! * scope **entire drawing** or **current selection**;
//! * apply mode **include in new set**, **exclude from new set** or **append**;
//! * the **shared modelled property set** (object type, layer, colour, linetype,
//!   lineweight, linetype scale, transparency, space, text content and block
//!   name). AutoCAD does **not** document FILTER and QSELECT property sets as
//!   identical, so this is a declared common subset, not a parity claim.
//!
//! FILTER expressions are typed logical trees: `AND`/`OR` (≥ 1 member), `XOR`
//! (exactly 2) and `NOT` (exactly 1), with balanced Begin/End groups represented
//! by [`FilterExpression::Group`]. The arity rules are validated before any
//! match; an invalid tree is a named refusal and changes nothing. Named filters
//! (`filter.nfl`) are host file I/O: this build has no host bridge and refuses
//! them by name (`filter.named_unsupported`).
//!
//! The object-type table, the predicate/expression evaluation and the legacy
//! `PROPERTY VALUE` parsing live in the `types`, `predicate` and `parse`
//! submodules of this file; `type_matches` and `geometry_key` are re-exported
//! here so their paths are unchanged.

#![allow(unused_imports, unused_macros)]
use crate::command_payload::{
    validate_expression, validate_predicate, SelectionApply, SelectionScope,
};
use crate::property_value::property_value;
use crate::{
    Application, Command, CommandId, CommandOutcome, CommandPayload, SelectionRef, SelectionSet,
    SelectionToolPayload, SessionState,
};
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{
    CadError, CadResult, Diagnostic, DocumentId, EntityId, InstancePath, LayerId, SpaceId,
};

mod parse;
mod predicate;
mod types;

use parse::{is_named_filter_query, legacy_apply, legacy_predicate, named_filter_refusal};
use predicate::SelectionQuery;

pub use types::{geometry_key, type_matches};

mod batch;
mod query_candidates;
pub(crate) use batch::batch;
pub use query_candidates::ref_hidden;
pub(crate) use query_candidates::{
    command_name, model_ref, no_match_message, prefix, query_candidates, require_none_payload,
    selection_outcome, template_signature, EntitySignature, QueryCandidate, MAX_QUERY_CANDIDATES,
};
