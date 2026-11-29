//! yacr headless CLI (spec v2.0 §19).
//!
//! Every operation goes through the same application/database path as the UI.
//! stdout carries exactly the structured JSON result (or, with `--out`, is
//! empty); all human-facing text and every error goes to stderr. Errors are
//! structured and the process exits non-zero — there is no opaque success.

#![allow(unused_imports, unused_macros)]
use std::path::PathBuf;
use std::process::ExitCode;

use cad_cli_tools::{
    parse_azimuth_degrees, parse_elevation_degrees, parse_fov_degrees, parse_gpu_budget_flag,
    parse_gpu_budget_percent_flag, parse_view_preset, CliError, CliInvocation, CliOperation,
    GpuPreference, Locale, PlotFormat,
};
use cad_domain::Point3;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.is_empty() || arguments[0] == "--help" || arguments[0] == "-h" {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let Some(operation) = CliOperation::parse(&arguments[0]) else {
        let locale = pre_scan_locale(&arguments);
        let error = CliError::usage(format!("unknown operation: {}", arguments[0]));
        let exit = error.exit_code();
        eprint!("{USAGE}");
        report(
            &error.with_locale(locale),
            operation_for_unknown(&arguments[0]),
        );
        return ExitCode::from(exit);
    };

    let mut input: Option<String> = None;
    let mut invocation = CliInvocation::new(operation, "");
    let mut out: Option<PathBuf> = None;
    // Pre-scan `--locale` so a bad option's human message uses the requested
    // language regardless of argument order.
    let locale = pre_scan_locale(&arguments);
    invocation.locale = locale;
    let mut index = 1;
    while index < arguments.len() {
        match arguments[index].as_str() {
            "--points" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(CliError::usage("--points needs a value"), operation, locale);
                };
                match parse_points(value) {
                    Ok(points) => invocation.points = points,
                    Err(error) => return fail(CliError::usage(error), operation, locale),
                }
            }
            "--out" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(CliError::usage("--out needs a path"), operation, locale);
                };
                out = Some(value.into());
            }
            "--png" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(CliError::usage("--png needs a path"), operation, locale);
                };
                invocation.png = Some(value.into());
            }
            "--width" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--width needs a pixel count"),
                        operation,
                        locale,
                    );
                };
                match parse_positive_dimension(value) {
                    Ok(width) => invocation.render_width = width,
                    Err(message) => return fail(CliError::usage(message), operation, locale),
                }
            }
            "--height" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--height needs a pixel count"),
                        operation,
                        locale,
                    );
                };
                match parse_positive_dimension(value) {
                    Ok(height) => invocation.render_height = height,
                    Err(message) => return fail(CliError::usage(message), operation, locale),
                }
            }
            "--view" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage(
                            "--view needs a preset (top|bottom|front|back|left|right|isometric)",
                        ),
                        operation,
                        locale,
                    );
                };
                match parse_view_preset(value) {
                    Some(preset) => invocation.view_preset = Some(preset),
                    None => {
                        return fail(
                            CliError::usage(format!(
                                "--view must be one of top, bottom, front, back, left, right, \
                                 isometric (got '{value}')"
                            )),
                            operation,
                            locale,
                        );
                    }
                }
            }
            "--azimuth" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--azimuth needs a value in -360..=360 degrees"),
                        operation,
                        locale,
                    );
                };
                match parse_azimuth_degrees(value) {
                    Ok(azimuth) => invocation.view_azimuth_degrees = Some(azimuth),
                    Err(message) => return fail(CliError::usage(message), operation, locale),
                }
            }
            "--elevation" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--elevation needs a value in -90..=90 degrees"),
                        operation,
                        locale,
                    );
                };
                match parse_elevation_degrees(value) {
                    Ok(elevation) => invocation.view_elevation_degrees = Some(elevation),
                    Err(message) => return fail(CliError::usage(message), operation, locale),
                }
            }
            "--fov" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--fov needs a value in 1..=179 degrees"),
                        operation,
                        locale,
                    );
                };
                match parse_fov_degrees(value) {
                    Ok(fov) => invocation.view_fov_degrees = Some(fov),
                    Err(message) => return fail(CliError::usage(message), operation, locale),
                }
            }
            "--legacy-shading" => invocation.legacy_shading = true,
            "--layout" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(CliError::usage("--layout needs a name"), operation, locale);
                };
                invocation.layout = Some(value.clone());
            }
            "--dpi" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--dpi needs a positive number"),
                        operation,
                        locale,
                    );
                };
                match parse_positive_finite(value) {
                    Ok(dpi) => invocation.plot_dpi = Some(dpi),
                    Err(message) => return fail(CliError::usage(message), operation, locale),
                }
            }
            "--plot-format" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--plot-format needs png, svg or pdf"),
                        operation,
                        locale,
                    );
                };
                match PlotFormat::parse(value) {
                    Some(format) => invocation.plot_format = format,
                    None => {
                        return fail(
                            CliError::usage(format!(
                                "--plot-format must be png, svg or pdf (got '{value}')"
                            )),
                            operation,
                            locale,
                        );
                    }
                }
            }
            "--locale" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(CliError::usage("--locale needs a tag"), operation, locale);
                };
                invocation.locale = Locale::parse(value);
            }
            "--font" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--font needs <name=path> or <path>"),
                        operation,
                        locale,
                    );
                };
                let (name, path) = match value.split_once('=') {
                    Some((name, path)) => (name.to_string(), path.to_string()),
                    None => {
                        let path = value.clone();
                        let name = std::path::Path::new(&path)
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| path.clone());
                        (name, path)
                    }
                };
                invocation.fonts.push((name, path.into()));
            }
            "--images-dir" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--images-dir needs a directory path"),
                        operation,
                        locale,
                    );
                };
                invocation.images_dir = Some(PathBuf::from(value));
            }
            "--gpu" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--gpu needs auto, high or low"),
                        operation,
                        locale,
                    );
                };
                match GpuPreference::parse(value) {
                    Some(gpu) => invocation.gpu = gpu,
                    None => {
                        return fail(
                            CliError::usage(format!(
                                "--gpu must be auto, high or low (got '{value}')"
                            )),
                            operation,
                            locale,
                        );
                    }
                }
            }
            "--max-batches" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--max-batches needs a non-negative integer"),
                        operation,
                        locale,
                    );
                };
                match parse_u64_or_zero(value) {
                    Some(limit) => invocation.max_batches = Some(limit),
                    None => {
                        return fail(
                            CliError::usage(format!(
                                "--max-batches needs an integer >= 0 (got '{value}')"
                            )),
                            operation,
                            locale,
                        );
                    }
                }
            }
            "--max-vertices" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--max-vertices needs a non-negative integer"),
                        operation,
                        locale,
                    );
                };
                match parse_u64_or_zero(value) {
                    Some(limit) => invocation.max_vertices = Some(limit),
                    None => {
                        return fail(
                            CliError::usage(format!(
                                "--max-vertices needs an integer >= 0 (got '{value}')"
                            )),
                            operation,
                            locale,
                        );
                    }
                }
            }
            "--gpu-budget-mb" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--gpu-budget-mb needs a non-negative integer of MiB"),
                        operation,
                        locale,
                    );
                };
                match parse_gpu_budget_flag(value) {
                    Ok(flag) => invocation.gpu_budget_flag = flag,
                    Err(message) => return fail(CliError::usage(message), operation, locale),
                }
            }
            "--gpu-budget-percent" => {
                index += 1;
                let Some(value) = arguments.get(index) else {
                    return fail(
                        CliError::usage("--gpu-budget-percent needs a percentage in 10..=100"),
                        operation,
                        locale,
                    );
                };
                match parse_gpu_budget_percent_flag(value) {
                    Ok(flag) => invocation.gpu_budget_percent_flag = flag,
                    Err(message) => return fail(CliError::usage(message), operation, locale),
                }
            }
            "--gpu-memory-detail" => invocation.gpu_memory_detail = true,
            other if other.starts_with("--") => {
                return fail(
                    CliError::usage(format!("unknown option: {other}")),
                    operation,
                    locale,
                );
            }
            other => {
                if input.is_some() {
                    return fail(
                        CliError::usage(format!("unexpected extra argument: {other}")),
                        operation,
                        locale,
                    );
                }
                input = Some(other.to_string());
            }
        }
        index += 1;
    }
    let Some(input) = input else {
        return fail(
            CliError::usage("missing input drawing path"),
            operation,
            locale,
        );
    };
    invocation.input = input.into();

    // A bad `--view`/`--azimuth`/`--elevation`/`--fov` combination is a usage
    // error before any import or GPU work. The 3D view flags apply to `render`
    // only; other operations ignore them exactly like `--width`/`--height`.
    if operation == CliOperation::FixedViewportRender {
        if let Err(error) = invocation.requested_view() {
            return fail(error, operation, locale);
        }
    }

    match cad_cli_tools::run_to_output(&invocation, out.as_deref()) {
        Ok(json) => {
            // stdout stays pure JSON: with `--out` it is intentionally empty.
            if out.is_none() {
                println!("{json}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => fail(error.with_locale(locale), operation, locale),
    }
}

#[path = "main/main_usage.rs"]
mod main_usage;
pub(crate) use main_usage::{
    fail, human_message, operation_for_unknown, parse_points, parse_positive_dimension,
    parse_positive_finite, parse_u64_or_zero, pre_scan_locale, report, USAGE,
};
