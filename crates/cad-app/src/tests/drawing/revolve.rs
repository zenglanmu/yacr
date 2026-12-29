//! `REVOLVE` command contracts.
//!
//! A **fake** modeler answers `RevolveProfile` with the unit box, so the command
//! layer (profile validation, construction-line axis identification and plane
//! check, world-axis fallback, one-transaction insert) is pinned independently of
//! the kernel. The real kernel is not linked into `cad-app`: whether solidcore
//! accepts an arbitrary axis origin/direction is NOT VERIFIED by this file.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DrawingDatabaseBuilder, EntityRenderAttributes, Layer};
use cad_kernel_adapter::{
    ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::extrude_profile::line;
use super::solids::{p, unit_box};
include!("selected_construction.rs");
