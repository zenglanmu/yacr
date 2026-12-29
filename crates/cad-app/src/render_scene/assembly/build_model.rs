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
