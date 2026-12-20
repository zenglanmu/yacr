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

#[path = "build/build_fragment_like_4.rs"]
mod build_fragment_like_4;
#[path = "build/build_merge_4.rs"]
mod build_merge_4;
#[path = "build/build_paper_space_3.rs"]
mod build_paper_space_3;
pub(crate) use build_fragment_like_4::{
    fragment_like, push_unique_diagnostic, report_body_edges_derived, report_clip_degradation,
};
pub(crate) use build_merge_4::{merge, weaker};
pub use build_paper_space_3::{
    build_paper_space, build_paper_space_plot, build_paper_space_plot_with_viewport_overrides,
    build_paper_space_with_viewport_overrides,
};
