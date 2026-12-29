//! Applied-history rebuild with a `REVOLVE` base feature (fake modeler).
//!
//! `FEATUREEDIT` on the angle and `FEATURESUPPRESS`/`FEATUREUNSUPPRESS`/
//! `FEATUREDELETE`/`FEATUREREORDER`/`ROLLBACK`/`ROLLFORWARD` all replay the
//! recorded revolve base (profile rows plus an optional construction-axis LINE
//! plus the angle) and the downstream `BooleanSubtract`/`Shell` rows. The fake
//! modeler answers every operation with the unit box and logs the request, so
//! the command/rebuild layer is pinned independently of the kernel; the real
//! revolution is exercised by `cad-cli-tools/tests/solid_revolve_rebuild.rs`.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, EntityRenderAttributes, FeatureOperation, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::extrude_profile::{exact_target, refusal_text, TARGET_BODY};
use super::solids::{p, unit_box};
include!("revolve_command.rs");
include!("suppressing_downstream.rs");
