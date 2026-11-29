#![allow(unused_imports, unused_macros)]
use super::*;

/// One stable, code-prefixed refusal for `CLIP` / `CLIPIT`.
pub(crate) fn clip_refusal(
    code: impl std::fmt::Display,
    detail: impl std::fmt::Display,
) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// The one sentence every "this object cannot be clipped" refusal shares.
pub(crate) fn not_clippable_detail(entity: u128, class: &str, type_key: &str) -> String {
    format!(
        "entity {entity} is a {class} ({type_key}); CLIP/CLIPIT clip a raster image or a \
         model-space block reference, and PDF/DGN/DWF underlay clipping has no model in this \
         build, so nothing was written"
    )
}
/// Whether a **pixel-space** ring is convex, in the exact sense the image clip
/// renderer needs.
///
/// This mirrors `cad_representation::provider::image::polygon_is_convex` — the
/// renderer fan-triangulates an image clip polygon, so only a convex ring is a
/// visible-region polygon it can fill. The rule is the same one:
///
/// * fewer than three vertices is trivially convex (the parser and
///   [`super::super::image_edit::polygon_clip`] refuse those first);
/// * consecutive **collinear** edges are allowed (a zero cross product does not
///   fix a winding sign, tolerance `1e-9 * |e1| * |e2|`);
/// * any sign change between consecutive edge cross products is a reflex vertex,
///   i.e. non-convex.
///
/// It is deliberately a plain test, not a second triangulator: the points it reads
/// are the pixel-space vertices [`super::super::image_edit::polygon_clip`] produced, so
/// the check and the write cannot disagree about the ring. Self-intersection is
/// *not* re-checked here: `polygon_clip` already refuses it
/// (`imageclip.polygon_self_intersection`) on the same pixel ring, before the
/// write.
pub(crate) fn pixel_ring_is_convex(ring: &[[f64; 2]]) -> bool {
    let count = ring.len();
    if count < 3 {
        return true;
    }
    let mut sign = 0i8;
    for index in 0..count {
        let a = ring[index];
        let b = ring[(index + 1) % count];
        let c = ring[(index + 2) % count];
        let e1 = (b[0] - a[0], b[1] - a[1]);
        let e2 = (c[0] - b[0], c[1] - b[1]);
        let length = e1.0.hypot(e1.1) * e2.0.hypot(e2.1);
        if length <= 0.0 {
            // A repeated vertex has no turn to classify.
            continue;
        }
        let cross = e1.0 * e2.1 - e1.1 * e2.0;
        if cross.abs() <= 1e-9 * length {
            // Collinear: allowed, does not fix the winding sign.
            continue;
        }
        let direction = if cross > 0.0 { 1 } else { -1 };
        if sign == 0 {
            sign = direction;
        } else if sign != direction {
            return false;
        }
    }
    true
}
/// Whether any selected boundary entity carries a curved segment (an `ARC` or a
/// non-zero polyline bulge), i.e. whether the ring was chord-approximated.
pub(crate) fn boundary_has_arcs(boundary: &[DbEntity]) -> bool {
    boundary.iter().any(|entity| match &entity.geometry {
        SemanticGeometry::Arc { .. } => true,
        SemanticGeometry::Polyline { bulges, .. } => {
            bulges.iter().any(|bulge| bulge.abs() >= 1e-12)
        }
        _ => false,
    })
}
/// The distinct class names of the boundary entities, for the diagnostic.
pub(crate) fn boundary_kinds(boundary: &[DbEntity]) -> String {
    let mut kinds: Vec<&'static str> = Vec::new();
    for entity in boundary {
        let kind = class_name(&entity.geometry);
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    kinds.join("/")
}
/// Build the closed boundary ring of a `CLIPIT` selection.
///
/// A single closed polyline is its own ring; every other combination is stitched
/// by the shared JOIN chainer, so the tolerance and the touching rule are the
/// ones `JOIN`/`PEDIT JOIN` already use. The result must close
/// (`clipit.open_boundary`), be a simple non-degenerate ring
/// ([`crate::app_layout_geometry::validate_clip_polygon`]) and is returned with
/// the repeated closing vertex dropped (the open form every clip model stores).
pub(crate) fn boundary_ring(boundary: &[DbEntity]) -> CadResult<Vec<Point3>> {
    let (points, bulges) = match boundary {
        [one] => single_boundary_ring(one)?,
        many => chained_boundary_ring(many)?,
    };
    let mut ring = flatten_ring(&points, &bulges)?;
    // A closed polyline may store the start vertex twice; every clip model keeps
    // the open ring, so drop that trailing duplicate before validating.
    if ring.len() >= 2
        && distance(ring[0], ring[ring.len() - 1]) <= super::super::join::join_tolerance()
    {
        ring.pop();
    }
    crate::app_layout_geometry::validate_clip_polygon(&ring, "clipit")?;
    Ok(ring)
}
/// The `(points, bulges)` of a one-entity boundary.
pub(crate) fn single_boundary_ring(entity: &DbEntity) -> CadResult<(Vec<Point3>, Vec<f64>)> {
    match &entity.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            if !closed {
                return Err(clip_refusal(
                    "clipit.open_boundary",
                    format!(
                        "CLIPIT boundary entity {} is an open polyline; a clip boundary must be \
                         closed",
                        entity.id.0
                    ),
                ));
            }
            let mut bulges = bulges.clone();
            if bulges.len() < points.len() {
                bulges.resize(points.len(), 0.0);
            }
            Ok((points.clone(), bulges))
        }
        other => Err(clip_refusal(
            "clipit.open_boundary",
            format!(
                "the only selected boundary entity {} is a {}; a single LINE or ARC cannot close a \
                 clip boundary",
                entity.id.0,
                class_name(other)
            ),
        )),
    }
}
/// The `(points, bulges)` of a multi-entity boundary, stitched by the JOIN
/// chainer.
pub(crate) fn chained_boundary_ring(boundary: &[DbEntity]) -> CadResult<(Vec<Point3>, Vec<f64>)> {
    let mut pieces = Vec::with_capacity(boundary.len());
    for entity in boundary {
        if matches!(
            entity.geometry,
            SemanticGeometry::Polyline { closed: true, .. }
        ) {
            return Err(clip_refusal(
                "clipit.boundary_closed",
                format!(
                    "boundary entity {} is a closed polyline and cannot be chained with the \
                     other selected edges; select either that one closed polyline or the open \
                     edges, not both",
                    entity.id.0
                ),
            ));
        }
        pieces.push(piece_from_geometry(&entity.geometry, "clipit")?);
    }
    let mut chain = chain_pieces(pieces, "clipit")?;
    let tolerance = super::super::join::join_tolerance();
    let first = chain.points[0];
    let last = *chain.points.last().expect("a chained piece has points");
    if distance(first, last) > tolerance {
        return Err(clip_refusal(
            "clipit.open_boundary",
            format!(
                "the selected boundary entities do not close: the chain ends at ({}, {}, {}) but \
                 starts at ({}, {}, {}), {} world units apart",
                last.x,
                last.y,
                last.z,
                first.x,
                first.y,
                first.z,
                distance(first, last)
            ),
        ));
    }
    // The chain repeats the start vertex at the end; a clip ring is stored open.
    // The last remaining bulge belongs to the closing edge (`points[n-1]` back to
    // `points[0]`), so only the duplicated vertex is dropped here.
    chain.points.pop();
    Ok((chain.points, chain.bulges))
}
/// Replace every arc/bulged segment with [`CLIP_ARC_CHORDS`] chords.
///
/// A clip ring is a straight-segment polygon (that is what both stored clip
/// models are), so a selected ARC can only enter it as a declared chord
/// approximation. The chords use the same plane frame the tessellator draws the
/// arc in, so the approximation is the curve the drawing itself shows.
pub(crate) fn flatten_ring(points: &[Point3], bulges: &[f64]) -> CadResult<Vec<Point3>> {
    if points.is_empty() {
        return Err(clip_refusal(
            "clipit.degenerate_boundary",
            "the selected boundary entities produced no vertices",
        ));
    }
    if bulges.iter().all(|bulge| bulge.abs() < 1e-12) {
        return Ok(points.to_vec());
    }
    let normal = cad_geometry::polyline_plane_normal(points);
    let count = points.len();
    let mut ring: Vec<Point3> = Vec::with_capacity(count + CLIP_ARC_CHORDS);
    for (index, point) in points.iter().enumerate() {
        ring.push(*point);
        let bulge = bulges.get(index).copied().unwrap_or(0.0);
        if bulge.abs() < 1e-12 {
            continue;
        }
        let next = points[(index + 1) % count];
        let Some(SemanticGeometry::Arc {
            center,
            normal: arc_normal,
            radius,
            start,
            sweep,
        }) = bulge_arc_geometry(*point, next, bulge, normal)
        else {
            return Err(clip_refusal(
                "clipit.degenerate_boundary",
                format!(
                    "the bulged boundary segment ({}, {}, {}) -> ({}, {}, {}) has no circular arc \
                     in the boundary plane",
                    point.x, point.y, point.z, next.x, next.y, next.z
                ),
            ));
        };
        for step in 1..CLIP_ARC_CHORDS {
            let angle = start + sweep * (step as f64) / (CLIP_ARC_CHORDS as f64);
            ring.push(arc_point(center, arc_normal, radius, angle));
        }
    }
    Ok(ring)
}
