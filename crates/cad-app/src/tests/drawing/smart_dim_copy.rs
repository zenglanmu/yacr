//! `DRAWSMARTDIM` on a selected drawing-copy geometry row (`VIEW_*`,
//! `SECTION_*`, `DETAIL_*`): the copy layer's viewport projects the copy and
//! the measured value is the copy's displayed geometry (projected line length,
//! copy circle diameter, copy arc radius, copy ellipse major diameter), not the
//! original 3D model measurement. Copy layers without a matching viewport or
//! hidden copy layers keep the existing refusals; the model-entity path is
//! unchanged, and two copy LINEs on the same displayed copy layer take the
//! existing angle/parallel-distance path through that layer's viewport.

use super::*;
use crate::command_payload::DashLayerOps;
use crate::tests::inquiry::app_from_builder;
use cad_db::Layer;
include!("front_copy.rs");
include!("hidden_unmapped.rs");
