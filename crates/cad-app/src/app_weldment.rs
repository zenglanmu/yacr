//! Weldment structural members (`STRUCTURALMEMBER <size>`).
//!
//! The bounded weldment slice: each selected **vertical (Z-aligned)** model LINE
//! becomes a square-section solid member, extruded along the line with the
//! injected modeler. Members are new `Body3d` rows and are recorded as
//! `tables/weldment.json` rows (minor 44) for the FeatureManager tree. Gussets,
//! end caps, weld beads, profiles from a library, and horizontal/skewed members
//! are explicit boundaries.

#![allow(unused_imports, unused_macros)]
use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_domain::{BrepCurve, EntityId, Point3, SemanticGeometry, TaskStamp};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
};

mod end_trim;
mod gusset;
mod structural_member;
mod weld_bead;
mod weldment_end_cap;
mod weldment_member;
pub(crate) use weldment_end_cap::{invalid, section_profile, square_profile};
pub use weldment_end_cap::{WeldmentEndCap, WeldmentGusset, WeldmentWeld};
pub(crate) use weldment_member::{extrude_member, subtract_member};
pub use weldment_member::{
    weldment_cut_rows, WeldProfile, WeldProfileInput, WeldSymbol, WeldmentCutRow, WeldmentMember,
};
