//! BIM expansion: `CEILING`, `STAIR`, `RAMP`, `FOOTING`, MEP runs and regions.
//!
//! The exact-solid kernel is replaced by the shared fake extrude modeler, so
//! these contracts pin validation, profile construction, exact-solid call
//! arguments, one revision / one undo step and the declared BIM identity
//! independently of the kernel.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimEvidence, BimValue};
use cad_domain::{BrepCurve, Registration};

mod mep_runs;
include!("ceiling_defaults.rs");
include!("bimarea_bimspace.rs");
