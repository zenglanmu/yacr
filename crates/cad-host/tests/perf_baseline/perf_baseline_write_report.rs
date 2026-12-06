#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn write_report(
    dir: &Path,
    results: &[FixtureResult],
    steps: usize,
    warmup: usize,
) -> String {
    std::fs::create_dir_all(dir).expect("create output dir");
    let mut md = String::new();
    md.push_str("# Pan/Zoom CPU-cost measurement\n\n");
    md.push_str(&format!("Generated: {}\n\n", timestamp_human()));
    md.push_str(
        "Measured path: real `deliver_external_open` (acadrust import) → per-step \
         `InteractionRequest` dispatch (pan drag / scroll zoom, the React host's \
         `handle_input` → `dispatch_interaction` path, running `immediate_command` + \
         `sync_render`) → preparation settle (CPU overlay rebuild incl. \
         `DrawingDatabase::bounds()`).\n\n\
         **CPU only: no wgpu frame is drawn, no GPU is touched.** Numbers are for a \
         same-machine BEFORE/AFTER comparison, not an absolute claim.\n\n",
    );
    md.push_str(&format!(
        "Steps per motion: {steps}; warmup steps per motion: {warmup} (untimed).\n\n"
    ));

    md.push_str("## Entity counts\n\n| Fixture | Bytes | Entities |\n|---|---:|---:|\n");
    for r in results {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            r.path, r.bytes, r.entity_count
        ));
    }
    md.push('\n');

    md.push_str(
        "## Merge ratio (display fragments → draw items)\n\n\
         Model-space scene build (the same compaction the host open draws): `fragments_in` \
         is the display-fragment count before merging, `batches_out` is the draw-item count \
         after (render batches + image draws). `ratio` = fragments per draw item. `same-style \
         adj` counts adjacent emitted batches sharing every style attribute. `order-only` / \
         `topology-only` split only by paint order / by line-vs-mesh topology. `mergeable \
         lines` counts adjacent line batches that pass every merge gate (style, order, vertex \
         cap, 8,192-unit extent) but stayed separate at a representation boundary — each is \
         one draw item a representation-spanning merge would remove.\n\n",
    );
    md.push_str(
        "| Fixture | Entities | fragments_in | batches_out | ratio | same-style adj | order-only | topology-only | mergeable lines |\n\
         |---|---:|---:|---:|---:|---:|---:|---:|---:|\n",
    );
    for r in results {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {:.3} | {} | {} | {} | {} |\n",
            short(&r.path),
            r.entity_count,
            r.merge.fragments_in,
            r.merge.batches_out,
            r.merge.merge_ratio(),
            r.merge.adjacent_same_style,
            r.merge.adjacent_differing_by_draw_order,
            r.merge.adjacent_differing_by_topology,
            r.merge.adjacent_mergeable_line_pairs,
        ));
    }
    md.push('\n');

    md.push_str("## Per-step wall time (ms)\n\n");
    md.push_str("| Motion (fixture) | n | min | mean | median | p95 | max | total |\n");
    md.push_str("|---|---:|---:|---:|---:|---:|---:|---:|\n");
    for r in results {
        let pan_label = format!("pan [{}]", short(&r.path));
        let zoom_label = format!("zoom [{}]", short(&r.path));
        md.push_str(&stats_row(&pan_label, &r.pan));
        md.push('\n');
        md.push_str(&stats_row(&zoom_label, &r.zoom));
        md.push('\n');
    }
    md.push('\n');

    // Direct bounds() attribution (median of 3 calls, one-shot diagnostic).
    md.push_str("## `DrawingDatabase::bounds()` diagnostic (median of 3 calls)\n\n");
    md.push_str("| Fixture | Entities | bounds median ms | ms/entity |\n|---|---:|---:|---:|\n");
    for r in results {
        md.push_str(&format!(
            "| {} | {} | {:.3} | {:.6} |\n",
            short(&r.path),
            r.entity_count,
            r.bounds.median_ms,
            per_entity(r.bounds.median_ms, r.entity_count)
        ));
    }
    md.push_str(
        "\nDirect `bounds()` cost is a lower bound on the per-step preparation cost; it is \
         called each step the transient overlay rebuilds (every `viewport_bounds` change).\n\n",
    );

    // Scaling ratio between fixtures (O(#entities) evidence).
    if results.len() >= 2 {
        let (a, b) = (&results[0], &results[1]);
        md.push_str("## Scaling between fixtures (mean per step)\n\n");
        md.push_str("| Fixture | Entities | pan mean ms | zoom mean ms |\n|---|---:|---:|---:|\n");
        for r in results {
            md.push_str(&format!(
                "| {} | {} | {:.3} | {:.3} |\n",
                short(&r.path),
                r.entity_count,
                r.pan.mean_ms,
                r.zoom.mean_ms
            ));
        }
        md.push('\n');
        let entity_ratio = if a.entity_count == 0 {
            f64::NAN
        } else {
            b.entity_count as f64 / a.entity_count as f64
        };
        md.push_str(&format!(
            "Entity-count ratio {}/{} = {:.2}x\n\n",
            short(&b.path),
            short(&a.path),
            entity_ratio
        ));
        md.push_str(&format!(
            "Mean pan-step ratio = {:.2}x; mean zoom-step ratio = {:.2}x; \
             direct `bounds()` median ratio = {:.2}x\n\n",
            ratio(b.pan.mean_ms, a.pan.mean_ms),
            ratio(b.zoom.mean_ms, a.zoom.mean_ms),
            ratio(b.bounds.median_ms, a.bounds.median_ms),
        ));
        md.push_str(&format!(
            "Per-entity pan mean = {:.6} ms/entity ({}), {:.6} ms/entity ({})\n\n",
            per_entity(a.pan.mean_ms, a.entity_count),
            short(&a.path),
            per_entity(b.pan.mean_ms, b.entity_count),
            short(&b.path),
        ));
    }

    md.push_str(
        "## Reproduce\n\n```bash\nexport PATH=\"$HOME/.cargo/bin:$PATH\"\n\
         YACR_PERF_DWGS=\"$PWD/fixtures/unpublic/debug-default-fonts.dwg:$PWD/fixtures/unpublic/complex-test.dwg\" \\\n\
         cargo test -p cad-host --test perf_baseline -- --ignored --nocapture --test-threads=1\n\
         ```\n\n\
         (Release profile for a lower-overhead comparison: append `--release` before `--`.)\n\n",
    );

    md.push_str(
        "## Skipped / not run\n\n\
         - No renderer/GPU frame: this is command + CPU preparation only (no wgpu, no vendor GPU).\n\
         - Merge counters are static scene-build counts (`fragments_in`/`batches_out`), not a GPU draw-call measurement.\n\
         - No selection present: `drawing_pick_items` full-entity clone is not exercised here.\n\
         - Single machine / single run; no cross-machine or thermal bounds claim.\n",
    );

    let report = dir.join("baseline.md");
    std::fs::write(&report, &md).expect("write baseline.md");
    report.display().to_string()
}
pub(crate) fn write_summary(dir: &Path, results: &[FixtureResult], steps: usize) {
    let mut json = String::from("{\n");
    json.push_str("  \"schema_version\": 1,\n");
    json.push_str("  \"kind\": \"pan_zoom_cpu_baseline\",\n");
    json.push_str(&format!("  \"steps\": {steps},\n"));
    json.push_str("  \"fixtures\": [\n");
    for (i, r) in results.iter().enumerate() {
        let comma = if i + 1 == results.len() { "" } else { "," };
        json.push_str("    {\n");
        json.push_str(&format!("      \"path\": {:?},\n", r.path));
        json.push_str(&format!("      \"bytes\": {},\n", r.bytes));
        json.push_str(&format!("      \"entity_count\": {},\n", r.entity_count));
        json.push_str(&format!(
            "      \"fragments_in\": {},\n",
            r.merge.fragments_in
        ));
        json.push_str(&format!(
            "      \"batches_out\": {},\n",
            r.merge.batches_out
        ));
        json.push_str(&format!(
            "      \"merge_ratio\": {:.4},\n",
            r.merge.merge_ratio()
        ));
        json.push_str(&format!(
            "      \"adjacent_same_style\": {},\n",
            r.merge.adjacent_same_style
        ));
        json.push_str(&format!(
            "      \"adjacent_differing_by_draw_order\": {},\n",
            r.merge.adjacent_differing_by_draw_order
        ));
        json.push_str(&format!(
            "      \"adjacent_differing_by_topology\": {},\n",
            r.merge.adjacent_differing_by_topology
        ));
        json.push_str(&format!(
            "      \"adjacent_mergeable_line_pairs\": {},\n",
            r.merge.adjacent_mergeable_line_pairs
        ));
        json.push_str(&format!("      \"bounds\": {},\n", stats_json(&r.bounds)));
        json.push_str(&format!("      \"pan\": {},\n", stats_json(&r.pan)));
        json.push_str(&format!("      \"zoom\": {}\n", stats_json(&r.zoom)));
        json.push_str(&format!("    }}{comma}\n"));
    }
    json.push_str("  ]\n}\n");
    std::fs::write(dir.join("summary.json"), json).expect("write summary.json");
}
pub(crate) fn stats_json(s: &Stats) -> String {
    format!(
        "{{\"n\":{},\"min_ms\":{:.4},\"mean_ms\":{:.4},\"median_ms\":{:.4},\"p95_ms\":{:.4},\"max_ms\":{:.4},\"total_ms\":{:.4}}}",
        s.n, s.min_ms, s.mean_ms, s.median_ms, s.p95_ms, s.max_ms, s.total_ms
    )
}
pub(crate) fn ratio(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        f64::NAN
    } else {
        a / b
    }
}
pub(crate) fn per_entity(ms: f64, entities: usize) -> f64 {
    if entities == 0 {
        f64::NAN
    } else {
        ms / entities as f64
    }
}
pub(crate) fn short(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}
pub(crate) fn timestamp_human() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("unix {secs}")
}
pub(crate) fn output_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("YACR_PERF_OUT") {
        return PathBuf::from(dir);
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    PathBuf::from(format!("/tmp/opencode/yacr-perf/{stamp}"))
}
pub(crate) fn env_usize(key: &str, default: usize) -> usize {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}
/// Baseline: entity count, per-step mean/median/p95, total, and the scaling
/// ratio between fixtures. Prints the report path; writes `baseline.md` and
/// `summary.json`.
#[test]
#[ignore = "real-DWG perf baseline; requires YACR_TEST_DWG/YACR_PERF_DWGS, not a CI gate"]
pub(crate) fn pan_zoom_cpu_baseline() {
    let raw = std::env::var("YACR_PERF_DWGS")
        .ok()
        .or_else(|| std::env::var("YACR_TEST_DWG").ok());
    let Some(raw) = raw else {
        eprintln!(
            "SKIP pan_zoom_cpu_baseline: set YACR_PERF_DWGS (colon-separated) or YACR_TEST_DWG"
        );
        return;
    };
    let paths: Vec<PathBuf> = raw
        .split(':')
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect();

    let steps = env_usize("YACR_PERF_STEPS", 30);
    let warmup = env_usize("YACR_PERF_WARMUP", 5);
    let dir = output_dir();

    let mut results = Vec::new();
    for path in &paths {
        if !path.is_file() {
            eprintln!(
                "SKIP fixture: {} does not exist (YACR_PERF_DWGS/YACR_TEST_DWG)",
                path.display()
            );
            continue;
        }
        // A fresh host per fixture: no camera/tool state leaks across fixtures.
        let core = build_core();
        let result = run_fixture(&core, path, steps, warmup);
        eprintln!(
            "{}: entities={} fragments_in={} batches_out={} merge_ratio={:.3} bounds median={:.3}ms \
             pan mean={:.3}ms median={:.3}ms p95={:.3}ms total={:.1}ms zoom mean={:.3}ms \
             median={:.3}ms p95={:.3}ms total={:.1}ms",
            short(&result.path),
            result.entity_count,
            result.merge.fragments_in,
            result.merge.batches_out,
            result.merge.merge_ratio(),
            result.bounds.median_ms,
            result.pan.mean_ms,
            result.pan.median_ms,
            result.pan.p95_ms,
            result.pan.total_ms,
            result.zoom.mean_ms,
            result.zoom.median_ms,
            result.zoom.p95_ms,
            result.zoom.total_ms,
        );
        results.push(result);
    }

    if results.is_empty() {
        eprintln!("SKIP pan_zoom_cpu_baseline: no readable fixture path was provided");
        return;
    }

    let report = write_report(&dir, &results, steps, warmup);
    write_summary(&dir, &results, steps);
    eprintln!("wrote {report}");
    eprintln!("wrote {}/summary.json", dir.display());
}
