//! Applied-history rebuild with a `SWEEP` base feature.
//!
//! `SWEEP` records all whole-entity inputs plus the session `sweepTwist` and
//! `sweepTwistLaw` numbers on the applied row; `FEATURESUPPRESS`/`UNSUPPRESS`/
//! `FEATUREDELETE`/`FEATUREREORDER`/`ROLLBACK`/`ROLLFORWARD` replay the same
//! geometry the command built (single-segment kernel path, multi-segment
//! analytic path, twist and guide included). The numeric `FEATUREEDIT` on a
//! sweep row is refused with zero writes, a legacy sweep row without the twist
//! settings refuses rebuild without guessing (the `FEATUREEDIT <order> SWEEP
//! TWIST <deg> LAW <0|1|2>` mode is covered by `feature_edit_loft_sweep.rs`), and
//! a face sub-element profile (recorded
//! only as its parent body's id) refuses rebuild instead of approximating.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::extrude_profile::{exact_target, refusal_text};
use super::solids::unit_box;
include!("sweep_commands.rs");
include!("multi_sweep.rs");
