//! `CENTERMARK` / `CENTERLINE` on drawing-copy geometry (`VIEW_*`/
//! `SECTION_*`/`DETAIL_*`): whole-entity model-space copies on one displayed
//! copy layer are projected through that layer's viewport and written as
//! static paper LINE annotations (layer 0, `draw_order = 805`, z = 0, one
//! transaction / undo). Arm length and `EXTENSION`/`GAP` are paper mm; copy
//! rows stay untouched and other selections keep the existing refusals.
#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::DashLayerOps;
use crate::tests::inquiry::app_from_builder;
use cad_db::Layer;
include!("centermark_front.rs");
include!("centermark_copy.rs");
