#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn pick_profile_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("YACR_PROFILE_PICK").is_some())
}
/// The process resident set size in kibibytes, read from `/proc` on Linux.
/// `None` elsewhere (or when the file cannot be read). A diagnostic for the
/// pick-index footprint evidence only; it never affects a pick.
#[cfg(target_os = "linux")]
pub(crate) fn process_rss_kb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find_map(|line| {
        line.strip_prefix("VmRSS:")
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|kb| kb.parse().ok())
    })
}
#[cfg(not(target_os = "linux"))]
pub(crate) fn process_rss_kb() -> Option<u64> {
    None
}
/// Whether the pick path must fall back to the exhaustive scan.
///
/// A diagnostic escape hatch (`YACR_PICK_EXHAUSTIVE`) for evidence runs that
/// need the pre-index path, and the branch the fallback contract is tested
/// through. It never silently changes behaviour: the pick still returns the
/// same report, and the profile log states the mode.
pub(crate) fn exhaustive_forced() -> bool {
    static FORCED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FORCED.get_or_init(|| std::env::var_os("YACR_PICK_EXHAUSTIVE").is_some())
}
/// What the last pick's broad phase did. A diagnostic, never behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickStats {
    /// `true` when the persisted spatial index narrowed the scan; `false` for
    /// the exhaustive fallback.
    pub indexed: bool,
    /// Expanded pick items in the drawing.
    pub items: usize,
    /// Items handed to the precise stage (equal to `items` on the fallback).
    pub candidates: usize,
}
/// The broad phase of the last pick on this thread (indexed vs exhaustive, and
/// the item/candidate counts). `None` before any pick has run.
pub fn last_pick_stats() -> Option<PickStats> {
    LAST_PICK_STATS.with(|cell| cell.get())
}
pub(crate) fn record_pick_stats(stats: PickStats) {
    LAST_PICK_STATS.with(|cell| cell.set(Some(stats)));
}
/// Derive the world-space pick tolerance from the tolerance policy.
///
/// A pick is a screen-space gesture: the policy expresses the pick/selection
/// radius in logical pixels ([`TolerancePolicy::pickbox_logical_pixels`], the
/// AutoCAD `PICKBOX` analogue) and the projection converts it to world units.
/// The snap/candidate aperture ([`TolerancePolicy::interaction_logical_pixels`])
/// is deliberately **not** used here: pick and snap are distinct quantities.
///
/// * **Orthographic** — the scale is already world units per logical pixel.
/// * **Perspective** — the world size of a pixel grows with depth; a pixel at
///   the camera target distance spans `2·d·tan(fov/2) / height` world units.
///
/// The result is floored at [`TolerancePolicy::computation_world`] so a pick can
/// never be tighter than the numeric predicate tolerance, and is rejected when
/// non-finite (a degenerate viewport or projection).
pub fn pick_tolerance(
    policy: &TolerancePolicy,
    camera: &Camera,
    logical_size: [f64; 2],
) -> CadResult<f64> {
    camera.validate()?;
    if !logical_size[0].is_finite() || logical_size[0] <= 0.0 || !logical_size[1].is_finite() {
        return Err(CadError::InvalidInput(
            "pick viewport size must be finite and positive".into(),
        ));
    }
    let world_per_px = match camera.projection {
        Projection::Orthographic { scale } => scale,
        Projection::Perspective {
            vertical_fov_radians,
        } => {
            let height = logical_size[1].max(1.0);
            let depth = camera.distance().max(1e-9);
            2.0 * depth * (vertical_fov_radians * 0.5).tan() / height
        }
    };
    let tolerance = (policy.pickbox_logical_pixels * world_per_px)
        .max(policy.computation_world)
        .max(f64::MIN_POSITIVE);
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(CadError::InvalidInput(
            "pick tolerance is not finite and positive".into(),
        ));
    }
    Ok(tolerance)
}
/// Whether a ref is drawn under the temporary layer overrides.
///
/// This is the **exact** rule `select_all`/`select_box` apply: every step of the
/// ref's instance path and its target entity must be visible under
/// [`LayerOverrideSet::is_layer_visible`], judged on each step's **effective**
/// layer (see [`crate::picking::ref_visibility`]). It is reused here — not
/// duplicated as a second predicate — so a screen/ray pick targets the same set
/// the rendered base contains. A ref with an unresolved step is refused (never
/// silently included): an entity that cannot be resolved is not visible.
///
/// This convenience wrapper resolves the drawing's layer-`0` id itself; a loop
/// over many refs should call [`ref_visibility`] with one
/// [`DrawingDatabase::root_layer_scope`].
pub fn ref_is_visible(
    database: &DrawingDatabase,
    overrides: &LayerOverrideSet,
    hidden: &crate::SelectionSet,
    reference: &SelectionRef,
) -> bool {
    ref_visibility(
        database,
        overrides,
        hidden,
        database.root_layer_scope(),
        reference,
    ) == Some(true)
}
/// The shared visibility walk over one selection ref's chain.
///
/// `root` must be [`DrawingDatabase::root_layer_scope`], resolved **once** by
/// the caller so a per-item loop never rescans the layer table.
///
/// Each step is judged on its **effective** layer: its own layer, except that a
/// block member which is itself on layer `0` follows the containing `INSERT`'s
/// layer, chained through nested blocks (`cad_db::LayerScope`). This is the same
/// resolution the display expansion uses for `ByLayer` styles, so a hidden
/// layer cannot hide an entity in one place and colour it in another.
///
/// `Some(false)` means "a step is on a hidden layer **or** the ref is in the
/// session hidden set"; `None` means a step's entity does not exist, which the
/// caller reports rather than treating as either answer. HIDEOBJECTS /
/// ISOLATEOBJECTS therefore suppress picking through the same walk that decides
/// layer visibility, never through a second predicate.
pub fn ref_visibility(
    database: &DrawingDatabase,
    overrides: &LayerOverrideSet,
    hidden: &crate::SelectionSet,
    root: LayerScope,
    reference: &SelectionRef,
) -> Option<bool> {
    if crate::select_filter::ref_hidden(hidden, reference) {
        return Some(false);
    }
    let mut visible = true;
    walk_ref_chain(database, root, reference, |layer| {
        visible &= overrides.is_layer_visible(database, layer);
    })?;
    Some(visible)
}
/// The effective layer of the ref's **target** entity, or `None` when a step of
/// the instance path does not resolve.
///
/// Used by the layer-view commands (`LAYISO`/`LAYOFF`) so the layer a selection
/// belongs to is the same layer that decides its visibility and owns its
/// `ByLayer` styles: a block member on layer `0` belongs to its `INSERT`'s
/// layer, never to layer `0`.
pub fn ref_effective_layer(
    database: &DrawingDatabase,
    root: LayerScope,
    reference: &SelectionRef,
) -> Option<LayerId> {
    let mut layer = None;
    walk_ref_chain(database, root, reference, |effective| {
        layer = Some(effective);
    })?;
    layer
}
/// Walk one ref's `INSERT` chain, handing each step's **effective** layer to
/// `visit`.
///
/// The single walk behind [`ref_visibility`] and [`ref_effective_layer`], so the
/// two cannot answer differently. The scope descends with
/// [`LayerScope::child_scope`] using **this** step's effective layer, which is
/// what makes the layer-`0` rule chain one level per `INSERT` instead of
/// repeatedly against the root.
///
/// `None` when a step's entity is missing; nothing is invented for it.
pub(crate) fn walk_ref_chain(
    database: &DrawingDatabase,
    root: LayerScope,
    reference: &SelectionRef,
    mut visit: impl FnMut(LayerId),
) -> Option<()> {
    let mut scope = root;
    for id in reference
        .instance
        .0
        .iter()
        .chain(std::iter::once(&reference.entity))
    {
        let effective = scope.effective_layer(database.entity(*id)?.layer);
        visit(effective);
        scope = scope.child_scope(effective);
    }
    Some(())
}
/// Collect the model-space pick items of a drawing.
///
/// `INSERT`s are expanded through their block definitions: the composed
/// transform is accumulated and the insert chain is recorded as the
/// [`InstancePath`] of every child, so two placements of one block yield two
/// distinct refs. Expansion is bounded by [`MAX_INSTANCE_DEPTH`] and cuts
/// cycles, exactly like [`DrawingDatabase::bounds`]; a truncated or cyclic
/// branch is skipped rather than producing a wrong hit.
///
/// This is the vendor-agnostic entry: an `Opaque` entity produces an `Opaque`
/// item and stays unpickable. Hosts that hold a settled vendor snapshot use
/// [`drawing_pick_items_with_vendor`] (see [`vendor`]).
pub fn drawing_pick_items(database: &DrawingDatabase, document: DocumentId) -> Vec<PickItem> {
    drawing_pick_items_with_vendor(database, document, None)
}
/// Resolve one selection ref to its accumulated world transform, walking
/// **only** the ref's own `INSERT` chain instead of scanning the drawing.
///
/// This is the O(|instance path|) counterpart of [`drawing_pick_items`]: the
/// root of the instance path must be a model-space `INSERT`, every further step
/// must be an `INSERT` member of the previous step's block (visibility-filtered
/// exactly like [`DrawingDatabase::block_entities`]), and the target must be a
/// non-`INSERT` entity the full scan would have pushed as an item.
///
/// Returns `None` for every ref the full scan would **not** have produced — a
/// foreign document, a deleted entity, a broken/cyclic/over-deep path, a
/// truncated branch, or an `INSERT` root that only exists as an expansion — so
/// a caller can report the same "unresolved" outcome and never fabricate one.
pub fn resolve_pick_transform(
    database: &DrawingDatabase,
    document: DocumentId,
    reference: &SelectionRef,
) -> Option<Transform3> {
    if reference.document != document {
        return None;
    }
    let target = database.entity(reference.entity)?;
    let mut transform = Transform3::identity();
    let mut scope: Option<BlockId> = None;
    let mut stack: Vec<BlockId> = Vec::new();
    for (depth, insert_id) in reference.instance.0.iter().enumerate() {
        if depth >= MAX_INSTANCE_DEPTH {
            return None;
        }
        let insert = database.entity(*insert_id)?;
        match scope {
            None => {
                // The scan only starts from model space.
                if !matches!(insert.space, SpaceId::Model) {
                    return None;
                }
            }
            Some(block) => {
                // A nested step must be a visible member of the previous block.
                if !database
                    .block_entities(block)
                    .iter()
                    .any(|e| e.id == *insert_id)
                {
                    return None;
                }
            }
        }
        let SemanticGeometry::Insert {
            block,
            transform: local,
            ..
        } = &insert.geometry
        else {
            return None;
        };
        if stack.contains(block) {
            return None;
        }
        stack.push(*block);
        transform = transform.matrix_mul(local);
        scope = Some(*block);
    }
    match scope {
        None => {
            if !matches!(target.space, SpaceId::Model) {
                return None;
            }
        }
        Some(block) => {
            if !database
                .block_entities(block)
                .iter()
                .any(|e| e.id == reference.entity)
            {
                return None;
            }
        }
    }
    // An `INSERT` is always expanded, never pushed as an item.
    if matches!(target.geometry, SemanticGeometry::Insert { .. }) {
        return None;
    }
    Some(transform)
}
/// The persisted pick acceleration for one drawing identity.
///
/// It bundles the `INSERT`-expanded item list, a conservative-bounds
/// [`ChunkGridIndex`] (ADR-0012 §7), and the list of items whose bounds are
/// unknown. It is keyed by the drawing's own [`SceneIdentity`] (which embeds
/// the `Revision`), so it shares the single invalidation truth the rest of the
/// app uses (ADR-0012 §5) instead of inventing a second one.
///
/// Items are stored as [`SelectionRef`]s only; their geometry and accumulated
/// transform are resolved from the database for the (few) candidates a query
/// returns, so a large `INSERT` expansion is never deep-copied into the cache.
pub struct PickIndex {
    pub(crate) scene: SceneIdentity,
    pub(crate) document: DocumentId,
    /// Pass token of the vendor snapshot this index was built against (`None`
    /// when it was built without a store). A vendor pass changes without a
    /// database revision, so this is part of the cache key (ADR-0028 D2);
    /// otherwise a pick after the plugin settles would reuse the old broad
    /// phase and miss (or keep) an entity the new snapshot moved.
    pub(crate) vendor_revision: Option<u64>,
    /// Every expanded item's identity, in expansion order (`ordinal -> ref`).
    pub(crate) items: Vec<SelectionRef>,
    /// Bounded items: their ordinal and conservative world AABB.
    pub(crate) broad: ChunkGridIndex,
    /// Ordinals whose conservative bounds are unknown (opaque payloads, a
    /// compound with an unbounded child): always candidates, so their
    /// `skipped` entry is never lost.
    pub(crate) unbounded: Vec<u32>,
}
