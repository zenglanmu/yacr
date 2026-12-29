//! HATCH boundary association S5 P0 on the parametric / constraint write paths.
//!
//! The shared combined write path (`apply_drawing_changes_combined`) already
//! rebuilds or degrades an associated HATCH for every ordinary edit. These
//! tests pin the two remaining boundary-changing paths that rewrite element
//! geometry directly:
//!
//! * the parametric write paths (`apply_parametric_update` for `PARAM
//!   bind/unbind` and `SETENTITYPROPERTY param.<name>`, and
//!   `set_active_configuration` for `PARAM CONFIG`) reuse the same
//!   `hatch_rebind` hook, so a parameter-driven boundary change lands the
//!   rebuilt/degraded hatch in the same revision / `ChangeSet` / undo step;
//! * constraint commands (`DIMCONSTRAINT` / `GEOMCONSTRAINT`) solve and commit
//!   through the shared transaction path, and their undo record carries the
//!   dependent hatch patch so one undo restores boundary and hatch together.
//!
//! Topology rules pinned here mirror the ordinary-edit S5 contract: a boundary
//! that still closes keeps the association and rebuilds; a boundary that stops
//! closing degrades by clearing only the association and keeping the stored
//! hatch geometry; a hatch on a locked/frozen layer is skipped and keeps its
//! association; a non-associative hatch is never touched; a refused batch
//! writes nothing (hatch rows included); and no boundary edit produces a
//! duplicate or recursive hatch update.

#![allow(unused_imports, unused_macros)]
use super::super::inquiry::app_from_builder;
use super::hatch;
use super::hatch::undo_depth;
use super::param;
use super::*;

use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, LayerAttributes};
use cad_domain::param::{Expr, ParamBindings, ParamKind, ParamRow, ParamSeq, ParamTable};
include!("param_bind.rs");
include!("constraint_radius.rs");
