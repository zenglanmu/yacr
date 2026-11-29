//! JSON report body for the real-DWG render-frame perf test.
//!
//! Split out of `report.rs` for the code-size gate. The document is unchanged;
//! the parent module serializes it to `realscene.json`.

use std::time::{SystemTime, UNIX_EPOCH};

use super::super::fixture::FixtureReport;
use super::{field, frame_summary_json, stats_json};

pub(super) fn document(
    reports: &[FixtureReport],
    frames: usize,
    deep_zoom: f64,
    width: u32,
    height: u32,
) -> serde_json::Value {
    let adapter = reports
        .first()
        .map(|r| r.adapter.clone())
        .unwrap_or_default();
    // JSON.
    let mut fixtures_json = Vec::new();
    for r in reports {
        let phases_json: Vec<serde_json::Value> = r
            .phases
            .iter()
            .map(|p| {
                serde_json::json!({
                    "name": p.name,
                    "frames": p.records.len(),
                    "instance_stream_uploads_before": p.uploads_before,
                    "instance_stream_uploads_after": p.uploads_after,
                    "mesh_chunk_uploads_before": p.mesh_uploads_before,
                    "mesh_chunk_uploads_after": p.mesh_uploads_after,
                    "draw_calls_first_frame": p.draw_calls_first,
                    "tier": p.tier,
                    "accelerated": p.accelerated,
                    "over_budget": p.over_budget,
                    "world_per_px": p.world_per_px,
                    "wall_ms": stats_json(&field(&p.records, |r| r.wall_ms)),
                    "cpu_ms": stats_json(&field(&p.records, |r| r.cpu_ms)),
                    "residual_ms": stats_json(&field(&p.records, |r| r.residual_ms)),
                    "plan_ms": stats_json(&field(&p.records, |r| r.plan_ms)),
                    "uniform_ms": stats_json(&field(&p.records, |r| r.uniform_ms)),
                    "encode_ms": stats_json(&field(&p.records, |r| r.encode_ms)),
                    "submit_ms": stats_json(&field(&p.records, |r| r.submit_ms)),
                    "wait_ms": stats_json(&field(&p.records, |r| r.wait_ms)),
                })
            })
            .collect();
        fixtures_json.push(serde_json::json!({
            "path": r.path,
            "bytes": r.bytes,
            "entity_count": r.entity_count,
            "model_entities": r.model_entities,
            "import_completeness": r.import_completeness,
            "fonts": {
                "requested_count": r.fonts.requested_count,
                "requested_unique_count": r.fonts.requested_unique_count,
                "requested_unique": r.fonts.requested_unique,
                "registered": r.fonts.registered,
                "fallback_keys": r.fonts.fallback_keys,
                "dir": r.fonts.dir,
                "note": r.fonts.note,
            },
            "fragment_classes": {
                "lines": r.fragments.lines,
                "line_vertices": r.fragments.line_vertices,
                "meshes": r.fragments.meshes,
                "mesh_triangles": r.fragments.mesh_triangles,
                "glyph_meshes": r.fragments.glyph_meshes,
                "glyph_triangles": r.fragments.glyph_triangles,
                "texts": r.fragments.texts,
                "instances": r.fragments.instances,
                "images": r.fragments.images,
            },
            "batch_classes": {
                "line_batches": r.batches.line_batches,
                "line_vertices": r.batches.line_vertices,
                "mesh_batches": r.batches.mesh_batches,
                "mesh_triangles": r.batches.mesh_triangles,
                "glyph_batches": r.batches.glyph_batches,
                "glyph_triangles": r.batches.glyph_triangles,
                "mesh_edge_batches": r.batches.mesh_edge_batches,
                "overlay_draws": r.batches.overlay_draws,
                "opaque": r.batches.opaque,
                "transparent": r.batches.transparent,
                "invisible": r.batches.invisible,
                "images": r.batches.images,
            },
            "merge_stats_fontless": r.merge_stats.as_ref().map(|m| serde_json::json!({
                "fragments_in": m.fragments_in,
                "batches_out": m.batches_out,
                "merge_ratio": m.merge_ratio(),
                "adjacent_same_style": m.adjacent_same_style,
                "adjacent_mergeable_line_pairs": m.adjacent_mergeable_line_pairs,
            })),
            "full_scene_legacy_frame": frame_summary_json(&r.legacy),
            "full_scene_instanced_frame": frame_summary_json(&r.instanced),
            "full_scene_instanced_universal_frame": frame_summary_json(&r.instanced_universal),
            "default_budget_legacy_frame": frame_summary_json(&r.legacy_default),
            "default_budget_instanced_frame": frame_summary_json(&r.instanced_default),
            "default_budget_instanced_universal_frame": frame_summary_json(
                &r.instanced_universal_default
            ),
            "instance_streams": r.instance_streams,
            "instance_segments": r.instance_segments,
            "uploads_after_upload": r.uploads_after_upload,
            "mesh_chunks": r.mesh_chunks,
            "mesh_vertices": r.mesh_vertices,
            "mesh_uploads_after_upload": r.mesh_uploads_after_upload,
            "non_background": r.non_background,
            "png": r.png,
            "phases": phases_json,
        }));
    }
    let document = serde_json::json!({
        "schema_version": 1,
        "kind": "realscene_render_frame_perf",
        "generated_unix": SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        "adapter": adapter,
        "width": width,
        "height": height,
        "frames_per_phase": frames,
        "deep_zoom_factor": deep_zoom,
        "fixtures": fixtures_json,
    });
    document
}
