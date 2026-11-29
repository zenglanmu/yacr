#![allow(unused_imports, unused_macros)]
use super::*;

/// Parse a `--azimuth` value in degrees (see [`validate_azimuth_degrees`]).
pub fn parse_azimuth_degrees(value: &str) -> Result<f64, String> {
    match value.trim().parse::<f64>() {
        Ok(azimuth) => validate_azimuth_degrees(azimuth),
        Err(_) => Err(format!(
            "--azimuth must be a finite number in \
             {MIN_RENDER_AZIMUTH_DEGREES}..={MAX_RENDER_AZIMUTH_DEGREES} degrees (got '{value}')"
        )),
    }
}
/// Parse an `--elevation` value in degrees (see [`validate_elevation_degrees`]).
pub fn parse_elevation_degrees(value: &str) -> Result<f64, String> {
    match value.trim().parse::<f64>() {
        Ok(elevation) => validate_elevation_degrees(elevation),
        Err(_) => Err(format!(
            "--elevation must be a finite number in \
             {MIN_RENDER_ELEVATION_DEGREES}..={MAX_RENDER_ELEVATION_DEGREES} degrees (got '{value}')"
        )),
    }
}

// ---------------------------------------------------------------------------
// Invocation
// ---------------------------------------------------------------------------
/// A versioned invocation record; re-running it reproduces the command.
#[derive(Debug, Clone)]
pub struct CliInvocation {
    pub schema_version: u32,
    pub operation: CliOperation,
    pub input: PathBuf,
    /// Measure input in the input file's coordinate space.
    pub points: Vec<Point3>,
    /// Fonts to shape text with, as `(key, path)`.
    pub fonts: Vec<(String, PathBuf)>,
    /// Explicit directory to resolve drawing image references from
    /// (`--images-dir`). `None` resolves images relative to the drawing's own
    /// directory only. Native render/plot only.
    pub images_dir: Option<PathBuf>,
    /// Optional file that receives the JSON result atomically.
    pub out: Option<PathBuf>,
    /// Optional PNG that `render` writes the offscreen frame to.
    pub png: Option<PathBuf>,
    /// Offscreen frame width in pixels for `render`/`plot`.
    pub render_width: u32,
    /// Offscreen frame height in pixels for `render`/`plot`.
    pub render_height: u32,
    /// `--view <preset>` for `render`: a named 3D standard view
    /// ([`StandardView::ALL`]). `None` keeps the 2D plan path unless
    /// `--azimuth`/`--elevation` are also given.
    pub view_preset: Option<StandardView>,
    /// `--azimuth <deg>` for `render`: 3D orbit azimuth in the CAD `+Z`-up frame.
    /// Must be supplied together with [`Self::view_elevation_degrees`] and is
    /// mutually exclusive with [`Self::view_preset`].
    pub view_azimuth_degrees: Option<f64>,
    /// `--elevation <deg>` for `render`: 3D orbit elevation. Must be supplied
    /// together with [`Self::view_azimuth_degrees`].
    pub view_elevation_degrees: Option<f64>,
    /// `--fov <deg>` for `render`: vertical field of view of a 3D view. Only
    /// valid when a 3D view was requested (a lone `--fov` is a usage error).
    pub view_fov_degrees: Option<f64>,
    /// `--legacy-shading`: draw this frame with the legacy single-light PBR path
    /// (`Renderer::set_ibl_enabled(false)`) instead of the session's IBL default.
    pub legacy_shading: bool,
    /// Layout to plot by name (`plot`). `None` selects the first layout.
    pub layout: Option<String>,
    /// Plot resolution in dots per inch (`plot`). When set, the canvas is sized
    /// from the sheet; when absent the `--width`/`--height` canvas is used.
    pub plot_dpi: Option<f64>,
    /// Plot output format (`plot`). `Png` (default) runs the headless GPU
    /// raster path; `Svg`/`Pdf` run the CPU-only vector path and never create a
    /// GPU device.
    pub plot_format: PlotFormat,
    /// Adapter preference for `render`/`plot` (`--gpu auto|high|low`); native only.
    #[cfg(not(target_arch = "wasm32"))]
    pub gpu: GpuPreference,
    /// Hard cap on accumulated render batches (`--max-batches N`, `0` = no
    /// cap). Protects the host against a block-reference explosion expanding
    /// into tens of millions of batches (memory protection, never an OOM kill).
    pub max_batches: Option<u64>,
    /// Hard cap on accumulated render vertices (`--max-vertices N`, `0` = no
    /// cap). Same protection as `max_batches`.
    pub max_vertices: Option<u64>,
    /// `--gpu-budget-mb` (render/plot): an explicit GPU memory cap in MiB.
    ///
    /// Precedence is **flag > `YACR_GPU_BUDGET_MB` > the percentage policy**: an
    /// `Absent` flag keeps the renderer's own env/default policy, and
    /// `Uncapped`/`Capped` replace the cap. An explicit cap always wins over
    /// `--gpu-budget-percent` / `YACR_GPU_BUDGET_PERCENT` (the renderer's
    /// documented `explicit_bytes > percent_of_vram`), and there is no cap at all
    /// when neither is available. The cap is never the card's VRAM itself.
    pub gpu_budget_flag: GpuBudgetFlag,
    /// `--gpu-budget-percent` (render/plot): share of the probed device-local VRAM.
    ///
    /// Precedence is **flag > `YACR_GPU_BUDGET_PERCENT` > the 90 % default**;
    /// `Absent` keeps the renderer's env/default percentage. `--gpu-budget-mb` /
    /// `YACR_GPU_BUDGET_MB` still wins: an explicit byte cap is not a percentage.
    pub gpu_budget_percent_flag: GpuBudgetPercentFlag,
    /// `--gpu-memory-detail` (render/plot): also print the per-category GPU
    /// memory breakdown on stderr.
    pub gpu_memory_detail: bool,
    /// Locale for human-facing stderr messages (never machine output).
    pub locale: Locale,
}
/// Default offscreen frame width for `render`/`plot`.
pub const DEFAULT_RENDER_WIDTH: u32 = 1280;
/// Default offscreen frame height for `render`/`plot`.
pub const DEFAULT_RENDER_HEIGHT: u32 = 720;
/// Default hard cap on accumulated render batches (0 in `CliInvocation` =
/// unlimited only when the user passes `--max-batches 0`).
pub const DEFAULT_MAX_RENDER_BATCHES: u64 = 4_000_000;
/// Default hard cap on accumulated render vertices.
pub const DEFAULT_MAX_RENDER_VERTICES: u64 = 128_000_000;
impl CliInvocation {
    pub fn new(operation: CliOperation, input: impl Into<PathBuf>) -> Self {
        CliInvocation {
            schema_version: CLI_SCHEMA_VERSION,
            operation,
            input: input.into(),
            points: Vec::new(),
            fonts: Vec::new(),
            images_dir: None,
            out: None,
            png: None,
            render_width: DEFAULT_RENDER_WIDTH,
            render_height: DEFAULT_RENDER_HEIGHT,
            view_preset: None,
            view_azimuth_degrees: None,
            view_elevation_degrees: None,
            view_fov_degrees: None,
            legacy_shading: false,
            layout: None,
            plot_dpi: None,
            plot_format: PlotFormat::default(),
            #[cfg(not(target_arch = "wasm32"))]
            gpu: GpuPreference::Auto,
            max_batches: Some(DEFAULT_MAX_RENDER_BATCHES),
            max_vertices: Some(DEFAULT_MAX_RENDER_VERTICES),
            gpu_budget_flag: GpuBudgetFlag::Absent,
            gpu_budget_percent_flag: GpuBudgetPercentFlag::Absent,
            gpu_memory_detail: false,
            locale: Locale::default(),
        }
    }

    /// Resolve the requested `render` 3D view.
    ///
    /// `Ok(None)` is the unchanged 2D plan path. Every inconsistent combination
    /// is a `usage` error (exit code 2) instead of a silent ignore:
    ///
    /// * `--view` together with `--azimuth`/`--elevation`;
    /// * `--azimuth` without `--elevation` (or vice versa);
    /// * `--fov` without any 3D view;
    /// * an out-of-range angle or field of view (also refused when the value was
    ///   set programmatically, not only through the argument parser).
    pub fn requested_view(&self) -> Result<Option<RequestedView>, CliError> {
        let has_angles =
            self.view_azimuth_degrees.is_some() || self.view_elevation_degrees.is_some();
        if self.view_preset.is_some() && has_angles {
            return Err(CliError::usage(
                "--view and --azimuth/--elevation are mutually exclusive; use one way to \
                 choose the 3D view",
            ));
        }
        if has_angles
            && (self.view_azimuth_degrees.is_none() || self.view_elevation_degrees.is_none())
        {
            return Err(CliError::usage(
                "--azimuth and --elevation must be supplied together",
            ));
        }
        if self.view_fov_degrees.is_some() && self.view_preset.is_none() && !has_angles {
            return Err(CliError::usage(
                "--fov only applies to a 3D view; pass --view, or --azimuth with --elevation",
            ));
        }
        if let Some(fov) = self.view_fov_degrees {
            validate_fov_degrees(fov).map_err(CliError::usage)?;
        }
        match (
            self.view_preset,
            self.view_azimuth_degrees,
            self.view_elevation_degrees,
        ) {
            (Some(preset), None, None) => Ok(Some(RequestedView::Preset(preset))),
            (None, Some(azimuth), Some(elevation)) => {
                let azimuth = validate_azimuth_degrees(azimuth).map_err(CliError::usage)?;
                let elevation = validate_elevation_degrees(elevation).map_err(CliError::usage)?;
                Ok(Some(RequestedView::Angles {
                    azimuth_degrees: azimuth,
                    elevation_degrees: elevation,
                }))
            }
            _ => Ok(None),
        }
    }
}

// ---------------------------------------------------------------------------
// Structured errors
// ---------------------------------------------------------------------------
/// The process exit code of a GPU-memory refusal (budget or device OOM).
///
/// Distinct from every other code this CLI produces, so a script can tell a
/// memory refusal apart from a usage error (2) and from a generic failure (1)
/// without parsing text. Documented in `docs/build.md`.
pub const EXIT_GPU_MEMORY_REFUSED: u8 = 7;
/// A structured CLI failure ready to be serialized to stderr.
///
/// `code` and `context` are stable machine data; `message` is human text whose
/// language may follow `locale`.
#[derive(Debug, Clone)]
pub struct CliError {
    pub code: String,
    pub message: String,
    /// Boxed because `serde_json::Value` is 72 bytes in this workspace
    /// (`preserve_order`/`indexmap` is unified in through the dependency graph),
    /// which would make the error variant exactly the 128-byte
    /// `clippy::result_large_err` ceiling. The JSON document is unchanged; only
    /// the in-memory layout differs.
    pub context: Box<serde_json::Value>,
    /// Locale for the human-facing `message` line only.
    pub locale: Locale,
}
impl CliError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        CliError {
            code: code.into(),
            message: message.into(),
            context: Box::new(serde_json::Value::Null),
            locale: Locale::default(),
        }
    }

    pub fn with_context(mut self, context: serde_json::Value) -> Self {
        self.context = Box::new(context);
        self
    }

    /// Set the human-message locale. Machine keys are unaffected.
    pub fn with_locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    pub fn locale(&self) -> Locale {
        self.locale
    }

    /// A usage error (exit code 2) for bad argument combinations.
    pub fn usage(message: impl Into<String>) -> Self {
        CliError::new(error_code::USAGE, message)
    }

    /// The error document written to stderr.
    ///
    /// `operation` and every key are stable; only `error.message` is localized.
    pub fn to_json(&self, operation: CliOperation) -> serde_json::Value {
        serde_json::json!({
            "schema_version": CLI_SCHEMA_VERSION,
            "operation": operation.as_str(),
            "error": {
                "code": self.code,
                "message": self.message,
                "context": self.context.as_ref(),
            }
        })
    }

    /// Process exit status: 2 for usage errors, 7 for a GPU-memory refusal
    /// (application budget or device out-of-memory), 1 for everything else.
    pub fn exit_code(&self) -> u8 {
        if self.code == error_code::USAGE {
            2
        } else if self.code == error_code::GPU_MEMORY_REFUSED {
            EXIT_GPU_MEMORY_REFUSED
        } else {
            1
        }
    }
}
impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for CliError {}
/// Map a domain error to a stable machine code.
pub fn error_code_for(error: &CadError) -> &'static str {
    match error {
        CadError::NotImplemented(_) => error_code::NOT_IMPLEMENTED,
        CadError::InvalidInput(_) => error_code::INVALID_INPUT,
        CadError::Unsupported(_) => error_code::UNSUPPORTED,
        CadError::ResourceMissing(_) => error_code::RESOURCE_MISSING,
        CadError::CorruptData(_) => error_code::CORRUPT_DATA,
        CadError::GpuFailure(_) => error_code::GPU_FAILURE,
        CadError::Invariant(_) => error_code::INVARIANT,
        CadError::PermissionDenied => error_code::PERMISSION_DENIED,
        CadError::Cancelled => error_code::CANCELLED,
        CadError::StaleResult => error_code::STALE_RESULT,
    }
}
/// Convert a domain error into a structured CLI error with redacted context.
///
/// Only the technical error kind is attached as context; file contents, paths
/// and identity values are never copied into the default machine document.
pub fn cli_error_from_domain(error: CadError) -> CliError {
    let code = error_code_for(&error);
    let message = error.to_string();
    CliError::new(code, message)
}
/// So `?` works on a `CadResult` inside an operation that returns
/// `Result<_, CliError>` (the native render/plot paths, which must keep a
/// GPU-memory refusal's own code and exit status instead of flattening it into
/// `gpu_failure`).
impl From<CadError> for CliError {
    fn from(error: CadError) -> Self {
        cli_error_from_domain(error)
    }
}
pub(crate) fn domain<T>(result: CadResult<T>) -> Result<T, CliError> {
    result.map_err(cli_error_from_domain)
}

// ---------------------------------------------------------------------------
// Atomic output
// ---------------------------------------------------------------------------
