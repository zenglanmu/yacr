//! Resolution of the `SLICE` `Object` / `Surface` cutting plane from one picked
//! reference.
//!
//! `Object` picks one whole planar 2D object — a `CIRCLE`, `ARC`, `ELLIPSE` or
//! a `POLYLINE` whose vertices are all finite, coplanar and not all collinear —
//! and reads its supporting plane from the geometry: the centre and normal for
//! the curves, or the first vertex and the first non-collinear cross product
//! for a polyline (which is then checked for coplanarity of **every** vertex).
//! A single `LINE`, a collinear/fewer-than-three-vertex polyline and every
//! other geometry are refused by name: they do not define a unique plane.
//!
//! `Surface` picks one **face sub-element** (`brep:face:<shell>/<face>`) of one
//! top-level `Body3d` carrying an exact B-Rep; the face must be a
//! `BrepSurface::Plane`. The plane origin and outward normal are mapped to
//! world space exactly like `WALLBYFACE`/`HOLE FACE`/`resolve_mate_ref`: the
//! body placement is applied to the origin and to the (negated when
//! `face.reversed`) surface normal, which is renormalised. A whole-entity pick
//! (no face sub-element), a non-`brep:face:` key (a mesh face or edge key), a
//! malformed key, a missing shell/face, a non-body row, a body without an
//! exact B-Rep and a non-planar face are all refused by name.
//!
//! Every refusal is a named `InvalidInput` (`slice.object_*` / `slice.surface_*`
//! / the shared `slice.pick_*` ref checks) and leaves the drawing untouched:
//! this module only reads geometry and never writes.

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{
    BrepPlacement, BrepSurface, CadError, CadResult, DocumentId, Point3, SelectionRef,
    SemanticGeometry,
};

use crate::draw_tool::SlicePlane;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn normalized(v: Point3) -> Option<Point3> {
    let length = v.x.hypot(v.y).hypot(v.z);
    (length.is_finite() && length > 1e-12).then(|| Point3 {
        x: v.x / length,
        y: v.y / length,
        z: v.z / length,
    })
}

fn finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

/// The human name of one geometry kind, for the `slice.object_unsupported`
/// message (never a translated UI string).
fn geometry_kind(geometry: &SemanticGeometry) -> &'static str {
    match geometry {
        SemanticGeometry::Line { .. } => "LINE",
        SemanticGeometry::Polyline { .. } => "POLYLINE",
        SemanticGeometry::Circle { .. } => "CIRCLE",
        SemanticGeometry::Arc { .. } => "ARC",
        SemanticGeometry::Ellipse { .. } => "ELLIPSE",
        SemanticGeometry::Spline { .. } => "SPLINE",
        SemanticGeometry::Point(_) => "POINT",
        SemanticGeometry::Mesh(_) => "MESH",
        SemanticGeometry::Body3d(_) => "3D body",
        SemanticGeometry::Insert { .. } => "INSERT block reference",
        SemanticGeometry::Text { .. } => "TEXT",
        SemanticGeometry::Shape { .. } => "SHAPE",
        SemanticGeometry::Compound(_) => "compound",
        SemanticGeometry::Dimension(_) => "DIMENSION",
        SemanticGeometry::Hatch(_) => "HATCH",
        SemanticGeometry::MultiLeader(_) => "MULTILEADER",
        SemanticGeometry::Table(_) => "TABLE",
        SemanticGeometry::Image { .. } => "IMAGE",
        SemanticGeometry::Mask { .. } => "mask",
        SemanticGeometry::AttributeDefinition(_) => "ATTDEF",
        SemanticGeometry::PointCloud { .. } => "point cloud",
        SemanticGeometry::Opaque { .. } => "opaque entity",
    }
}

/// Resolve the cutting plane one `Object` / `Surface` pick names, in world
/// space: `(origin, unit normal)`.
///
/// `drawing` and `document` are the target document (the picked reference must
/// belong to it); `plane` must be `Object` or `Surface`. The returned normal is
/// the picked object's/face's own orientation — the command uses both
/// half-spaces, so the sign only labels which half is "positive" and the
/// canonical three-point construction preserves it.
pub fn slice_plane_pick_frame(
    drawing: &DrawingDatabase,
    document: DocumentId,
    plane: SlicePlane,
    pick: &SelectionRef,
) -> CadResult<(Point3, Point3)> {
    if !plane.takes_pick() {
        return Err(invalid(
            "slice.plane",
            format!(
                "the {} cutting plane is defined by free points, not by a picked object",
                plane.key()
            ),
        ));
    }
    if pick.document != document {
        return Err(invalid(
            "slice.pick_foreign_document",
            "the picked cutting-plane object belongs to another document",
        ));
    }
    if !pick.instance.0.is_empty() {
        return Err(invalid(
            "slice.pick_not_addressable",
            "the picked cutting-plane object is a block member; pick a top-level planar object or face",
        ));
    }
    let entity = drawing.entity(pick.entity).ok_or_else(|| {
        invalid(
            "slice.pick_missing",
            format!("entity {} does not exist any more", pick.entity.0),
        )
    })?;
    match plane {
        SlicePlane::Object => object_plane(entity, pick),
        SlicePlane::Surface => surface_plane(entity, pick),
        _ => unreachable!("only Object and Surface take an entity pick"),
    }
}

/// The plane of one whole planar 2D object.
fn object_plane(entity: &DbEntity, pick: &SelectionRef) -> CadResult<(Point3, Point3)> {
    if pick.sub_element.is_some() {
        return Err(invalid(
            "slice.object_selection",
            format!(
                "the Object option takes a whole planar 2D object, not the sub-element {:?} of \
                 entity {}; use Surface for a face",
                pick.sub_element.as_ref().map(|sub| sub.source_key.as_str()),
                entity.id.0
            ),
        ));
    }
    match &entity.geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            if !(radius.is_finite() && *radius > 0.0) {
                return Err(invalid(
                    "slice.object_degenerate",
                    format!(
                        "the picked CIRCLE on entity {} has no positive finite radius",
                        entity.id.0
                    ),
                ));
            }
            curve_frame(*center, *normal, "CIRCLE", entity.id.0)
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            ..
        } => {
            if !(radius.is_finite() && *radius > 0.0) {
                return Err(invalid(
                    "slice.object_degenerate",
                    format!(
                        "the picked ARC on entity {} has no positive finite radius",
                        entity.id.0
                    ),
                ));
            }
            curve_frame(*center, *normal, "ARC", entity.id.0)
        }
        SemanticGeometry::Ellipse { center, normal, .. } => {
            curve_frame(*center, *normal, "ELLIPSE", entity.id.0)
        }
        SemanticGeometry::Polyline { points, .. } => polyline_plane(points, entity.id.0),
        SemanticGeometry::Line { .. } => Err(invalid(
            "slice.object_no_plane",
            format!(
                "entity {} is a single LINE; one straight line does not define a cutting plane \
                 (pick a CIRCLE, ARC, ELLIPSE or planar POLYLINE, or use 3points/Zaxis)",
                entity.id.0
            ),
        )),
        other => Err(invalid(
            "slice.object_unsupported",
            format!(
                "entity {} is a {}; the Object option supports a CIRCLE, ARC, ELLIPSE or planar \
                 POLYLINE as the cutting plane",
                entity.id.0,
                geometry_kind(other)
            ),
        )),
    }
}

/// The centre/normal plane of one circular or elliptical curve object.
fn curve_frame(
    center: Point3,
    normal: Point3,
    kind: &str,
    entity: u128,
) -> CadResult<(Point3, Point3)> {
    if !finite(center) {
        return Err(invalid(
            "slice.object_degenerate",
            format!("the picked {kind} on entity {entity} has a non-finite centre"),
        ));
    }
    let normal = normalized(normal).ok_or_else(|| {
        invalid(
            "slice.object_degenerate",
            format!("the picked {kind} on entity {entity} has no usable plane normal"),
        )
    })?;
    Ok((center, normal))
}

/// The plane of a polyline: at least three finite vertices, not all collinear,
/// and **every** vertex within tolerance of the plane through the first
/// non-collinear triple.
fn polyline_plane(points: &[Point3], entity: u128) -> CadResult<(Point3, Point3)> {
    if points.iter().any(|point| !finite(*point)) {
        return Err(invalid(
            "slice.object_degenerate",
            format!("the picked POLYLINE on entity {entity} has a non-finite vertex"),
        ));
    }
    if points.len() < 3 {
        return Err(invalid(
            "slice.object_no_plane",
            format!(
                "the picked POLYLINE on entity {entity} has {} vertex/vertices; at least three \
                 non-collinear vertices are needed to define a cutting plane",
                points.len()
            ),
        ));
    }
    let origin = points[0];
    let mut normal: Option<Point3> = None;
    'search: for i in 1..points.len() {
        for j in (i + 1)..points.len() {
            if let Some(candidate) =
                normalized(cross(sub(points[i], origin), sub(points[j], origin)))
            {
                normal = Some(candidate);
                break 'search;
            }
        }
    }
    let normal = normal.ok_or_else(|| {
        invalid(
            "slice.object_no_plane",
            format!(
                "all vertices of the picked POLYLINE on entity {entity} are collinear; they do \
                 not define a cutting plane"
            ),
        )
    })?;
    let mut extent = 0.0_f64;
    for point in points {
        let delta = sub(*point, origin);
        extent = extent.max(delta.x.hypot(delta.y).hypot(delta.z));
    }
    let tolerance = 1e-9 * (1.0 + extent);
    for point in points {
        let distance = dot(sub(*point, origin), normal).abs();
        if !distance.is_finite() || distance > tolerance {
            return Err(invalid(
                "slice.object_not_coplanar",
                format!(
                    "the picked POLYLINE on entity {entity} is not planar: a vertex lies \
                     {distance:.6e} off the plane through its first non-collinear vertices \
                     (tolerance {tolerance:.6e})"
                ),
            ));
        }
    }
    Ok((origin, normal))
}

/// The plane of one planar B-Rep face sub-element of an exact body.
fn surface_plane(entity: &DbEntity, pick: &SelectionRef) -> CadResult<(Point3, Point3)> {
    let key = pick
        .sub_element
        .as_ref()
        .map(|sub| sub.source_key.as_str())
        .ok_or_else(|| {
            invalid(
                "slice.surface_no_face",
                format!(
                    "the pick resolved to the whole entity {} with no face sub-element; the \
                     Surface option needs a planar face (brep:face:<shell>/<face>)",
                    entity.id.0
                ),
            )
        })?;
    let rest = key.strip_prefix("brep:face:").ok_or_else(|| {
        invalid(
            "slice.surface_not_face",
            format!(
                "the picked sub-element {key:?} is not a B-rep face (brep:face:<shell>/<face>); \
                 mesh faces and edge keys are not cutting planes"
            ),
        )
    })?;
    let Some((shell_text, face_text)) = rest.split_once('/') else {
        return Err(invalid(
            "slice.surface_invalid_key",
            format!("the face sub-element key {key:?} does not spell brep:face:<shell>/<face>"),
        ));
    };
    let (Ok(shell_id), Ok(face_id)) = (shell_text.parse::<u32>(), face_text.parse::<u32>()) else {
        return Err(invalid(
            "slice.surface_invalid_key",
            format!("the face sub-element key {key:?} has a non-numeric shell/face id"),
        ));
    };
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            "slice.surface_not_face",
            format!(
                "entity {} is not a 3D body; the Surface option needs a B-rep face of an exact \
                 body",
                entity.id.0
            ),
        ));
    };
    let brep = body.exact_brep().ok_or_else(|| {
        invalid(
            "slice.surface_no_exact",
            format!(
                "body {} has no exact B-Rep; the plane of its face is not known",
                entity.id.0
            ),
        )
    })?;
    let shell = brep
        .shells
        .iter()
        .find(|shell| shell.id == shell_id)
        .ok_or_else(|| {
            invalid(
                "slice.surface_not_face",
                format!("the selected shell {shell_id} does not exist in the body's B-Rep"),
            )
        })?;
    let face = shell
        .faces
        .iter()
        .find(|face| face.id == face_id)
        .ok_or_else(|| {
            invalid(
                "slice.surface_not_face",
                format!("the selected face {face_id} does not exist in shell {shell_id}"),
            )
        })?;
    let BrepSurface::Plane { origin, normal, .. } = &face.surface else {
        return Err(invalid(
            "slice.surface_not_planar",
            format!(
                "face {face_id} of shell {shell_id} on entity {} is not planar; the Surface \
                 option needs a planar face",
                entity.id.0
            ),
        ));
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    // Outward convention, matching WALLBYFACE / HOLE FACE / resolve_mate_ref:
    // the placement-mapped surface normal, negated when the face is reversed.
    let local = if face.reversed {
        Point3 {
            x: -normal.x,
            y: -normal.y,
            z: -normal.z,
        }
    } else {
        *normal
    };
    let world_normal = normalized(placement.apply_direction(local)).ok_or_else(|| {
        invalid(
            "slice.surface_degenerate",
            format!(
                "the selected face normal on entity {} is not a usable direction",
                entity.id.0
            ),
        )
    })?;
    let world_origin = placement.apply(*origin);
    if !finite(world_origin) {
        return Err(invalid(
            "slice.surface_degenerate",
            format!(
                "the selected face plane origin on entity {} is not finite",
                entity.id.0
            ),
        ));
    }
    Ok((world_origin, world_normal))
}
