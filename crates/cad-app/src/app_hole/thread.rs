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
//! Validation runs before selection or any kernel work. When `thread_standard`
//! names a standard metric coarse or fine thread (`M3`, `M3x0.35`, `M4`,
//! `M4x0.5`, `M5`, `M5x0.5`, `M6`, `M6x0.75`, `M8`, `M8x1`, `M10`,
//! `M10x1.25`, `M12`, `M12x1.25`, `M14x1.5`, `M16`, `M16x1.5`, `M18x1.5`,
//! `M20` or `M20x1.5`), the name is resolved against [`METRIC_THREADS`]
//! (unknown or damaged strings are `hole.thread`) and the main hole `diameter`
//! must equal that standard's tap-drill diameter within `1e-6`
//! (`hole.thread_standard`). Only then does the existing nominal validation
//! run: a non-finite or non-positive nominal (or one above
//! [`HOLE_MAX_THREAD_NOMINAL`]) is `hole.thread`; a nominal not larger than the
//! main hole diameter is `hole.thread_diameter`. The counterbore/countersink
//! mouth diameter is not the main hole diameter and does not enter that
//! comparison: only `thread_nominal > hole diameter` is required. A numeric
//! `THREAD <nominal>` has `thread_standard == None` and keeps the old checks
//! (no tap-drill validation).

use super::*;
use cad_db::{DbEntity, DbObject, EntityRenderAttributes};
use cad_domain::Revision;

/// Largest accepted thread nominal diameter; matches the `HOLE_MAX_DEPTH`
/// bound the grammar seam uses for lengths.
pub(super) const HOLE_MAX_THREAD_NOMINAL: f64 = 1_000_000.0;

/// One ISO metric thread: the designation, nominal (major) diameter, pitch
/// (coarse for the bare `M<d>` names, fine for the `M<d>x<pitch>` names) and
/// tap-drill diameter, in millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct MetricThread {
    /// Canonical designation: `M` uppercase and the pitch separator `x`
    /// lowercase (`M6`, `M8x1`).
    pub(super) name: &'static str,
    /// Nominal (major) diameter: also the cosmetic circle diameter.
    /// Documented for the table; the grammar already stores the nominal in
    /// `thread_nominal` and the host only reads `name`/`tap_drill`.
    #[allow(dead_code)]
    pub(super) nominal: f64,
    /// ISO metric pitch (documented; never enters the validation).
    #[allow(dead_code)]
    pub(super) pitch: f64,
    /// Tap-drill hole diameter required for this standard.
    pub(super) tap_drill: f64,
}

/// The supported ISO metric coarse and fine thread table (the single Rust
/// source; the front-end `METRIC_THREADS` in
/// `apps/desktop-ui/src/domains/mechanical/hole.ts` mirrors it for the panel and
/// the grammar resolves only the nominal). The bare `M<d>` entries are the
/// coarse threads, the `M<d>x<pitch>` entries the common fine threads; each
/// `tap_drill` is the common metric tap-drill diameter for that designation.
pub(super) const METRIC_THREADS: [MetricThread; 20] = [
    MetricThread {
        name: "M3",
        nominal: 3.0,
        pitch: 0.5,
        tap_drill: 2.5,
    },
    MetricThread {
        name: "M3x0.35",
        nominal: 3.0,
        pitch: 0.35,
        tap_drill: 2.7,
    },
    MetricThread {
        name: "M4",
        nominal: 4.0,
        pitch: 0.7,
        tap_drill: 3.3,
    },
    MetricThread {
        name: "M4x0.5",
        nominal: 4.0,
        pitch: 0.5,
        tap_drill: 3.5,
    },
    MetricThread {
        name: "M5",
        nominal: 5.0,
        pitch: 0.8,
        tap_drill: 4.2,
    },
    MetricThread {
        name: "M5x0.5",
        nominal: 5.0,
        pitch: 0.5,
        tap_drill: 4.5,
    },
    MetricThread {
        name: "M6",
        nominal: 6.0,
        pitch: 1.0,
        tap_drill: 5.0,
    },
    MetricThread {
        name: "M6x0.75",
        nominal: 6.0,
        pitch: 0.75,
        tap_drill: 5.2,
    },
    MetricThread {
        name: "M8",
        nominal: 8.0,
        pitch: 1.25,
        tap_drill: 6.8,
    },
    MetricThread {
        name: "M8x1",
        nominal: 8.0,
        pitch: 1.0,
        tap_drill: 7.0,
    },
    MetricThread {
        name: "M10",
        nominal: 10.0,
        pitch: 1.5,
        tap_drill: 8.5,
    },
    MetricThread {
        name: "M10x1.25",
        nominal: 10.0,
        pitch: 1.25,
        tap_drill: 8.8,
    },
    MetricThread {
        name: "M12",
        nominal: 12.0,
        pitch: 1.75,
        tap_drill: 10.2,
    },
    MetricThread {
        name: "M12x1.25",
        nominal: 12.0,
        pitch: 1.25,
        tap_drill: 10.8,
    },
    MetricThread {
        name: "M14x1.5",
        nominal: 14.0,
        pitch: 1.5,
        tap_drill: 12.5,
    },
    MetricThread {
        name: "M16",
        nominal: 16.0,
        pitch: 2.0,
        tap_drill: 14.0,
    },
    MetricThread {
        name: "M16x1.5",
        nominal: 16.0,
        pitch: 1.5,
        tap_drill: 14.5,
    },
    MetricThread {
        name: "M18x1.5",
        nominal: 18.0,
        pitch: 1.5,
        tap_drill: 16.5,
    },
    MetricThread {
        name: "M20",
        nominal: 20.0,
        pitch: 2.5,
        tap_drill: 17.5,
    },
    MetricThread {
        name: "M20x1.5",
        nominal: 20.0,
        pitch: 1.5,
        tap_drill: 18.5,
    },
];

/// Largest accepted tap-drill diameter difference: `5` vs `5.0` and parsed
/// decimals such as `6.8` compare within this tolerance.
const TAP_DRILL_TOLERANCE: f64 = 1e-6;

/// Resolve a standard designation case-insensitively (`M`/`m` and the `x`
/// separator both match either case; the canonical name is returned).
pub(super) fn metric_thread(name: &str) -> Option<&'static MetricThread> {
    METRIC_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// The cosmetic thread circle appended to the hole transaction.
#[derive(Debug, Clone, Copy)]
pub(super) struct CosmeticThread {
    /// Hole centre on the hole's top plane.
    pub(super) center: Point3,
    /// Thread nominal (major) diameter: finite, positive, at most
    /// [`HOLE_MAX_THREAD_NOMINAL`] and larger than the main hole diameter.
    pub(super) nominal: f64,
}

/// Validate the optional `thread_standard` and `thread_nominal` before
/// selection or kernel work.
///
/// Returns the nominal when present so the caller can build the circle on the
/// resolved hole top plane.
pub(super) fn validate_thread(input: &HoleInput) -> CadResult<Option<f64>> {
    if let Some(name) = input.thread_standard.as_deref() {
        let standard = metric_thread(name).ok_or_else(|| {
            invalid(
                "hole.thread",
                format!(
                    "unknown standard metric thread `{name}`; expected M3, M3x0.35, M4, M4x0.5, \
                     M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, M10x1.25, M12, M12x1.25, M14x1.5, \
                     M16, M16x1.5, M18x1.5, M20 or M20x1.5"
                ),
            )
        })?;
        if (input.diameter - standard.tap_drill).abs() > TAP_DRILL_TOLERANCE {
            return Err(invalid(
                "hole.thread_standard",
                format!(
                    "{} needs the {:.2} tap-drill hole diameter, got {:.2}",
                    standard.name, standard.tap_drill, input.diameter
                ),
            ));
        }
    }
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
