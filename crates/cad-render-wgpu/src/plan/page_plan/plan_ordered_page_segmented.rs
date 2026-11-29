#![allow(unused_imports, unused_macros)]
use super::*;

/// The segmented page planner. Preconditions (enforced by [`plan_ordered_page`]):
/// the cull removed at least one chunk and the estimated active count is at most
/// [`SEGMENTED_ACTIVE_THRESHOLD`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn plan_ordered_page_segmented(
    batches: &[GpuBatch],
    ordered: &[usize],
    cursor: usize,
    budget: &FrameBudget,
    initial: cad_scene::FrameUsage,
    cull: &ChunkCull,
    facts: &BatchFacts,
    index: &OrderedPageIndex,
) -> GpuPlan {
    let len = ordered.len();
    let bytes_prefix = &index.bytes_prefix;
    let base_bytes = bytes_prefix[cursor];

    // --- byte boundary ------------------------------------------------------
    // The first position `p` in `[cursor, len)` whose cumulative page bytes
    // (including `p`) exceed `max_bytes`. Gaps charge bytes too (byte charging is
    // batch-granular and cull-independent), so this is a prefix-sum search over
    // `ordered`, not part of the active walk. With `max_bytes == usize::MAX` the
    // predicate is never true (the boundary is +∞).
    let byte_exceeds = |p: usize| {
        initial
            .bytes
            .saturating_add(bytes_prefix[p + 1] - base_bytes)
            > budget.max_bytes
    };
    // Binary search for the first `p` where `byte_exceeds(p)` holds. The
    // predicate is monotonic (prefix sums are non-decreasing), so this finds the
    // boundary; `len` means the byte limit is never crossed.
    let mut lo = cursor;
    let mut hi = len;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if byte_exceeds(mid) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    let byte_fail = lo;

    // --- active positions in `[cursor, len)`, ascending ---------------------
    let batch_pos = &index.batch_pos;
    let mut active: Vec<u32> = Vec::new();
    for c in 0..facts.chunk_batches[0].len() {
        if cull.stream_visible(c) {
            active.extend_from_slice(&facts.chunk_batches[0][c]);
        }
    }
    for c in 0..facts.chunk_batches[1].len() {
        if cull.mesh_visible(c) {
            active.extend_from_slice(&facts.chunk_batches[1][c]);
        }
    }
    for c in 0..facts.chunk_batches[2].len() {
        if cull.arc_visible(c) {
            active.extend_from_slice(&facts.chunk_batches[2][c]);
        }
    }
    active.extend_from_slice(&facts.always_active);
    // Drop batches already drawn on an earlier page (position < cursor) and any
    // batch not in `ordered` this frame, then order by position and de-duplicate.
    active.retain(|&b| {
        let pos = batch_pos[b as usize];
        pos != u32::MAX && pos as usize >= cursor
    });
    active.sort_unstable_by_key(|&b| batch_pos[b as usize]);
    active.dedup_by_key(|b| batch_pos[*b as usize]);
    // Always evaluate the cursor batch: an image reservation may already exceed
    // the budget, in which case even a zero-charge batch fails.
    if active.first().map(|&b| batch_pos[b as usize] as usize) != Some(cursor) {
        active.insert(0, ordered[cursor] as u32);
    }

    // --- vertex/triangle boundary over the active positions -----------------
    let mut usage = initial;
    let mut vt_fail = len;
    let mut vt_category = "vertices";
    let mut vt_requested = 0usize;
    for &b in &active {
        let pos = batch_pos[b as usize] as usize;
        // A byte failure at or before this position means the page never reaches
        // it; the byte category wins (charge_bytes runs first).
        if pos >= byte_fail {
            break;
        }
        let batch = &batches[ordered[pos]];
        let vertices = batch_budget_vertices(batch, cull);
        let triangles = batch_budget_triangles(batch, cull);
        let vertex_total = usage.vertices.checked_add(vertices);
        let next_vertices = vertex_total.unwrap_or(usize::MAX);
        if vertex_total.is_none() || next_vertices > budget.max_vertices {
            vt_fail = pos;
            vt_category = "vertices";
            vt_requested = next_vertices;
            break;
        }
        let triangle_total = usage.triangles.checked_add(triangles);
        let next_triangles = triangle_total.unwrap_or(usize::MAX);
        if triangle_total.is_none() || next_triangles > budget.max_triangles {
            vt_fail = pos;
            vt_category = "triangles";
            vt_requested = next_triangles;
            break;
        }
        usage.vertices = next_vertices;
        usage.triangles = next_triangles;
    }

    let fail_pos = byte_fail.min(vt_fail);
    let accepted = ordered[cursor..fail_pos].to_vec();
    // Usage follows the shared contract (see `plan_from_gpu`): bytes are the page
    // bytes of `cursor..fail_pos` (gaps included, batch-granular), and when the
    // failure is on vertices/triangles the failing batch's byte charge already
    // committed, so its bytes are included too. On a byte failure (or no failure)
    // nothing extra is added. Vertices/triangles are the active charges already
    // accumulated before `fail_pos`.
    let usage_end = if fail_pos < len && byte_fail != fail_pos {
        fail_pos + 1
    } else {
        fail_pos
    };
    usage.bytes = initial
        .bytes
        .saturating_add(bytes_prefix[usage_end] - base_bytes);
    if fail_pos == len {
        return GpuPlan {
            accepted,
            usage,
            over_budget: None,
        };
    }
    // Category precedence at the boundary batch: `charge_bytes` runs first and
    // `and_then` short-circuits, so a batch that crosses bytes *and* vertices is
    // reported as `"bytes"`.
    let (category, requested, limit) = if byte_fail == fail_pos {
        (
            "bytes",
            initial
                .bytes
                .saturating_add(bytes_prefix[fail_pos + 1] - base_bytes),
            budget.max_bytes,
        )
    } else {
        let limit = if vt_category == "vertices" {
            budget.max_vertices
        } else {
            budget.max_triangles
        };
        (vt_category, vt_requested, limit)
    };
    let report = OverBudget {
        category,
        requested,
        limit,
        skipped_batches: len - fail_pos,
    };
    GpuPlan {
        accepted,
        usage,
        over_budget: Some(OverBudgetReason {
            reason: over_budget_reason(&report),
            report,
        }),
    }
}
/// Plan exactly the cursor batch on its own against `budget`.
///
/// The **progress floor** of adaptive pacing: when a paced page would accept no
/// batch while the cursor still has work, the cursor batch alone is planned
/// against the un-paced ceiling, so every page makes progress and only a batch
/// that genuinely exceeds the ceiling is an error. `None` means the cursor is
/// exhausted or the batch does not fit the ceiling.
pub(crate) fn plan_cursor_batch(
    batches: &[GpuBatch],
    ordered: &[usize],
    cursor: usize,
    budget: &FrameBudget,
    cull: &ChunkCull,
) -> Option<GpuPlan> {
    let index = *ordered.get(cursor)?;
    let batch = batches.get(index)?;
    let mut usage = cad_scene::FrameUsage::default();
    budget
        .charge_bytes(&mut usage, batch.upload_size_bytes())
        .ok()?;
    budget
        .charge(
            &mut usage,
            batch_budget_vertices(batch, cull),
            batch_budget_triangles(batch, cull),
        )
        .ok()?;
    Some(GpuPlan {
        accepted: vec![index],
        usage,
        over_budget: None,
    })
}
/// The over-budget reason for a frame that crossed the **active** (paced) page
/// budget only to make progress.
///
/// The diagnostic code stays `render.frame_over_budget`; the category parameter
/// is [`crate::pacing::PACING_FLOOR_REASON`], so a reader can tell a paced floor
/// from a genuine ceiling overflow without a second diagnostic code.
pub(crate) fn pacing_floor_reason(
    plan: &GpuPlan,
    active: &FrameBudget,
    skipped_batches: usize,
) -> OverBudgetReason {
    let report = OverBudget {
        category: crate::pacing::PACING_FLOOR_REASON,
        requested: plan.usage.vertices,
        limit: active.max_vertices,
        skipped_batches,
    };
    OverBudgetReason {
        reason: over_budget_reason(&report),
        report,
    }
}
/// Report usage that crossed `budget`, if any.
///
/// Used to keep the `over_budget` contract intact when a page reserves more than
/// the active budget without going through the geometry planner (an image set
/// that fits the ceiling but not the paced page). Uses the existing
/// vertex/triangle/byte categories, so no second diagnostic code is introduced.
pub(crate) fn usage_over_budget_reason(
    usage: &cad_scene::FrameUsage,
    budget: &FrameBudget,
    skipped_batches: usize,
) -> Option<OverBudgetReason> {
    let (category, requested, limit) = if usage.vertices > budget.max_vertices {
        ("vertices", usage.vertices, budget.max_vertices)
    } else if usage.triangles > budget.max_triangles {
        ("triangles", usage.triangles, budget.max_triangles)
    } else if usage.bytes > budget.max_bytes {
        ("bytes", usage.bytes, budget.max_bytes)
    } else {
        return None;
    };
    let report = OverBudget {
        category,
        requested,
        limit,
        skipped_batches,
    };
    Some(OverBudgetReason {
        reason: over_budget_reason(&report),
        report,
    })
}
pub(crate) fn over_budget_reason(report: &OverBudget) -> DiagnosticReason {
    DiagnosticReason::partial(
        codes::RENDER_FRAME_OVER_BUDGET,
        vec![
            DiagnosticParameter::Identifier(report.category.to_string()),
            DiagnosticParameter::Count(report.requested as u64),
            DiagnosticParameter::Limit(report.limit as u64),
            DiagnosticParameter::Count(report.skipped_batches as u64),
        ],
    )
}
