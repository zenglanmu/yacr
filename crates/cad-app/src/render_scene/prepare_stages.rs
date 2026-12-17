//! The staged-base and publish phases of [`CadSceneController`].
//!
//! Split out of `render_scene/mod.rs` so the controller root stays a short
//! wrapper. [`CadSceneController::prepare_inner`] calls [`Self::stage_base`]
//! first (it never publishes any version) and then [`Self::publish_prepared`]
//! with the staged values, preserving the one "stage everything, then publish"
//! order of the original implementation.

use super::entity_index::EntityBatchIndex;
use super::prepared::SceneVersion;
use super::*;

/// Everything the base phase staged, before any visible version advances.
pub(super) struct PreparedBase {
    pub(super) version: Option<SceneVersion>,
    pub(super) stamp: TaskStamp,
    pub(super) base_changed: bool,
    pub(super) retire_taken: bool,
    pub(super) update_taken: bool,
    pub(super) base: ResidentScene,
    pub(super) next_entity_batches: EntityBatchIndex,
    pub(super) overwrites: Vec<(usize, Arc<RenderBatch>)>,
    pub(super) next_append: Option<BaseAppend>,
    pub(super) next_retired: BTreeSet<EntityId>,
    pub(super) staged_points: Option<(Vec<Point3>, PointDisplayStyle)>,
    pub(super) injected: Option<OverlayInputs>,
    pub(super) next_base: u64,
    pub(super) visual_version: (u64, u64),
    pub(super) flags_version: u64,
    pub(super) visual_changed: bool,
    pub(super) flags_changed: bool,
    pub(super) base_model_max_order: Option<i64>,
}

impl CadSceneController {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn stage_base(
        &mut self,
        doc: Option<&DrawingDatabase>,
        document: DocumentId,
        fonts: Option<Arc<FontEngine>>,
        layers: &LayerOverrideSet,
        space: SpaceSelection,
        overlays: &OverlayInputs,
    ) -> CadResult<Option<PreparedBase>> {
        if std::mem::take(&mut self.force_full_base) {
            // A forced rebuild must not reuse the released resident scene or any
            // incremental receipt bound to it. Clearing the base makes
            // `version_changed` true and takes the one `full_base` arm below.
            self.edit = None;
            self.base = None;
            self.base_append = None;
            self.entity_batches = EntityBatchIndex::default();
            self.retired.clear();
            self.model_max_order = None;
        }
        let version = doc.map(|db| SceneVersion {
            identity: self
                .shared_document
                .as_ref()
                .filter(|(cached, _)| std::ptr::eq(cached.as_ref(), db))
                .map(|(_, identity)| *identity)
                .unwrap_or_else(|| db.scene_identity()),
            document,
            fonts: self.fonts_revision,
            font_identity: fonts
                .as_ref()
                .map_or(0, |fonts| Arc::as_ptr(fonts) as usize),
            layers: layers.fingerprint(),
            space,
            document_epoch: self.document_epoch,
            images: self
                .images
                .as_ref()
                .map_or(0, |cache| Arc::as_ptr(cache) as usize),
            point_clouds: self
                .point_clouds
                .as_ref()
                .map_or(0, |cache| Arc::as_ptr(cache) as usize),
            vendor: self.vendor.as_ref().map(|store| store.revision()),
            vendor_identity: self
                .vendor
                .as_ref()
                .map_or(0, |store| Arc::as_ptr(store) as usize),
            display: self.display,
        });
        if let Some(db) = doc {
            crate::validate_space(db, space)?;
        }
        let version_changed = self.base.is_none() || self.version != version;
        // A delete-only commit keeps the resident base: the deleted ids are
        // accumulated as retired and hidden through the flags path. All the
        // preconditions (document/space/fonts/layers/images/vendor unchanged,
        // every deleted class hideable by a whole-entity flag) must hold, and the
        // accumulation must not have crossed the compaction threshold, otherwise
        // this is today's full rebuild and the retired set is cleared.
        let retire_candidate = self.edit.as_ref().and_then(|edit| {
            let CommitDelta::Retire(ids) = &edit.delta else {
                return None;
            };
            if self.base.is_none() || !std::ptr::eq(doc?, edit.after.as_ref()) {
                return None;
            }
            let old = self.version.as_ref()?;
            let new = version.as_ref()?;
            (retire_keeps_base(old, new)
                && ids.iter().all(|id| {
                    edit.before
                        .entity(*id)
                        .is_none_or(|entity| retire_is_hideable(&entity.geometry))
                }))
            .then(|| ids.clone())
        });
        let mut next_retired = match retire_candidate.as_ref() {
            Some(ids) => {
                let mut merged = self.retired.clone();
                merged.extend(ids.iter().copied());
                merged
            }
            None => self.retired.clone(),
        };
        let retire_taken =
            retire_candidate.is_some() && next_retired.len() <= self.retired_compaction_limit();
        if !retire_taken {
            next_retired = self.retired.clone();
        }
        let mut stamp = TaskStamp::new(document, self.revision + 1);
        stamp.configuration_version = self.fonts_revision;
        if let Some(db) = doc {
            stamp.object_revision = db.revision();
        }
        // P4: a single-entity display update keeps the resident base and
        // replaces that entity's own batches in place. The staging is
        // provisional: the rebuilt delta must have exactly the entity's resident
        // batch count (a geometry or linetype change can alter it), so a
        // mismatch declines to the full rebuild below instead of publishing a
        // partial range.
        let update_candidate = update::update_candidate(
            self.edit.as_ref(),
            doc,
            space,
            self.base.as_ref(),
            &self.entity_batches,
            &self.retired,
            self.version.as_ref(),
            version.as_ref(),
        );
        let update_rebuild = update_candidate.and_then(|(id, range)| {
            #[cfg(test)]
            if std::mem::take(&mut self.fail_next_update_fit) {
                return None;
            }
            let doc = doc.expect("an update candidate has a shared snapshot");
            update::stage_update(
                doc,
                id,
                &range,
                stamp.clone(),
                fonts.clone(),
                self.images.clone(),
                self.point_clouds.clone(),
                layers,
                self.vendor.as_deref(),
                self.display,
            )
            .map(|batches| (id, range, batches))
        });
        let update_taken = update_rebuild.is_some();
        let base_changed = version_changed && !retire_taken && !update_taken;
        let appended_entity = self.edit.as_ref().and_then(|edit| {
            let inserted = match &edit.delta {
                CommitDelta::Append(inserted) => *inserted,
                _ => return None,
            };
            // Undo trap: re-inserting a retired id must never append. The old
            // resident batches for that id are still in the base (hidden), so the
            // new ones would either double-draw once un-hidden or stay invisible;
            // the only correct answer is the full rebuild that compacts them.
            if self.retired.contains(&inserted) {
                return None;
            }
            if !std::ptr::eq(doc?, edit.after.as_ref()) {
                return None;
            }
            let old = self.version.as_ref()?;
            let new = version.as_ref()?;
            let entity = edit.after.entity(inserted)?;
            (base_changed
                && space == SpaceSelection::Model
                && self.base.is_some()
                && old.document == new.document
                && old.space == new.space
                && old.fonts == new.fonts
                && old.font_identity == new.font_identity
                && old.layers == new.layers
                && old.images == new.images
                && old.vendor == new.vendor
                && old.vendor_identity == new.vendor_identity
                && old.display == new.display
                && self
                    .model_max_order
                    .is_none_or(|order| entity.draw_order > order))
            .then(|| entity.clone())
        });
        // Stage every CPU result before publishing any version. A visual-overlay
        // edit keeps the base `Arc` (and its GPU revisions) unchanged.
        let next_append = if appended_entity.is_some() {
            self.base.as_ref().map(|base| BaseAppend {
                predecessor: base.clone(),
                keep_batches: base.batch_len(),
            })
        } else if base_changed || retire_taken {
            None
        } else {
            self.base_append.clone()
        };
        // An append is provisional until the freshly built per-entity delta is
        // known to be appendable; a declined append rebuilds the whole base and
        // publishes no append proof.
        let mut append_declined = false;
        let mut rebuilt = false;
        let (base, next_entity_batches, overwrites) =
            if let Some((_id, range, batches)) = update_rebuild {
                // O(changed): swap one per-batch `Arc` per resident slot of the moved
                // entity. The range was validated against the resident base, so a
                // refused replacement is an invariant violation, never a silent
                // partial update.
                let mut resident = self.base.as_ref().expect("update base").clone();
                let mut overwrites = Vec::with_capacity(batches.len());
                for (offset, batch) in batches.into_iter().enumerate() {
                    let index = range.start + offset;
                    assert!(
                        resident.replace_batch(index, batch.clone()),
                        "the staged update range was validated against the resident base"
                    );
                    overwrites.push((index, batch));
                }
                // The per-entity index is unchanged: the range and its length are.
                (resident, self.entity_batches.clone(), overwrites)
            } else if let Some(entity) = appended_entity.as_ref() {
                let delta = assembly::build_model_entity_scene(
                    doc.expect("append drawing"),
                    entity,
                    stamp.clone(),
                    fonts.clone(),
                    self.images.clone(),
                    layers,
                    self.vendor.as_deref(),
                    self.display,
                    self.point_clouds.clone(),
                )?;
                if appendable_delta(&delta) {
                    // O(changed): keep the predecessor's prefix `Arc` and push the
                    // freshly built per-entity delta as one appended segment. The
                    // predecessor is retained (never re-built), so a large resident
                    // scene is not copied.
                    let mut resident = self.base.as_ref().expect("append predecessor").clone();
                    let inserted_start = resident.batch_len();
                    resident.push_appended(Arc::new(delta));
                    // The inserted entity's batches are one contiguous suffix (the
                    // appended segment); an empty delta (hidden entity) records
                    // nothing and the append is declined downstream anyway.
                    let mut index = self.entity_batches.clone();
                    index.record(entity.id, inserted_start..resident.batch_len());
                    (resident, index, Vec::new())
                } else {
                    append_declined = true;
                    rebuilt = true;
                    let (delta, index) = self.full_base(doc, &stamp, &fonts, layers, space)?;
                    (ResidentScene::from_owned(delta), index, Vec::new())
                }
            } else if base_changed {
                // This also covers the undo trap (a re-inserted retired id declines
                // the append) and a retire that crossed the compaction threshold.
                rebuilt = true;
                let (delta, index) = self.full_base(doc, &stamp, &fonts, layers, space)?;
                (ResidentScene::from_owned(delta), index, Vec::new())
            } else {
                // Nothing structural changed, a delete-only commit kept the base, or
                // an in-place display update replaced one entity's batches: the
                // resident scene and its per-entity index are otherwise untouched.
                (
                    self.base.as_ref().expect("base prepared").clone(),
                    self.entity_batches.clone(),
                    Vec::new(),
                )
            };
        if rebuilt {
            // A full rebuild is the accepted epoch reset: it retires every pick
            // key and allocates fresh ones, so no retired id can still name a
            // resident batch.
            next_retired.clear();
        }
        // The index is model-space only: paper-space batches are not owned by a
        // single entity, so the previous (model) entries must not survive a
        // switch to a layout.
        let mut next_entity_batches = next_entity_batches;
        if space != SpaceSelection::Model {
            next_entity_batches.clear();
        }
        let next_append = if append_declined { None } else { next_append };
        // A declined append is a full rebuild, so it must rescan the markers
        // exactly like one; only an append that was actually taken may reuse the
        // previous marker set (the inserted entity is never a POINT).
        let append_taken = appended_entity.is_some() && !append_declined;
        let base_model_max_order = match appended_entity.as_ref() {
            Some(entity) => Some(entity.draw_order),
            None => doc.and_then(|db| {
                db.entities()
                    .filter(|entity| entity.space == cad_domain::SpaceId::Model)
                    .map(|entity| entity.draw_order)
                    .max()
            }),
        };
        // The visible POINT markers are drawing content: they can only change
        // when the base changes, so derive them once per base revision and reuse
        // the cache for every camera-only overlay rebuild (a full model-space
        // scan per navigation step would be wasted work). The derived positions
        // are injected into the effective inputs so they participate in the
        // overlay fingerprint below.
        let staged_points = if base_changed && !append_taken {
            let positions = match doc {
                Some(db) => visible_point_marker_positions(db, layers, space),
                None => Vec::new(),
            };
            let style = match doc {
                Some(db) => PointDisplayStyle {
                    mode: db.point_display_mode(),
                    size: db.point_display_size(),
                },
                None => PointDisplayStyle::default(),
            };
            // The test hook lives **inside** the staging arm so it fires exactly
            // when the drawing-wide scan actually ran (a taken append skips it).
            #[cfg(test)]
            if std::mem::take(&mut self.fail_after_point_staging) {
                return Err(cad_domain::CadError::Invariant(
                    "test: failure after POINT staging".into(),
                ));
            }
            Some((positions, style))
        } else {
            None
        };
        let (point_markers, point_display_style) = staged_points
            .as_ref()
            .map(|(positions, style)| (positions, *style))
            .unwrap_or((&self.point_markers, self.point_display_style));
        let injected = (overlays.point_markers != *point_markers
            || overlays.point_display_style != point_display_style)
            .then(|| OverlayInputs {
                point_markers: point_markers.clone(),
                point_display_style,
                ..overlays.clone()
            });
        let overlays = injected.as_ref().unwrap_or(overlays);
        let next_base = self.base_revision + u64::from(base_changed);
        let visual_version = (next_base, overlay_fingerprint(overlays));
        let flags_version = flags_fingerprint(overlays, &next_retired);
        let visual_changed = base_changed || self.visual_version != Some(visual_version);
        let flags_changed = base_changed || self.flags_version != Some(flags_version);
        // An in-place display update may change geometry/style without changing the
        // base revision, the overlay fingerprint or the flags: it must still publish
        // so the engine applies the in-place overwrites.
        if !base_changed && !visual_changed && !flags_changed && !update_taken {
            return Ok(None);
        }
        Ok(Some(PreparedBase {
            version,
            stamp,
            base_changed,
            retire_taken,
            update_taken,
            base,
            next_entity_batches,
            overwrites,
            next_append,
            next_retired,
            staged_points,
            injected,
            next_base,
            visual_version,
            flags_version,
            visual_changed,
            flags_changed,
            base_model_max_order,
        }))
    }
}
