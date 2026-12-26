//! `GEOMCONSTRAINT`: project selected sketch lines with the shared
//! `cad-constraint` solver.
//!
//! Relations cover `LINE`/`POINT` rows plus `CIRCLE`/`ARC` radii and centers
//! (`CONCENTRIC`, `TANGENT` on a LINE and a CIRCLE/ARC/ELLIPSE,
//! `RADIUS`/`DIAMETER`, `MIDPOINT` over one POINT and one LINE or ARC,
//! `SYMMETRIC` over two POINTs, two LINEs or
//! two CIRCLE/ARC entities about a LINE axis, `PIERCE` driving one POINT onto
//! a LINE/CIRCLE/ARC/ELLIPSE, `FIX` locking the current geometry of one
//! LINE/POINT/CIRCLE/ARC).
//! Each command adds a relation to
//! [`SessionState::constraint_relations`] and re-solves **all** relations over
//! the union of their entities, then writes every solved point/endpoint/center/
//! radius in one transaction/revision/undo step. Re-solving the whole set is
//! what keeps a later constraint from silently breaking an earlier one; a
//! conflicting set refuses and leaves both the geometry and the relation list
//! unchanged.
//!
//! The relation list persists with the document (`tables/constraints.json`,
//! format minor 33; axis/coordinate rows make it 34): `snapshot_document` writes it, `install_snapshot` decodes
//! and re-solves it before installing the session, and deleting a constrained
//! line prunes the relation at the shared reconciliation point so an orphan row
//! is never saved. Undo/redo of a deleting edit restores the geometry but not the
//! relation (the relation list is not part of the drawing undo record).

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_constraint::{Constraint, SolveOptions, SolveStatus};
use cad_db::DbEntity;
use cad_history::{drawing_patch, DrawingUndoRecord};

mod apply_sketch_constraint;
mod apply_sketch_constraint_with_value;
mod ellipse_support;
mod fix;
mod midpoint_symmetric;
mod nearest_endpoints;
mod pierce;
mod selection_lines;
mod sketch_constraint;
mod tangent;
pub(crate) use ellipse_support::{ellipse_support, ellipse_support_with_code};
pub(crate) use midpoint_symmetric::{arc_midpoint_direction, arc_start_sweep};
pub(crate) use nearest_endpoints::{
    distance, invalid, loaded_constraint_residual, nearest_endpoints, relations_from_table,
    relations_to_table, signed_line_distance, solve_imported_relations,
};
pub(crate) use selection_lines::{build_model, line_length, relation_constraints};
pub use sketch_constraint::{ConstraintRelation, SketchConstraint};
pub(crate) use sketch_constraint::{
    SelectedEllipse, SelectedLine, SelectedPoint, SelectedRadial, SolveModel,
};
