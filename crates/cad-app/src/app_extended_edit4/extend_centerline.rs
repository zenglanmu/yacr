#![allow(unused_imports, unused_macros)]
use super::*;

/// Apply `CENTERLINE`'s `EXTENSION` (outward) and `GAP` (inward) to the midway
/// line: both ends move by `extension - gap` along the line direction, so the
/// span grows by `2 × (extension - gap)`.
pub(crate) fn extend_centerline(
    line: &mut SemanticGeometry,
    extension: f64,
    gap: f64,
) -> CadResult<()> {
    let SemanticGeometry::Line { start, end } = line else {
        return Err(CadError::Invariant(
            "CENTERLINE lost its midway LINE before the option adjustment".into(),
        ));
    };
    let direction = sub(*end, *start);
    let span = length(direction);
    if span <= PARALLEL_TOLERANCE {
        return Err(invalid(
            "centerline",
            "degenerate",
            "the midway centreline has zero length",
        ));
    }
    let net = extension - gap;
    if !net.is_finite() {
        return Err(invalid(
            "centerline",
            "invalid_option",
            "the CENTERLINE extension becomes non-finite",
        ));
    }
    let step = scale(scale(direction, 1.0 / span), net);
    let new_start = sub(*start, step);
    let new_end = point_add(*end, step);
    // Both ends move outward by `net`, so the signed span is `span + 2*net`.
    // A negative or zero result means the gap consumed (and would invert) the
    // line; refusing here avoids storing a backwards LINE.
    if span + 2.0 * net <= PARALLEL_TOLERANCE {
        return Err(invalid(
            "centerline",
            "degenerate",
            "the CENTERLINE gap consumes the whole maintained span",
        ));
    }
    *start = new_start;
    *end = new_end;
    Ok(())
}
/// The colour index used by `CDORDER` (0 = ByBlock, 256 = non-palette true
/// colour, 7 = the default when a layer carries no row).
pub(crate) fn color_index(drawing: &DrawingDatabase, entity: &DbEntity) -> u16 {
    match drawing.entity_render_attributes(entity.id).color {
        EntityColor::ByBlock => 0,
        EntityColor::Explicit(rgb) => aci_for_rgb(rgb).unwrap_or(256),
        EntityColor::ByLayer => drawing
            .layer_attributes_ref(entity.layer)
            .and_then(|attributes| {
                attributes
                    .color
                    .aci
                    .map(u16::from)
                    .or_else(|| aci_for_rgb(attributes.color.rgb))
            })
            .unwrap_or(7),
    }
}
