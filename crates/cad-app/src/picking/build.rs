#![allow(unused_imports, unused_macros)]
use super::*;

impl PickIndex {
    /// Expand the drawing and build its broad phase (no vendor snapshot).
    ///
    /// Fails only if the caller hands the index a non-finite box, which
    /// [`cad_spatial::pick_world_bounds`] never produces; a family that cannot
    /// be bounded conservatively is stored as an always-candidate instead.
    pub fn build(database: &DrawingDatabase, document: DocumentId) -> CadResult<Self> {
        Self::build_with_vendor(database, document, None)
    }

    /// The vendor-aware counterpart of [`Self::build`].
    ///
    /// A vendor-backed opaque entity is bounded by its synthesized analytic
    /// stand-in, so the broad phase narrows it exactly like ordinary geometry.
    pub fn build_with_vendor(
        database: &DrawingDatabase,
        document: DocumentId,
        vendor: Option<&VendorRepresentationStore>,
    ) -> CadResult<Self> {
        let profile = pick_profile_enabled();
        let rss_before = if profile { process_rss_kb() } else { None };
        let started = profile.then(Instant::now);
        let borrowed = vendor::borrowed_pick_items(database, document, vendor);
        if let Some(started) = started {
            eprintln!(
                "YACR_PROFILE_PICK borrowed_pick_items count={} elapsed_ms={:.3}",
                borrowed.len(),
                started.elapsed().as_secs_f64() * 1000.0
            );
        }
        let build_started = profile.then(Instant::now);
        let mut items = Vec::with_capacity(borrowed.len());
        let mut entries: Vec<(u32, Bounds3)> = Vec::with_capacity(borrowed.len());
        let mut unbounded = Vec::new();
        for (ordinal, item) in borrowed.into_iter().enumerate() {
            let ordinal = u32::try_from(ordinal).map_err(|_| {
                CadError::InvalidInput("pick expansion exceeds the index ordinal space".into())
            })?;
            items.push(item.source);
            match cad_spatial::pick_world_bounds(item.geometry.as_ref(), &item.transform) {
                Some((min, max)) => entries.push((ordinal, Bounds3 { min, max })),
                None => unbounded.push(ordinal),
            }
        }
        let broad = ChunkGridIndex::build(&entries)?;
        // The `entries` scratch (payload + AABB pairs) is not part of the
        // retained index; drop it before reporting the footprint so the RSS
        // delta measures the index, not the build scratch.
        drop(entries);
        if let Some(started) = build_started {
            eprintln!(
                "YACR_PROFILE_PICK pick_index_build items={} bounded={} unbounded={} chunks={} rstar_chunks={} oversized={} stored={} elapsed_ms={:.3}",
                items.len(),
                broad.entry_count(),
                unbounded.len(),
                broad.chunk_count(),
                broad.rstar_chunks(),
                broad.oversized_count(),
                broad.stored_entry_count(),
                started.elapsed().as_secs_f64() * 1000.0
            );
        }
        if profile {
            // Process RSS across the build: a true measurement of the retained
            // index footprint. Allocator retention of freed build scratch can
            // only inflate it, so it is an upper bound; the before/after runs
            // use the same method.
            let rss_after = process_rss_kb();
            let delta = match (rss_before, rss_after) {
                (Some(before), Some(after)) => Some(after as i64 - before as i64),
                _ => None,
            };
            eprintln!(
                "YACR_PROFILE_PICK pick_index_footprint rss_before_kb={:?} rss_after_kb={:?} rss_delta_kb={:?}",
                rss_before, rss_after, delta
            );
        }
        Ok(PickIndex {
            scene: database.scene_identity(),
            document,
            vendor_revision: vendor.map(VendorRepresentationStore::revision),
            items,
            broad,
            unbounded,
        })
    }

    /// The drawing identity this index was built for.
    pub fn scene_identity(&self) -> SceneIdentity {
        self.scene
    }

    /// The document this index's refs name.
    pub fn document(&self) -> DocumentId {
        self.document
    }

    /// The vendor snapshot pass token this index was built against.
    pub fn vendor_revision(&self) -> Option<u64> {
        self.vendor_revision
    }

    /// Expanded pick items in the drawing.
    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    /// Items with a conservative bound in the broad phase.
    pub fn bounded_count(&self) -> usize {
        self.broad.entry_count()
    }

    /// Items kept as always-candidates (no conservative bound).
    pub fn unbounded_count(&self) -> usize {
        self.unbounded.len()
    }

    /// The candidate refs for a pick ray, in expansion order.
    pub(crate) fn ray_candidates(
        &self,
        ray: &Ray3,
        tolerance: f64,
    ) -> CadResult<Vec<SelectionRef>> {
        let mut ordinals = self.broad.ray_candidates(ray, tolerance)?;
        ordinals.extend_from_slice(&self.unbounded);
        ordinals.sort_unstable();
        ordinals.dedup();
        Ok(ordinals
            .into_iter()
            .map(|ordinal| self.items[ordinal as usize].clone())
            .collect())
    }
}
/// The cached index for `database`/`document`/vendor snapshot, building it on a
/// miss.
///
/// The vendor revision is part of the key because a plugin pass replaces the
/// snapshot without touching the database revision (ADR-0028 D2). `None` means
/// the caller must use the exhaustive fallback: the index was explicitly
/// disabled (`YACR_PICK_EXHAUSTIVE`) or could not be built. The reason is
/// always logged, never silently swallowed.
pub(crate) fn cached_pick_index(
    database: &DrawingDatabase,
    document: DocumentId,
    vendor: Option<&VendorRepresentationStore>,
) -> Option<Arc<PickIndex>> {
    if exhaustive_forced() {
        return None;
    }
    let scene = database.scene_identity();
    let vendor_revision = vendor.map(VendorRepresentationStore::revision);
    let cached = PICK_INDEX_CACHE.with(|cell| cell.borrow().clone());
    if let Some(index) = cached {
        if index.scene == scene
            && index.document == document
            && index.vendor_revision == vendor_revision
        {
            return Some(index);
        }
    }
    match PickIndex::build_with_vendor(database, document, vendor) {
        Ok(index) => {
            let index = Arc::new(index);
            PICK_INDEX_CACHE.with(|cell| *cell.borrow_mut() = Some(index.clone()));
            Some(index)
        }
        Err(error) => {
            eprintln!("YACR_PROFILE_PICK pick_index_unavailable reason={error:?}");
            None
        }
    }
}
/// Precise pick of the closest model-space geometry under a world ray.
///
/// Uses the persisted spatial index to narrow the scan to the ray's candidates
/// (ADR-0012 §10 S4); falls back to the exhaustive scan when the index is
/// unavailable. Both paths produce an identical [`PickReport`].
pub fn pick_ray(
    database: &DrawingDatabase,
    document: DocumentId,
    ray: &Ray3,
    options: &PickOptions,
) -> CadResult<PickReport> {
    pick_ray_filtered(database, document, ray, options, None, None, None)
}
/// The vendor-aware counterpart of [`pick_ray`].
///
/// An opaque entity with a settled derived representation is offered as its
/// synthesized analytic geometry instead of being skipped as `opaque`
/// (ADR-0028 D2). The item identity is still the committed `cad-db` entity.
pub fn pick_ray_with_vendor(
    database: &DrawingDatabase,
    document: DocumentId,
    ray: &Ray3,
    options: &PickOptions,
    vendor: Option<&VendorRepresentationStore>,
) -> CadResult<PickReport> {
    pick_ray_filtered(database, document, ray, options, None, None, vendor)
}
/// The layer-visibility-aware counterpart of [`pick_ray`].
///
/// Identical candidate set and ranking to [`pick_ray`], except that every
/// candidate hidden under `overrides` (see [`ref_is_visible`]) is dropped
/// **before** the precise stage, so the next visible candidate wins exactly as
/// it would in the rendered base. Without this the screen/ray pick could target
/// an entity on a temporarily hidden layer — a ref that is not resident in the
/// scene — and its `FLAG_HOVERED`/`FLAG_SELECTED` would surface as
/// `flags.unresolved` instead of a real highlight.
pub fn pick_ray_with_visibility(
    database: &DrawingDatabase,
    document: DocumentId,
    ray: &Ray3,
    options: &PickOptions,
    overrides: &LayerOverrideSet,
    hidden: &crate::SelectionSet,
) -> CadResult<PickReport> {
    pick_ray_filtered(
        database,
        document,
        ray,
        options,
        Some(overrides),
        Some(hidden),
        None,
    )
}
pub(crate) fn pick_ray_filtered(
    database: &DrawingDatabase,
    document: DocumentId,
    ray: &Ray3,
    options: &PickOptions,
    overrides: Option<&LayerOverrideSet>,
    hidden: Option<&crate::SelectionSet>,
    vendor: Option<&VendorRepresentationStore>,
) -> CadResult<PickReport> {
    let index = cached_pick_index(database, document, vendor);
    pick_ray_with_index_filtered(
        database,
        document,
        ray,
        options,
        index.as_deref(),
        overrides,
        hidden,
        vendor,
    )
}
/// Precise pick over the exhaustive item scan — the pre-index reference path.
///
/// Kept as the differential-test reference and the fallback body; the
/// [`PickReport`] it returns is the contract the indexed path must match
/// exactly (hit, tie-break, `skipped` list and order).
pub fn pick_ray_exhaustive(
    database: &DrawingDatabase,
    document: DocumentId,
    ray: &Ray3,
    options: &PickOptions,
) -> CadResult<PickReport> {
    pick_ray_exhaustive_filtered(database, document, ray, options, None, None, None)
}
pub(crate) fn pick_ray_exhaustive_filtered(
    database: &DrawingDatabase,
    document: DocumentId,
    ray: &Ray3,
    options: &PickOptions,
    overrides: Option<&LayerOverrideSet>,
    hidden: Option<&crate::SelectionSet>,
    vendor: Option<&VendorRepresentationStore>,
) -> CadResult<PickReport> {
    let profile = pick_profile_enabled();
    let started = profile.then(Instant::now);
    let items = vendor::borrowed_pick_items(database, document, vendor);
    // Drop the hidden candidates before the precise stage (the same predicate
    // the indexed path applies), so the exhaustive fallback and the index agree
    // on the visible set. Without overrides or a hidden set the list is
    // untouched.
    let items: Vec<_> = match (overrides, hidden) {
        (None, None) => items,
        (overrides, hidden) => {
            // One layer-table scan for the whole candidate list.
            let scope = database.root_layer_scope();
            let empty = crate::SelectionSet::new();
            let empty_overrides = LayerOverrideSet::new();
            let overrides = overrides.unwrap_or(&empty_overrides);
            let hidden = hidden.unwrap_or(&empty);
            items
                .into_iter()
                .filter(|item| {
                    ref_visibility(database, overrides, hidden, scope, &item.source) == Some(true)
                })
                .collect()
        }
    };
    let item_count = items.len();
    if let Some(started) = started {
        eprintln!(
            "YACR_PROFILE_PICK borrowed_pick_items count={item_count} elapsed_ms={:.3}",
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    record_pick_stats(PickStats {
        indexed: false,
        items: item_count,
        candidates: item_count,
    });
    let started = profile.then(Instant::now);
    let result = cad_spatial::pick_closest_borrowed(
        ray,
        items
            .iter()
            .map(|item| (&item.source, item.geometry.as_ref(), &item.transform)),
        options,
    );
    if let Some(started) = started {
        eprintln!(
            "YACR_PROFILE_PICK pick_closest_borrowed elapsed_ms={:.3}",
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    let started = profile.then(Instant::now);
    drop(items);
    if let Some(started) = started {
        eprintln!(
            "YACR_PROFILE_PICK borrowed_pick_items_drop elapsed_ms={:.3}",
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    result
}
/// The accumulated world transform of an index item.
///
/// Walks the ref's own instance path and composes the inserts' local
/// transforms, exactly like the expansion did. It deliberately skips the
/// membership re-validation [`resolve_pick_transform`] performs: the index was
/// built from the same expansion, so the path is already known good, and the
/// re-validation's `block_entities` allocation per candidate is what made a
/// wide candidate set slow. Returns `None` for a ref whose path no longer
/// resolves (a defensive fallback; such a ref is skipped, matching the
/// exhaustive scan which would not have produced it either).
pub(crate) fn item_transform(
    database: &DrawingDatabase,
    reference: &SelectionRef,
) -> Option<Transform3> {
    let mut transform = Transform3::identity();
    for insert_id in &reference.instance.0 {
        let insert = database.entity(*insert_id)?;
        match &insert.geometry {
            SemanticGeometry::Insert {
                transform: local, ..
            } => {
                transform = transform.matrix_mul(local);
            }
            _ => return None,
        }
    }
    Some(transform)
}
/// Precise pick through an explicit index (or the exhaustive fallback when
/// `index` is `None`). The single funnel both [`pick_ray`] and the fallback
/// contract test go through.
pub fn pick_ray_with_index(
    database: &DrawingDatabase,
    document: DocumentId,
    ray: &Ray3,
    options: &PickOptions,
    index: Option<&PickIndex>,
) -> CadResult<PickReport> {
    pick_ray_with_index_filtered(database, document, ray, options, index, None, None, None)
}
