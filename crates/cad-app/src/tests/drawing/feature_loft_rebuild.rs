//! Applied-history rebuild with a `LOFT` base feature.
//!
//! `LOFT` and `LOFT CLOSED` record the whole-entity profile inputs and the
//! `loft_closed` flag on the applied row; `FEATURESUPPRESS`/`FEATUREUNSUPPRESS`/
//! `FEATUREDELETE`/`FEATUREREORDER`/`ROLLBACK`/`ROLLFORWARD` replay the same
//! geometry the command built (the fake modeler answers downstream cut/shell
//! operations with the unit box and logs every call, while the Loft base itself
//! never touches it). The numeric `FEATUREEDIT` on a loft row is refused with
//! zero writes, and a legacy loft row without `loft_closed` refuses rebuild
//! without guessing; the `FEATUREEDIT <order> LOFT CLOSED|OPEN` mode is covered
//! by `feature_edit_loft_sweep.rs`.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::extrude_profile::{exact_target, refusal_text, TARGET_BODY};
use super::solids::unit_box;
include!("open_closed.rs");
include!("rollback_rollforward.rs");
