//! `PARAM {op: create|set|delete|rename|bind|unbind}` — parameter table and
//! binding edits (ADR-0043 D8/D9).
//!
//! [`crate::ParamOp::SetValue`] is the table-level value/expression write; the
//! property command's selection-scoped `param.<name>` write
//! ([`super::param_properties`]) is its narrow sibling. The structural operations
//! add/remove/rename rows, and the binding operations attach/detach element slot
//! bindings.
//!
//! Every op runs through the database's one merged write path,
//! [`cad_db::DrawingDatabase::apply_parametric_update`], so one command is one
//! transaction, one revision, one [`cad_db::ChangeSet`] and one undo step — the
//! parameter row and every re-derived element geometry move together. Nothing is
//! cascaded silently: deleting a parameter that a binding or another expression
//! still references is refused (`param.referenced`) instead of dropping the edge,
//! and a `Bind` naming a slot the type does not register is refused by the
//! database's static validation (`param.unknown_slot`).
//!
//! An empty or no-op op reports `param.unchanged`, opens no transaction and
//! records no history.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabase, ParamBindingPatch, ParamPatch, ParametricOutcome};
use cad_domain::param::{self, ParamBindings, ParamRow, ParamSeq};
use cad_history::DrawingUndoRecord;

#[allow(clippy::module_inception)]
mod param_command;
mod push_binding_patch;
pub(crate) use push_binding_patch::{
    push_binding_patch, refuse_if_referenced, to_cad, unchanged_outcome,
};
