//! Shared fixtures for the ACIS writer tests: authored planar B-reps, the
//! comparison helpers and the export-side body/block builders.
//!
//! Kept in one module so `tests::acis` (writer round trip and refusals) and
//! `tests::acis_export` (export contracts) use the *same* geometry instead of
//! two drifting copies, and so each test file stays inside the 1000-line gate.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_domain::{BrepCurve, BrepFace, BrepLoop, BrepShell, BrepSurface};
use cad_kernel_adapter::{
    tessellate_exchange, SolidExchange, TessellationBudget, TessellationTolerance,
};

use crate::export::acis::brep_to_sat;
use crate::sat_to_brep;

mod add;
mod block_entities;
pub(crate) use add::{
    add, assert_brep_equivalent, assert_loops_lie_in_their_planes, box_brep, brep_bounds, cross,
    diagonal, dot, newell, norm, planar_face, pyramid_brep, read_document, round_trip, scale,
    single_shell, solid_body, solid_body_with_display, sub, tessellated_volume, unit, wedge_brep,
};
pub(crate) use block_entities::{block_entities, db_with_blocked_solid};
