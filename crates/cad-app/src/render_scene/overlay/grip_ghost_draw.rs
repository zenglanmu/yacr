
/// `draw_order` of the ghost preview batches.
///
/// Above the selection highlight (`HIGHLIGHT_DRAW_ORDER`, `900_000`), the grip
/// markers (`GRIP_MARKER_DRAW_ORDER`, `950_000`) and the box-selection band
/// (`BOX_SELECT_DRAW_ORDER`, `1_750_000`), and below the generic tool preview
/// (`PREVIEW_DRAW_ORDER`, `2_000_000`): the ghost is the live result of the
/// gesture the user is dragging, so it stays above static chrome.
pub const GRIP_GHOST_DRAW_ORDER: i64 = 1_800_000;

/// Colour of the transformed ghost preview batches: a cool cyan, distinct from
/// the warm selection tint and the grip-marker blue.
pub const GRIP_GHOST_COLOR: [f32; 3] = [0.25, 0.85, 0.95];

/// Opacity of the transformed ghost preview batches (semi-transparent, so the
/// original geometry stays readable underneath).
pub const GRIP_GHOST_ALPHA: f32 = 0.6;

/// Maximum number of distinct selected entities a ghost preview resolves.
///
/// An over-limit selection draws **no** ghost and reports one
/// `overlay.grip-ghost-limit` diagnostic; it is never truncated.
pub const GRIP_GHOST_ENTITY_LIMIT: usize = 64;

/// Maximum number of overlay batches a ghost preview may emit.
pub const GRIP_GHOST_BATCH_LIMIT: usize = 256;

/// Maximum number of vertex / stored-edge / conic entries a ghost preview may
/// emit.
pub const GRIP_GHOST_VERTEX_LIMIT: usize = 20_000;

/// One diagnostic code per refusal class (never one per entity or per fragment).
pub const DIAGNOSTIC_GHOST_LIMIT: &str = "overlay.grip-ghost-limit";
pub const DIAGNOSTIC_GHOST_FONT: &str = "overlay.grip-ghost-font-missing";
pub const DIAGNOSTIC_GHOST_REPRESENTATION: &str = "overlay.grip-ghost-representation";
pub const DIAGNOSTIC_GHOST_UNSUPPORTED: &str = "overlay.grip-ghost-unsupported";
pub const DIAGNOSTIC_GHOST_UNAVAILABLE: &str = "overlay.grip-ghost-unavailable";

/// Transform one display batch by `transform` into a ghost batch.
///
/// Vertices and stored edge positions are mapped in **world** space (rebased
/// against the transformed `local_origin`), normals through the linear part,
/// analytic conic records through center and semi-diameter vectors. For a
/// negative-determinant transform every triangle index is swapped
/// (`[i0, i1, i2]` → `[i0, i2, i1]`) and `mirrored` is left `false`, because
/// the explicit swap already restores counter-clockwise winding.
#[must_use]
pub fn transform_ghost_batch(batch: &RenderBatch, transform: &Transform3) -> RenderBatch {
    let origin = transform.apply_point(batch.local_origin);
    let map_position = |value: &[f32; 3]| -> [f32; 3] {
        let world = Point3 {
            x: batch.local_origin.x + f64::from(value[0]),
            y: batch.local_origin.y + f64::from(value[1]),
            z: batch.local_origin.z + f64::from(value[2]),
        };
        let mapped = transform.apply_point(world);
        [
            (mapped.x - origin.x) as f32,
            (mapped.y - origin.y) as f32,
            (mapped.z - origin.z) as f32,
        ]
    };
    let mut out = batch.clone();
    out.local_origin = origin;
    out.vertices = batch.vertices.iter().map(map_position).collect();
    if !batch.normals.is_empty() {
        out.normals = batch
            .normals
            .iter()
            .map(|normal| {
                let mapped = transform.apply_vector(Point3 {
                    x: f64::from(normal[0]),
                    y: f64::from(normal[1]),
                    z: f64::from(normal[2]),
                });
                let length =
                    (mapped.x * mapped.x + mapped.y * mapped.y + mapped.z * mapped.z).sqrt();
                if length.is_finite() && length > 1e-12 {
                    [
                        (mapped.x / length) as f32,
                        (mapped.y / length) as f32,
                        (mapped.z / length) as f32,
                    ]
                } else {
                    *normal
                }
            })
            .collect();
    }
    out.edges = batch.edges.iter().map(map_position).collect();
    out.conics = batch
        .conics
        .iter()
        .map(|conic| RenderConic {
            center: transform.apply_point(conic.center),
            major: transform.apply_vector(conic.major),
            minor: transform.apply_vector(conic.minor),
            start: conic.start,
            sweep: conic.sweep,
            full: conic.full,
        })
        .collect();
    if transform.determinant() < 0.0 {
        for triangle in &mut out.indices {
            triangle.swap(1, 2);
        }
        // The indices above now carry the reflected winding explicitly.
        out.mirrored = false;
    } else {
        out.mirrored = batch.mirrored;
    }
    out
}

/// Build the ghost preview overlay for `ghost`.
///
/// Pure read: `database` is borrowed immutably and only display
/// representations are built and transformed. Returns an explicit empty overlay
/// when `ghost` is `None`, when the drag is a no-op, or when the preview is
/// refused by the budget/font/representation checks (the refusal emits exactly
/// one diagnostic and no batch).
#[allow(clippy::too_many_arguments)]
pub fn grip_ghost_overlay(
    database: &DrawingDatabase,
    selection: &SelectionSet,
    ghost: Option<&GripGhostPreview>,
    document: DocumentId,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
) -> VisualOverlay {
    let Some(ghost) = ghost else {
        return VisualOverlay::default();
    };
    let registry = ProviderRegistry::with_default_provider();
    let mut context = RepresentationContext::new(
        document,
        cad_domain::TolerancePolicy::default(),
        stamp.clone(),
    );
    if let Some(fonts) = fonts {
        context = context.with_fonts(fonts);
    }

    // Resolve what to preview and the transform to apply. `Stretch` is a
    // per-handle geometry edit on the hot entity; the four whole-selection
    // modes share one affine transform.
    let (entity_ids, stretch_geometry, transform) = match ghost.mode {
        GripMode::Stretch => {
            let Some(entity) = database.entity(ghost.grip.entity) else {
                return rejected(
                    DIAGNOSTIC_GHOST_UNAVAILABLE,
                    format!(
                        "grip ghost: the hot entity {} is not in the displayed drawing",
                        ghost.grip.entity.0
                    ),
                );
            };
            let geometry = match apply_grip(&entity.geometry, &ghost.grip, ghost.target) {
                Ok(geometry) => geometry,
                Err(error) => {
                    let message = error.to_string();
                    if message.starts_with(REASON_ZERO_DISPLACEMENT) {
                        return VisualOverlay::default();
                    }
                    return rejected(
                        DIAGNOSTIC_GHOST_UNAVAILABLE,
                        format!("grip ghost: {message}"),
                    );
                }
            };
            if geometry == entity.geometry {
                return VisualOverlay::default();
            }
            (vec![entity.id], Some(geometry), None)
        }
        mode => {
            let mut entity_ids: Vec<EntityId> = Vec::new();
            for reference in selection.refs() {
                if reference.document != document {
                    return rejected(
                        DIAGNOSTIC_GHOST_UNAVAILABLE,
                        "grip ghost: a selected reference belongs to another document".into(),
                    );
                }
                if entity_ids.contains(&reference.entity) {
                    continue;
                }
                if database.entity(reference.entity).is_none() {
                    return rejected(
                        DIAGNOSTIC_GHOST_UNAVAILABLE,
                        format!(
                            "grip ghost: selected entity {} is not in the displayed drawing",
                            reference.entity.0
                        ),
                    );
                }
                entity_ids.push(reference.entity);
            }
            if entity_ids.is_empty() {
                return VisualOverlay::default();
            }
            // No-op/degenerate drags draw nothing (matching the release no-op)
            // before any budget diagnostic is considered.
            let Some(transform) = ghost_transform(mode, ghost.base, ghost.from, ghost.target)
            else {
                return VisualOverlay::default();
            };
            if entity_ids.len() > GRIP_GHOST_ENTITY_LIMIT {
                return rejected(
                    DIAGNOSTIC_GHOST_LIMIT,
                    format!(
                        "grip ghost preview: {} selected entities exceed the {}-entity cap; \
                         preview omitted",
                        entity_ids.len(),
                        GRIP_GHOST_ENTITY_LIMIT
                    ),
                );
            }
            (entity_ids, None, Some(transform))
        }
    };

    let mut cache = SceneCache::new(SceneBudget::default());
    let mut batches: Vec<RenderBatch> = Vec::new();
    let mut vertex_total = 0usize;
    for id in &entity_ids {
        let entity = database
            .entity(*id)
            .expect("ghost targets were validated against the drawing");
        let modified: Option<cad_db::DbEntity> =
            stretch_geometry.as_ref().map(|geometry| cad_db::DbEntity {
                geometry: geometry.clone(),
                ..entity.clone()
            });
        let source = modified.as_ref().unwrap_or(entity);
        let mut representation = match registry.build_expanded(database, source, &context) {
            Ok(representation) => representation,
            Err(error) => {
                return rejected(
                    DIAGNOSTIC_GHOST_REPRESENTATION,
                    format!(
                        "grip ghost preview: entity {} could not be represented: {error}",
                        id.0
                    ),
                );
            }
        };
        if let Some((code, message)) = representation_refusal(&representation) {
            return rejected(code, message);
        }
        // Ghost styling: a semi-transparent cyan overlay above static chrome.
        for fragment in &mut representation.fragments {
            fragment.color = GRIP_GHOST_COLOR;
            fragment.color_unresolved = false;
            fragment.alpha = GRIP_GHOST_ALPHA;
            fragment.draw_order = GRIP_GHOST_DRAW_ORDER;
        }
        let delta = match cache.build_compact(&representation, stamp.clone()) {
            Ok(delta) => delta,
            Err(error) => {
                return rejected(
                    DIAGNOSTIC_GHOST_REPRESENTATION,
                    format!(
                        "grip ghost preview: entity {} could not be batched: {error}",
                        id.0
                    ),
                );
            }
        };
        // The overlay batch channel carries geometry only; an image or mask
        // fragment cannot be previewed through it, so omit the whole ghost
        // instead of silently dropping that part.
        if !delta.images.is_empty() || !delta.masks.is_empty() {
            return rejected(
                DIAGNOSTIC_GHOST_UNSUPPORTED,
                "grip ghost preview: an image or mask fragment cannot be drawn in the ghost \
                 overlay; preview omitted"
                    .into(),
            );
        }
        for batch in &delta.added {
            let transformed = match &transform {
                Some(transform) => transform_ghost_batch(batch, transform),
                None => batch.clone(),
            };
            vertex_total +=
                transformed.vertices.len() + transformed.edges.len() + transformed.conics.len();
            batches.push(transformed);
            if over_ghost_budget(batches.len(), vertex_total) {
                return rejected(
                    DIAGNOSTIC_GHOST_LIMIT,
                    format!(
                        "grip ghost preview: {} batches / {} vertices exceed the budget \
                         ({GRIP_GHOST_BATCH_LIMIT} batches / {GRIP_GHOST_VERTEX_LIMIT} vertices); \
                         preview omitted",
                        batches.len(),
                        vertex_total
                    ),
                );
            }
        }
    }

    VisualOverlay {
        batches,
        diagnostics: Vec::new(),
        completeness: Completeness::Complete,
    }
}

/// Whether `representation` cannot be previewed as ghost batches, with the one
/// diagnostic code/message to report.
///
/// Font diagnostics are checked first so a text entity with a missing font is
/// reported as `overlay.grip-ghost-font-missing` even when the provider also
/// emitted an unshaped `Text` primitive.
fn representation_refusal(
    representation: &DisplayRepresentation,
) -> Option<(&'static str, String)> {
    for diagnostic in &representation.diagnostics {
        if diagnostic.code == "text.font_unavailable" || diagnostic.code == "text.empty_outline" {
            return Some((
                DIAGNOSTIC_GHOST_FONT,
                format!("grip ghost preview: missing font ({})", diagnostic.message),
            ));
        }
    }
    if representation
        .fragments
        .iter()
        .any(|fragment| matches!(&fragment.primitive, DisplayPrimitive::Text { .. }))
    {
        return Some((
            DIAGNOSTIC_GHOST_FONT,
            "grip ghost preview: text has no shaped glyphs (missing font); preview omitted".into(),
        ));
    }
    if representation.fragments.iter().any(|fragment| {
        matches!(
            &fragment.primitive,
            DisplayPrimitive::Image { .. }
                | DisplayPrimitive::Mask { .. }
                | DisplayPrimitive::Instance { .. }
        )
    }) {
        return Some((
            DIAGNOSTIC_GHOST_UNSUPPORTED,
            "grip ghost preview: a selected fragment cannot be drawn as an overlay batch; \
             preview omitted"
                .into(),
        ));
    }
    if let Completeness::Missing(reasons) = &representation.completeness {
        let message = reasons
            .first()
            .cloned()
            .unwrap_or_else(|| "grip ghost preview: the representation is missing geometry".into());
        return Some((DIAGNOSTIC_GHOST_REPRESENTATION, message));
    }
    None
}

/// Whether the accumulated ghost batch/vertex counts exceed their caps.
fn over_ghost_budget(batches: usize, vertices: usize) -> bool {
    batches > GRIP_GHOST_BATCH_LIMIT || vertices > GRIP_GHOST_VERTEX_LIMIT
}

/// An explicit empty overlay with exactly one diagnostic and `Partial`
/// completeness — never a partial or fabricated batch.
fn rejected(code: &'static str, message: String) -> VisualOverlay {
    VisualOverlay {
        batches: Vec::new(),
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message: message.clone(),
        }],
        completeness: Completeness::Partial(vec![message]),
    }
}
