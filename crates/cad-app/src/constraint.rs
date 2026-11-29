//! `GEOMCONSTRAINT`: project selected sketch lines with the shared
//! `cad-constraint` solver.
//!
//! First slice: straight `LINE` rows only. Each command adds a relation to
//! [`SessionState::constraint_relations`] and re-solves **all** relations over
//! the union of their lines, then writes every solved endpoint in one
//! transaction/revision/undo step. Re-solving the whole set is what keeps a later
//! constraint from silently breaking an earlier one; a conflicting set refuses and
//! leaves both the geometry and the relation list unchanged.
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
mod nearest_endpoints;
mod selection_lines;
mod sketch_constraint;
pub(crate) use nearest_endpoints::{
    distance, invalid, loaded_constraint_residual, nearest_endpoints, relations_from_table,
    relations_to_table, solve_imported_relations,
};
pub(crate) use selection_lines::{build_model, line_length, relation_constraints};
pub use sketch_constraint::{ConstraintRelation, SketchConstraint};
pub(crate) use sketch_constraint::{SelectedLine, SelectedPoint, SelectedRadial, SolveModel};
