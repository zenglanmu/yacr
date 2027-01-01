//! Geometry derivation for the recorded model-document views
//! (`VIEWBASE`, `VIEWPROJ` and `VIEWUPDATE`).
//!
//! The non-hidden path reuses the exact `DRAWVIEW` projection of the selected
//! model sources: an exact B-rep body is expanded into its deduplicated neutral
//! edges (`app_drawing_view_body::expand_source_with_stats`), and every edge or
//! drawable curve is projected by `app_drawing_view_curves::project_geometry`
//! (true-length orthographic/axonometric projection, circles/arcs/ellipses
//! kept exact and flattened to `z = 0`). The `HIDDEN` path reuses the bounded
//! `MAKE2D` hidden-line pass (`app_make2d::geom::collect_filtered` +
//! `hlr::classify`) through the same helper `DRAWVIEW ... HIDDEN` uses, with a
//! predicate restricted to the recorded source entity ids, so a base view only
//! draws the entities it was created from (the stored display tessellation is
//! the occlusion surface; no exact B-rep HLR is invented).

use std::collections::BTreeSet;

use cad_db::{DbEntity, DbObject, DrawingDatabase};
use cad_domain::{
    BodyExact, CadError, CadResult, EntityId, LayerId, ObjectId, Point3, Revision,
    SemanticGeometry, SpaceId, Transform3,
};

use crate::app_drawing_detail_curves::is_model_source_layer;
use crate::app_drawing_view::bounds_of;
use crate::app_drawing_view_body::{copyable, expand_source_with_stats, SourceExpansionStats};
use crate::app_drawing_view_curves::{copy_type_key, project_geometry};
use crate::app_drawing_view_hlr::{hidden_lines_filtered, MAX_HIDDEN_SEGMENTS};

/// The direction tokens `VIEWBASE` and `VIEWPROJ` accept. The five
/// `DRAWVIEW` side directions, the plan view `TOP` (which `DRAWVIEW` does not
/// take as a projected side) and the three axonometric directions.
pub(crate) const VIEW_DIRECTIONS: [&str; 9] = [
    "FRONT",
    "BACK",
    "LEFT",
    "RIGHT",
    "TOP",
    "BOTTOM",
    "ISO",
    "DIMETRIC",
    "TRIMETRIC",
];

/// Maximum selected/recorded source entities one view may read.
pub(crate) const MAX_VIEW_SOURCE_ENTITIES: usize = 64;
/// Maximum derived copy rows (visible + hidden) one view may write per rebuild.
/// Equal to the synchronous HLR output budget, so a refused view never writes a
/// truncated subset.
pub(crate) const MAX_VIEW_ROWS: usize = MAX_HIDDEN_SEGMENTS;

/// The stable `VIEWBASE` diagnostic / refusal rows written at the fixed
/// draw orders of the existing `DRAWVIEW ... HIDDEN` copies.
pub(crate) const VIEW_VISIBLE_ORDER: i64 = 1000;
pub(crate) const VIEW_HIDDEN_ORDER: i64 = 900;

pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Whether `direction` is one of the nine modelled source-view directions.
pub(crate) fn is_view_direction(direction: &str) -> bool {
    VIEW_DIRECTIONS.contains(&direction)
}

/// The model→paper rotation for one source-view direction: `TOP` is the
/// identity plan projection; the other eight reuse the `DRAWVIEW` matrices.
pub(crate) fn view_direction_rotation(direction: &str) -> Option<Transform3> {
    if direction == "TOP" {
        return Some(Transform3::identity());
    }
    crate::app_drawing_view_rotation::projection_rotation(direction)
}

/// Why one entity cannot be a `VIEWBASE` source, if it cannot.
///
/// A `Body3d` is a source only with `BodyExact::Exact` (its exact B-rep edges
/// are projected; an `Unavailable` body never falls back to display geometry).
/// The drawable curves `DRAWVIEW` copies directly (LINE/POLYLINE/POINT/CIRCLE/
/// ARC/ELLIPSE/SPLINE) are sources too. Every other geometry (mesh, block
/// reference, text, hatch, …) is refused by name and never approximated.
pub(crate) fn source_refusal(entity: &DbEntity) -> Option<(&'static str, String)> {
    match &entity.geometry {
        SemanticGeometry::Body3d(body) => match &body.exact {
            BodyExact::Exact(_) => None,
            BodyExact::Unavailable { .. } => Some((
                "viewbase.not_exact",
                format!(
                    "entity {} is not an exact body (its exact B-rep is unavailable)",
                    entity.id.0
                ),
            )),
        },
        geometry if copyable(geometry) => None,
        _ => Some((
            "viewbase.unsupported_source",
            format!(
                "entity {} is neither an exact body nor a drawable curve",
                entity.id.0
            ),
        )),
    }
}

/// The derived rows of one recorded view before entity ids are allocated.
pub(crate) struct DerivedView {
    /// `(type_key, geometry)` of the visible rows, in deterministic source
    /// order.
    pub(crate) visible: Vec<(String, SemanticGeometry)>,
    /// Hidden runs (HLR only); every hidden row is an `AcDbLine`.
    pub(crate) hidden: Vec<SemanticGeometry>,
    /// Body-expansion skip counts of the non-hidden path.
    pub(crate) stats: SourceExpansionStats,
}

/// Derive the copy rows of one view from the current geometry of `source_ids`.
///
/// `hidden == false`: exact `DRAWVIEW` projection of the selected sources.
/// `hidden == true`: the bounded `MAKE2D` hidden-line classification limited to
/// the selected source ids; the result is visible + hidden paper-plane LINE
/// runs. Budget and empty-scene refusals of the HLR pass are returned as the
/// existing `drawing.view_hlr_budget` / `drawing.view_empty` errors.
pub(crate) fn derive_view_rows(
    drawing: &DrawingDatabase,
    source_ids: &[EntityId],
    direction: &str,
    hidden: bool,
) -> CadResult<DerivedView> {
    if hidden {
        let selected: BTreeSet<EntityId> = source_ids.iter().copied().collect();
        let lines =
            hidden_lines_filtered(drawing, direction, |entity| selected.contains(&entity.id))?;
        return Ok(DerivedView {
            visible: lines
                .visible
                .into_iter()
                .map(|geometry| ("AcDbLine".to_string(), geometry))
                .collect(),
            hidden: lines.hidden,
            stats: SourceExpansionStats::default(),
        });
    }
    let Some(rotation) = view_direction_rotation(direction) else {
        return Err(invalid(
            "viewbase.direction",
            format!("unsupported view direction {direction}"),
        ));
    };
    let mut visible = Vec::new();
    let mut stats = SourceExpansionStats::default();
    for id in source_ids {
        let Some(entity) = drawing.entity(*id) else {
            return Err(invalid(
                "viewbase.missing",
                format!("source entity {} does not exist", id.0),
            ));
        };
        let (rows, row_stats) = expand_source_with_stats(entity);
        stats.accumulate(row_stats);
        for row in &rows {
            // A depth edge that is edge-on in the projected direction collapses
            // and is skipped, exactly like the DRAWVIEW copy path.
            let Some(geometry) = project_geometry(&row.geometry, &rotation)? else {
                continue;
            };
            visible.push((
                copy_type_key(&row.object.type_key, &row.geometry, &geometry),
                geometry,
            ));
        }
    }
    Ok(DerivedView {
        visible,
        hidden: Vec::new(),
        stats,
    })
}

/// The row budget refusal under a caller-chosen code (`viewbase.budget`,
/// `viewdetail.budget` or `viewsection.budget`), returned before anything is
/// written, never after a truncated subset.
pub(crate) fn row_budget_error_named(code: &str, visible: usize, hidden: usize) -> CadError {
    invalid(
        code,
        format!(
            "the view produced {visible} visible + {hidden} hidden rows (limit: {MAX_VIEW_ROWS}); \
             nothing was written"
        ),
    )
}

/// Whether `error` is the HLR empty-scene refusal `drawing.view_empty` (a
/// `VIEWUPDATE` skips such a view with a diagnostic instead of refusing the
/// whole command).
pub(crate) fn is_view_empty_error(error: &CadError) -> bool {
    matches!(error, CadError::InvalidInput(message) if message.starts_with("drawing.view_empty"))
}

/// Build the actual model-space copy rows on `visible_layer` / `hidden_layer`
/// with fresh entity ids from `candidate`.
pub(crate) fn build_view_entities(
    candidate: &mut DrawingDatabase,
    visible_layer: LayerId,
    hidden_layer: Option<LayerId>,
    derived: &DerivedView,
) -> Vec<DbEntity> {
    let mut entities = Vec::with_capacity(derived.visible.len() + derived.hidden.len());
    for (index, (type_key, geometry)) in derived.visible.iter().enumerate() {
        let id = candidate.allocate_entity_id();
        entities.push(DbEntity {
            object: DbObject {
                id: ObjectId(id.0),
                type_key: type_key.clone(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: visible_layer,
            space: SpaceId::Model,
            geometry: geometry.clone(),
            draw_order: VIEW_VISIBLE_ORDER + index as i64,
        });
    }
    if let Some(hidden_layer) = hidden_layer {
        for (index, geometry) in derived.hidden.iter().enumerate() {
            let id = candidate.allocate_entity_id();
            entities.push(DbEntity {
                object: DbObject {
                    id: ObjectId(id.0),
                    type_key: "AcDbLine".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id,
                layer: hidden_layer,
                space: SpaceId::Model,
                geometry: geometry.clone(),
                draw_order: VIEW_HIDDEN_ORDER + index as i64,
            });
        }
    }
    entities
}

/// The top-model bounds of `drawing` (model-space rows outside the
/// application-owned copy layers), used to re-fit the initial sheet viewport.
pub(crate) fn top_model_bounds(drawing: &DrawingDatabase) -> Option<(Point3, Point3)> {
    let rows: Vec<DbEntity> = drawing
        .entities()
        .filter(|entity| {
            entity.space == SpaceId::Model && is_model_source_layer(drawing, entity.layer)
        })
        .cloned()
        .collect();
    bounds_of(&rows)
}
