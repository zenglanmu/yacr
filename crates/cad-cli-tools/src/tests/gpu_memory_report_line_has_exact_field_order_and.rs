#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn gpu_memory_report_line_has_exact_field_order_and_none_spelling() {
    use cad_render_wgpu::{BudgetSource, GpuMemorySource};

    let report = sample_gpu_memory_report();
    assert_eq!(
        gpu_memory_line(&report),
        "gpu-memory: total=5120 buffer=4096 texture=1024 peak=6144 budget=536870912 \
         cap=536870912 vram=1073741824 percent=none budget_source=explicit-bytes \
         source=accounted allocator_total=none reserved=none"
    );
    // No probe and no cap: absent values spell `none`, never `0` and never an
    // empty field. A percentage cap names the share and its source.
    let percentage = cad_render_wgpu::GpuMemoryReport {
        budget_source: BudgetSource::VramPercent,
        vram_bytes: Some(1024 * MIB),
        vram_all_heaps_bytes: Some(1024 * MIB),
        budget_percent: Some(75),
        ..report.clone()
    };
    assert_eq!(
        gpu_memory_line(&percentage),
        "gpu-memory: total=5120 buffer=4096 texture=1024 peak=6144 budget=536870912 \
         cap=536870912 vram=1073741824 percent=75 budget_source=vram-percent \
         source=accounted allocator_total=none reserved=none"
    );
    let bare = cad_render_wgpu::GpuMemoryReport {
        budget_bytes: None,
        cap_bytes: None,
        budget_source: BudgetSource::Unprobed,
        vram_bytes: None,
        vram_all_heaps_bytes: None,
        budget_percent: None,
        source: GpuMemorySource::Estimate,
        ..report.clone()
    };
    assert_eq!(
        gpu_memory_line(&bare),
        "gpu-memory: total=5120 buffer=4096 texture=1024 peak=6144 budget=none cap=none \
         vram=none percent=none budget_source=unprobed source=estimate allocator_total=none \
         reserved=none"
    );
    // The allocator cross-check is reported when the backend produces one.
    let with_allocator = cad_render_wgpu::GpuMemoryReport {
        source: GpuMemorySource::AllocatorReport,
        allocator_total_bytes: Some(2048),
        reserved_bytes: Some(4096),
        ..report
    };
    assert_eq!(
        gpu_memory_line(&with_allocator),
        "gpu-memory: total=5120 buffer=4096 texture=1024 peak=6144 budget=536870912 \
         cap=536870912 vram=1073741824 percent=none budget_source=explicit-bytes \
         source=allocator-report allocator_total=2048 reserved=4096"
    );
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn gpu_memory_detail_line_lists_every_category_in_a_stable_order() {
    // All 11 categories in `GpuMemoryCategory::ALL` order; zero-byte ones are
    // printed too, so no category can look unaccounted for.
    assert_eq!(
        gpu_memory_detail_line(&sample_gpu_memory_report()),
        "gpu-memory-detail: vertex=3072 index=512 uniform=0 instance=0 stream=0 mask=0 \
         color-target=1024 depth-target=0 image-texture=0 mask-texture=0 other=0"
    );
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn residency_detail_line_is_stable_and_names_absent_budget() {
    use cad_render_wgpu::RenderResidencyStats;

    let stats = RenderResidencyStats {
        texture_keys_resident: 25,
        texture_keys_downgraded: 21,
        texture_mip_skip_sum: 44,
        texture_bytes_resident: 357_522_540,
        texture_budget_bytes: None,
        texture_fallbacks: 2,
        pending_texture_rebuilds: 3,
        edge_segments_total: 3_681_294,
        edge_segments_skipped: 2_261_326,
        edge_pixels_skipped: 237_308,
        mesh_clusters_selected: 0,
        mesh_clusters_total: 0,
        mesh_cluster_error_px: 0.0,
        mesh_triangles_selected: 0,
        mesh_cluster_culling: false,
        texture_decode_count: 0,
        texture_decode_bytes: 0,
        mesh_chunk_triangles_selected: 0,
        mesh_chunk_clusters_total: 0,
        mesh_chunk_clusters_selected: 0,
        mesh_chunk_cluster_error_px: 0.0,
    };
    assert_eq!(
        residency_detail_line(&stats),
        "render-residency: textures=25 downgraded=21 mip-skips=44 texture-bytes=357522540 \
         budget=none fallbacks=2 pending=3 edge-segments=3681294 edge-skipped=2261326 \
         edge-pixels=237308 clusters=0/0 cluster-error=0 mesh-triangles=0 chunk-clusters=0/0 chunk-error=0 chunk-triangles=0 culling=cpu decode-count=0 decode-bytes=0"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn a_gpu_memory_refusal_has_its_own_code_and_exit_status() {
    let facts = sample_budget_refusal_facts();
    // One stable line: origin, category, used, requested, cap, limit.
    assert_eq!(
        gpu_memory_refusal_line(&facts),
        "gpu-memory-refused: origin=application-budget category=vertex used=400 requested=200 \
         cap=512 limit=512"
    );
    let error = gpu_memory_refusal_error(&facts);
    assert_eq!(error.code, error_code::GPU_MEMORY_REFUSED);
    assert_eq!(error.exit_code(), EXIT_GPU_MEMORY_REFUSED);
    // Stable, distinct, and never a success.
    assert_eq!(EXIT_GPU_MEMORY_REFUSED, 7);
    assert_ne!(EXIT_GPU_MEMORY_REFUSED, 0);
    assert_ne!(CliError::usage("x").exit_code(), EXIT_GPU_MEMORY_REFUSED);
    assert_ne!(
        CliError::new(error_code::GPU_FAILURE, "boom").exit_code(),
        EXIT_GPU_MEMORY_REFUSED
    );
    // The human line names the origin; the machine context carries the facts.
    assert!(error.message.contains(ORIGIN_APPLICATION_BUDGET));
    let json = error.to_json(CliOperation::FixedViewportRender);
    assert_eq!(json["error"]["code"], "gpu_memory_refused");
    assert_eq!(json["error"]["context"]["origin"], "application-budget");
    assert_eq!(json["error"]["context"]["category"], "vertex");
    assert_eq!(json["error"]["context"]["used_bytes"], 400);
    assert_eq!(json["error"]["context"]["requested_bytes"], 200);
    assert_eq!(json["error"]["context"]["cap_bytes"], 512);
    assert_eq!(json["error"]["context"]["limit_bytes"], 512);

    // A device OOM is the same code and exit status with a different origin
    // token — the caller can tell the two apart without parsing the message.
    let oom = GpuMemoryRefusalFacts {
        origin: ORIGIN_DEVICE_OUT_OF_MEMORY,
        cap_bytes: None,
        limit_bytes: None,
        device_message: Some("wgpu error: Out of Memory"),
        ..facts
    };
    assert_eq!(
        gpu_memory_refusal_line(&oom),
        "gpu-memory-refused: origin=device-out-of-memory category=vertex used=400 \
         requested=200 cap=none limit=none"
    );
    let oom_error = gpu_memory_refusal_error(&oom);
    assert_eq!(oom_error.exit_code(), EXIT_GPU_MEMORY_REFUSED);
    assert!(oom_error.message.contains(ORIGIN_DEVICE_OUT_OF_MEMORY));
    assert_eq!(
        oom_error.to_json(CliOperation::Plot)["error"]["context"]["device_message"],
        "wgpu error: Out of Memory"
    );
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn a_refused_frame_never_writes_the_png() {
    use cad_render_wgpu::headless::RgbaImage;

    let dir = std::env::temp_dir().join(format!("yacr-gpu-memory-{}", unique_counter()));
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("refused.png");

    // A refusal arrives as an `Err` frame: the writer must not touch the disk,
    // for both the optional (`render`) and required (`plot`) entry points.
    let refusal = gpu_memory_refusal_error(&sample_budget_refusal_facts());
    let refused = write_png_for_frame(Some(&png), Err(refusal)).unwrap_err();
    assert_eq!(refused.exit_code(), EXIT_GPU_MEMORY_REFUSED);
    assert!(!png.exists(), "a refused frame must not write a PNG");
    let refusal = gpu_memory_refusal_error(&sample_budget_refusal_facts());
    let refused = write_required_png(&png, Err(refusal)).unwrap_err();
    assert_eq!(refused.exit_code(), EXIT_GPU_MEMORY_REFUSED);
    assert!(!png.exists(), "a refused frame must not write a PNG");

    // The gate is not vacuous: a real frame is encoded and written.
    let image = RgbaImage {
        width: 2,
        height: 2,
        pixels: vec![255u8; 2 * 2 * 4],
    };
    let (returned, written) = write_png_for_frame(Some(&png), Ok(image.clone())).unwrap();
    assert_eq!(returned, image);
    let written = written.expect("a path was given");
    assert!(png.exists());
    assert_eq!(written.path, png);
    assert_eq!(
        written.bytes,
        std::fs::metadata(&png).unwrap().len() as usize
    );
    assert_eq!(png_dimensions(&std::fs::read(&png).unwrap()), Some((2, 2)));

    // No path for `render` means no file, and the frame still comes back for the
    // pixel statistics.
    let (_, written) = write_png_for_frame(None, Ok(image)).unwrap();
    assert!(written.is_none());

    std::fs::remove_dir_all(&dir).ok();
}
