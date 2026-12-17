//! CPU scene preparation. No UI handles, GPU resources or render callbacks.
//!
//! The crate-private controller lives here; the unit tests are split into the
//! sibling `tests` module so this file stays navigable.
use crate::layers::LayerOverrideSet;
use crate::vendor::VendorRepresentationStore;
use cad_db::DrawingDatabase;
use cad_domain::{CadResult, DocumentId, EntityId, Point3, SceneIdentity, SelectionRef, TaskStamp};
use cad_representation::{FontEngine, SpaceSelection};
use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;
mod assembly;
pub use assembly::*;
mod edit;
pub(crate) use edit::CommitDelta;
pub use edit::{BaseAppend, DrawingEditReceipt};
#[cfg(test)]
mod edit_tests;
mod entity_index;
#[cfg(test)]
mod guide_tests;
mod overlay;
#[path = "prepare_publish.rs"]
mod prepare_publish;
#[path = "prepare_stages.rs"]
mod prepare_stages;
mod prepared;
mod release;
#[cfg(test)]
mod section_tests;
pub use prepared::PreparedScene;
use prepared::{appendable_delta, SceneVersion};
mod resident;
mod retire;
#[cfg(test)]
mod retire_tests;
mod settings;
use retire::{
    flags_fingerprint, merge_retired_flags, retire_is_hideable, retire_keeps_base,
    RETIRED_COMPACTION_THRESHOLD,
};
pub use settings::DisplaySettings;
#[cfg(test)]
mod attribute_edit_tests;
#[cfg(test)]
mod display_mode_tests;
#[cfg(test)]
mod tframes_tests;
mod update;
#[cfg(test)]
mod update_tests;
#[cfg(test)]
mod vendor_tests;
#[cfg(test)]
mod wipeout_tests;
use entity_index::EntityBatchIndex;
pub use overlay::*;
pub use resident::ResidentScene;

/// Decoded raster-image cache fed to the base scene build, re-exported so the UI
/// bridge can name the type carried by [`PreparedScene::images`].
pub use cad_resources::pointcloud::DecodedPointCloudCache;
pub use cad_resources::DecodedImageCache;
/// The batch type carried by [`PreparedScene::overwrites`], re-exported so the
/// engine can name an in-place overwrite without a direct `cad-scene` dependency.
pub use cad_scene::RenderBatch;
/// The delta type a [`ResidentScene`] is built from and the type carried by
/// [`PreparedScene::highlight`], re-exported so a consumer that must retain the
/// overlay `Arc` by identity (for example the engine's flags-only fast path) can
/// name it without a direct `cad-scene` dependency.
pub use cad_scene::SceneDelta;

#[derive(Clone, Default)]
pub struct CadSceneController {
    version: Option<SceneVersion>,
    /// `(base_revision, sub-element overlay fingerprint)`.
    visual_version: Option<(u64, u64)>,
    /// Fingerprint of the entity-flag inputs (entity-level selection/hover/hidden).
    flags_version: Option<u64>,
    /// Monotonic revision of the staged entity-flag set. Bumped only when the
    /// flags themselves are re-resolved; the engine overwrites the published
    /// value with its global publication revision.
    flags_revision: u64,
    pub fonts_revision: u64,
    revision: u64,
    base_revision: u64,
    /// The resident CPU base. A full build replaces it wholesale; an accepted
    /// append pushes one segment onto the retained predecessor (`ResidentScene`
    /// keeps the prefix `Arc` shared, so the append never copies the scene).
    base: Option<ResidentScene>,
    /// Exact shared snapshot which produced the successfully published base.
    /// Incoming/adopted documents are not evidence of successful preparation.
    published_drawing: Option<Arc<DrawingDatabase>>,
    // Retain resource identities, not just addresses: allocator reuse must not
    // make a replacement engine/snapshot look like the preceding resource.
    base_fonts: Option<Arc<FontEngine>>,
    base_vendor: Option<Arc<VendorRepresentationStore>>,
    base_append: Option<BaseAppend>,
    edit: Option<DrawingEditReceipt>,
    /// Resident batch ownership: for every visible model-space entity that
    /// emitted at least one render batch, the range of the resident base stream
    /// its own compacted delta occupies. Bookkeeping only (module `entity_index`).
    ///
    /// Invariants: replaced wholesale by a full base build, extended by an
    /// accepted append, empty off model space, and never left stale (an entity
    /// that produces no batches has no entry).
    entity_batches: EntityBatchIndex,
    /// Ids whose resident batches were deleted but are still physically present
    /// in the base, suppressed by `FLAG_HIDDEN` until a full rebuild compacts
    /// them. Reset by every full base build.
    retired: BTreeSet<EntityId>,
    model_max_order: Option<i64>,
    /// Consume the next preparation as a forced full base build, bypassing the
    /// append/update/retire shortcuts.
    ///
    /// Set only by the engine's released-payload rebuild funnel: after the CPU
    /// geometry is released, a device loss or a refused overwrite must rebuild
    /// from the live inputs, never reuse the GpuOnly resident scene.
    force_full_base: bool,
    #[cfg(test)]
    fail_after_point_staging: bool,
    /// Test-only: treat the next in-place display update as not fitting, so the
    /// controller's full-rebuild fallback is exercised without a renderer.
    #[cfg(test)]
    fail_next_update_fit: bool,
    /// Test override for [`RETIRED_COMPACTION_THRESHOLD`]; `None` uses the
    /// documented default.
    #[cfg(test)]
    retired_compaction_threshold: Option<usize>,
    visual_overlay: Option<Arc<SceneDelta>>,
    visual_diagnostics: Option<Vec<cad_domain::Diagnostic>>,
    visual_completeness: Option<cad_domain::Completeness>,
    entity_flags: Option<Vec<(SelectionRef, u32)>>,
    flags_diagnostics: Option<Vec<cad_domain::Diagnostic>>,
    flags_completeness: Option<cad_domain::Completeness>,
    shared_document: Option<(Arc<DrawingDatabase>, SceneIdentity)>,
    document_epoch: u64,
    /// Decoded raster-image cache fed to the base build, stored so a later
    /// [`PreparedScene`] carries it to the renderer. `None` = no image context.
    images: Option<Arc<DecodedImageCache>>,
    /// Decoded point clouds referenced by the drawing, keyed by resource key.
    /// Recomputed only when the referenced key set changes, so ordinary edits
    /// reuse the decoded point buffers and the same `Arc` pointer keeps
    /// [`SceneVersion`] stable.
    point_clouds: Option<Arc<DecodedPointCloudCache>>,
    point_cloud_keys: BTreeSet<String>,
    /// Derived vendor display snapshot (display-only; never `cad-db` state).
    vendor: Option<Arc<VendorRepresentationStore>>,
    /// Session display tokens (`WIPEOUTFRAME`/`FILL`/`QTEXT`/`VIEWRES`) that
    /// change the derived primitives; a flip forces a base rebuild.
    display: DisplaySettings,
    /// Visible POINT positions derived from the displayed drawing
    /// (ADR 0015 decision E). Cached because they can only change when the base
    /// changes; a camera-only overlay rebuild reuses them instead of rescanning
    /// the model space on every navigation step.
    point_markers: Vec<Point3>,
    /// The displayed drawing's POINT display style (`$PDMODE` / `$PDSIZE`),
    /// cached beside [`Self::point_markers`] for the same reason: it belongs to
    /// the drawing, so it can only change when the base changes.
    point_display_style: PointDisplayStyle,
    pub ready: Option<PreparedScene>,
    pub diagnostic: Option<String>,
}

impl CadSceneController {
    pub fn prepare_shared(
        &mut self,
        doc: Option<Arc<DrawingDatabase>>,
        document: DocumentId,
        fonts: Option<Arc<FontEngine>>,
        layers: &LayerOverrideSet,
        space: SpaceSelection,
    ) -> CadResult<()> {
        self.prepare_shared_with_overlays(
            doc,
            document,
            fonts,
            layers,
            space,
            &OverlayInputs::default(),
        )
    }

    /// Like [`Self::prepare_shared`] but also rebuilds the transient selection
    /// highlight / tool-preview overlay.
    ///
    /// The base drawing `Arc` is reused unless its own inputs changed, so a
    /// selection or preview-cursor change only rebuilds the highlight batches.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare_shared_with_overlays(
        &mut self,
        doc: Option<Arc<DrawingDatabase>>,
        document: DocumentId,
        fonts: Option<Arc<FontEngine>>,
        layers: &LayerOverrideSet,
        space: SpaceSelection,
        overlays: &OverlayInputs,
    ) -> CadResult<()> {
        self.prepare_shared_with_overlays_and_images(
            doc, document, fonts, layers, space, overlays, None,
        )
    }

    /// [`Self::prepare_shared_with_overlays`] plus the decoded raster-image
    /// cache fed to the base scene build.
    ///
    /// The cache is stored on the controller so the published [`PreparedScene`]
    /// carries it for the GPU image upload. `None` is exactly the previous
    /// behaviour (outline-only image frames), so existing callers are
    /// unaffected. A new cache pointer is part of the base version, so
    /// installing one after the base was built rebuilds the image batches.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare_shared_with_overlays_and_images(
        &mut self,
        doc: Option<Arc<DrawingDatabase>>,
        document: DocumentId,
        fonts: Option<Arc<FontEngine>>,
        layers: &LayerOverrideSet,
        space: SpaceSelection,
        overlays: &OverlayInputs,
        images: Option<Arc<DecodedImageCache>>,
    ) -> CadResult<()> {
        self.prepare_shared_with_overlays_and_images_and_edit(
            doc, document, fonts, layers, space, overlays, images, None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn prepare_shared_with_overlays_and_images_and_edit(
        &mut self,
        doc: Option<Arc<DrawingDatabase>>,
        document: DocumentId,
        fonts: Option<Arc<FontEngine>>,
        layers: &LayerOverrideSet,
        space: SpaceSelection,
        overlays: &OverlayInputs,
        images: Option<Arc<DecodedImageCache>>,
        edit: Option<&DrawingEditReceipt>,
    ) -> CadResult<()> {
        self.edit = edit
            .filter(|edit| {
                self.published_drawing
                    .as_ref()
                    .is_some_and(|old| Arc::ptr_eq(old, &edit.before))
                    && doc
                        .as_ref()
                        .is_some_and(|new| Arc::ptr_eq(new, &edit.after))
            })
            .cloned();
        let same = match (&self.shared_document, &doc) {
            (Some((old, _)), Some(new)) => Arc::ptr_eq(old, new),
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.document_epoch += 1;
            self.shared_document = doc.as_ref().map(|db| (db.clone(), db.scene_identity()));
        }
        self.images = images;
        self.prepare_with_overlays_doc(doc.as_deref(), document, fonts, layers, space, overlays)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        &mut self,
        doc: Option<&DrawingDatabase>,
        document: DocumentId,
        fonts: Option<Arc<FontEngine>>,
        layers: &LayerOverrideSet,
        space: SpaceSelection,
    ) -> CadResult<()> {
        self.prepare_with_overlays(
            doc,
            document,
            fonts,
            layers,
            space,
            &OverlayInputs::default(),
        )
    }

    /// [`Self::prepare`] plus transient highlight / preview overlay inputs.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare_with_overlays(
        &mut self,
        doc: Option<&DrawingDatabase>,
        document: DocumentId,
        fonts: Option<Arc<FontEngine>>,
        layers: &LayerOverrideSet,
        space: SpaceSelection,
        overlays: &OverlayInputs,
    ) -> CadResult<()> {
        // A borrowed preparation cannot establish shared-snapshot provenance.
        self.published_drawing = None;
        self.edit = None;
        self.prepare_with_overlays_doc(doc, document, fonts, layers, space, overlays)
    }

    /// Rebuild the decoded point-cloud cache only when the referenced resource
    /// key set changes. A decoded cloud is keyed by its content-addressed
    /// resource name, so an unchanged key guarantees identical bytes.
    fn install_point_cloud_cache(&mut self, doc: Option<&DrawingDatabase>) {
        let keys: BTreeSet<String> = doc
            .map(|database| {
                database
                    .entities()
                    .filter_map(|entity| match &entity.geometry {
                        cad_domain::SemanticGeometry::PointCloud {
                            resource: Some(key),
                            ..
                        } => Some(key.clone()),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        if keys == self.point_cloud_keys && (keys.is_empty() || self.point_clouds.is_some()) {
            return;
        }
        self.point_cloud_keys = keys;
        self.point_clouds = doc
            .filter(|_| !self.point_cloud_keys.is_empty())
            .map(|database| Arc::new(crate::point_cloud::point_cloud_cache_for_database(database)));
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_with_overlays_doc(
        &mut self,
        doc: Option<&DrawingDatabase>,
        document: DocumentId,
        fonts: Option<Arc<FontEngine>>,
        layers: &LayerOverrideSet,
        space: SpaceSelection,
        overlays: &OverlayInputs,
    ) -> CadResult<()> {
        self.install_point_cloud_cache(doc);
        let result = self.prepare_inner(doc, document, fonts, layers, space, overlays);
        self.diagnostic = result.as_ref().err().map(ToString::to_string);
        result
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_inner(
        &mut self,
        doc: Option<&DrawingDatabase>,
        document: DocumentId,
        fonts: Option<Arc<FontEngine>>,
        layers: &LayerOverrideSet,
        space: SpaceSelection,
        overlays: &OverlayInputs,
    ) -> CadResult<()> {
        let Some(staged) =
            self.stage_base(doc, document, fonts.clone(), layers, space, overlays)?
        else {
            return Ok(());
        };
        self.publish_prepared(doc, document, fonts, overlays, staged)
    }

    /// Re-resolve the entity-level flags from `overlays` and publish them into
    /// the staged (and, when present, the already published) scene.
    ///
    /// This is the **single** flags resolver: the full preparation and the
    /// engine's synchronous flags-only path both go through it, so the renderer
    /// flag table can never be fed by a second, divergent truth. It reuses
    /// `flags_version` as the change fingerprint and `selection_entity_flags`
    /// as the resolver.
    ///
    /// Returns whether the flags changed. Only the flags are touched:
    /// `revision`, `base_revision`, the base `Arc` and the overlay `Arc` are
    /// left exactly as they were, so a flags-only refresh never invalidates the
    /// committed scene or its overlay suffix. `flags_revision` advances when the
    /// flags change (the engine then stamps the global publication revision).
    pub fn refresh_flags_only(
        &mut self,
        doc: Option<&DrawingDatabase>,
        document: DocumentId,
        overlays: &OverlayInputs,
    ) -> bool {
        let retired = self.retired.clone();
        self.refresh_flags(doc, document, overlays, &retired, false)
    }

    /// [`Self::refresh_flags_only`] with an explicit re-resolution override.
    ///
    /// `force` re-resolves even when the fingerprint is unchanged; the full
    /// preparation passes its `flags_changed` (which includes `base_changed`)
    /// because a new base can change what an unchanged ref resolves to.
    ///
    /// `retired` is the id set this resolution must suppress with `FLAG_HIDDEN`;
    /// the caller passes the **staged** set during a preparation and the
    /// controller's current set on the engine's sync path.
    fn refresh_flags(
        &mut self,
        doc: Option<&DrawingDatabase>,
        document: DocumentId,
        overlays: &OverlayInputs,
        retired: &BTreeSet<EntityId>,
        force: bool,
    ) -> bool {
        let flags_version = flags_fingerprint(overlays, retired);
        if !force && self.flags_version == Some(flags_version) && self.entity_flags.is_some() {
            return false;
        }
        let (mut flags, diagnostics, completeness) = match doc {
            Some(db) => {
                let scene = selection_entity_flags(db, overlays, document);
                (scene.flags, scene.diagnostics, scene.completeness)
            }
            None => (Vec::new(), Vec::new(), cad_domain::Completeness::Complete),
        };
        // A retired entity is no longer in the database, so it cannot go through
        // the resolver (which would report it as `highlight.unresolved`). Merge
        // its whole-entity hidden bit directly into the resolved set.
        merge_retired_flags(&mut flags, document, retired);
        self.flags_version = Some(flags_version);
        self.flags_revision = self
            .flags_revision
            .checked_add(1)
            .expect("flags revision exhausted");
        self.entity_flags = Some(flags.clone());
        self.flags_diagnostics = Some(diagnostics.clone());
        self.flags_completeness = Some(completeness.clone());
        if let Some(ready) = self.ready.as_mut() {
            // Refresh the published flags in place. `revision`/`base_revision`
            // and both geometry `Arc`s stay untouched: this is not a new scene.
            let mut highlight_diagnostics = self.visual_diagnostics.clone().unwrap_or_default();
            highlight_diagnostics.extend(diagnostics);
            ready.entity_flags = flags;
            ready.highlight_diagnostics = highlight_diagnostics;
            ready.highlight_completeness = self
                .visual_completeness
                .clone()
                .unwrap_or(cad_domain::Completeness::Complete)
                .combine(completeness);
            ready.flags_revision = self.flags_revision;
        }
        true
    }

    /// The range of the resident model-space base (`ready.base`) owned by `id`,
    /// if that entity contributed at least one render batch.
    ///
    /// An entity that produces no batches — hidden layer, non-drawable geometry,
    /// a POINT (whose glyph is a drawing-wide overlay, not a base batch) — has
    /// **no** entry, as does every entity of a paper-space base. Crate-internal
    /// bookkeeping for incremental update/delete; deliberately not published on
    /// the wire or in the scene status.
    // Consumed by the upcoming incremental update/delete phases; the index is
    // maintained (and tested) now, so this getter is intentionally unused by
    // production code until then.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn entity_batch_range(&self, id: EntityId) -> Option<Range<usize>> {
        self.entity_batches.get(id)
    }

    /// Number of entities tracked by [`Self::entity_batch_range`]. Diagnostics
    /// and tests only; not part of the published scene status.
    #[cfg(test)]
    pub(crate) fn entity_batch_index_len(&self) -> usize {
        self.entity_batches.len()
    }

    /// Number of retired ids still physically present in the resident base.
    /// Diagnostics and tests only; not part of the published scene status.
    #[cfg(test)]
    pub(crate) fn retired_count(&self) -> usize {
        self.retired.len()
    }

    /// Lower the retire-compaction threshold for a test.
    ///
    /// A production controller never calls this and keeps
    /// [`RETIRED_COMPACTION_THRESHOLD`].
    #[cfg(test)]
    pub(crate) fn set_retired_compaction_threshold(&mut self, threshold: usize) {
        self.retired_compaction_threshold = Some(threshold);
    }

    /// Force the next in-place display update to decline its footprint fit, so the
    /// full-rebuild fallback is exercised without a renderer. Test only.
    #[cfg(test)]
    pub(crate) fn set_fail_next_update_fit(&mut self, fail: bool) {
        self.fail_next_update_fit = fail;
    }

    fn retired_compaction_limit(&self) -> usize {
        #[cfg(test)]
        if let Some(threshold) = self.retired_compaction_threshold {
            return threshold;
        }
        RETIRED_COMPACTION_THRESHOLD
    }
}

#[cfg(test)]
mod reference_fallback_tests;
#[cfg(test)]
mod tests;
