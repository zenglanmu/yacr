#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::*;

use crate::{
    DisplayFragment, DisplayPrimitive, DisplayRepresentation, ProviderRegistry,
    RepresentationContext,
};

use super::clip_polygon::{clip_conic, clip_mesh, clip_polyline};
use super::clip_reason;
use super::image::{visible_image, ImageRegion};
use super::selection::{ClipRefusal, ViewportState};
use super::view::viewport_transform;

#[path = "build/build_paper.rs"]
mod build_paper;
#[path = "build/fragment_like.rs"]
mod fragment_like;
#[path = "build/merge_weaker.rs"]
mod merge_weaker;
pub use build_paper::{
    build_paper_space, build_paper_space_plot, build_paper_space_plot_with_viewport_overrides,
    build_paper_space_with_viewport_overrides,
};
pub(crate) use fragment_like::{
    fragment_like, push_unique_diagnostic, report_body_edges_derived, report_clip_degradation,
};
pub(crate) use merge_weaker::{merge, weaker};
