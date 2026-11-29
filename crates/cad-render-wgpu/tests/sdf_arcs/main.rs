//! SDF conic (analytic circle/arc) fences — real GPU, slice B.
//!
//! These are **real-GPU** integration tests (the same headless path as
//! `headless_render.rs`: a real wgpu device on whatever adapter is visible, the
//! Quadro P620 / Vulkan on the project machine). They assert the SDF raster
//! against the **f64 analytic curve** the conic represents, so a wrong
//! parameterization, a missing `discard`, or a bad precision reduction fails.
//! See `docs/adr/0008-sdf-conic-rendering.md`.

#![allow(unused_imports, unused_macros)]
use cad_domain::{DocumentId, EntityId, InstancePath, Point3, SelectionRef, TaskStamp};

use cad_render_wgpu::headless::{create_headless_gpu, HeadlessGpu, RgbaImage};

use cad_render_wgpu::{BackendPreference, Camera2d, RenderTarget, Renderer};

use cad_scene::{LinetypePattern, RenderBatch, RenderConic, RenderTopology, SceneDelta};

use std::f64::consts::TAU;

mod arc_core;
mod arc_ink;
#[path = "main/main_size.rs"]
mod main_size;
#[path = "main/main_vertical_line.rs"]
mod main_vertical_line;
mod unified_line;
pub(crate) use main_size::{
    aligned_camera, analytic_distance, arc, band_peak, camera, chord_lines_batch, circle,
    conic_batch, coverage, coverage_at, gpu, init, perpendicular_ink, pixel_at, pixel_coord,
    pixel_world, radial_ink, rendered_coverage, scene, source, straight_lines, SIZE,
};
pub(crate) use main_vertical_line::{core_mask, mask_components, vertical_line};
