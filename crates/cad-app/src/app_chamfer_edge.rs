//! ADR-0036 P2.0: `CHAMFEREDGE` — one or more exact edge chamfers (Round 61
//! multi-edge) on the selected body, committed as one transaction.
//!
//! The modeler capability already existed as a named refusal, so the command was
//! unreachable. This module makes it reachable through the host's ordinary
//! edge-pick capture **without** inventing an edge identity and without a second
//! tolerance:
//!
//! * the target is the **current selection**: exactly one directly addressable
//!   exact `AcDb3dSolid` body in model space. A face sub-element ref (what a body
//!   click produces through `Mesh::face_sources`) collapses to its owning body,
//!   exactly like MASSPROP's routing; a block-instance path is refused;
//! * each pick is a **seed point** — the `PickHit.point` the host resolved
//!   through the one pick funnel — and travels to the modeler as
//!   `SolidEdgeSelector::NearestToPoint`. The seeds are applied **in pick order**
//!   to the evolving body: every kernel answer becomes the next call's input.
//!   The kernel owns edge selection (its own `max(1e-9, 1e-3 · bbox diagonal)`
//!   rule), so `cad-app` adds no tolerance;
//! * the two set-back distances are the session typed channel
//!   ([`ToolParameter::ChamferDistanceA`] / `B`), read **at execute time**: the
//!   tool start deliberately does not validate them, because the distance
//!   controls are the only thing that can fix an out-of-range value;
//! * a body whose lift needs non-planar surfaces is **not** pre-judged here: the
//!   kernel answers `solid.lift_requires_planar` and that reason passes through
//!   unchanged. Any refusal on any seed returns before the document is touched,
//!   so the whole command writes nothing (all-or-nothing).
//!
//! The result replaces the selected row **in place**: same entity id, same
//! `AcDb3dSolid` type key, exactly one revision bump, exactly one undo entry, and
//! every refusal happens before the transaction (no revision, no history). One
//! run accepts at most 32 edges (`chamferedge.edge_budget`), a repeated seed is
//! `chamferedge.duplicate_seed`, and one seed keeps the historical single-edge
//! payload/diagnostic/undo-label verbatim. This is the same in-place edit shape
//! documented in
//! [`crate::app_drawing::modify_extra`].
//!
//! # Evidence boundary
//!
//! `cad-app` links no kernel: the contracts here use a fake modeler, and the real
//! `solidcore` chamfer is exercised by `cad-cli-tools/tests/solid_command.rs`.
//! Nothing here is GPU, pixel, carrier or performance evidence.

//! # Shared distance channel (by design)
//!
//! `ChamferMethod`/angle/`trim` are 2D `CHAMFER` concepts; CHAMFEREDGE always
//! consumes **both** `chamferDistanceA` and `chamferDistanceB` as 3D set-backs
//! from the one session channel, so a stale ANGLE-mode `B` becomes a real
//! set-back here.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, SolidEdgeSelector, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
    MAX_CHAMFER_DISTANCE,
};

/// Maximum number of edge picks one `CHAMFEREDGE` / `FILLETEDGE` run accepts
/// (Round 61 multi-edge capture).
///
/// The capture stops at this count (`draw kind '<key>' has reached its maximum
/// of 32 edge picks`) and the command refuses a longer seed list by name
/// (`chamferedge.edge_budget` / `filletedge.edge_budget`) before any kernel
/// work. 32 edges is one transaction's worth of sequential blends; the bound is
/// a command-level budget, not a kernel capability limit.
pub(crate) const MAX_SOLID_EDGE_PICKS: usize = 32;

/// Two seeds closer than this are the same click and are refused by name
/// (`*.duplicate_seed`) rather than letting the kernel pick an edge twice.
pub(crate) const DUPLICATE_EDGE_SEED_TOLERANCE: f64 = 1e-12;

mod chamfer_solid_edge;
mod solid_edit_target;
pub(crate) use chamfer_solid_edge::{describe_entity, invalid, validate_chamfer_distance};
pub use solid_edit_target::{
    chamfer_edge_target, extrude_cut_target, fillet_edge_target, hole_target, press_pull_target,
    shell_target, ChamferEdgeTarget, SolidEditTarget,
};
pub(crate) use solid_edit_target::{
    solid_face_edit_target, FaceEditWords, CHAMFER_WORDS, EXTRUDECUT_WORDS, HOLE_WORDS,
    PRESS_PULL_WORDS, SHELL_WORDS,
};
