#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn benchmark_json_is_deterministic_for_an_unchanged_document() {
    let controller = HostController::with_demo_document([1920.0, 1080.0]).unwrap();
    let invocation = CliInvocation::new(CliOperation::Benchmark, "missing.dwg");
    let a = run_benchmark(&controller, &invocation, None).unwrap();
    let b = run_benchmark(&controller, &invocation, None).unwrap();
    // Everything except the measured times is byte-identical; counts are exact.
    for key in ["scene", "memory_bytes", "budgets", "sample_hash", "claim"] {
        assert_eq!(a[key], b[key], "key {key} drifted");
    }
    assert_eq!(a["memory_bytes"]["file"], b["memory_bytes"]["file"]);
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn plot_format_parses_and_defaults_to_png() {
    assert_eq!(PlotFormat::default(), PlotFormat::Png);
    assert_eq!(PlotFormat::parse("png"), Some(PlotFormat::Png));
    assert_eq!(PlotFormat::parse("SVG"), Some(PlotFormat::Svg));
    assert_eq!(PlotFormat::parse(" pdf "), Some(PlotFormat::Pdf));
    assert_eq!(PlotFormat::parse("hpgl"), None);
    assert_eq!(PlotFormat::parse(""), None);
    assert!(PlotFormat::Svg.is_vector());
    assert!(PlotFormat::Pdf.is_vector());
    assert!(!PlotFormat::Png.is_vector());
    assert_eq!(PlotFormat::Pdf.as_str(), "pdf");
}
/// The vector plot fixtures: the committed synthetic A4 layout, and a scratch
/// output directory on the target filesystem.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn vector_fixture_output(extension: &str) -> std::path::PathBuf {
    let dir = plot_scratch_dir(&format!("vector-{extension}"));
    dir.join(format!("out.{extension}"))
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn plot_svg_layout_to_a_structurally_valid_document() {
    let png = vector_fixture_output("svg");
    let mut invocation = CliInvocation::new(CliOperation::Plot, plot_fixture());
    invocation.plot_format = PlotFormat::Svg;
    invocation.render_width = 320;
    invocation.render_height = 452;
    invocation.png = Some(png.clone());

    let json = run(&invocation).expect("SVG plot must succeed without a GPU");
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["operation"], "plot");
    assert_eq!(value["format"], "svg");
    assert_eq!(value["status"], "ok");
    // The fixture's standalone PLOTSETTINGS object is A3 at 90°, so the vector
    // report carries the same imported provenance and the rotated page.
    assert_eq!(value["paper"]["provenance"], "imported");
    assert_eq!(value["paper"]["rotation_degrees"], 90.0);
    assert_eq!(value["paper"]["width"], 297.0);
    // The physical vector page is positive and independent of the pixel target.
    assert!(value["width_mm"].as_f64().unwrap() > 0.0);
    assert!(value["height_mm"].as_f64().unwrap() > 0.0);

    let bytes = std::fs::read(&png).expect("SVG written");
    assert_eq!(bytes.len() as u64, value["bytes"].as_u64().unwrap());
    assert!(!bytes.is_empty());
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.starts_with("<?xml version=\"1.0\""));
    assert!(text.contains("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(text.trim_end().ends_with("</svg>"));
    assert!(text.contains("<polyline") || text.contains("<polygon"));
    std::fs::remove_dir_all(png.parent().unwrap()).ok();
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn plot_pdf_layout_to_a_structurally_valid_document() {
    let pdf = vector_fixture_output("pdf");
    let mut invocation = CliInvocation::new(CliOperation::Plot, plot_fixture());
    invocation.plot_format = PlotFormat::Pdf;
    invocation.render_width = 320;
    invocation.render_height = 452;
    invocation.png = Some(pdf.clone());

    let json = run(&invocation).expect("PDF plot must succeed without a GPU");
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["format"], "pdf");
    assert_eq!(value["status"], "ok");
    assert_eq!(value["paper"]["provenance"], "imported");

    let bytes = std::fs::read(&pdf).expect("PDF written");
    assert_eq!(bytes.len() as u64, value["bytes"].as_u64().unwrap());
    assert!(bytes.starts_with(b"%PDF-1.4"));
    // The PDF header carries a binary high-bit comment line, so scan the ASCII
    // structure without requiring the whole file to be valid UTF-8.
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Type /Catalog"));
    assert!(text.contains("/MediaBox"));
    assert!(text.contains("xref"));
    assert!(text.trim_end().ends_with("%%EOF"));
    std::fs::remove_dir_all(pdf.parent().unwrap()).ok();
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn vector_plot_of_a_missing_input_fails_before_any_output() {
    let mut invocation = CliInvocation::new(CliOperation::Plot, "missing.dwg");
    invocation.plot_format = PlotFormat::Svg;
    let error = run(&invocation).unwrap_err();
    assert_eq!(error.code, error_code::INVALID_INPUT);
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn vector_plot_output_defaults_to_the_format_extension() {
    // No `--png`: the default path must carry the chosen format's extension so a
    // vector document never lands in a filename that claims to be PNG.
    let dir = plot_scratch_dir("vector-default-ext");
    let input = dir.join("sheet.dwg");
    std::fs::copy(plot_fixture(), &input).unwrap();
    let mut invocation = CliInvocation::new(CliOperation::Plot, &input);
    invocation.plot_format = PlotFormat::Pdf;
    let json = run(&invocation).expect("vector plot must succeed");
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    let output = value["output"].as_str().unwrap();
    assert!(output.ends_with(".plot.pdf"), "{output}");
    assert!(std::path::Path::new(output).exists());
    std::fs::remove_dir_all(&dir).ok();
}
#[test]
pub(crate) fn atomic_write_leaves_no_temp_on_failure() {
    let dir = std::env::temp_dir().join(format!("yacr-atomic-{}", unique_counter()));
    std::fs::create_dir_all(&dir).unwrap();
    // A directory cannot be replaced by rename, so this must fail cleanly.
    let blocked = dir.join("target-dir");
    std::fs::create_dir_all(&blocked).unwrap();
    assert!(write_atomic(&blocked, b"nope").is_err());
    // No stray temp files remain.
    let leftovers: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "temp files left: {leftovers:?}");
    std::fs::remove_dir_all(&dir).ok();
}

// ---------------------------------------------------------------------------
// GPU memory: budget precedence, the report line, the refusal exit contract
// ---------------------------------------------------------------------------
/// A `GpuMemoryReport` with every field set explicitly, built the way the
/// renderer would report it (no GPU needed: the type is plain data).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn sample_gpu_memory_report() -> cad_render_wgpu::GpuMemoryReport {
    use cad_render_wgpu::{BudgetSource, GpuMemoryCategory, GpuMemoryReport, GpuMemorySource};
    let mut category_bytes = [0u64; GpuMemoryCategory::COUNT];
    category_bytes[GpuMemoryCategory::Vertex.index()] = 3072;
    category_bytes[GpuMemoryCategory::Index.index()] = 512;
    category_bytes[GpuMemoryCategory::ColorTarget.index()] = 1024;
    GpuMemoryReport {
        buffer_bytes: 4096,
        texture_bytes: 1024,
        total_bytes: 5120,
        peak_bytes: 6144,
        reserved_bytes: None,
        allocator_total_bytes: None,
        budget_bytes: Some(512 * MIB),
        cap_bytes: Some(512 * MIB),
        budget_source: BudgetSource::ExplicitBytes,
        vram_bytes: Some(1024 * MIB),
        vram_all_heaps_bytes: Some(1024 * MIB),
        budget_percent: None,
        source: GpuMemorySource::Accounted,
        category_bytes,
    }
}
/// The refusal facts the exit-code mapping is defined over.
///
/// A `GpuMemoryRefusal` has no public constructor (its message is only ever built
/// by the renderer), so the mapping is tested on the CLI's own copy of the
/// fields — which is exactly what the CLI maps from.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn sample_budget_refusal_facts() -> GpuMemoryRefusalFacts<'static> {
    GpuMemoryRefusalFacts {
        origin: ORIGIN_APPLICATION_BUDGET,
        category: "vertex",
        used_bytes: 400,
        requested_bytes: 200,
        cap_bytes: Some(512),
        limit_bytes: Some(512),
        device_message: None,
    }
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn gpu_budget_flag_parses_and_wins_over_env_and_default() {
    // `0` is the documented explicit "uncapped", never a one-mebibyte cap.
    assert_eq!(parse_gpu_budget_flag("0").unwrap(), GpuBudgetFlag::Uncapped);
    assert_eq!(
        parse_gpu_budget_flag(" 2048 ").unwrap(),
        GpuBudgetFlag::Capped(2048 * MIB)
    );
    // A bad value is a usage error, never a silent fall-back to the default.
    for bad in ["", "  ", "abc", "-1", "1.5", "1e9", "0x10"] {
        assert!(
            parse_gpu_budget_flag(bad).is_err(),
            "{bad:?} must be rejected"
        );
    }
    // A cap that cannot be expressed in bytes is rejected instead of wrapping.
    assert!(parse_gpu_budget_flag("18446744073709551615").is_err());

    // Precedence flag > env > policy. `base` is the policy the renderer really
    // resolved on construction (`GpuBudgetConfig::resolve_env`), so this compares
    // against the real env/default policies instead of a stub.
    use cad_render_wgpu::gpu_memory::DEFAULT_GPU_BUDGET_PERCENT;
    use cad_render_wgpu::GpuBudgetConfig;
    let vram = Some(8_192 * MIB);
    let from_env = GpuBudgetConfig::resolve_env(Some("2048"), None); // YACR_GPU_BUDGET_MB=2048
    let from_default = GpuBudgetConfig::default();
    // No flag: the env override, else the 90 % default, survives untouched.
    assert_eq!(
        apply_gpu_budget_flag(from_env, GpuBudgetFlag::Absent).explicit_bytes,
        Some(2048 * MIB)
    );
    let default_policy = apply_gpu_budget_flag(from_default, GpuBudgetFlag::Absent);
    let default_resolved = default_policy.resolve(vram);
    assert_eq!(default_resolved.percent, Some(DEFAULT_GPU_BUDGET_PERCENT));
    assert_eq!(
        default_resolved.budget.cap_bytes,
        Some((8_192 * MIB) * u64::from(DEFAULT_GPU_BUDGET_PERCENT) / 100)
    );
    assert_eq!(
        default_resolved.source,
        cad_render_wgpu::BudgetSource::VramPercent,
        "no cap and a probe answer: the cap is a share of the card"
    );
    // The flag replaces the env cap (and the default one).
    assert_eq!(
        apply_gpu_budget_flag(from_env, parse_gpu_budget_flag("64").unwrap()).explicit_bytes,
        Some(64 * MIB)
    );
    // `--gpu-budget-mb 0` explicitly uncaps even over an env cap.
    assert_eq!(
        apply_gpu_budget_flag(from_env, GpuBudgetFlag::Uncapped).explicit_bytes,
        Some(0)
    );
    // The flag replaces only the cap: the base policy's percentage/refusal
    // fraction stay (the renderer decides that the explicit cap wins).
    let based = GpuBudgetConfig {
        refuse_at: 0.5,
        percent_of_vram: 40,
        ..GpuBudgetConfig::default()
    };
    let capped = apply_gpu_budget_flag(based, GpuBudgetFlag::Capped(MIB));
    assert_eq!(capped.refuse_at, 0.5);
    assert_eq!(capped.percent_of_vram, 40);
    // The invocation defaults mean "no flag given": the renderer's own policy.
    let fresh = CliInvocation::new(CliOperation::FixedViewportRender, "x.dwg");
    assert_eq!(fresh.gpu_budget_flag, GpuBudgetFlag::Absent);
    assert_eq!(fresh.gpu_budget_percent_flag, GpuBudgetPercentFlag::Absent);
    assert!(!fresh.gpu_memory_detail);
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn gpu_budget_percent_parses_with_its_own_precedence_and_range() {
    use cad_render_wgpu::gpu_memory::{MAX_GPU_BUDGET_PERCENT, MIN_GPU_BUDGET_PERCENT};
    use cad_render_wgpu::GpuBudgetConfig;

    // The CLI mirrors the renderer's range (it cannot depend on
    // `cad-render-wgpu` on wasm); this pins the two so they cannot drift.
    assert_eq!(MIN_GPU_BUDGET_PERCENT, super::super::MIN_GPU_BUDGET_PERCENT);
    assert_eq!(MAX_GPU_BUDGET_PERCENT, super::super::MAX_GPU_BUDGET_PERCENT);

    assert_eq!(
        parse_gpu_budget_percent_flag(" 90 ").unwrap(),
        GpuBudgetPercentFlag::Percent(90)
    );
    assert_eq!(
        parse_gpu_budget_percent_flag("10").unwrap(),
        GpuBudgetPercentFlag::Percent(10)
    );
    assert_eq!(
        parse_gpu_budget_percent_flag("100").unwrap(),
        GpuBudgetPercentFlag::Percent(100)
    );
    // Out of range, empty, fractional and non-numeric values are usage errors:
    // never a silent clamp to 10/100 and never a fall-back to the default.
    for bad in ["", "  ", "9", "0", "101", "255", "90.5", "abc", "-10"] {
        assert!(
            parse_gpu_budget_percent_flag(bad).is_err(),
            "{bad:?} must be rejected"
        );
    }

    let vram = Some(8_192 * MIB);
    // Environment/base: `YACR_GPU_BUDGET_PERCENT=40`, else the 90 % default.
    let from_env = GpuBudgetConfig::resolve_env(None, Some("40"));
    let from_default = GpuBudgetConfig::default();
    // Precedence: flag > env > default.
    assert_eq!(
        apply_gpu_budget_percent_flag(from_default, GpuBudgetPercentFlag::Absent)
            .resolve(vram)
            .percent,
        Some(90)
    );
    assert_eq!(
        apply_gpu_budget_percent_flag(from_env, GpuBudgetPercentFlag::Absent)
            .resolve(vram)
            .percent,
        Some(40)
    );
    assert_eq!(
        apply_gpu_budget_percent_flag(from_env, GpuBudgetPercentFlag::Percent(75))
            .resolve(vram)
            .percent,
        Some(75)
    );
    // Percent vs MB: the percentage changes only the share; an explicit env cap
    // (or `--gpu-budget-mb`) still wins, exactly as the renderer resolves it.
    let env_mb = GpuBudgetConfig::resolve_env(Some("2048"), Some("40"));
    let percent_flag = apply_gpu_budget_percent_flag(env_mb, GpuBudgetPercentFlag::Percent(75));
    assert_eq!(percent_flag.percent_of_vram, 75);
    let resolved = percent_flag.resolve(vram);
    assert_eq!(resolved.budget.cap_bytes, Some(2048 * MIB));
    assert_eq!(
        resolved.source,
        cad_render_wgpu::BudgetSource::ExplicitBytes,
        "an explicit cap is not a percentage of the card"
    );
    // `--gpu-budget-mb` replaces that explicit cap, and `0` uncaps even then.
    assert_eq!(
        apply_gpu_budget_flag(percent_flag, parse_gpu_budget_flag("64").unwrap())
            .resolve(vram)
            .budget
            .cap_bytes,
        Some(64 * MIB)
    );
    assert_eq!(
        apply_gpu_budget_flag(percent_flag, GpuBudgetFlag::Uncapped)
            .resolve(vram)
            .budget
            .cap_bytes,
        None
    );
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn the_resolved_policy_is_installed_on_a_renderer_without_a_gpu() {
    // `Renderer::new` reads the environment, so only the values the invocation
    // sets explicitly are asserted here (no GPU and no env dependence).
    let mut renderer = cad_render_wgpu::Renderer::new(cad_render_wgpu::BackendPreference::Auto);
    let mut invocation = CliInvocation::new(CliOperation::FixedViewportRender, "x.dwg");
    // No flags: the renderer's own env/default policy is kept verbatim (the test
    // asserts only that it stays in the renderer's accepted range, because the
    // process environment may legitimately carry an override).
    apply_resolved_gpu_budget(&mut renderer, &invocation);
    assert!(
        renderer.gpu_budget_config().effective_percent() >= MIN_GPU_BUDGET_PERCENT
            && renderer.gpu_budget_config().effective_percent() <= MAX_GPU_BUDGET_PERCENT,
        "no flag must leave a valid policy in force"
    );
    invocation.gpu_budget_percent_flag = GpuBudgetPercentFlag::Percent(42);
    apply_resolved_gpu_budget(&mut renderer, &invocation);
    assert_eq!(renderer.gpu_budget_config().percent_of_vram, 42);
    // The explicit cap composes on top; the percentage is still recorded.
    invocation.gpu_budget_flag = GpuBudgetFlag::Capped(128 * MIB);
    apply_resolved_gpu_budget(&mut renderer, &invocation);
    assert_eq!(renderer.gpu_budget_config().explicit_bytes, Some(128 * MIB));
    assert_eq!(renderer.gpu_budget_config().percent_of_vram, 42);
    invocation.gpu_budget_flag = GpuBudgetFlag::Uncapped;
    apply_resolved_gpu_budget(&mut renderer, &invocation);
    assert_eq!(renderer.gpu_budget_config().explicit_bytes, Some(0));
}
