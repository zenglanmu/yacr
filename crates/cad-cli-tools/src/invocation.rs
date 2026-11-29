//! invocation module.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::StandardView;

/// Stable machine error codes. These never change with locale.
pub mod error_code {
    pub const INVALID_INPUT: &str = "invalid_input";
    pub const UNSUPPORTED: &str = "unsupported";
    pub const NOT_IMPLEMENTED: &str = "not_implemented";
    pub const RESOURCE_MISSING: &str = "resource_missing";
    pub const CORRUPT_DATA: &str = "corrupt_data";
    pub const GPU_FAILURE: &str = "gpu_failure";
    pub const INVARIANT: &str = "invariant";
    pub const PERMISSION_DENIED: &str = "permission_denied";
    pub const CANCELLED: &str = "cancelled";
    pub const STALE_RESULT: &str = "stale_result";
    /// The operation's input contract was violated (bad option combination).
    pub const USAGE: &str = "usage";
    /// A result could not be written to `--out`.
    pub const OUTPUT_WRITE_FAILED: &str = "output_write_failed";
    /// A GPU allocation was refused **for memory**: the renderer's application
    /// budget or the device reporting out-of-memory. Exit code
    /// [`EXIT_GPU_MEMORY_REFUSED`]; never a success and never a blank PNG.
    pub const GPU_MEMORY_REFUSED: &str = "gpu_memory_refused";
}

mod cli_schema_version;
mod parse_azimuth_degrees;
#[cfg(not(target_arch = "wasm32"))]
pub use cli_schema_version::GpuPreference;
pub(crate) use cli_schema_version::MIB;
pub use cli_schema_version::{
    parse_fov_degrees, parse_gpu_budget_flag, parse_gpu_budget_percent_flag, parse_view_preset,
    validate_azimuth_degrees, validate_elevation_degrees, validate_fov_degrees, CliOperation,
    GpuBudgetFlag, GpuBudgetPercentFlag, Locale, PlotFormat, RequestedView, CLI_SCHEMA_VERSION,
    DEFAULT_LOCALE, DEFAULT_RENDER_FOV_DEGREES, MAX_GPU_BUDGET_PERCENT, MAX_RENDER_AZIMUTH_DEGREES,
    MAX_RENDER_ELEVATION_DEGREES, MAX_RENDER_FOV_DEGREES, MIN_GPU_BUDGET_PERCENT,
    MIN_RENDER_AZIMUTH_DEGREES, MIN_RENDER_ELEVATION_DEGREES, MIN_RENDER_FOV_DEGREES,
};
pub(crate) use parse_azimuth_degrees::domain;
pub use parse_azimuth_degrees::{
    cli_error_from_domain, error_code_for, parse_azimuth_degrees, parse_elevation_degrees,
    CliError, CliInvocation, DEFAULT_MAX_RENDER_BATCHES, DEFAULT_MAX_RENDER_VERTICES,
    DEFAULT_RENDER_HEIGHT, DEFAULT_RENDER_WIDTH, EXIT_GPU_MEMORY_REFUSED,
};
