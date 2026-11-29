#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn flushing_upload_writes_without_a_device_is_a_noop() {
    // The progressive-upload flush is called between staging slices. Before a
    // device exists there is no queue to flush (and no pending write), so the
    // call must be inert rather than panic or fabricate a submission.
    for preference in [
        BackendPreference::Auto,
        BackendPreference::WebGpu,
        BackendPreference::WebGl2,
    ] {
        Renderer::new(preference).flush_upload_writes();
    }
}
#[test]
pub(crate) fn uninitialized_renderer_reports_no_active_backend() {
    // A preference is not an activated backend. Before the host supplies a
    // device there is no actual backend and no capabilities (audit B02).
    for preference in [
        BackendPreference::Auto,
        BackendPreference::WebGpu,
        BackendPreference::WebGl2,
    ] {
        let renderer = Renderer::new(preference);
        assert_eq!(renderer.active_backend(), None);
        assert!(
            renderer.capabilities().is_none(),
            "no device yet for {preference:?}"
        );
    }
}
#[test]
pub(crate) fn preference_and_active_backend_are_distinct_concepts() {
    // The requested preference is retained even while activation is pending.
    let renderer = Renderer::new(BackendPreference::WebGl2);
    assert_eq!(renderer.preference, BackendPreference::WebGl2);
    assert_eq!(renderer.active_backend(), None);
}
#[test]
pub(crate) fn backend_names_are_stable() {
    assert_eq!(ActiveBackend::WebGpu.as_str(), "webgpu");
    assert_eq!(ActiveBackend::WebGl2.as_str(), "webgl2");
    assert_eq!(ActiveBackend::Native.as_str(), "native");
}
#[test]
pub(crate) fn mesh_pipeline_declares_position_and_normal_attributes() {
    // Regression: `mesh.wgsl` reads `@location(0)` position and
    // `@location(1)` normal from two separate vertex buffers. The pipeline
    // must declare both layouts or wgpu rejects `cad-mesh-pipeline` at
    // creation ("Location[1] ... is not provided by the previous stage
    // outputs").
    let layouts = [mesh_vertex_layout(), mesh_normal_layout()];
    let locations: Vec<u32> = layouts
        .iter()
        .flat_map(|layout| layout.attributes.iter().map(|attr| attr.shader_location))
        .collect();
    assert_eq!(locations, vec![0, 1]);
    assert!(layouts.iter().all(|layout| layout.array_stride == 12));
}
#[test]
pub(crate) fn render_errors_distinguish_device_loss_from_a_bad_frame() {
    assert!(RenderError::DeviceLost("reset".into()).is_device_loss());
    assert!(!RenderError::Frame("validation".into()).is_device_loss());
    assert!(!RenderError::NotInitialized("no device".into()).is_device_loss());
}
#[test]
pub(crate) fn upload_time_is_absent_before_any_upload() {
    let renderer = Renderer::default();
    assert!(renderer.last_upload_ms().is_none());
}
#[test]
pub(crate) fn commit_timing_is_absent_before_any_commit_and_defaults_to_zero() {
    let renderer = Renderer::default();
    assert!(renderer.last_commit_timing().is_none());
    let timing = crate::CommitTiming::default();
    assert_eq!(timing.total_us, 0);
    for stage in [
        timing.rebase_us,
        timing.append_us,
        timing.gc_us,
        timing.pulled_us,
        timing.pick_us,
        timing.lineweight_us,
    ] {
        assert_eq!(stage, 0);
    }
}
#[test]
pub(crate) fn render_before_init_is_not_a_device_loss() {
    let mut renderer = Renderer::default();
    let target = RenderTarget::new(64, 64);
    let frame = renderer.render(Camera2d::default(), &target);
    assert!(matches!(frame, Err(RenderError::NotInitialized(_))));
    assert!(!renderer.is_device_lost());
}
#[test]
pub(crate) fn noted_device_loss_is_explicit_and_clears_batches() {
    let mut renderer = Renderer::default();
    // Simulate a batch having been uploaded, then a host-observed loss.
    let loss = renderer.note_device_lost("driver reset");
    assert!(loss.is_device_loss());
    assert!(renderer.is_device_lost());
    assert_eq!(renderer.batch_count(), 0);
    let target = RenderTarget::new(64, 64);
    let frame = renderer.render(Camera2d::default(), &target);
    assert!(matches!(frame, Err(RenderError::DeviceLost(_))));
}
#[test]
pub(crate) fn over_budget_diagnostic_carries_structured_parameters() {
    let report = OverBudget {
        category: "vertices",
        requested: 100,
        limit: 50,
        skipped_batches: 3,
    };
    let reason = Renderer::over_budget_reason(&report);
    assert_eq!(reason.code, codes::RENDER_FRAME_OVER_BUDGET);
    assert!(reason.parameters.contains(&DiagnosticParameter::Limit(50)));
}
#[test]
pub(crate) fn device_lost_diagnostic_has_stable_code() {
    let reason = Renderer::device_lost_reason("test");
    assert_eq!(reason.code, codes::RENDER_DEVICE_LOST);
}
#[test]
pub(crate) fn draw_passes_remap_accepted_positions_to_global_indices() {
    // The budget accepted global batches 10, 11, 12 (upload order). Batch 10
    // is transparent and farthest, 11 opaque with the higher draw order, and
    // 12 opaque with a lower draw order.
    let accepted = vec![10usize, 11, 12];
    let entries = vec![
        BatchOrderEntry {
            draw_order: 0,
            alpha: 0.5,
            centroid: [100.0, 0.0, 0.0],
        },
        BatchOrderEntry {
            draw_order: 5,
            alpha: 1.0,
            centroid: [1.0, 0.0, 0.0],
        },
        BatchOrderEntry {
            draw_order: 1,
            alpha: 1.0,
            centroid: [2.0, 0.0, 0.0],
        },
    ];
    let passes = draw_passes(&accepted, &entries, Some([0.0, 0.0, 0.0]));
    // Opaque first, ascending draw order: global 12 (order 1), then 11 (5).
    assert_eq!(passes.opaque, vec![12, 11]);
    // Transparent after, single element global 10.
    assert_eq!(passes.transparent, vec![10]);
    assert_eq!(passes.invisible, 0);
}
#[test]
pub(crate) fn draw_passes_report_invisible_batches() {
    let accepted = vec![0usize, 1];
    let entries = vec![
        BatchOrderEntry {
            draw_order: 0,
            alpha: 0.0,
            centroid: [0.0; 3],
        },
        BatchOrderEntry {
            draw_order: 0,
            alpha: 1.0,
            centroid: [0.0; 3],
        },
    ];
    let passes = draw_passes(&accepted, &entries, Some([0.0; 3]));
    assert_eq!(passes.opaque, vec![1]);
    assert!(passes.transparent.is_empty());
    assert_eq!(passes.invisible, 1);
}
#[test]
pub(crate) fn image_quad_maps_the_unit_square_through_the_transform() {
    let batch = ImageBatch {
        resource: ResourceKey("texture".into()),
        transform: Transform3::translation(Point3 {
            x: 2.0,
            y: 3.0,
            z: 0.0,
        }),
        clip: None,
        alpha: 1.0,
        draw_order: 0,
        sources: Vec::new(),
        adjust: ImageAdjust::default(),
    };
    let (vertices, indices) = image_quad_vertices(&batch);
    // Four vertices of 20 bytes (position vec3 + uv vec2), two triangles.
    assert_eq!(vertices.len(), 4 * 20);
    assert_eq!(indices, vec![0, 1, 2, 0, 2, 3]);
    let read = |i: usize| {
        let mut out = [0.0f32; 5];
        for (j, slot) in out.iter_mut().enumerate() {
            let start = i * 20 + j * 4;
            *slot = f32::from_le_bytes(vertices[start..start + 4].try_into().unwrap());
        }
        out
    };
    // The CAD origin is the lower-left with v pointing up, while decoded image
    // rows are top-down, so `v` is flipped: corner (0,0) gets UV (0,1) and
    // corner (1,1) gets UV (1,0).
    assert_eq!(read(0), [2.0, 3.0, 0.0, 0.0, 1.0]);
    assert_eq!(read(2), [3.0, 4.0, 0.0, 1.0, 0.0]);
}
#[test]
pub(crate) fn image_quad_uses_the_clip_polygon_instead_of_the_unit_square() {
    use cad_representation::ImageVertex;
    use std::sync::Arc;
    // A world-space left half of the unit square with matching UVs; the batch
    // transform is a large translation that must NOT be applied to the clip.
    let clip: Arc<[ImageVertex]> = Arc::from(
        vec![
            ImageVertex {
                position: Point3 {
                    x: -0.8,
                    y: -0.8,
                    z: 0.0,
                },
                uv: [0.0, 0.0],
            },
            ImageVertex {
                position: Point3 {
                    x: 0.0,
                    y: -0.8,
                    z: 0.0,
                },
                uv: [0.5, 0.0],
            },
            ImageVertex {
                position: Point3 {
                    x: 0.0,
                    y: 0.8,
                    z: 0.0,
                },
                uv: [0.5, 1.0],
            },
            ImageVertex {
                position: Point3 {
                    x: -0.8,
                    y: 0.8,
                    z: 0.0,
                },
                uv: [0.0, 1.0],
            },
        ]
        .into_boxed_slice(),
    );
    let batch = ImageBatch {
        resource: ResourceKey("texture".into()),
        transform: Transform3::translation(Point3 {
            x: 100.0,
            y: 100.0,
            z: 0.0,
        }),
        clip: Some(clip),
        alpha: 1.0,
        draw_order: 0,
        sources: Vec::new(),
        adjust: ImageAdjust::default(),
    };
    let (vertices, indices) = image_quad_vertices(&batch);
    // Four clip vertices, fan-triangulated (0,1,2),(0,2,3).
    assert_eq!(vertices.len(), 4 * 20);
    assert_eq!(indices, vec![0, 1, 2, 0, 2, 3]);
    let read = |i: usize| {
        let mut out = [0.0f32; 5];
        for (j, slot) in out.iter_mut().enumerate() {
            let start = i * 20 + j * 4;
            *slot = f32::from_le_bytes(vertices[start..start + 4].try_into().unwrap());
        }
        out
    };
    // Clip positions are used verbatim (no transform), and `v` is flipped.
    assert_eq!(read(0), [-0.8, -0.8, 0.0, 0.0, 1.0]);
    assert_eq!(read(3), [-0.8, 0.8, 0.0, 0.0, 0.0]);
}
/// One ear of a concave `IMAGECLIP` boundary: the provider emits a convex piece
/// per ear, so a three-vertex piece must fan into exactly one triangle with the
/// piece's own per-vertex UVs (the renderer needs no concave path of its own).
#[test]
pub(crate) fn a_three_vertex_clip_piece_draws_exactly_one_interpolated_triangle() {
    use cad_representation::ImageVertex;
    use std::sync::Arc;
    let clip: Arc<[ImageVertex]> = Arc::from(
        vec![
            ImageVertex {
                position: Point3 {
                    x: 1.0,
                    y: 2.0,
                    z: 0.0,
                },
                uv: [0.0, 0.0],
            },
            ImageVertex {
                position: Point3 {
                    x: 3.0,
                    y: 2.0,
                    z: 0.0,
                },
                uv: [1.0, 0.0],
            },
            ImageVertex {
                position: Point3 {
                    x: 1.0,
                    y: 5.0,
                    z: 0.0,
                },
                uv: [0.0, 1.0],
            },
        ]
        .into_boxed_slice(),
    );
    let batch = ImageBatch {
        resource: ResourceKey("texture".into()),
        transform: Transform3::identity(),
        clip: Some(clip),
        alpha: 1.0,
        draw_order: 0,
        sources: Vec::new(),
        adjust: ImageAdjust::default(),
    };
    let (vertices, indices) = image_quad_vertices(&batch);
    assert_eq!(vertices.len(), 3 * 20);
    assert_eq!(indices, vec![0, 1, 2]);
    let read = |i: usize| {
        let mut out = [0.0f32; 5];
        for (j, slot) in out.iter_mut().enumerate() {
            let start = i * 20 + j * 4;
            *slot = f32::from_le_bytes(vertices[start..start + 4].try_into().unwrap());
        }
        out
    };
    // World positions verbatim, UVs flipped to texture-row order.
    assert_eq!(read(0), [1.0, 2.0, 0.0, 0.0, 1.0]);
    assert_eq!(read(1), [3.0, 2.0, 0.0, 1.0, 1.0]);
    assert_eq!(read(2), [1.0, 5.0, 0.0, 0.0, 0.0]);
}
