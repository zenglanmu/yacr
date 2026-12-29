//! `INTERFERENCECHECK` multi-body contracts: two to eight selected whole
//! bodies/meshes are screened pairwise in selection order, at most four
//! overlapping exact pairs take the boolean path, and the rest report
//! `interference.pair_budget`. An empty selection auto-collects every top-level
//! model-space `Body3d`/`Mesh` in ascending entity id order. The two-body
//! contracts stay in the sibling `interference` module.

#![allow(unused_imports, unused_macros)]
use super::interference::{app_with, cube, exact_body, run, select, with_modeler, Answer, Call};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_kernel_adapter::BooleanOp;
include!("overlapping_bodies.rs");
include!("empty_selection.rs");
