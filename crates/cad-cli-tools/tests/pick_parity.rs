//! GPU id-pass picking vs CPU picking, on real DWG fixtures.
//!
//! ## What it measures
//!
//! For each committed real-DWG fixture the harness:
//!
//! 1. imports the drawing and builds the display scene exactly like
//!    `realscene_render_perf` / `cad-cli-tools render` (shared app path, real
//!    font engine, `SceneCache::build_compact`);
//! 2. uploads it to a **real headless wgpu device** and renders one frame;
//! 3. samples a grid of pixels. Each sample is picked twice:
//!    * **GPU** — `Renderer::pick_at`, the on-demand id pass plus a one-texel
//!      readback (the P3a-1 machinery);
//!    * **CPU** — `cad_app::picking::pick_at_screen`, the reference path
//!      (`cad_spatial` precise picking over the database);
//! 4. classifies every sample and reports per class.
//!
//! ## Honest scope
//!
//! * Real DWG geometry on the default Vulkan ICD (no `VK_ICD_FILENAMES` is ever
//!   set here). The adapter line in the report is the actual run's adapter.
//!
//! The two picks have deliberately different semantics and the harness does not
//! pretend otherwise. The GPU pick is **exact at the pixel**: it reports the
//! front-most fragment the rasterizer actually produced. The CPU pick is a **ray
//! with a tolerance** (`TolerancePolicy`'s interaction radius in logical pixels),
//! so it can hit geometry that passes near the pixel without covering it. A
//! sample the CPU hits and the GPU does not is therefore not a defect.
//!
//! Where **both** sides hit, two rates are reported: the exact-match rate and the
//! rate at which the CPU can reproduce the GPU's entity at that pixel. A
//! disagreement the CPU cannot reproduce at all is printed in full and fails the
//! test — it is never smoothed over. Sub-element (mesh face) identities are not
//! compared: the id pass cannot derive a face (no primitive index in the fragment
//! stage), so the comparison is entity-level only.
//!
//! Not part of the default CI gates (`#[ignore]`): it needs real DWGs and a real
//! GPU. Run it with
//! `cargo test -p cad-cli-tools --test pick_parity --locked -- --ignored --nocapture`
//! and override the sample budget with `YACR_PICK_PARITY_GRID=<cols>x<rows>` (or
//! the fixture list with `YACR_PICK_PARITY_DWGS=<colon-separated paths>`).

#![cfg(not(target_arch = "wasm32"))]
#![allow(unused_imports, unused_macros)]
use std::path::PathBuf;
use std::sync::Arc;

use cad_app::camera::{Camera, Projection};
use cad_app::host::HostController;
use cad_domain::{Point3, TaskStamp, TolerancePolicy};
use cad_render_wgpu::headless::{create_headless_gpu, HeadlessGpu};
use cad_render_wgpu::{BackendPreference, Camera2d, RenderTarget, Renderer};
use cad_representation::{ProviderRegistry, RepresentationContext};
use cad_scene::{RenderTopology, SceneBudget, SceneCache, SceneDelta};
use cad_spatial::{pick_closest, BackFacePolicy, PickOptions};

#[path = "pick_parity/pick_parity_gpu_id_pass_matches_cpu_picking_on_real_fixtures.rs"]
mod pick_parity_gpu_id_pass_matches_cpu_picking_on_real_fixtures;
#[path = "pick_parity/pick_parity_repo_root.rs"]
mod pick_parity_repo_root;
#[path = "pick_parity/pick_parity_run_fixture.rs"]
mod pick_parity_run_fixture;
pub(crate) use pick_parity_gpu_id_pass_matches_cpu_picking_on_real_fixtures::gpu_id_pass_matches_cpu_picking_on_real_fixtures;
pub(crate) use pick_parity_repo_root::{
    fit_view, fixture_paths, grid, repo_root, BatchClass, Conflict, FixtureParity, Tally,
};
pub(crate) use pick_parity_run_fixture::{report, run_fixture};
