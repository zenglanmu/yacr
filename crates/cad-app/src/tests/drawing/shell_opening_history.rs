//! `SHELLBOX` opening-face history: a non-default opening is recorded on the
//! applied shell row and every rebuild path (`FEATUREEDIT`, suppression, rollback)
//! replays that opening instead of hard-coding the default `+Z` top face.
//!
//! The fake modeler answers every extrusion/primitive/subtract with the unit
//! box and logs the cavity `PrimitiveSpec`, so the opening face is pinned by
//! the cavity's exact extents while the command/rebuild layer is tested without
//! the real kernel.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, PrimitiveSpec, SolidModeler, SolidOperation,
    SolidOutcome, SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::solids::unit_box;
include!("shellbox_records.rs");
include!("rollback_rollforward_rebuild.rs");
