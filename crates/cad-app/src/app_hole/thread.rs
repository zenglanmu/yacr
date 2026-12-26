//! `THREAD <nominal>`: the cosmetic thread decoration appended to a hole.
//!
//! The machining cut is unchanged. `THREAD <nominal>` appends one
//! **construction `CIRCLE`** in model space on the hole's top plane: the centre
//! is the hole centre at the hole's top `z` (the top display bound for the
//! explicit form, for `POINT` the point's `z` when strictly inside the body and
//! the body top otherwise, and the selected face centroid for the `FACE` form),
//! the radius is `nominal / 2` and the normal is world `+Z` (the circle lies
//! in the world XY plane). It is display/sketch metadata only: the existing feature
//! profile builders skip `render_attributes.construction` rows, so the circle
//! never contributes to a sketch profile, extrude, sweep or loft. The `.ymodel`
//! format already carries `render_attributes.construction` (minor 81), so no
//! schema or `FORMAT_MINOR` change is needed.
//!
//! Validation runs before selection or any kernel work: a non-finite or
//! non-positive nominal (or one above [`HOLE_MAX_THREAD_NOMINAL`]) is
//! `hole.thread`; a nominal not larger than the main hole diameter is
//! `hole.thread_diameter`. The counterbore/countersink mouth diameter is not the
//! main hole diameter and does not enter that comparison: only
//! `thread_nominal > hole diameter` is required.

use super::*;
use cad_db::{DbEntity, DbObject, EntityRenderAttributes};
use cad_domain::Revision;

/// Largest accepted thread nominal diameter; matches the `HOLE_MAX_DEPTH`
/// bound the grammar seam uses for lengths.
pub(super) const HOLE_MAX_THREAD_NOMINAL: f64 = 1_000_000.0;

/// The cosmetic thread circle appended to the hole transaction.
#[derive(Debug, Clone, Copy)]
pub(super) struct CosmeticThread {
    /// Hole centre on the hole's top plane.
    pub(super) center: Point3,
    /// Thread nominal (major) diameter: finite, positive, at most
    /// [`HOLE_MAX_THREAD_NOMINAL`] and larger than the main hole diameter.
    pub(super) nominal: f64,
}

/// Validate the optional `thread_nominal` before selection or kernel work.
///
/// Returns the nominal when present so the caller can build the circle on the
/// resolved hole top plane.
pub(super) fn validate_thread(input: HoleInput) -> CadResult<Option<f64>> {
    let Some(nominal) = input.thread_nominal else {
        return Ok(None);
    };
    if !(nominal.is_finite() && nominal > 0.0) {
        return Err(invalid(
            "hole.thread",
            format!("the thread nominal diameter must be finite and positive, got {nominal}"),
        ));
    }
    if nominal > HOLE_MAX_THREAD_NOMINAL {
        return Err(invalid(
            "hole.thread",
            format!(
                "the thread nominal diameter must be at most {HOLE_MAX_THREAD_NOMINAL}, \
                 got {nominal}"
            ),
        ));
    }
    if nominal <= input.diameter {
        return Err(invalid(
            "hole.thread_diameter",
            format!(
                "the thread nominal diameter must be larger than the hole diameter {}, \
                 got {nominal}",
                input.diameter
            ),
        ));
    }
    Ok(Some(nominal))
}

/// The render attributes of the cosmetic circle: sketch construction geometry.
pub(super) fn construction_attributes() -> EntityRenderAttributes {
    let mut attributes = EntityRenderAttributes::default();
    attributes.construction = true;
    attributes
}

/// The next free draw order above every model-space entity.
fn next_draw_order(drawing: &DrawingDatabase) -> i64 {
    drawing
        .model_space()
        .iter()
        .map(|entity| entity.draw_order)
        .max()
        .map(|max| max.saturating_add(1))
        .unwrap_or(0)
}

/// Build the model-space construction `CIRCLE` entity for `thread`: a fresh
/// entity id, the next model-space draw order, layer 0 and world `+Z` normal.
pub(super) fn build_circle(drawing: &mut DrawingDatabase, thread: CosmeticThread) -> DbEntity {
    let id = drawing.allocate_entity_id();
    let draw_order = next_draw_order(drawing);
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: thread.center,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: thread.nominal * 0.5,
        },
        draw_order,
    }
}
