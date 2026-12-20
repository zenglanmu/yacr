//! Native headless render and paper-space plot operations.

#![allow(unused_imports, unused_macros)]
use super::*;

mod camera;

mod paper_json;
mod render_gpu;
mod write_required_png;
pub(crate) use paper_json::WrittenPng;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use paper_json::{
    paper_json, plot_representation, plot_representation_with_mode, plot_visible, run_plot_png,
    select_plot_layout,
    synthetic_plot_database, write_png_for_frame,
};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use render_gpu::{
    plot_target, render_document, render_gpu, run_plot, run_plot_vector, run_render,
};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use write_required_png::{
    images_json, mesh_textures_json, paper_to_render_transform, representation_texture_keys,
    write_required_png,
};
