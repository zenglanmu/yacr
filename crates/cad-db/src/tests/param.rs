//! The merged parametric write path (`DrawingDatabase::apply_parametric_update`).
//!
//! What must hold (ADR-0043 D6/D8):
//!
//! 1. static failures refuse the whole batch — the database, the side table and
//!    the revision stay untouched;
//! 2. one batch is **one** revision and **one** `ChangeSet`;
//! 3. the scope names `TableKind::Parameters` **and** every shard whose row was
//!    rewritten. `copyable_shard` in `cad-store-zip` copies any shard it was not
//!    told about, so a missing `element()` would save the old `params`/geometry
//!    bytes on the second save while reporting success;
//! 4. a geometry failure keeps last-good geometry and publishes
//!    `param.blocked`; it never refuses the parameter commit;
//! 5. an empty batch is a no-op.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;

use cad_domain::param::{
    BinaryOp, Expr, ParamSeq, ParamTable, PARAM_GEOMETRY_FAILED, PARAM_UNKNOWN_REFERENCE,
    PARAM_UNKNOWN_SLOT,
};
use cad_domain::ymodel::{shard_of, ModelKey};
use cad_domain::{
    DatabaseId, DocumentIdentity, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry,
    TransactionId, UnitContext,
};
use serde_json::{json, Value};

use super::*;

mod one_commit_is_one_revision_and_one_changeset;
mod undo_of_a_bind_restores_the_pre_bind_geometry;
pub(crate) use one_commit_is_one_revision_and_one_changeset::{
    a_binding_patch_for_an_unknown_entity_is_refused,
    a_builder_binding_for_an_unknown_entity_is_refused, a_cycle_refuses_the_whole_batch,
    a_dangling_reference_refuses_the_whole_batch,
    a_degenerate_binding_keeps_stored_geometry_and_repeats_on_reopen,
    a_geometry_failure_keeps_last_good_geometry_and_reports_blocked,
    a_noop_binding_patch_still_marks_its_shard,
    a_stale_stored_radius_is_diagnosed_but_not_rewritten_on_open, an_empty_batch_is_a_noop,
    an_unknown_slot_refuses_the_whole_batch, circle_geometry,
    one_commit_is_one_revision_and_one_changeset, snapshot_of, stale_radius_db,
    the_same_batch_on_two_identical_databases_is_deterministic,
};
pub(crate) use undo_of_a_bind_restores_the_pre_bind_geometry::{
    a_binding_on_an_insert_is_refused_by_the_build,
    a_binding_only_change_on_a_locked_layer_is_refused,
    a_dangling_binding_is_refused_not_downgraded_to_blocked,
    a_geometry_write_on_a_locked_layer_is_refused,
    an_over_budget_parameter_table_is_refused_on_encode_and_decode, lock_layer_zero,
    unbinding_forward_keeps_the_last_evaluated_geometry,
    undo_of_a_bind_restores_the_pre_bind_geometry,
};
