//! Statistics and the markdown/JSON report writers.

use std::path::Path;

use super::fixture::{FixtureReport, FrameStatsSummary};
use super::frames::FrameRecord;

mod json;
mod markdown;

#[derive(Clone, Copy)]
struct Stats {
    n: usize,
    min: f64,
    mean: f64,
    median: f64,
    p95: f64,
    max: f64,
}

fn stats(samples: &[f64]) -> Stats {
    if samples.is_empty() {
        return Stats {
            n: 0,
            min: f64::NAN,
            mean: f64::NAN,
            median: f64::NAN,
            p95: f64::NAN,
            max: f64::NAN,
        };
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = sorted.len();
    let at = |p: f64| sorted[(((n as f64) * p).ceil() as usize).clamp(1, n) - 1];
    Stats {
        n,
        min: sorted[0],
        mean: sorted.iter().sum::<f64>() / n as f64,
        median: at(0.5),
        p95: at(0.95),
        max: sorted[n - 1],
    }
}

fn field(records: &[FrameRecord], f: impl Fn(&FrameRecord) -> f64) -> Stats {
    stats(&records.iter().map(f).collect::<Vec<_>>())
}

pub(crate) fn write_report(
    dir: &Path,
    reports: &[FixtureReport],
    frames: usize,
    deep_zoom: f64,
    width: u32,
    height: u32,
) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let md = markdown::write_markdown(reports, frames, deep_zoom, width, height);
    std::fs::write(dir.join("realscene.md"), &md)?;

    let document = json::document(reports, frames, deep_zoom, width, height);
    std::fs::write(
        dir.join("realscene.json"),
        serde_json::to_string_pretty(&document).unwrap(),
    )?;
    Ok(())
}

fn stats_json(s: &Stats) -> serde_json::Value {
    serde_json::json!({
        "n": s.n,
        "min": s.min,
        "mean": s.mean,
        "median": s.median,
        "p95": s.p95,
        "max": s.max,
    })
}

fn frame_summary_json(s: &FrameStatsSummary) -> serde_json::Value {
    serde_json::json!({
        "draw_calls": s.draw_calls,
        "opaque_batches": s.opaque_batches,
        "transparent_batches": s.transparent_batches,
        "invisible_batches": s.invisible_batches,
        "image_batches": s.image_batches,
        "instanced_draws": s.instanced_draws,
        "instanced_batches": s.instanced_batches,
        "instance_streams": s.instance_streams,
        "mesh_draws": s.mesh_draws,
        "merged_mesh_batches": s.merged_mesh_batches,
        "mesh_chunks": s.mesh_chunks,
        "uniform_writes": s.uniform_writes,
        "vertices": s.vertices,
        "triangles": s.triangles,
        "over_budget": s.over_budget,
        "tier": s.tier,
        "accelerated": s.accelerated,
        "accelerated_draws": s.accelerated_draws,
    })
}
