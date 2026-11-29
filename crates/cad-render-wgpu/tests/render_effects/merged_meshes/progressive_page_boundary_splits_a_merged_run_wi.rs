#![allow(unused_imports, unused_macros)]
use super::*;

/// Progressive-page boundary inside a merged run: a page that accepts only part
/// of a merged chunk must neither lose nor duplicate geometry — the accumulated
/// final page must equal the single full-budget frame.
#[test]
pub(crate) fn progressive_page_boundary_splits_a_merged_run_without_loss() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    // 8 non-overlapping quads that all merge into one chunk (one run per batch).
    let batches = quad_grid_batches(2, 4, false);

    renderer.set_line_instancing(true);
    renderer.set_mesh_merging(true);
    renderer.clear_batches();
    renderer
        .upload(&scene(batches.clone()))
        .expect("upload merged scene");
    assert_eq!(
        renderer.mesh_chunk_count(),
        1,
        "all 8 quads must share one chunk"
    );

    // Reference: the full-budget frame coalesces the whole chunk into one draw.
    let reference_stats = renderer
        .render(camera_2d(), &target)
        .expect("render full-budget frame");
    assert_eq!(reference_stats.merged_mesh_batches, 8);
    assert_eq!(
        reference_stats.mesh_draws, 1,
        "the full-budget frame coalesces the whole run"
    );
    let reference = renderer.read_target_rgba().expect("read full frame").pixels;

    // Force one merged batch per page (a merged quad charges 200 B), so the page
    // boundary falls *inside* the merged run.
    renderer.frame_budget = FrameBudget {
        max_vertices: usize::MAX,
        max_triangles: usize::MAX,
        max_bytes: 200,
    };
    renderer.set_progressive_rendering(true);
    let mut pages = 0;
    loop {
        let stats = renderer.render(camera_2d(), &target).expect("render page");
        assert_eq!(
            stats.merged_mesh_batches, 1,
            "each page must accept exactly one merged batch"
        );
        pages += 1;
        assert!(
            pages <= batches.len(),
            "progressive frame did not terminate"
        );
        if !renderer.frame_pending() {
            break;
        }
    }
    assert_eq!(pages, batches.len(), "one page per merged batch");
    assert_eq!(
        renderer.read_target_rgba().expect("read pages").pixels,
        reference,
        "a page boundary inside a merged run must not lose or duplicate geometry"
    );
}
