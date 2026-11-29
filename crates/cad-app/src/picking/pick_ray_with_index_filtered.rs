#![allow(unused_imports, unused_macros)]
use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn pick_ray_with_index_filtered(
    database: &DrawingDatabase,
    document: DocumentId,
    ray: &Ray3,
    options: &PickOptions,
    index: Option<&PickIndex>,
    overrides: Option<&LayerOverrideSet>,
    hidden: Option<&crate::SelectionSet>,
    vendor: Option<&VendorRepresentationStore>,
) -> CadResult<PickReport> {
    let Some(index) = index else {
        return pick_ray_exhaustive_filtered(
            database, document, ray, options, overrides, hidden, vendor,
        );
    };
    let profile = pick_profile_enabled();
    let started = profile.then(Instant::now);
    let mut candidates = filter_by_index(index, ray, options.tolerance)?;
    // The index is a conservative AABB broad phase and is keyed by scene
    // identity, which a session-only layer override does not change; the
    // visibility rule therefore has to be applied here, at query time.
    if overrides.is_some() || hidden.is_some() {
        let scope = database.root_layer_scope();
        let empty_overrides = LayerOverrideSet::new();
        let overrides = overrides.unwrap_or(&empty_overrides);
        let empty = crate::SelectionSet::new();
        let hidden = hidden.unwrap_or(&empty);
        candidates.retain(|source| {
            ref_visibility(database, overrides, hidden, scope, source) == Some(true)
        });
    }
    let candidate_count = candidates.len();
    if let Some(started) = started {
        eprintln!(
            "YACR_PROFILE_PICK pick_broad_phase mode=indexed items={} candidates={} elapsed_ms={:.3}",
            index.item_count(),
            candidate_count,
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    record_pick_stats(PickStats {
        indexed: true,
        items: index.item_count(),
        candidates: candidate_count,
    });
    // Resolve only the candidates' geometry and accumulated transform from the
    // database; the item's identity (entity + instance path) is preserved
    // exactly, so two insert instances stay separable. A vendor-backed opaque
    // entity is resolved to its synthesized analytic stand-in here, with the
    // primitives kept in local coordinates and the same accumulated transform
    // the expansion produced (no double transform).
    let mut resolved: Vec<(&SelectionRef, Cow<'_, SemanticGeometry>, Transform3)> =
        Vec::with_capacity(candidate_count);
    for source in &candidates {
        let Some(entity) = database.entity(source.entity) else {
            continue;
        };
        let Some(transform) = item_transform(database, source) else {
            continue;
        };
        let geometry = match vendor.and_then(|store| vendor::vendor_pick_geometry(entity, store)) {
            Some(synthesized) => Cow::Owned(synthesized),
            None => Cow::Borrowed(&entity.geometry),
        };
        resolved.push((source, geometry, transform));
    }
    let started = profile.then(Instant::now);
    let result = cad_spatial::pick_closest_borrowed(
        ray,
        resolved
            .iter()
            .map(|(source, geometry, transform)| (*source, geometry.as_ref(), transform)),
        options,
    );
    if let Some(started) = started {
        eprintln!(
            "YACR_PROFILE_PICK pick_closest_borrowed elapsed_ms={:.3}",
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    result
}
/// Precise pick of the closest model-space geometry under a logical screen pixel.
///
/// Combines [`Camera::screen_to_ray`] with [`pick_ray`] and a tolerance derived
/// from `policy`. An invalid pixel or viewport (no ray) is [`CadError::InvalidInput`].
pub fn pick_at_screen(
    database: &DrawingDatabase,
    document: DocumentId,
    camera: &Camera,
    logical: [f64; 2],
    logical_size: [f64; 2],
    policy: &TolerancePolicy,
    back_faces: BackFacePolicy,
) -> CadResult<PickReport> {
    pick_at_screen_filtered(
        database,
        document,
        camera,
        logical,
        logical_size,
        policy,
        back_faces,
        None,
        None,
        None,
    )
}
/// The layer-visibility-aware counterpart of [`pick_at_screen`].
///
/// The screen→ray→pick funnel of [`pick_at_screen`], with the temporary layer
/// overrides applied to the candidate set (see [`pick_ray_with_visibility`]).
/// This is the entry point a host uses so hover and click can never target an
/// entity that a temporarily hidden layer keeps out of the rendered base.
#[allow(clippy::too_many_arguments)]
pub fn pick_at_screen_with_visibility(
    database: &DrawingDatabase,
    document: DocumentId,
    camera: &Camera,
    logical: [f64; 2],
    logical_size: [f64; 2],
    policy: &TolerancePolicy,
    back_faces: BackFacePolicy,
    overrides: &LayerOverrideSet,
    hidden: &crate::SelectionSet,
) -> CadResult<PickReport> {
    pick_at_screen_filtered(
        database,
        document,
        camera,
        logical,
        logical_size,
        policy,
        back_faces,
        Some(overrides),
        Some(hidden),
        None,
    )
}
/// The vendor-aware counterpart of [`pick_at_screen_with_visibility`].
///
/// This is what a host calls for click-select and hover once a plugin pass has
/// settled: the same screen→ray→pick funnel and visibility rule, with
/// vendor-backed opaque entities offered as their synthesized analytic
/// geometry (ADR-0028 D2). The cache key includes the snapshot's revision, so a
/// fresh pass is never served a stale broad phase.
#[allow(clippy::too_many_arguments)]
pub fn pick_at_screen_with_visibility_and_vendor(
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
) -> CadResult<PickReport> {
    pick_at_screen_filtered(
        database,
        document,
        camera,
        logical,
        logical_size,
        policy,
        back_faces,
        Some(overrides),
        Some(hidden),
        vendor,
    )
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn pick_at_screen_filtered(
    database: &DrawingDatabase,
    document: DocumentId,
    camera: &Camera,
    logical: [f64; 2],
    logical_size: [f64; 2],
    policy: &TolerancePolicy,
    back_faces: BackFacePolicy,
    overrides: Option<&LayerOverrideSet>,
    hidden: Option<&crate::SelectionSet>,
    vendor: Option<&VendorRepresentationStore>,
) -> CadResult<PickReport> {
    let profile = pick_profile_enabled();
    let total_started = profile.then(Instant::now);
    let started = profile.then(Instant::now);
    let ray = camera
        .screen_to_ray(logical, logical_size)
        .ok_or_else(|| CadError::InvalidInput("screen pixel does not produce a pick ray".into()))?;
    let tolerance = pick_tolerance(policy, camera, logical_size)?;
    let options = PickOptions::new(tolerance)?.with_back_faces(back_faces);
    if let Some(started) = started {
        eprintln!(
            "YACR_PROFILE_PICK pick_at_screen_setup elapsed_ms={:.3}",
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    let result = pick_ray_filtered(
        database, document, &ray, &options, overrides, hidden, vendor,
    );
    if let Some(started) = total_started {
        eprintln!(
            "YACR_PROFILE_PICK pick_at_screen_total elapsed_ms={:.3}",
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    result
}
/// Narrow the index's items to the candidates a pick ray can reach.
///
/// The index is a conservative AABB broad phase only; the returned refs keep
/// their exact identity (document + entity + instance path), and their order is
/// the drawing's expansion order, so the precise stage's stable tie handling is
/// unchanged. A candidate's geometry is resolved by the caller.
pub fn filter_by_index(
    index: &PickIndex,
    ray: &Ray3,
    tolerance: f64,
) -> CadResult<Vec<SelectionRef>> {
    index.ray_candidates(ray, tolerance)
}
