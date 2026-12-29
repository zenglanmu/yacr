//! `FEATUREEDIT` non-numeric modes on an applied Loft or Sweep base row.
//!
//! `FEATUREEDIT <order> LOFT CLOSED|OPEN` writes the row's `loft_closed` flag
//! and `FEATUREEDIT <order> SWEEP TWIST <deg> LAW <0|1|2>` writes
//! `sweep_twist`/`sweep_twist_law`; both replay the chain from the recorded
//! inputs (downstream cuts recomputed, one transaction/undo/revision). A legacy
//! row missing the fields is completed by the edit. The historical numeric form
//! still refuses Loft/Sweep rows with the old `feature.edit_unsupported` texts,
//! and wrong row types/invalid sweep values write nothing.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::extrude_profile::refusal_text;
use super::solids::unit_box;
include!("loft_feature.rs");
include!("loft_feature_edit.rs");
