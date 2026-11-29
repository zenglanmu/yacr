#![allow(unused_imports, unused_macros)]
use super::*;

/// One stable, code-prefixed refusal for `XCLIP`.
pub(crate) fn xclip_refusal(
    code: impl std::fmt::Display,
    detail: impl std::fmt::Display,
) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// The refusal for a boundary the render path cannot map to a world region.
///
/// `Polygon` and `Rotation` are the **axis-aligned oracle**'s answers, not
/// degradations: a polygon boundary and a rotated/sheared rectangle are both
/// rendered regions now, so [`block_clip_boundary`] never returns them and these
/// two arms exist only so the exhaustive match stays honest about that
/// distinction.
pub(crate) fn xclip_boundary_refusal(rejection: BlockClipRejection) -> CadError {
    match rejection {
        BlockClipRejection::Rotation => xclip_refusal(
            "xclip.rotation_unsupported_internal",
            "the block-local rectangle maps to a rotated or sheared world quad; that quad is a \
             renderable region, so this answer is not a refusal and no boundary was written",
        ),
        BlockClipRejection::Polygon => xclip_refusal(
            "xclip.polygon_unsupported_internal",
            "the boundary is a polygon; polygons are renderable regions, so this answer is not a \
             refusal and no boundary was written",
        ),
        BlockClipRejection::NonXyPlane => xclip_refusal(
            "xclip.non_xy_plane",
            "the block-local boundary does not map onto a plane parallel to world XY; the \
             representation clippers cut in world XY, so a tilted boundary has no region they \
             can express and nothing was written",
        ),
        BlockClipRejection::Degenerate => xclip_refusal(
            "xclip.degenerate_transform",
            "the INSERT transform is singular/non-finite or the mapped boundary has a repeated \
             vertex or no area, so nothing was written",
        ),
        BlockClipRejection::Inverted => xclip_refusal(
            "xclip.invert_not_renderable",
            "an inverted clip region keeps the unbounded outside of its boundary, which has no \
             region polygon in this build, so nothing was written",
        ),
        BlockClipRejection::Arity => xclip_refusal(
            "xclip.degenerate_polygon",
            "the block-local boundary has fewer than three points, so it is not a region and \
             nothing was written",
        ),
        BlockClipRejection::SelfIntersecting => xclip_refusal(
            "xclip.self_intersecting",
            "the block-local boundary crosses or touches itself, so it has no well-defined \
             interior and nothing was written",
        ),
    }
}
/// The `xclip.*` code one ring-validation refusal maps to.
///
/// The validator's own codes are the shared `viewport.*` family; this command's
/// contract keeps its `xclip.*` spelling, so the two stable code sets stay one
/// statement about the same rule.
pub(crate) fn xclip_polygon_refusal_code(code: &str) -> &'static str {
    match code {
        cad_representation::viewport_reason::POLYGON_SELF_INTERSECTING => "xclip.self_intersecting",
        cad_representation::viewport_reason::POLYGON_NON_PLANAR => "xclip.non_coplanar",
        _ => "xclip.degenerate_polygon",
    }
}
/// The stored depth band of an optional clip (`None` when there is no clip).
///
/// Used to carry the band across a boundary redefinition: a stored pair is
/// already validated, so re-applying it cannot fail.
pub(crate) fn current_depth(clip: &Option<BlockClip>) -> (Option<f64>, Option<f64>) {
    match clip {
        Some(clip) => (clip.front_clip, clip.back_clip),
        None => (None, None),
    }
}
/// One phrase stating a stored clip's depth band.
///
/// An absent side prints as `-inf`/`inf` because that is what it means: that side
/// of the band is unbounded, not zero. `no depth band` is the historical 2D
/// boundary, which every clip without groups 40/41 (and every clip stored before
/// clip depth existed) carries.
pub(crate) fn depth_note(clip: &BlockClip) -> String {
    match (clip.front_clip, clip.back_clip) {
        (None, None) => ", no depth band".to_string(),
        (front, back) => format!(
            ", depth band block-local z {}..{}",
            front.map_or("-inf".to_string(), |value| value.to_string()),
            back.map_or("inf".to_string(), |value| value.to_string())
        ),
    }
}
/// One short note describing why a stored boundary is not rendered.
pub(crate) fn xclip_rejection_note(rejection: BlockClipRejection) -> &'static str {
    match rejection {
        BlockClipRejection::Polygon => "rendered as a polygonal region (oracle answer only)",
        BlockClipRejection::Rotation => "rendered as the rotated quad (oracle answer only)",
        BlockClipRejection::NonXyPlane => "stored but not renderable (non-XY block plane)",
        BlockClipRejection::Degenerate => "stored but not renderable (degenerate transform)",
        BlockClipRejection::Inverted => "stored but not renderable (inverted)",
        BlockClipRejection::Arity => "stored but not renderable (fewer than three points)",
        BlockClipRejection::SelfIntersecting => "stored but not renderable (self-intersecting)",
    }
}
/// The world-space region a stored boundary maps to, as one report phrase.
///
/// A rectangle keeps its historical `world rect (…)..(…)` wording so an existing
/// reader cannot be surprised; every other shape names the ring it really is.
pub(crate) fn xclip_region_note(region: &WorldRectBoundary) -> String {
    if let Some((min, max)) = region.as_rect() {
        return format!(
            "world rect ({}, {})..({}, {})",
            min[0], min[1], max[0], max[1]
        );
    }
    match region.pieces() {
        [only] => format!(
            "world {}-point clip ring (concave/rotated boundaries included)",
            only.boundary().len()
        ),
        pieces => format!("world clip region of {} disjoint pieces", pieces.len()),
    }
}
/// Refuse an `ON`/`OFF` that has no stored boundary to switch.
pub(crate) fn xclip_no_boundary(entity: u128, option: &str) -> CadError {
    xclip_refusal(
        "xclip.no_boundary",
        format!(
            "XCLIP {option}: INSERT {entity} has no stored clip boundary; use \
             `XCLIP RECT …` or `XCLIP POLY …` first"
        ),
    )
}
/// Require the INSERT transform to be a finite, invertible **plan** transform.
///
/// A block clipped in its own XY plane is only meaningful in world space when
/// the reference maps that plane onto a plane parallel to world XY; a tilted
/// (3D-rotated) reference has no world rectangle to clip against. This is the
/// same rule [`block_clip_rect`] applies to the boundary itself.
pub(crate) fn xclip_plan_transform(transform: &Transform3) -> CadResult<()> {
    if transform.inverse().is_none() {
        return Err(xclip_refusal(
            "xclip.degenerate_transform",
            "the INSERT transform is singular or non-finite, so a block-local clip cannot be \
             mapped to world space; nothing was written",
        ));
    }
    let normal = transform.apply_vector(Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    });
    let length = normal.x.hypot(normal.y).hypot(normal.z);
    if !length.is_finite() || length <= 1e-12 {
        return Err(xclip_refusal(
            "xclip.degenerate_transform",
            "the INSERT transform maps the block's Z axis to zero length; nothing was written",
        ));
    }
    let tolerance = 1e-9 * length.max(1.0);
    if normal.x.abs() > tolerance || normal.y.abs() > tolerance {
        return Err(xclip_refusal(
            "xclip.non_xy_plane",
            format!(
                "the INSERT transform tilts the block plane (its Z axis maps to ({}, {}, {})); a \
                 block-local clip needs a plane parallel to world XY, so nothing was written",
                normal.x, normal.y, normal.z
            ),
        ));
    }
    Ok(())
}
