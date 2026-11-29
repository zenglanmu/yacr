#![allow(unused_imports, unused_macros)]
use super::*;

/// Machine schema version for CLI result and error documents.
///
/// This is a stable contract identifier: it does not change with `--locale`.
pub const CLI_SCHEMA_VERSION: u32 = 1;
/// Default locale for human-facing messages (simplified Chinese).
pub const DEFAULT_LOCALE: &str = "zh-CN";

// ---------------------------------------------------------------------------
// Operations
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliOperation {
    Scan,
    ProxyReport,
    Measure,
    BuildRepresentation,
    FixedViewportRender,
    Plot,
    Benchmark,
}
impl CliOperation {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "scan" => Some(Self::Scan),
            "proxy-report" => Some(Self::ProxyReport),
            "measure" => Some(Self::Measure),
            "build-representation" => Some(Self::BuildRepresentation),
            "render" => Some(Self::FixedViewportRender),
            "plot" => Some(Self::Plot),
            "benchmark" => Some(Self::Benchmark),
            _ => None,
        }
    }

    /// The stable machine key reported in result and error documents.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Scan => "scan",
            Self::ProxyReport => "proxy-report",
            Self::Measure => "measure",
            Self::BuildRepresentation => "build-representation",
            Self::FixedViewportRender => "render",
            Self::Plot => "plot",
            Self::Benchmark => "benchmark",
        }
    }
}

// ---------------------------------------------------------------------------
// Human locale (never affects machine output)
// ---------------------------------------------------------------------------
/// Locale for human-facing strings printed on stderr.
///
/// Machine output (stdout JSON and error `code`s) is locale-independent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    ZhCn,
    En,
}
impl Locale {
    /// Normalize an input tag; unsupported tags fall back to `zh-CN`.
    pub fn parse(tag: &str) -> Self {
        let lower = tag.trim().to_ascii_lowercase();
        if lower == "en" || lower.starts_with("en-") {
            Locale::En
        } else {
            Locale::ZhCn
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Locale::ZhCn => "zh-CN",
            Locale::En => "en",
        }
    }
}

// ---------------------------------------------------------------------------
// Plot output format
// ---------------------------------------------------------------------------
/// Output format for the `plot` operation.
///
/// `Png` is the raster path (headless GPU + PNG encode, the default). `Svg` and
/// `Pdf` are the CPU-only vector path: they never create a GPU device, so they
/// work on a machine with no Vulkan adapter at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlotFormat {
    #[default]
    Png,
    Svg,
    Pdf,
}
impl PlotFormat {
    /// Parse a user-supplied `--plot-format` value. Unknown values stay `None`
    /// so the caller can report a usage error instead of guessing.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "png" => Some(Self::Png),
            "svg" => Some(Self::Svg),
            "pdf" => Some(Self::Pdf),
            _ => None,
        }
    }

    /// The stable machine key (extension-friendly).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Svg => "svg",
            Self::Pdf => "pdf",
        }
    }

    /// True for the CPU-only vector formats, which must not touch a GPU.
    pub fn is_vector(self) -> bool {
        matches!(self, Self::Svg | Self::Pdf)
    }
}

// ---------------------------------------------------------------------------
// GPU adapter preference (CLI-local so wasm stays free of `cad-render-wgpu`)
// ---------------------------------------------------------------------------
/// Adapter preference for `render`/`plot` (`--gpu auto|high|low`).
///
/// Mirrors `cad_render_wgpu::GpuSelection` semantics; the conversion to the
/// renderer type exists only on native (see `ops.rs::render_gpu`), because
/// `cad-cli-tools` depends on the renderer only natively. `render`/`plot` are
/// themselves native operations, so the field is absent on wasm.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GpuPreference {
    /// First adapter of the highest-priority backend.
    #[default]
    Auto,
    /// Prefer a discrete GPU; fall back to the backend default when absent.
    HighPerformance,
    /// Prefer an integrated GPU; fall back to the backend default when absent.
    LowPower,
}
#[cfg(not(target_arch = "wasm32"))]
impl GpuPreference {
    /// Stable CLI/UI name.
    pub fn as_str(self) -> &'static str {
        match self {
            GpuPreference::Auto => "auto",
            GpuPreference::HighPerformance => "high",
            GpuPreference::LowPower => "low",
        }
    }
    /// Parse the stable name; unknown values are `None`.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "auto" => Some(GpuPreference::Auto),
            "high" => Some(GpuPreference::HighPerformance),
            "low" => Some(GpuPreference::LowPower),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// GPU memory budget flag (CLI-local so wasm stays free of `cad-render-wgpu`)
// ---------------------------------------------------------------------------
/// The existence of `--gpu-budget-mb` in the process arguments.
///
/// Tri-state on purpose: an **absent** flag must leave the renderer's own policy
/// (`YACR_GPU_BUDGET_MB`, else the percentage of probed VRAM, else no cap at all
/// when the backend cannot be probed) untouched, while `--gpu-budget-mb 0` is an explicit
/// "uncapped" that must beat both. Collapsing the two into `Option<u64>` would
/// make `0` indistinguishable from "not given".
///
/// Native-only meaning (`render`/`plot` are native operations), but the type
/// itself is plain data so the wasm build keeps compiling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GpuBudgetFlag {
    /// `--gpu-budget-mb` was not passed: the renderer's env/default policy holds.
    #[default]
    Absent,
    /// `--gpu-budget-mb 0`: explicitly no cap (reported as `uncapped`).
    Uncapped,
    /// `--gpu-budget-mb <n>`: the cap, already converted to **bytes**.
    Capped(u64),
}
/// One mebibyte: the unit of `--gpu-budget-mb` and `YACR_GPU_BUDGET_MB`.
pub(crate) const MIB: u64 = 1024 * 1024;
/// Parse a `--gpu-budget-mb` value into [`GpuBudgetFlag`].
///
/// `0` is the documented explicit "uncapped"; anything else must be a whole
/// number of MiB that still fits in a `u64` of bytes. A bad value is an error
/// (never a silent fall-back to the default), because a typo must not look
/// applied.
pub fn parse_gpu_budget_flag(value: &str) -> Result<GpuBudgetFlag, String> {
    let trimmed = value.trim();
    let mib: u64 = trimmed
        .parse()
        .map_err(|_| format!("--gpu-budget-mb needs an integer >= 0 (got '{value}')"))?;
    if mib == 0 {
        return Ok(GpuBudgetFlag::Uncapped);
    }
    let bytes = mib.checked_mul(MIB).ok_or_else(|| {
        format!("--gpu-budget-mb value is too large to express in bytes (got '{value}')")
    })?;
    Ok(GpuBudgetFlag::Capped(bytes))
}
/// The existence of `--gpu-budget-percent` in the process arguments.
///
/// Same tri-state reason as [`GpuBudgetFlag`]: absent must leave the renderer's
/// own policy (`YACR_GPU_BUDGET_PERCENT`, else 90 % of the probed VRAM) alone,
/// while an explicit value replaces the percentage even when the environment set
/// one. An explicit byte cap (`--gpu-budget-mb` / `YACR_GPU_BUDGET_MB`) still
/// wins over any percentage — that precedence belongs to `cad-render-wgpu`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GpuBudgetPercentFlag {
    /// `--gpu-budget-percent` was not passed: `YACR_GPU_BUDGET_PERCENT` or the
    /// renderer's 90 % default applies.
    #[default]
    Absent,
    /// `--gpu-budget-percent <10..=100>`: share of the probed device-local VRAM.
    Percent(u8),
}
/// Parse a `--gpu-budget-percent` value into [`GpuBudgetPercentFlag`].
///
/// The accepted range is the renderer's own `10..=100` (below it ordinary CAD
/// scenes would be refused on any card; a caller that wants a tiny fixed cap must
/// pass `--gpu-budget-mb`). A bad value is a usage error, never a silent fall-back
/// to the default.
pub fn parse_gpu_budget_percent_flag(value: &str) -> Result<GpuBudgetPercentFlag, String> {
    let trimmed = value.trim();
    let percent: u8 = trimmed
        .parse()
        .map_err(|_| format!("--gpu-budget-percent needs a whole percentage (got '{value}')"))?;
    if !(MIN_GPU_BUDGET_PERCENT..=MAX_GPU_BUDGET_PERCENT).contains(&percent) {
        return Err(format!(
            "--gpu-budget-percent must be {MIN_GPU_BUDGET_PERCENT}..={MAX_GPU_BUDGET_PERCENT} \
             (got '{value}')"
        ));
    }
    Ok(GpuBudgetPercentFlag::Percent(percent))
}
/// The smallest accepted `--gpu-budget-percent`, mirrored from `cad-render-wgpu`.
pub const MIN_GPU_BUDGET_PERCENT: u8 = 10;
/// The largest accepted `--gpu-budget-percent`, mirrored from `cad-render-wgpu`.
pub const MAX_GPU_BUDGET_PERCENT: u8 = 100;

// ---------------------------------------------------------------------------
// 3D camera/view for `render`
// ---------------------------------------------------------------------------
/// Default vertical field of view for a 3D `render` view, in degrees (`--fov`).
///
/// Matches the app camera's own 3D entry default (`π/4` radians = 45°), so the
/// CLI frames a solid the same way the interactive host does.
pub const DEFAULT_RENDER_FOV_DEGREES: f64 = 45.0;
/// Accepted `--fov` range, inclusive, in degrees.
pub const MIN_RENDER_FOV_DEGREES: f64 = 1.0;
/// Accepted `--fov` range, inclusive, in degrees.
pub const MAX_RENDER_FOV_DEGREES: f64 = 179.0;
/// Accepted `--azimuth` range, inclusive, in degrees.
pub const MIN_RENDER_AZIMUTH_DEGREES: f64 = -360.0;
/// Accepted `--azimuth` range, inclusive, in degrees.
pub const MAX_RENDER_AZIMUTH_DEGREES: f64 = 360.0;
/// Accepted `--elevation` range, inclusive, in degrees.
pub const MIN_RENDER_ELEVATION_DEGREES: f64 = -90.0;
/// Accepted `--elevation` range, inclusive, in degrees.
pub const MAX_RENDER_ELEVATION_DEGREES: f64 = 90.0;
/// A requested 3D view for `render`: a named preset or explicit orbit angles.
///
/// `render` without one of these keeps the unchanged 2D plan path; this type is
/// only produced by [`CliInvocation::requested_view`], which also refuses the
/// inconsistent flag combinations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RequestedView {
    /// One of [`StandardView::ALL`] (`--view <preset>`).
    Preset(StandardView),
    /// `--azimuth <deg>` plus `--elevation <deg>` in the CAD `+Z`-up frame.
    Angles {
        azimuth_degrees: f64,
        elevation_degrees: f64,
    },
}
impl RequestedView {
    /// Unit vector from the target toward the eye in the CAD `+Z`-up world frame.
    ///
    /// A preset uses [`StandardView::eye_offset`]; angles use
    /// `(cos(el)·cos(az), cos(el)·sin(az), sin(el))`.
    pub fn direction(self) -> Point3 {
        match self {
            RequestedView::Preset(view) => view.eye_offset(),
            RequestedView::Angles {
                azimuth_degrees,
                elevation_degrees,
            } => {
                let azimuth = azimuth_degrees.to_radians();
                let elevation = elevation_degrees.to_radians();
                let cos_elevation = elevation.cos();
                Point3 {
                    x: cos_elevation * azimuth.cos(),
                    y: cos_elevation * azimuth.sin(),
                    z: elevation.sin(),
                }
            }
        }
    }

    /// The up hint for this view.
    ///
    /// Presets use [`StandardView::up_hint`]. Angles use world `+Z`, except when
    /// the direction is near-vertical (`|dir.z| > 0.999`), where a `+Z` hint
    /// would be parallel to the line of sight and the camera basis degenerate;
    /// world `+Y` is used there instead (the documented top-down convention).
    pub fn up_hint(self) -> Point3 {
        match self {
            RequestedView::Preset(view) => view.up_hint(),
            RequestedView::Angles { .. } => {
                let z = Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                };
                let y = Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                };
                if self.direction().z.abs() > 0.999 {
                    y
                } else {
                    z
                }
            }
        }
    }

    /// The `StandardView::key` this view names, or `None` for explicit angles.
    ///
    /// This is the `camera.view` value of the `render` result JSON: an unnamed
    /// angle pair reports `null` rather than inventing a preset name.
    pub fn preset_key(self) -> Option<&'static str> {
        match self {
            RequestedView::Preset(view) => Some(view.key()),
            RequestedView::Angles { .. } => None,
        }
    }
}
/// Parse a `--view` preset case-insensitively against [`StandardView::ALL`].
///
/// `None` means "not a known preset"; the caller reports the valid names so a
/// typo can never be silently ignored.
pub fn parse_view_preset(value: &str) -> Option<StandardView> {
    let wanted = value.trim().to_ascii_lowercase();
    StandardView::ALL
        .iter()
        .copied()
        .find(|view| view.key() == wanted)
}
/// Validate an azimuth value in degrees, refusing rather than clamping.
pub fn validate_azimuth_degrees(value: f64) -> Result<f64, String> {
    if !value.is_finite()
        || !(MIN_RENDER_AZIMUTH_DEGREES..=MAX_RENDER_AZIMUTH_DEGREES).contains(&value)
    {
        return Err(format!(
            "--azimuth must be a finite number in \
             {MIN_RENDER_AZIMUTH_DEGREES}..={MAX_RENDER_AZIMUTH_DEGREES} degrees (got '{value}')"
        ));
    }
    Ok(value)
}
/// Validate an elevation value in degrees, refusing rather than clamping.
pub fn validate_elevation_degrees(value: f64) -> Result<f64, String> {
    if !value.is_finite()
        || !(MIN_RENDER_ELEVATION_DEGREES..=MAX_RENDER_ELEVATION_DEGREES).contains(&value)
    {
        return Err(format!(
            "--elevation must be a finite number in \
             {MIN_RENDER_ELEVATION_DEGREES}..={MAX_RENDER_ELEVATION_DEGREES} degrees (got '{value}')"
        ));
    }
    Ok(value)
}
/// Parse a `--fov` value in degrees.
///
/// `1..=179` inclusive; non-finite and out-of-range values are usage errors, not
/// a clamp, so a bad field of view can never silently frame a different picture.
pub fn parse_fov_degrees(value: &str) -> Result<f64, String> {
    match value.trim().parse::<f64>() {
        Ok(fov) => validate_fov_degrees(fov),
        Err(_) => Err(format!(
            "--fov must be a finite number in \
             {MIN_RENDER_FOV_DEGREES}..={MAX_RENDER_FOV_DEGREES} degrees (got '{value}')"
        )),
    }
}
/// Validate a field of view in degrees, refusing rather than clamping.
pub fn validate_fov_degrees(value: f64) -> Result<f64, String> {
    if !value.is_finite() || !(MIN_RENDER_FOV_DEGREES..=MAX_RENDER_FOV_DEGREES).contains(&value) {
        return Err(format!(
            "--fov must be a finite number in \
             {MIN_RENDER_FOV_DEGREES}..={MAX_RENDER_FOV_DEGREES} degrees (got '{value}')"
        ));
    }
    Ok(value)
}
