#![allow(unused_imports, unused_macros)]
use super::*;

pub fn build_scene(database: &DrawingDatabase, stamp: TaskStamp) -> CadResult<SceneDelta> {
    build_scene_with_fonts(database, stamp, None)
}
/// Read-only counts describing how much the scene builder merged.
///
/// `fragments_in` is the display-fragment count the representation stage
/// produced (before merging); `batches_out` is the number of draw items the
/// scene emitted. Both come from the same build that produces the drawn
/// [`SceneDelta`], so the ratio is the real adjacency-merge yield, not an
/// estimate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SceneAssemblyStats {
    /// Display fragments the representation stage produced, before merging.
    pub fragments_in: usize,
    /// Draw items emitted: render batches plus image draw items (one GPU draw
    /// each).
    pub batches_out: usize,
    /// Adjacent emitted render batches that share every draw-relevant style
    /// attribute (alpha, colour, lineweight, linetype and their unresolved
    /// flags). Counted across the whole flat model-space stream, so it includes
    /// boundaries between entities that the per-entity merge cannot join; it is
    /// an upper bound on the extra adjacency a stronger (cross-representation)
    /// merge predicate could exploit.
    pub adjacent_same_style: usize,
    /// Adjacent style- and topology-class-equal render batches that differ only
    /// by paint order (`draw_order`). Zero until `draw_order` threading lands.
    pub adjacent_differing_by_draw_order: usize,
    /// Adjacent render batches that share style and paint order but are split by
    /// line-vs-mesh topology (one mesh-class, one line-class).
    pub adjacent_differing_by_topology: usize,
    /// Adjacent line batches that satisfy every gate the merge predicate applies
    /// (style, paint order, combined vertex cap, 8,192-unit local extent) yet
    /// stayed separate because they came from different representations — the
    /// realizable draw reduction a representation-spanning line merge would get.
    pub adjacent_mergeable_line_pairs: usize,
}
impl SceneAssemblyStats {
    /// Fragments per emitted draw item. `0.0` when nothing was emitted.
    pub fn merge_ratio(&self) -> f64 {
        if self.batches_out == 0 {
            0.0
        } else {
            self.fragments_in as f64 / self.batches_out as f64
        }
    }
}
/// Build scene batches, shaping text with `fonts` when supplied.
pub fn build_scene_with_fonts(
    database: &DrawingDatabase,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
) -> CadResult<SceneDelta> {
    build_scene_with_overrides(database, stamp, fonts, &LayerOverrideSet::new())
}
/// Temporary layer visibility changes batches without reparsing the database.
pub fn build_scene_with_overrides(
    database: &DrawingDatabase,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
    overrides: &LayerOverrideSet,
) -> CadResult<SceneDelta> {
    build_scene_with_space(database, stamp, fonts, overrides, SpaceSelection::Model)
}
/// Build model geometry or a layout's paper geometry and clipped viewports.
/// Inspect [`layout_descriptors`] for per-layout support diagnostics.
pub fn build_scene_with_space(
    database: &DrawingDatabase,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
    overrides: &LayerOverrideSet,
    space: SpaceSelection,
) -> CadResult<SceneDelta> {
    build_scene_with_space_and_images(database, stamp, fonts, None, overrides, space)
}
/// Like [`build_scene_with_space`] but also feeds decoded raster images.
///
/// When `images` is `Some`, an `Image` whose key is present in the cache becomes
/// a texture primitive (`DisplayPrimitive::Image`) instead of an outline-only
/// frame; a key absent from the cache still draws the frame plus the provider's
/// honest `image.*` diagnostic. Passing `None` is exactly the previous
/// behaviour, so existing callers are unaffected.
#[allow(clippy::too_many_arguments)]
pub fn build_scene_with_space_and_images(
    database: &DrawingDatabase,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
    images: Option<Arc<DecodedImageCache>>,
    overrides: &LayerOverrideSet,
    space: SpaceSelection,
) -> CadResult<SceneDelta> {
    build_scene_stats(database, stamp, fonts, images, overrides, space).map(|(delta, _stats)| delta)
}
/// Like [`build_scene_with_space_and_images`] but also merges vendor primitives.
#[allow(clippy::too_many_arguments)]
pub fn build_scene_with_space_and_images_and_vendor(
    database: &DrawingDatabase,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
    images: Option<Arc<DecodedImageCache>>,
    overrides: &LayerOverrideSet,
    space: SpaceSelection,
    vendor: Option<&VendorRepresentationStore>,
) -> CadResult<SceneDelta> {
    build_scene_with_space_and_images_and_vendor_indexed(
        database,
        stamp,
        fonts,
        images,
        overrides,
        space,
        vendor,
        DisplaySettings::default(),
        None,
    )
    .map(|(delta, _ranges)| delta)
}
/// [`build_scene_with_space_and_images_and_vendor`] plus the resident-batch
/// ownership of every visible **model-space** entity.
///
/// The returned map records, for each entity whose own compacted delta was
/// non-empty, the range of `delta.added` its batches occupy. The iteration,
/// compaction and extend order are exactly the ones the delta-only entry point
/// runs (it delegates here), so the [`SceneDelta`] is byte-for-byte unchanged.
/// Paper space contributes no ranges: its batches are not owned by one entity.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_scene_with_space_and_images_and_vendor_indexed(
    database: &DrawingDatabase,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
    images: Option<Arc<DecodedImageCache>>,
    overrides: &LayerOverrideSet,
    space: SpaceSelection,
    vendor: Option<&VendorRepresentationStore>,
    display: DisplaySettings,
    point_clouds: Option<Arc<DecodedPointCloudCache>>,
) -> CadResult<(SceneDelta, BTreeMap<EntityId, Range<usize>>)> {
    build_scene_stats_with_vendor_indexed(
        database,
        stamp,
        fonts,
        images,
        overrides,
        space,
        vendor,
        display,
        point_clouds,
    )
    .map(|(delta, _stats, ranges)| (delta, ranges))
}
/// Like [`build_scene_with_space_and_images`] but also returns read-only
/// [`SceneAssemblyStats`] (fragments in vs. draw items out). Purely additive
/// reporting: the returned [`SceneDelta`] is byte-for-byte the same as the
/// reporting-free call.
#[allow(clippy::too_many_arguments)]
pub fn build_scene_stats(
    database: &DrawingDatabase,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
    images: Option<Arc<DecodedImageCache>>,
    overrides: &LayerOverrideSet,
    space: SpaceSelection,
) -> CadResult<(SceneDelta, SceneAssemblyStats)> {
    build_scene_stats_with_vendor(database, stamp, fonts, images, overrides, space, None)
}
/// Like [`build_scene_stats`] but also merges the vendor derived representation.
///
/// The store is display-only: a fragment it contributes still carries the source
/// entity's id, so picking/selection keeps targeting the original `TCH_*` entity.
#[allow(clippy::too_many_arguments)]
pub fn build_scene_stats_with_vendor(
    database: &DrawingDatabase,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
    images: Option<Arc<DecodedImageCache>>,
    overrides: &LayerOverrideSet,
    space: SpaceSelection,
    vendor: Option<&VendorRepresentationStore>,
) -> CadResult<(SceneDelta, SceneAssemblyStats)> {
    build_scene_stats_with_vendor_indexed(
        database,
        stamp,
        fonts,
        images,
        overrides,
        space,
        vendor,
        DisplaySettings::default(),
        None,
    )
    .map(|(delta, stats, _ranges)| (delta, stats))
}
/// [`build_scene_stats_with_vendor`] plus per-entity ownership of the emitted
/// model-space batches (the index the controller maintains as
/// `entity_batches`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_scene_stats_with_vendor_indexed(
    database: &DrawingDatabase,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
    images: Option<Arc<DecodedImageCache>>,
    overrides: &LayerOverrideSet,
    space: SpaceSelection,
    vendor: Option<&VendorRepresentationStore>,
    display: DisplaySettings,
    point_clouds: Option<Arc<DecodedPointCloudCache>>,
) -> CadResult<(
    SceneDelta,
    SceneAssemblyStats,
    BTreeMap<EntityId, Range<usize>>,
)> {
    let registry = ProviderRegistry::with_default_provider();
    let mut context = display.apply(
        RepresentationContext::new(stamp.document, TolerancePolicy::default(), stamp.clone())
            .with_packed_line_segments(),
    );
    // The drawing's active annotation scale reaches the annotative TEXT/MTEXT
    // representation for MODEL space only. Paper space is deliberately left
    // unscaled: this build stores one global header scale (no per-layout paper
    // scale), and applying the model-space scale to paper geometry would be
    // wrong; ANNOALLVISIBLE/ANNOAUTOSCALE are not modelled either.
    if let Some(scale) = scene_annotation_scale_for_space(database, &space) {
        context = context.with_annotation_scale(scale);
    }
    if let Some(fonts) = &fonts {
        context = context.with_fonts(Arc::clone(fonts));
    }
    if let Some(images) = images {
        context = context.with_images(images);
    }
    if let Some(point_clouds) = point_clouds {
        context = context.with_point_clouds(point_clouds);
    }
    let mut cache = SceneCache::new(SceneBudget::default());
    let mut combined = SceneDelta {
        stamp: stamp.clone(),
        added: Vec::new(),
        images: Vec::new(),
        masks: Vec::new(),
    };
    let mut stats = SceneAssemblyStats::default();
    let mut entity_batches: BTreeMap<EntityId, Range<usize>> = BTreeMap::new();
    let plan_cut = display
        .plan_cut_micrometres
        .map(|micrometres| micrometres as f64 / 1_000_000.0);
    let plan_depth = display
        .plan_depth_micrometres
        .map(|micrometres| micrometres as f64 / 1_000_000.0);
    let plan_crop = display.plan_crop_micrometres.map(|crop| {
        [
            crop[0] as f64 / 1_000_000.0,
            crop[1] as f64 / 1_000_000.0,
            crop[2] as f64 / 1_000_000.0,
            crop[3] as f64 / 1_000_000.0,
        ]
    });
    // A view-local plan range takes precedence over the document section plane:
    // both clip the same way, and stacking a view range with the document plane
    // would need a second independent clip list.
    let mut clips: Vec<ClipPlane> = Vec::new();
    let mut crop_clips: Vec<ClipPlane> = Vec::new();
    if let Some(cut) = plan_cut {
        if let Some(clip) = plan_cut_clip(cut) {
            clips.push(clip);
        }
    }
    if let Some(depth) = plan_depth {
        if let Some(lower) = ClipPlane::new(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: depth,
            },
            Point3 {
                x: 0.0,
                y: 0.0,
                z: -1.0,
            },
        ) {
            clips.push(lower);
        }
    }
    if let Some([min_x, min_y, max_x, max_y]) = plan_crop {
        for (origin, normal) in [
            (
                Point3 {
                    x: min_x,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: -1.0,
                    y: 0.0,
                    z: 0.0,
                },
            ),
            (
                Point3 {
                    x: max_x,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
            ),
            (
                Point3 {
                    x: 0.0,
                    y: min_y,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: -1.0,
                    z: 0.0,
                },
            ),
            (
                Point3 {
                    x: 0.0,
                    y: max_y,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
            ),
        ] {
            if let Some(clip) = ClipPlane::new(origin, normal) {
                clips.push(clip);
                crop_clips.push(clip);
            }
        }
    }
    if plan_cut.is_none() && plan_depth.is_none() && plan_crop.is_none() {
        if let Some(section) = section_clip(database) {
            clips.push(section);
        }
    }
    let mut cut_segments: Vec<(Point3, Point3)> = Vec::new();
    let mut plan_symbols: Vec<RenderBatch> = Vec::new();
    match space {
        SpaceSelection::Model => {
            for entity in crate::layers::visible_model_entities(database, overrides) {
                let representation = model_entity_representation(
                    database,
                    entity,
                    &registry,
                    &context,
                    &stamp,
                    vendor,
                    fonts.as_deref(),
                )?;
                stats.fragments_in += representation.fragments.len();
                let mut delta = cache.build_compact(&representation, stamp.clone())?;
                // The cut contour is collected from the unclipped triangles: the
                // clip keeps only the below-plane halves, whose boundary is the
                // plane intersection we need.
                if let Some(cut) = plan_cut {
                    collect_cut_segments(&delta, cut, &mut cut_segments);
                    if let Some(symbol) = plan_symbol_batch(database, entity, cut, &stamp) {
                        plan_symbols.push(symbol);
                    }
                }
                for clip in &clips {
                    clip_delta(&mut delta, clip);
                }
                stats.batches_out += delta.added.len() + delta.images.len() + delta.masks.len();
                let start = combined.added.len();
                combined.added.extend(delta.added);
                combined.images.extend(delta.images);
                combined.masks.extend(delta.masks);
                // An entity that emits no render batches (a POINT, text without
                // a font engine, empty geometry) owns no resident range.
                if combined.added.len() > start {
                    entity_batches.insert(entity.id, start..combined.added.len());
                }
            }
        }
        SpaceSelection::Paper(layout) => {
            let visible = |entity: &cad_db::DbEntity| {
                !database.entity_hidden(entity.id) && overrides.is_entity_visible(database, entity)
            };
            let representation = cad_representation::build_paper_space_with_viewport_overrides(
                &registry,
                database,
                layout,
                &context,
                &visible,
                display.viewport_layer_overrides,
            )?;
            stats.fragments_in += representation.fragments.len();
            let delta = cache.build_compact(&representation, stamp.clone())?;
            stats.batches_out += delta.added.len() + delta.images.len() + delta.masks.len();
            combined.added.extend(delta.added);
            combined.images.extend(delta.images);
            combined.masks.extend(delta.masks);
        }
    }
    if !cut_segments.is_empty() {
        let mut derived = SceneDelta {
            stamp: stamp.clone(),
            added: Vec::new(),
            images: Vec::new(),
            masks: Vec::new(),
        };
        append_cut_batches(&mut derived, &cut_segments, &stamp);
        derived.added.extend(poche_batches(&cut_segments, &stamp));
        // The crop is a view boundary for the derived cut too; clipping after
        // building the loops keeps the outline/poche inside the same rectangle
        // as the model.
        for clip in &crop_clips {
            clip_delta(&mut derived, clip);
        }
        stats.batches_out += derived.added.len();
        combined.added.extend(derived.added);
    }
    if !plan_symbols.is_empty() {
        stats.batches_out += plan_symbols.len();
        combined.added.extend(plan_symbols);
    }
    tally_adjacent_merge_candidates(&combined.added, &mut stats);
    Ok((combined, stats, entity_batches))
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn model_entity_representation(
    database: &DrawingDatabase,
    entity: &cad_db::DbEntity,
    registry: &ProviderRegistry,
    context: &RepresentationContext,
    stamp: &TaskStamp,
    vendor: Option<&VendorRepresentationStore>,
    fonts: Option<&FontEngine>,
) -> CadResult<cad_representation::DisplayRepresentation> {
    let mut representation = registry.build_expanded(database, entity, context)?;
    append_vendor_fragments(
        &mut representation,
        database,
        registry,
        context,
        entity,
        stamp.document,
        vendor,
        fonts,
    );
    let block_vendor = BlockVendorContext {
        database,
        registry,
        context,
        document: stamp.document,
        vendor,
        fonts,
    };
    let placement = InstancePlacement {
        transform: cad_domain::Transform3::identity(),
        path: InstancePath::default(),
    };
    append_block_vendor_fragments(
        &mut representation,
        &block_vendor,
        &entity.geometry,
        entity.id,
        &placement,
        0,
        &mut Vec::new(),
    );
    Ok(representation)
}
/// Use precisely the full-build provider/style/compaction path for one entity.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_model_entity_scene(
    database: &DrawingDatabase,
    entity: &cad_db::DbEntity,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
    images: Option<Arc<DecodedImageCache>>,
    overrides: &LayerOverrideSet,
    vendor: Option<&VendorRepresentationStore>,
    display: DisplaySettings,
    point_clouds: Option<Arc<DecodedPointCloudCache>>,
) -> CadResult<SceneDelta> {
    let mut cache = SceneCache::new(SceneBudget::default());
    if !overrides.is_entity_visible(database, entity) || database.entity_hidden(entity.id) {
        return Ok(SceneDelta {
            stamp,
            added: vec![],
            images: vec![],
            masks: vec![],
        });
    }
    let registry = ProviderRegistry::with_default_provider();
    let mut context = display.apply(
        RepresentationContext::new(stamp.document, TolerancePolicy::default(), stamp.clone())
            .with_packed_line_segments(),
    );
    // The incremental single-entity path rebuilds a model-space entity, so it
    // applies the same active annotation scale as the full scene build.
    if let Some(scale) = scene_annotation_scale_for_space(database, &SpaceSelection::Model) {
        context = context.with_annotation_scale(scale);
    }
    if let Some(fonts) = &fonts {
        context = context.with_fonts(fonts.clone());
    }
    if let Some(images) = images {
        context = context.with_images(images);
    }
    if let Some(point_clouds) = point_clouds {
        context = context.with_point_clouds(point_clouds);
    }
    let representation = model_entity_representation(
        database,
        entity,
        &registry,
        &context,
        &stamp,
        vendor,
        fonts.as_deref(),
    )?;
    cache.build_compact(&representation, stamp)
}

/// The drawing's active annotation scale for representation (`CANNOSCALE`).
///
/// `database.annotation_scale()` resolves a table row by name first (the table
/// is authoritative), falls back to the stored header value for an imported
/// unknown name, and yields `1.0` when neither is usable; the provider decides
/// whether the factor is usable and reports `annotative.invalid_scale` rather
/// than silently scaling.
fn model_annotation_scale(
    database: &DrawingDatabase,
) -> Option<cad_representation::AnnotationScaleRef> {
    let (name, factor, _resolved) = database.annotation_scale();
    name.map(|name| cad_representation::AnnotationScaleRef::new(name, factor))
}

/// The active annotation scale a scene build applies for `space`.
///
/// Model space receives the drawing's active `CANNOSCALE` (table row first,
/// stored header value as fallback). Paper space deliberately returns `None`:
/// this build models one global header scale, not per-layout paper scales, so
/// paper geometry is never scaled by the model annotation scale.
pub fn scene_annotation_scale_for_space(
    database: &DrawingDatabase,
    space: &SpaceSelection,
) -> Option<cad_representation::AnnotationScaleRef> {
    match space {
        SpaceSelection::Model => model_annotation_scale(database),
        SpaceSelection::Paper(_) => None,
    }
}
/// Read-only merge-ratio measurement for the model-space scene of `database`.
///
/// Builds the model-space batches with a throwaway cache (no fonts, no layer
/// overrides, no decoded images) — the same compaction path the host open draws
/// — and returns the fragment/batch counters. It never touches live scene state
/// and does not change what the host draws.
pub fn model_scene_merge_stats(
    database: &DrawingDatabase,
    stamp: TaskStamp,
) -> CadResult<SceneAssemblyStats> {
    let (_delta, stats) = build_scene_stats(
        database,
        stamp,
        None,
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
    )?;
    Ok(stats)
}
