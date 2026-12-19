//! Multi-candidate pickbox query — the one missing piece selection cycling
//! needs (`SELECTIONCYCLING`).
//!
//! [`pick_at_screen`](super::pick_at_screen) and its siblings answer "what is
//! the **one** object under this pixel": the closest hit wins and a
//! [`PickReport`](cad_spatial::PickReport) carries exactly one `hit`. Selection
//! cycling needs the opposite question — "**every** object whose geometry lies
//! within this pickbox, nearest first" — so that overlapping geometry can be
//! stepped through with one key instead of picking the topmost object forever.
//!
//! This module adds that query **without touching the single-hit contract**:
//!
//! * the screen→ray funnel, the pick tolerance ([`pick_tolerance`]) and the
//!   back-face policy are the very same ones the click and hover picks use, so
//!   a candidate can never exist at a pixel the click path reports as empty;
//! * the precise stage is `cad_spatial::pick_closest_borrowed` run **per
//!   candidate item**, so the identity mapping (entity + instance path +
//!   sub-element) and the `skipped` reasons are the library's, not a second
//!   implementation — a candidate hit is byte-identical to the hit the
//!   single-hit path would report for that one item;
//! * the ranking is the single path's ranking `(distance, offset)`, so
//!   `candidates[0]` is **exactly** what [`pick_at_screen`] returns. That is
//!   the invariant a hover highlight relies on: index `0` is today's behaviour,
//!   and cycling only ever moves to a candidate the pick really found.
//!
//! What this is **not**: a selection, a highlight, a list box or a cycling
//! index. It reads the database and returns real candidates; which one is
//! selected, and when, is the host's decision.
//!
//! The result is bounded ([`MAX_SELECTION_CYCLE_CANDIDATES`]) and says so
//! ([`PickCandidates::truncated`]) instead of silently reporting a shorter list
//! as if it were complete.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_spatial::SkippedGeometry;

/// The largest number of candidates one pickbox query reports.
///
/// A pickbox is a few logical pixels wide, so reaching this bound takes
/// pathological overlap (a dozen coincident copies). It exists so a degenerate
/// drawing can never make one hover query unbounded — never to hide candidates
/// silently: [`PickCandidates::truncated`] records that the bound was hit.
pub const MAX_SELECTION_CYCLE_CANDIDATES: usize = 16;

/// Every object under one pickbox, nearest first.
///
/// `candidates` is ordered exactly like the single-hit ranking: smallest ray
/// distance first, then smallest perpendicular offset at equal depth, and
/// insertion order for an exact tie. Identities are unique — the same
/// `(entity, instance, sub-element)` appears once.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PickCandidates {
    /// The hits, best (topmost) first. `candidates[0]` is the hit
    /// [`pick_at_screen`](super::pick_at_screen) reports for the same pixel.
    pub candidates: Vec<PickHit>,
    /// Items that cannot be tested precisely, with the library's stable reason
    /// each (`Unsupported`), deduplicated by identity. Never a candidate and
    /// never conflated with a miss.
    pub skipped: Vec<SkippedGeometry>,
    /// Whether more than [`MAX_SELECTION_CYCLE_CANDIDATES`] distinct candidates
    /// were found and the tail was dropped. `false` means the list is complete.
    pub truncated: bool,
}

/// Every distinct object within the pickbox at a logical screen pixel.
///
/// The full-argument entry point a host calls: same ray, tolerance, back-face
/// policy and visibility rule as `pick_at_screen_with_visibility_and_vendor`,
/// but reporting the whole candidate stack instead of the top hit only. An
/// invalid pixel or viewport (no ray) is [`CadError::InvalidInput`], exactly
/// like the single-hit funnel — never an empty list that would read as "no
/// object here".
///
/// The temporary layer overrides and the hidden set are applied with the one
/// visibility predicate (`ref_visibility`), so an entity that hover/click
/// cannot reach is never a candidate either. With both empty the filter is
/// skipped (no layer-table scan on the common path) and the candidate set is
/// the pickup catalogue's own.
#[allow(clippy::too_many_arguments)]
pub fn pick_candidates_at_screen(
    database: &DrawingDatabase,
    document: DocumentId,
    camera: &Camera,
    logical: [f64; 2],
    logical_size: [f64; 2],
    policy: &TolerancePolicy,
    back_faces: BackFacePolicy,
    overrides: &LayerOverrideSet,
    hidden: &crate::SelectionSet,
    vendor: Option<&VendorRepresentationStore>,
) -> CadResult<PickCandidates> {
    let ray = camera
        .screen_to_ray(logical, logical_size)
        .ok_or_else(|| CadError::InvalidInput("screen pixel does not produce a pick ray".into()))?;
    let tolerance = pick_tolerance(policy, camera, logical_size)?;
    let options = PickOptions::new(tolerance)?.with_back_faces(back_faces);
    pick_candidates_along_ray(
        database, document, &ray, &options, overrides, hidden, vendor,
    )
}

/// The world-ray counterpart: every candidate within `options.tolerance` of the
/// ray, nearest first.
///
/// Used by [`pick_candidates_at_screen`] and directly testable without a
/// camera. `options` is validated by the precise stage per item; a degenerate
/// ray is refused there (`CadError::InvalidInput`) at the first item, matching
/// the single-hit path's validation.
#[allow(clippy::too_many_arguments)]
pub fn pick_candidates_along_ray(
    database: &DrawingDatabase,
    document: DocumentId,
    ray: &Ray3,
    options: &PickOptions,
    overrides: &LayerOverrideSet,
    hidden: &crate::SelectionSet,
    vendor: Option<&VendorRepresentationStore>,
) -> CadResult<PickCandidates> {
    let sources = candidate_sources(database, document, ray, options, overrides, hidden, vendor)?;
    let mut found: Vec<PickHit> = Vec::new();
    let mut skipped: Vec<SkippedGeometry> = Vec::new();
    for source in sources {
        // Resolve the item's own geometry and accumulated transform: the
        // identity stays exactly the ref the catalogue produced (a vendor-backed
        // opaque entity keeps its committed `EntityId` and instance path), and
        // the primitives stay in local coordinates for the same accumulated
        // transform — no double transform, no re-targeted identity.
        let Some(entity) = database.entity(source.entity) else {
            continue;
        };
        let Some(transform) = item_transform(database, &source) else {
            continue;
        };
        let geometry = match vendor.and_then(|store| vendor::vendor_pick_geometry(entity, store)) {
            Some(synthesized) => Cow::Owned(synthesized),
            None => Cow::Borrowed(&entity.geometry),
        };
        // One item per precise query, through the library's own ranking, so the
        // hit (identity, sub-element resolution, tie handling) is the single-hit
        // path's result for that item rather than a parallel reimplementation.
        let report = cad_spatial::pick_closest_borrowed(
            ray,
            std::iter::once((&source, geometry.as_ref(), &transform)),
            options,
        )?;
        if let Some(hit) = report.hit {
            found.push(hit);
        }
        for skipped_item in report.skipped {
            if !skipped.iter().any(|seen| {
                seen.source == skipped_item.source && seen.reason == skipped_item.reason
            }) {
                skipped.push(skipped_item);
            }
        }
    }
    // The single path's ranking, applied to the whole stack: closest first, then
    // the smaller perpendicular offset, and a stable sort keeps catalogue order
    // for an exact tie. `candidates[0]` is therefore the single hit.
    found.sort_by(|a, b| {
        a.distance
            .total_cmp(&b.distance)
            .then(a.offset.total_cmp(&b.offset))
    });
    let mut candidates: Vec<PickHit> = Vec::with_capacity(found.len());
    for hit in found {
        // The ref catalogue yields one item per identity, so this dedupe only
        // guards against a future broad phase that hands the same identity
        // twice: a cycling index must never point at two identical targets.
        if candidates.iter().any(|kept| kept.source == hit.source) {
            continue;
        }
        candidates.push(hit);
    }
    let truncated = candidates.len() > MAX_SELECTION_CYCLE_CANDIDATES;
    if truncated {
        candidates.truncate(MAX_SELECTION_CYCLE_CANDIDATES);
    }
    Ok(PickCandidates {
        candidates,
        skipped,
        truncated,
    })
}

/// The candidate identities a pick ray can reach, before the precise stage.
///
/// Identical broad phase to the single-hit path: the cached spatial index when
/// one is available (`filter_by_index`, which is a conservative AABB test), the
/// exhaustive catalogue expansion otherwise. Either way the refs keep their
/// exact identity and their drawing expansion order, and the visibility rule is
/// applied at ref level — the index is keyed by scene identity, which a
/// session-only layer override does not change, so the predicate has to be
/// applied here, exactly as `pick_ray_with_index_filtered` does.
fn candidate_sources(
    database: &DrawingDatabase,
    document: DocumentId,
    ray: &Ray3,
    options: &PickOptions,
    overrides: &LayerOverrideSet,
    hidden: &crate::SelectionSet,
    vendor: Option<&VendorRepresentationStore>,
) -> CadResult<Vec<SelectionRef>> {
    let index = cached_pick_index(database, document, vendor);
    let mut sources = match index.as_deref() {
        Some(index) => filter_by_index(index, ray, options.tolerance)?,
        None => vendor::borrowed_pick_items(database, document, vendor)
            .into_iter()
            .map(|item| item.source)
            .collect(),
    };
    if !overrides.is_empty() || !hidden.is_empty() {
        let scope = database.root_layer_scope();
        sources.retain(|source| {
            ref_visibility(database, overrides, hidden, scope, source) == Some(true)
        });
    }
    Ok(sources)
}
