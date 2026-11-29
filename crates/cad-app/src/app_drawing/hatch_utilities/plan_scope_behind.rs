#![allow(unused_imports, unused_macros)]
use super::*;

/// The reorder plan for one draw-order scope: its hatches run contiguous and in
/// relative order, immediately below its lowest non-hatch row.
///
/// Returns the changed rows only (an already-correct hatch is skipped), so an
/// empty plan means "nothing to do in this scope". The `i64` arithmetic is
/// checked: `count` and `min_order - count` are the two refusals.
pub(crate) fn plan_scope_behind(rows: &[DbEntity]) -> CadResult<Vec<(DbEntity, DbEntity)>> {
    let mut hatches: Vec<&DbEntity> = rows.iter().filter(|row| is_hatch(row)).collect();
    if hatches.is_empty() {
        return Ok(Vec::new());
    }
    let min_order = rows
        .iter()
        .filter(|row| !is_hatch(row))
        .map(|row| row.draw_order)
        .min();
    let Some(min_order) = min_order else {
        // Nothing but hatches: each hatch is already behind every non-hatch.
        return Ok(Vec::new());
    };
    if hatches.iter().all(|row| row.draw_order < min_order) {
        return Ok(Vec::new());
    }
    let count = i64::try_from(hatches.len()).map_err(|_| order_exhausted())?;
    let first = min_order.checked_sub(count).ok_or_else(order_exhausted)?;
    // `first` is the lowest target and `first + (n-1) = min_order - 1` is the
    // highest; both are representable once `min_order - n` is.
    hatches.sort_by_key(|row| (row.draw_order, row.id.0));
    let mut plan = Vec::with_capacity(hatches.len());
    for (index, before) in hatches.into_iter().enumerate() {
        let target = first + index as i64;
        if before.draw_order == target {
            continue;
        }
        let mut after = before.clone();
        after.draw_order = target;
        plan.push((before.clone(), after));
    }
    Ok(plan)
}
/// A command refusal carrying its stable reason code.
pub(crate) fn refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
pub(crate) fn not_addressable(entity: EntityId, detail: &str) -> CadError {
    refusal(
        "hatchgenerateboundary.not_addressable",
        format!(
            "entity {} is not a directly addressable model-space entity: {detail}",
            entity.0
        ),
    )
}
pub(crate) fn order_exhausted() -> CadError {
    refusal(
        "hatchtoback.order_exhausted",
        "the target draw orders would underflow i64 in at least one space or block",
    )
}
pub(crate) fn unchanged_outcome(reports: &[ScopeReport]) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: "hatchtoback.unchanged".into(),
            message: format!(
                "HATCHTOBACK: every hatch is already behind every other object of its own space \
                 — {}",
                describe(reports)
            ),
        }],
        measurement: None,
        point_report: None,
    }
}
/// One hatch loop as a **closed** world-space polyline.
///
/// The loop is stored in the hatch plane's 2D OCS frame; [`HatchPlane::to_world`]
/// is the single mapping back (the same arbitrary-axis basis the display uses).
/// A repeated last point is dropped, together with the last bulge when the source
/// stored one per vertex: that trailing segment is the degenerate closure, and a
/// closed polyline already implies it.
pub(crate) fn boundary_polyline(
    loop_: &HatchLoop,
    plane: HatchPlane,
    entity: EntityId,
) -> CadResult<SemanticGeometry> {
    let (points, bulges) = loop_world_ring(loop_, plane).map_err(|detail| {
        refusal(
            "hatchgenerateboundary.invalid_loop",
            format!("hatch {} {detail}", entity.0),
        )
    })?;
    Ok(SemanticGeometry::Polyline {
        points,
        bulges,
        closed: true,
        width: 0.0,
    })
}
/// Convert one hatch-plane loop into a closed world-space ring.
///
/// This is the shared loop-to-polyline conversion used by HATCHGENERATEBOUNDARY
/// and BOUNDARY (2026-11-07): [`HatchPlane::to_world`] is the single mapping back
/// (the same arbitrary-axis basis the display uses), a repeated last point is
/// dropped together with its degenerate closing bulge, and a straight ring gets
/// one zero bulge per vertex.
///
/// The error is a detail sentence (the caller prefixes its own entity/reason
/// code); it only describes a malformed loop the caller must refuse.
pub(crate) fn loop_world_ring(
    loop_: &HatchLoop,
    plane: HatchPlane,
) -> Result<(Vec<Point3>, Vec<f64>), String> {
    let mut points = loop_.points.clone();
    let mut bulges = loop_.bulges.clone();
    if points.len() >= 2 && points.first() == points.last() {
        points.pop();
        if bulges.len() == loop_.points.len() {
            bulges.pop();
        }
    }
    if points.len() < 2 {
        return Err("has a boundary loop with fewer than two vertices".into());
    }
    if !bulges.is_empty() && bulges.len() != points.len() {
        return Err(format!(
            "has {} bulge(s) for {} boundary vertices",
            bulges.len(),
            points.len()
        ));
    }
    if bulges.is_empty() {
        bulges = vec![0.0; points.len()];
    }
    let points = points
        .into_iter()
        .map(|point| plane.to_world(point))
        .collect();
    Ok((points, bulges))
}
