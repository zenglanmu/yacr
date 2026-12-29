//! The architecture commands: `WALL`, `LEVEL`, `GRIDLINE`, `ROOM`.
//!
//! The exact-solid kernel is replaced by the shared fake extrude modeler, so
//! these contracts pin the command layer (validation, one revision, one undo
//! step, BIM identity) independently of the kernel. A carrier with no modeler
//! must refuse by name and write nothing.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::*;

mod levels;
mod openings;
mod slab_opening_support;
mod slab_openings;
use crate::app_arch::{real_property, text_property};
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimValue};
use cad_domain::Registration;
include!("wall_creates.rs");
include!("door_cuts.rs");
