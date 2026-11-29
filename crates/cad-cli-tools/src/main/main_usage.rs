#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const USAGE: &str = "\
yacr headless CLI

Usage:
  cad-cli-tools <operation> <input.dwg> [options]

Operations:
  scan                 entity/layer/bounds/completeness summary
  proxy-report         entity capability table and proxy diagnostics
  measure              distance (2 points), angle (3), length (>=4)
  build-representation primitive/vertex counts through the provider registry
  render               fixed-viewport frame on a headless GPU adapter
  plot                 paper-space layout -> raster PNG (headless GPU)
  benchmark            representation build timing for the input

Options:
  --points \"x,y;x,y;...\"  measurement points in drawing units
  --out <file>            write the JSON result to <file> atomically
                          (same-dir temp file + rename); stdout stays empty
  --png <file>            render/plot: write the raster as a PNG (atomic)
  --width <u32>           render/plot: frame width in pixels (default 1280)
  --height <u32>          render/plot: frame height in pixels (default 720)
  --view <preset>         render: 3D standard view: top|bottom|front|back|left|
                          right|isometric (case-insensitive). Omit for the 2D
                          plan view
  --azimuth <degrees>     render: 3D orbit azimuth in -360..=360 (CAD +Z-up);
                          requires --elevation and excludes --view
  --elevation <degrees>   render: 3D orbit elevation in -90..=90; requires
                          --azimuth
  --fov <degrees>         render: vertical field of view for a 3D view, 1..=179
                          (default 45); a lone --fov is a usage error
  --legacy-shading        render: disable IBL for this frame (legacy single-light
                          PBR); without it the session default (IBL on) is used
  --layout <name>         plot: layout to plot (default: the first layout)
  --dpi <f64>             plot: raster resolution; sizes the canvas from the
                          sheet instead of --width/--height
  --plot-format <fmt>     plot: png (default, headless GPU) | svg | pdf
                          (svg/pdf are CPU-only and need no GPU adapter);
                          --png names the output file for every format
  --locale <tag>          human-facing stderr language: zh-CN (default) or en.
                          Machine output keys/schema never change with locale.
  --allow-fingerprint-mismatch  import despite a mismatched drawing hash
  --font <name=path>      register a TTF/OTF/WOFF font for text shaping
                          (repeatable; name defaults to the file name)
  --images-dir <dir>      render/plot: directory to resolve raster image
                          references from (drawing-relative files still win);
                          missing/undecodable images are reported, never faked
  --gpu <auto|high|low>   render/plot adapter preference: high prefers a
                          discrete GPU, low an integrated one (default auto)
  --max-batches <n>       render/plot: hard cap on accumulated scene batches;
                          exceeding it fails explicitly instead of exhausting
                          memory (default 4000000; 0 disables the cap)
  --max-vertices <n>      render/plot: hard cap on accumulated scene vertices
                          (default 128000000; 0 disables the cap)
  --gpu-budget-mb <n>     render/plot: explicit application GPU memory cap in
                          MiB. This is an application ESTIMATE, not the card's
                          VRAM. Precedence: this flag > YACR_GPU_BUDGET_MB env
                          var > the percentage policy. An explicit cap always
                          wins over --gpu-budget-percent. 0 = explicitly uncapped
                          (reported as such); a refusal exits 7 and writes no PNG.
  --gpu-budget-percent <10..=100>
                          render/plot: share of the probed device-local VRAM the
                          renderer may claim. Precedence: this flag >
                          YACR_GPU_BUDGET_PERCENT env var > the 90 % default.
                          The probe is advertised device-local memory, not free
                          memory. When the backend cannot answer, no cap is
                          applied (budget_source=unprobed); nothing is guessed.
                          --gpu-budget-mb / YACR_GPU_BUDGET_MB still wins.
  --gpu-memory-detail     render/plot: also print the per-category GPU memory
                          breakdown on stderr

GPU memory report (render/plot, after a successful frame; stderr):
  gpu-memory: total=<n> buffer=<n> texture=<n> peak=<n> budget=<n|none>
              cap=<n|none> vram=<n|none> percent=<n|none>
              budget_source=<vram-percent|explicit-bytes|unprobed>
              source=<accounted|allocator-report|estimate>
              allocator_total=<n|none> reserved=<n|none>
  Every number is the renderer's own report. `vram` is the only field about the
  card: the backend's advertised device-local memory (never free memory), `none`
  when the backend cannot report it; `percent`/`budget_source` name which rule
  produced the cap.

Exit codes:
  0 success   1 failure   2 usage
  7 GPU memory refused (application budget from --gpu-budget-mb /
    --gpu-budget-percent of the probed VRAM / YACR_GPU_BUDGET_*, or the device
    reporting out of memory): nothing was rendered and no PNG was written; the
    origin is named on the stable line `gpu-memory-refused: origin=...
    category=... used=... requested=... cap=... limit=...`
";
/// Find a `--locale <tag>` pair anywhere in the arguments, for early errors.
pub(crate) fn pre_scan_locale(arguments: &[String]) -> Locale {
    let mut index = 0;
    while index < arguments.len() {
        if arguments[index] == "--locale" {
            if let Some(tag) = arguments.get(index + 1) {
                return Locale::parse(tag);
            }
        }
        index += 1;
    }
    Locale::default()
}
/// Localize the structured error message and print it to stderr, then return
/// the non-zero exit code. The machine `code` is locale-independent.
pub(crate) fn fail(error: CliError, operation: CliOperation, locale: Locale) -> ExitCode {
    let exit = error.exit_code();
    report(&error.with_locale(locale), operation);
    ExitCode::from(exit)
}
pub(crate) fn report(error: &CliError, operation: CliOperation) {
    eprintln!("{}", human_message(error, operation));
    match serde_json::to_string_pretty(&error.to_json(operation)) {
        Ok(json) => eprintln!("{json}"),
        Err(_) => eprintln!(
            "{{\"schema_version\":1,\"operation\":\"{}\"}}",
            operation.as_str()
        ),
    }
}
/// A short human-facing line; the structured document follows on the next line.
///
/// `--locale` only affects this line (and the default zh-CN case), never the
/// stable machine keys or error codes.
pub(crate) fn human_message(error: &CliError, operation: CliOperation) -> String {
    // The locale is echoed in the invocation; the human prefix is intentionally
    // minimal and does not encode any machine-relevant data beyond the code.
    if error.locale() == Locale::En {
        format!(
            "[{}] error {}: {}",
            operation.as_str(),
            error.code,
            error.message
        )
    } else {
        format!(
            "[{}] 错误 {}: {}",
            operation.as_str(),
            error.code,
            error.message
        )
    }
}
/// Unknown operations have no `CliOperation`; report under a stable placeholder.
pub(crate) fn operation_for_unknown(_name: &str) -> CliOperation {
    CliOperation::Scan
}
/// Parse a render dimension; zero and non-numeric values are usage errors
/// (never a silent `max(1)` clamp).
pub(crate) fn parse_positive_dimension(value: &str) -> Result<u32, String> {
    match value.trim().parse::<u32>() {
        Ok(0) | Err(_) => Err(format!(
            "dimension must be a positive integer (got '{value}')"
        )),
        Ok(dimension) => Ok(dimension),
    }
}
/// Parse a positive, finite floating-point option value.
///
/// `0`, negatives, `NaN` and `inf` are usage errors rather than silently
/// clamped, so a bad resolution can never produce a misleading canvas.
pub(crate) fn parse_positive_finite(value: &str) -> Result<f64, String> {
    match value.trim().parse::<f64>() {
        Ok(number) if number.is_finite() && number > 0.0 => Ok(number),
        _ => Err(format!(
            "value must be a positive finite number (got '{value}')"
        )),
    }
}
/// Parse an integer budget limit for `--max-batches`/`--max-vertices`.
/// `0` is valid and means "no cap" (the memory-protection guard is disabled);
/// anything else must be a positive `u64`.
pub(crate) fn parse_u64_or_zero(value: &str) -> Option<u64> {
    value.trim().parse::<u64>().ok()
}
pub(crate) fn parse_points(value: &str) -> Result<Vec<Point3>, String> {
    let mut points = Vec::new();
    for pair in value.split(';') {
        if pair.trim().is_empty() {
            continue;
        }
        let coordinates: Vec<&str> = pair.split(',').collect();
        if coordinates.len() < 2 || coordinates.len() > 3 {
            return Err(format!("point '{pair}' must be x,y or x,y,z"));
        }
        let mut numbers = [0.0f64; 3];
        for (slot, text) in numbers.iter_mut().zip(coordinates.iter()) {
            *slot = text
                .trim()
                .parse::<f64>()
                .map_err(|_| format!("point '{pair}' is not numeric"))?;
        }
        points.push(Point3 {
            x: numbers[0],
            y: numbers[1],
            z: numbers[2],
        });
    }
    Ok(points)
}
