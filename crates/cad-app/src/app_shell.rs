//! `SHELL`: hollow one selected exact **axis-aligned box** in place.
//!
//! The pinned `solidcore` seam reports `shell: false` (no generic offset-shell
//! operation), so this first slice deliberately does **not** invent one. It
//! composes the two exact operations the kernel does support:
//!
//! 1. a box primitive for the inner cavity, inset by the wall thickness on X/Y
//!    and extended through the top face; and
//! 2. an exact `Boolean::Subtract` of that cavity from the selected body.
//!
//! The result is a real exact `Body3d { Solid, Exact }` with an open top and a
//! uniform wall, replaced in place (one revision, one undo entry). It is not a
//! mesh approximation and not a shrunken display shell.
//!
//! # Scope and named refusals
//!
//! This slice supports **one axis-aligned box body** (six planar faces, two per
//! world axis, no placement). Every other exact solid — a cylinder, a rotated
//! box, a body with NURBS faces — is refused with `shell.requires_axis_aligned_box`
//! before any kernel work instead of being silently approximated. The wall is
//! 10% of the box's smallest extent; the top face is the removed face. A
//! user-typed thickness/face selection needs the PropertyManager field this
//! command does not have yet (the mechanical status strip only projects an
//! active tool's parameters), so those remain explicit limitations, not hidden
//! claims.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, PrimitiveSpec, SolidOperation, SolidOutcome, SolidProduct,
    SolidRequest,
};

mod opening_face;
mod shell_wall_ratio;
pub(crate) use opening_face::{cavity_box, invalid, opening_face, rebuild_shell_brep};
pub use shell_wall_ratio::SHELL_WALL_RATIO;
pub(crate) use shell_wall_ratio::{
    axis_aligned_box, axis_of, component, parse_opening_label, BoxExtents, FaceAxis,
    DEFAULT_OPENING,
};
