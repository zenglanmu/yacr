//! Live ghost preview of the selected geometry during a hot-session grip drag.
//!
//! ## What this draws
//!
//! While a grip drag is armed in a hot session (`Stretch`/`Move`/`Rotate`/
//! `Scale`/`Mirror`), the host fills [`OverlayInputs::grip_ghost`]. This module
//! resolves the selected entities **read-only** against the drawing, reuses the
//! default representation provider and the ordinary display-representation to
//! [`RenderBatch`] converter to build one transient overlay batch per fragment,
//! applies the session transform (translation, rotation about the base, uniform
//! scale about the base, XY reflection, or `apply_grip` for `Stretch`), and
//! returns the result as a [`VisualOverlay`].
//!
//! Nothing here mutates the database: the transform applies to copies of the
//! display batches, never to `cad-db` rows, history or a transaction. The release
//! commit still runs its own command preflight and owns the transaction/undo
//! entry, so the ghost can never become a write path.
//!
//! ## Mirror winding
//!
//! A reflection has determinant `−1` and reverses triangle winding in world
//! space. [`transform_ghost_batch`] swaps the second and third index of every
//! triangle (`[i0, i2, i1]`) for a negative-determinant transform and leaves the
//! batch's `mirrored` back-face flag off, so the explicit winding correction is
//! the single statement about orientation. Normals, stored edge positions and
//! analytic conic records are transformed alongside the vertices.
//!
//! ## Budgets and refusals
//!
//! The preview is bounded by an explicit entity/batch/vertex budget
//! ([`GRIP_GHOST_ENTITY_LIMIT`], [`GRIP_GHOST_BATCH_LIMIT`],
//! [`GRIP_GHOST_VERTEX_LIMIT`]). Exceeding any cap, a missing/unshaped font, a
//! representation error, or a primitive that the overlay batch channel cannot
//! draw (image/mask/instance) **omits the whole ghost** and emits exactly **one**
//! `overlay.grip-ghost-*` diagnostic; it never draws a partial or fabricated
//! preview and never blocks the release commit. A `Stretch` drag that the model
//! refuses (for example a degenerate radius) also draws nothing; a normal
//! zero-displacement no-op is an explicit empty overlay with no diagnostic.
//!
//! ## Host gating
//!
//! Only `cad-host` decides *when* a ghost exists: a 2D hot-session drag of the
//! hot handle in a mode whose `Copy` form can commit. No session, no drag, a
//! dragged non-hot handle, a 3D view or a copy-refused grip mode leaves
//! [`OverlayInputs::grip_ghost`] `None`; this module then returns the default
//! empty overlay. `grip_marker_positions` keeps its existing `Rotate`/`Scale`/
//! `Mirror` stay-put gating — the ghost geometry and the grip markers are two
//! distinct overlay channels.

use super::*;

use cad_representation::DisplayPrimitive;
use cad_scene::{RenderConic, SceneBudget, SceneCache};

use crate::grips::{apply_grip, ghost_transform, GripMode, REASON_ZERO_DISPLACEMENT};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grips::{GripId, GripKind};
    use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
    use cad_domain::{
        DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId,
        TextAlignH, TextAlignV, Transform3,
    };

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    fn entity(id: u128, geometry: SemanticGeometry) -> DbEntity {
        DbEntity {
            object: DbObject {
                id: ObjectId(id),
                type_key: "AcDbEntity".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(id),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry,
            draw_order: id as i64,
        }
    }

    fn line_drawing() -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder
            .insert_entity(entity(
                1,
                SemanticGeometry::Line {
                    start: p(0.0, 0.0),
                    end: p(2.0, 0.0),
                },
            ))
            .unwrap();
        builder.finish().unwrap()
    }

    fn text_drawing() -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder
            .insert_entity(entity(
                1,
                SemanticGeometry::Text {
                    text: "GHOST".into(),
                    position: p(0.0, 0.0),
                    style: cad_domain::StyleId(0),
                    height: 2.0,
                    rotation: 0.0,
                    font: None,
                    h_align: TextAlignH::Left,
                    v_align: TextAlignV::Baseline,
                    wrap_width: None,
                    width_factor: 1.0,
                    line_spacing: cad_domain::TextLineSpacing::default(),
                    mirrored: false,
                },
            ))
            .unwrap();
        builder.finish().unwrap()
    }

    fn model_ref(entity: u128) -> SelectionRef {
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(entity),
            instance: InstancePath::default(),
            sub_element: None,
        }
    }

    fn stamp() -> TaskStamp {
        TaskStamp::new(DocumentId(1), 1)
    }

    fn ghost(mode: GripMode, base: Point3, from: Point3, target: Point3) -> GripGhostPreview {
        GripGhostPreview {
            mode,
            base,
            from,
            target,
            copy: false,
            grip: GripId {
                entity: EntityId(1),
                kind: GripKind::Endpoint,
                index: 0,
            },
        }
    }

    fn world_points(overlay: &VisualOverlay) -> Vec<Point3> {
        let mut points = Vec::new();
        for batch in &overlay.batches {
            for vertex in &batch.vertices {
                points.push(Point3 {
                    x: batch.local_origin.x + f64::from(vertex[0]),
                    y: batch.local_origin.y + f64::from(vertex[1]),
                    z: batch.local_origin.z + f64::from(vertex[2]),
                });
            }
            for conic in &batch.conics {
                points.push(conic.center);
            }
        }
        points
    }

    fn has_point(points: &[Point3], x: f64, y: f64) -> bool {
        points
            .iter()
            .any(|point| (point.x - x).abs() <= 1e-6 && (point.y - y).abs() <= 1e-6)
    }

    /// A `Move` drag produces a real transformed overlay batch with ghost
    /// styling, and leaves the authoritative drawing untouched.
    #[test]
    fn a_move_ghost_transforms_the_selected_line_without_writing() {
        let db = line_drawing();
        let revision = db.revision();
        let before = db.entity(EntityId(1)).unwrap().geometry.clone();
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let ghost = ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(5.0, 3.0));
        let overlay =
            grip_ghost_overlay(&db, &selection, Some(&ghost), DocumentId(1), stamp(), None);
        assert!(overlay.diagnostics.is_empty(), "{:?}", overlay.diagnostics);
        assert_eq!(overlay.completeness, Completeness::Complete);
        assert!(!overlay.batches.is_empty());
        for batch in &overlay.batches {
            assert_eq!(batch.draw_order, GRIP_GHOST_DRAW_ORDER);
            assert_eq!(batch.color, GRIP_GHOST_COLOR);
            assert_eq!(batch.alpha, GRIP_GHOST_ALPHA);
            assert!(
                batch.draw_order > GRIP_MARKER_DRAW_ORDER,
                "the ghost draws above the static grip markers"
            );
        }
        let points = world_points(&overlay);
        assert!(has_point(&points, 5.0, 3.0), "{points:?}");
        assert!(has_point(&points, 7.0, 3.0), "{points:?}");
        assert_eq!(
            db.revision(),
            revision,
            "the ghost never writes the database"
        );
        assert_eq!(db.entity(EntityId(1)).unwrap().geometry, before);
    }

    /// `Stretch` previews the hot entity's `apply_grip` geometry, not a
    /// whole-selection transform, and also never writes.
    #[test]
    fn a_stretch_ghost_previews_the_computed_grip_geometry() {
        let db = line_drawing();
        let revision = db.revision();
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let preview = GripGhostPreview {
            grip: GripId {
                entity: EntityId(1),
                kind: GripKind::Endpoint,
                index: 1,
            },
            ..ghost(GripMode::Stretch, p(2.0, 0.0), p(2.0, 0.0), p(4.0, 1.0))
        };
        let overlay = grip_ghost_overlay(
            &db,
            &selection,
            Some(&preview),
            DocumentId(1),
            stamp(),
            None,
        );
        assert!(overlay.diagnostics.is_empty(), "{:?}", overlay.diagnostics);
        let points = world_points(&overlay);
        assert!(has_point(&points, 0.0, 0.0), "{points:?}");
        assert!(has_point(&points, 4.0, 1.0), "{points:?}");
        assert!(
            !has_point(&points, 2.0, 0.0),
            "the moved endpoint is previewed"
        );
        assert_eq!(db.revision(), revision);
        assert_eq!(
            db.entity(EntityId(1)).unwrap().geometry,
            SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(2.0, 0.0)
            }
        );
    }

    /// No-op drags and an absent ghost are explicit empty overlays with no
    /// diagnostics and no fabricated batch.
    #[test]
    fn no_ghost_and_noop_drags_draw_nothing() {
        let db = line_drawing();
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let absent = grip_ghost_overlay(&db, &selection, None, DocumentId(1), stamp(), None);
        assert!(absent.is_empty());
        assert!(absent.diagnostics.is_empty());
        assert_eq!(absent.completeness, Completeness::Complete);
        for ghost in [
            ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(0.0, 0.0)),
            ghost(GripMode::Rotate, p(0.0, 0.0), p(1.0, 0.0), p(1.0, 0.0)),
            ghost(GripMode::Scale, p(0.0, 0.0), p(0.0, 0.0), p(0.0, 0.0)),
            ghost(GripMode::Mirror, p(0.0, 0.0), p(0.0, 0.0), p(0.0, 0.0)),
        ] {
            let overlay =
                grip_ghost_overlay(&db, &selection, Some(&ghost), DocumentId(1), stamp(), None);
            assert!(overlay.is_empty(), "{ghost:?}");
            assert!(overlay.diagnostics.is_empty(), "{ghost:?}");
        }
    }

    /// `Rotate`, `Scale` and `Mirror` ghosts follow the same pure parameters as
    /// the release commands.
    #[test]
    fn rotate_scale_and_mirror_ghosts_follow_the_commit_parameters() {
        let db = line_drawing();
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let rotated = grip_ghost_overlay(
            &db,
            &selection,
            Some(&ghost(
                GripMode::Rotate,
                p(0.0, 0.0),
                p(1.0, 0.0),
                p(0.0, 1.0),
            )),
            DocumentId(1),
            stamp(),
            None,
        );
        let points = world_points(&rotated);
        assert!(has_point(&points, 0.0, 0.0), "{points:?}");
        assert!(has_point(&points, 0.0, 2.0), "{points:?}");

        let scaled = grip_ghost_overlay(
            &db,
            &selection,
            Some(&ghost(
                GripMode::Scale,
                p(0.0, 0.0),
                p(0.0, 0.0),
                p(3.0, 4.0),
            )),
            DocumentId(1),
            stamp(),
            None,
        );
        let points = world_points(&scaled);
        assert!(has_point(&points, 0.0, 0.0), "{points:?}");
        assert!(has_point(&points, 10.0, 0.0), "{points:?}");

        let mirrored = grip_ghost_overlay(
            &db,
            &selection,
            Some(&ghost(
                GripMode::Mirror,
                p(0.0, 0.0),
                p(0.0, 0.0),
                p(0.0, 1.0),
            )),
            DocumentId(1),
            stamp(),
            None,
        );
        let points = world_points(&mirrored);
        assert!(has_point(&points, 0.0, 0.0), "{points:?}");
        assert!(has_point(&points, -2.0, 0.0), "{points:?}");
    }

    /// A negative-determinant mirror swaps triangle winding explicitly and does
    /// not also ask the renderer to flip back-face culling.
    #[test]
    fn a_mirror_ghost_swaps_triangle_winding() {
        let batch = RenderBatch {
            local_origin: p(0.0, 0.0),
            topology: RenderTopology::Mesh,
            vertices: vec![[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
            normals: vec![[1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
            indices: vec![[0, 1, 2]],
            edges: Vec::new(),
            text_glyph: false,
            conics: Vec::new(),
            mirrored: false,
            alpha: 1.0,
            color: [1.0, 1.0, 1.0],
            color_unresolved: false,
            lineweight: 0.0,
            lineweight_unresolved: false,
            linetype: cad_db::LinetypePattern::continuous(),
            linetype_unresolved: false,
            sources: Vec::new(),
            draw_order: 0,
        };
        let mirror = ghost_transform(GripMode::Mirror, p(0.0, 0.0), p(0.0, 0.0), p(0.0, 1.0))
            .expect("Y-axis reflection");
        assert!(mirror.determinant() < 0.0);
        let transformed = transform_ghost_batch(&batch, &mirror);
        assert_eq!(transformed.indices, vec![[0, 2, 1]]);
        assert!(
            !transformed.mirrored,
            "the explicit swap is the winding fix"
        );
        assert!(transformed.vertices[0][0] < 0.0);
        assert!(transformed.normals[0][0] < 0.0);

        let identity = Transform3::identity();
        let unchanged = transform_ghost_batch(&batch, &identity);
        assert_eq!(unchanged.indices, vec![[0, 1, 2]]);
        assert_eq!(unchanged.vertices, batch.vertices);
    }

    /// Over the entity cap the ghost is omitted as a whole, with exactly one
    /// diagnostic naming the real count, and the database is untouched.
    #[test]
    fn an_over_limit_selection_omits_the_ghost_with_one_diagnostic() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        let count = GRIP_GHOST_ENTITY_LIMIT + 1;
        for index in 0..count {
            builder
                .insert_entity(entity(
                    index as u128 + 1,
                    SemanticGeometry::Line {
                        start: p(index as f64, 0.0),
                        end: p(index as f64, 1.0),
                    },
                ))
                .unwrap();
        }
        let db = builder.finish().unwrap();
        let revision = db.revision();
        let selection =
            SelectionSet::from_refs((0..count).map(|index| model_ref(index as u128 + 1)));
        let overlay = grip_ghost_overlay(
            &db,
            &selection,
            Some(&ghost(
                GripMode::Move,
                p(0.0, 0.0),
                p(0.0, 0.0),
                p(1.0, 0.0),
            )),
            DocumentId(1),
            stamp(),
            None,
        );
        assert!(overlay.batches.is_empty(), "never a truncated ghost");
        assert_eq!(overlay.diagnostics.len(), 1, "exactly one diagnostic");
        assert_eq!(overlay.diagnostics[0].code, DIAGNOSTIC_GHOST_LIMIT);
        assert!(overlay.diagnostics[0].message.contains(&count.to_string()));
        assert!(matches!(overlay.completeness, Completeness::Partial(_)));
        assert_eq!(db.revision(), revision);
        assert!(over_ghost_budget(GRIP_GHOST_BATCH_LIMIT + 1, 0));
        assert!(over_ghost_budget(0, GRIP_GHOST_VERTEX_LIMIT + 1));
        assert!(!over_ghost_budget(
            GRIP_GHOST_BATCH_LIMIT,
            GRIP_GHOST_VERTEX_LIMIT
        ));
    }

    /// Unshaped text (no font engine / missing font) draws no ghost and reports
    /// exactly one font diagnostic.
    #[test]
    fn a_missing_font_omits_the_ghost_with_one_diagnostic() {
        let db = text_drawing();
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let overlay = grip_ghost_overlay(
            &db,
            &selection,
            Some(&ghost(
                GripMode::Move,
                p(0.0, 0.0),
                p(0.0, 0.0),
                p(2.0, 1.0),
            )),
            DocumentId(1),
            stamp(),
            None,
        );
        assert!(overlay.batches.is_empty());
        assert_eq!(overlay.diagnostics.len(), 1);
        assert_eq!(overlay.diagnostics[0].code, DIAGNOSTIC_GHOST_FONT);
        assert!(matches!(overlay.completeness, Completeness::Partial(_)));
    }

    /// The fingerprint sees every ghost input, so dragging the target rebuilds
    /// only the transient overlay.
    #[test]
    fn the_overlay_fingerprint_tracks_the_ghost_inputs() {
        let baseline = overlay_fingerprint(&OverlayInputs::default());
        let with = OverlayInputs {
            grip_ghost: Some(ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(1.0, 0.0))),
            ..OverlayInputs::default()
        };
        let hashed = overlay_fingerprint(&with);
        assert_ne!(baseline, hashed);
        assert_eq!(hashed, overlay_fingerprint(&with));
        assert!(!with.is_empty());

        let moved = OverlayInputs {
            grip_ghost: Some(ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(2.0, 0.0))),
            ..with.clone()
        };
        assert_ne!(hashed, overlay_fingerprint(&moved));
        let rotated = OverlayInputs {
            grip_ghost: Some(ghost(
                GripMode::Rotate,
                p(0.0, 0.0),
                p(1.0, 0.0),
                p(0.0, 1.0),
            )),
            ..with.clone()
        };
        assert_ne!(hashed, overlay_fingerprint(&rotated));
        let mut copied = with.grip_ghost.expect("ghost");
        copied.copy = true;
        let copied = OverlayInputs {
            grip_ghost: Some(copied),
            ..with.clone()
        };
        assert_ne!(hashed, overlay_fingerprint(&copied));
        let mut base_moved = with.grip_ghost.expect("ghost");
        base_moved.base = p(1.0, 0.0);
        assert_ne!(
            hashed,
            overlay_fingerprint(&OverlayInputs {
                grip_ghost: Some(base_moved),
                ..with
            })
        );
    }

    /// The scene preparation includes the ghost batch under the selection
    /// highlight gate, and a moved target republishes different vertices.
    #[test]
    fn the_scene_assembly_publishes_the_ghost_and_rebuilds_on_target_move() {
        use crate::layers::LayerOverrideSet;
        use crate::render_scene::CadSceneController;
        use cad_representation::SpaceSelection;
        use std::sync::Arc;

        let db = Arc::new(line_drawing());
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let visibility = crate::viewer_config::OverlayVisibility {
            axes: false,
            grid: false,
            selection_highlight: true,
            ..crate::viewer_config::OverlayVisibility::default()
        };
        let mut overlays = OverlayInputs {
            selection,
            grip_ghost: Some(ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(3.0, 0.0))),
            visibility,
            ..OverlayInputs::default()
        };
        let mut controller = CadSceneController::default();
        controller
            .prepare_shared_with_overlays(
                Some(db.clone()),
                DocumentId(1),
                None,
                &LayerOverrideSet::new(),
                SpaceSelection::Model,
                &overlays,
            )
            .unwrap();
        let first = controller.ready.as_ref().expect("prepared scene");
        let first_ghost: Vec<_> = first
            .highlight
            .added
            .iter()
            .filter(|batch| batch.draw_order == GRIP_GHOST_DRAW_ORDER)
            .collect();
        assert_eq!(first_ghost.len(), 1);
        let first_x = first_ghost[0].local_origin.x;
        assert!((first_x - 3.0).abs() <= 1e-6, "{first_x}");

        // Moving the drag target changes only the transient overlay: the same
        // base drawing is republished with the shifted ghost batch.
        overlays.grip_ghost = Some(ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(9.0, 0.0)));
        controller
            .prepare_shared_with_overlays(
                Some(db.clone()),
                DocumentId(1),
                None,
                &LayerOverrideSet::new(),
                SpaceSelection::Model,
                &overlays,
            )
            .unwrap();
        let second = controller.ready.as_ref().expect("prepared scene");
        let second_ghost: Vec<_> = second
            .highlight
            .added
            .iter()
            .filter(|batch| batch.draw_order == GRIP_GHOST_DRAW_ORDER)
            .collect();
        assert_eq!(second_ghost.len(), 1);
        let second_x = second_ghost[0].local_origin.x;
        assert!((second_x - 9.0).abs() <= 1e-6 && second_x > first_x);

        // The selection-highlight gate also gates the ghost, exactly like the
        // grip markers.
        overlays.visibility.selection_highlight = false;
        controller
            .prepare_shared_with_overlays(
                Some(db),
                DocumentId(1),
                None,
                &LayerOverrideSet::new(),
                SpaceSelection::Model,
                &overlays,
            )
            .unwrap();
        let off = controller.ready.as_ref().expect("prepared scene");
        assert!(
            off.highlight
                .added
                .iter()
                .all(|batch| batch.draw_order != GRIP_GHOST_DRAW_ORDER),
            "no ghost batch when the selection highlight is off"
        );
    }
}
