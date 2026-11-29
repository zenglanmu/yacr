#![allow(unused_imports, unused_macros)]
use super::*;

/// Resolve candidates from an already-built target list.
///
/// `mode` only labels the profile line (`cached`, `uncached`); the geometry and
/// engine inputs are identical on every path, so results cannot differ by mode.
pub(crate) fn resolve_candidates(
    targets: &[SnapTarget],
    cursor: Point3,
    world_per_px: f64,
    space: &SpaceId,
    mode: &'static str,
    policy: &TolerancePolicy,
) -> CadResult<Vec<SnapCandidate>> {
    let plane = WorkPlane {
        origin: cursor,
        u: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        v: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
    };
    let ray = Ray3 {
        origin: cursor,
        direction: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    };
    let profile = snap_profile_enabled();
    let started = profile.then(Instant::now);
    let result = MeasurementEngine::new(*policy).snap_targets(
        targets,
        &ray,
        Some(&plane),
        world_per_px,
        Some(space.clone()),
    );
    if let Some(started) = started {
        eprintln!(
            "YACR_PROFILE_SNAP snap_candidates_resolve mode={mode} targets={} candidates={} elapsed_ms={:.3}",
            targets.len(),
            result.as_ref().map(|candidates| candidates.len()).unwrap_or(0),
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    result
}
/// Remember the candidate set a pointer move resolved, for the hint overlay.
pub(crate) fn record_snap_query(key: SnapQueryKey, candidates: Arc<Vec<SnapCandidate>>) {
    let stored = candidates
        .first()
        .map(|candidate| point_bits(candidate.point))
        .unwrap_or(key.cursor);
    SNAP_QUERY_CACHE.with(|cell| {
        *cell.borrow_mut() = Some(SnapQueryCache {
            key,
            stored,
            candidates,
        })
    });
}
/// The candidate set of the last move if `key` names the same query.
///
/// The hint overlay reads the *stored* tool cursor back, which is the snapped
/// point; hence a key may match either the raw cursor the move resolved or the
/// stored point it produced.
pub(crate) fn cached_hint_candidates(key: &SnapQueryKey) -> Option<Arc<Vec<SnapCandidate>>> {
    SNAP_QUERY_CACHE.with(|cell| {
        let cached = cell.borrow();
        let cached = cached.as_ref()?;
        let same_cursor = key.cursor == cached.key.cursor || key.cursor == cached.stored;
        (same_cursor
            && key.scene == cached.key.scene
            && key.document == cached.key.document
            && key.space == cached.key.space
            && key.world_per_px_bits == cached.key.world_per_px_bits)
            .then(|| cached.candidates.clone())
    })
}
/// Snap candidates near a world cursor on the model work plane.
///
/// This is the pure bridge between the database and the object-snap overlay:
/// the caller (a host) holds the live cursor and the viewport's
/// `world_per_px`, and gets back the real [`SnapCandidate`]s the measurement
/// snap engine resolves, ready to hand to `CadView::set_snap_hints`.
///
/// **Cursor/ray convention.** A measurement or draw cursor is a world point on
/// the planar work plane, not a screen ray. The pick ray is therefore built as
/// `origin = cursor`, `direction = +Z`, and the snap plane is the world-Z plane
/// through the cursor (`origin = cursor`, `u = +X`, `v = +Y`). With a plane the
/// engine uses the ray∩plane point as its proximity probe, so the probe is
/// exactly `cursor`; candidate points on that plane have ray parameter `t = 0`
/// and are accepted (`accept` only rejects `t < 0`). This mirrors the
/// engine's own test convention (`snap.rs` builds a downward ray onto `z = 0`)
/// but keeps the plane at the cursor's height so a non-zero-z planar drawing is
/// not silently shifted.
///
/// Only geometry exactly on the cursor's plane is in front of the ray; that is
/// the planar 2D contract, stated rather than faked. `space` is the session's
/// active space and is passed as the engine's space filter; because
/// [`crate::drawing_pick_items`] only walks **model** space, a non-model `space`
/// honestly yields no candidates (paper-space snapping is not built here).
///
/// The transform-baked targets are cached per scene identity
/// ([`cached_snap_targets`]), so repeated pointer moves over an unchanged
/// drawing do not re-expand or re-bake it. The resolved set is also recorded as
/// the last move's query, so the hint overlay can reuse it
/// ([`snap_candidates_for_hint`]).
///
/// Returns [`CadError::InvalidInput`] for a non-finite cursor or a
/// non-positive/non-finite `world_per_px`; it never fabricates a candidate.
pub fn snap_candidates_near(
    drawing: &DrawingDatabase,
    document: DocumentId,
    cursor: Point3,
    world_per_px: f64,
    space: SpaceId,
) -> CadResult<Vec<SnapCandidate>> {
    snap_candidates_near_with_policy(
        drawing,
        document,
        cursor,
        world_per_px,
        space,
        &TolerancePolicy::default(),
    )
}
/// [`snap_candidates_near`] with an explicit interaction tolerance policy.
///
/// This is the live path: the host passes the policy derived from its effective
/// configuration ([`TolerancePolicy::interaction_logical_pixels`] is the
/// configured object-snap aperture). The candidate set is cached per query, and
/// the aperture is part of that key, so changing `view.aperture.sizePixels` takes
/// effect for the very next query instead of reusing a stale set.
///
/// Returns [`CadError::InvalidInput`] for a non-finite cursor, a
/// non-positive/non-finite `world_per_px` or a non-positive/non-finite aperture;
/// it never fabricates a candidate.
pub fn snap_candidates_near_with_policy(
    drawing: &DrawingDatabase,
    document: DocumentId,
    cursor: Point3,
    world_per_px: f64,
    space: SpaceId,
    policy: &TolerancePolicy,
) -> CadResult<Vec<SnapCandidate>> {
    validate_snap_inputs(cursor, world_per_px)?;
    let targets = cached_snap_targets(drawing, document);
    let candidates = resolve_candidates(&targets, cursor, world_per_px, &space, "cached", policy)?;
    let key = SnapQueryKey::new(drawing, document, cursor, world_per_px, &space, policy);
    record_snap_query(key, Arc::new(candidates.clone()));
    Ok(candidates)
}
/// Snap candidates over the exhaustive target build — the pre-cache reference
/// path.
///
/// Kept as the differential-test reference for [`snap_candidates_near`]; it
/// must return exactly the same candidates. It deliberately does not touch the
/// target or query caches.
pub fn snap_candidates_near_uncached(
    drawing: &DrawingDatabase,
    document: DocumentId,
    cursor: Point3,
    world_per_px: f64,
    space: SpaceId,
) -> CadResult<Vec<SnapCandidate>> {
    validate_snap_inputs(cursor, world_per_px)?;
    let targets = snap_targets_for(drawing, document);
    resolve_candidates(
        &targets,
        cursor,
        world_per_px,
        &space,
        "uncached",
        &TolerancePolicy::default(),
    )
}
/// Snap candidates for the hint overlay at the tool's stored cursor.
///
/// When the active tool's stored point is the one the last move resolved (the
/// snapped point, or the raw point when nothing snapped), the move's candidate
/// set is returned instead of walking the drawing again. Otherwise the query is
/// resolved normally. Either way the point the tool will commit is untouched:
/// the stored tool point remains the single source for a commit.
///
/// `policy` must be the same policy the move resolved with: the cached query is
/// keyed by the aperture, so a stale set can never be reused after the user
/// changes `view.aperture.sizePixels`.
pub(crate) fn snap_candidates_for_hint(
    drawing: &DrawingDatabase,
    document: DocumentId,
    cursor: Point3,
    world_per_px: f64,
    space: SpaceId,
    policy: &TolerancePolicy,
) -> CadResult<Vec<SnapCandidate>> {
    validate_snap_inputs(cursor, world_per_px)?;
    let key = SnapQueryKey::new(drawing, document, cursor, world_per_px, &space, policy);
    let profile = snap_profile_enabled();
    let started = profile.then(Instant::now);
    if let Some(candidates) = cached_hint_candidates(&key) {
        let reused = (*candidates).clone();
        if let Some(started) = started {
            eprintln!(
                "YACR_PROFILE_SNAP snap_candidates_resolve mode=reused candidates={} elapsed_ms={:.3}",
                reused.len(),
                started.elapsed().as_secs_f64() * 1000.0
            );
        }
        return Ok(reused);
    }
    snap_candidates_near_with_policy(drawing, document, cursor, world_per_px, space, policy)
}
