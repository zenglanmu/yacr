//! `INTERFERENCECHECK`: bounded read-only interference evaluation of two or
//! more bodies/meshes (the multi-row and pair-budget contracts live in the
//! sibling `interference_multi` module). The exact contracts use a fake
//! [`SolidModeler`] so the command layer is pinned independently of the kernel;
//! the known overlapping boxes are exercised against the real `solidcore`
//! modeler by the `cad-cli-tools` integration contract.

#![allow(unused_imports, unused_macros)]
use super::solids::unit_box;
use super::*;
use crate::tasks::{SolidBooleanOperand, SolidBooleanPlan};
use crate::tests::inquiry::app_from_builder;
use cad_kernel_adapter::{
    BooleanOp, MassAccuracy, ModelerCapabilities, ModelerPrimitives, SolidMassProperties,
    SolidModeler, SolidOperation, SolidOutcome, SolidProduct, SolidRequest, SolidResult,
    SolidUnsupportedReason,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
include!("disjoint_mesh.rs");
include!("touching_faces.rs");
