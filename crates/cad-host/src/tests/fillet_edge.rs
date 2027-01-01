//! Host contracts for `FILLETEDGE`'s edge-pick capture (single- and multi-edge).
//!
//! `FILLETEDGE` is a **solid edge** edit: each captured seed is the
//! `PickHit.point` the ordinary pick funnel resolved, the target body is the
//! current selection, and Enter turns the capture into the host-built
//! `CommandPayload::SolidEdgeSeed { body, seed }` (one pick) or
//! `CommandPayload::SolidEdgeSeeds { body, seeds }` (two or more picks in
//! capture order); the radius is the session typed channel. These tests drive
//! the real `HostCore` request path (no UI, no GPU) and pin that shape, including
//! a perspective view where the historical `world_point` route
//! (`Viewport::screen_to_work_plane`) would hard-stamp a fabricated `z`.
//!
//! Synthetic capture/wire contracts over `HostCore`; **no kernel runs here** and
//! this is not visual/GPU evidence. The kernel round is exercised by
//! `cad-kernel-solidcore/tests/fillet.rs`.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::{
    AppMode, Camera, CommandId, DrawIntent, DrawToolKind, ExtendedCommandId, Projection,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, InstancePath,
    LayerId, Mesh, ObjectId, Precision, Registration, Revision, SemanticGeometry, SpaceId,
    SubElementId,
};
use cad_kernel_adapter::{
    ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOutcome, SolidRequest, SolidResult,
    SolidUnsupportedReason,
};

mod fixtures;
mod multi_pick;
mod one_pick;
mod tool_start;

pub(crate) use fixtures::{
    box_body, captured_points, click_logical, inject_fake_modeler, install_bodies,
    metrics_revision, p3, perspective_view, screen_of, select_body, start_fillet_edge, top_view,
    FakeModeler, BODY_A, BODY_B,
};
