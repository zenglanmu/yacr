#![allow(unused_imports, unused_macros)]
use super::*;

/// Reject a reflection for a kind whose parameterisation would reverse.
///
/// The requirement is that a flip is either represented honestly or refused;
/// for `Arc`/`Ellipse`/`Text` this build refuses rather than risk an inverted
/// sweep or a silently unreflected text run (ADR 0019 decision B: the flat-text
/// domain has no reflection).
pub(crate) fn require_orientation_preserving(transform: &Transform3, what: &str) -> CadResult<()> {
    if transform.determinant() < 0.0 {
        return Err(CadError::Unsupported(format!(
            "transform of {what} would mirror it; a reflected {what} is not \
             represented by this build and is refused rather than dropped"
        )));
    }
    Ok(())
}
/// Whether all three coordinates of `point` are finite.
///
/// [`transform_is_finite`] only judges the matrix; a finite matrix applied to a
/// finite point can still overflow to infinity, so a transform that must return
/// an exact, evaluable image checks the result too.
pub(crate) fn finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
pub(crate) fn uniform_scale(transform: &Transform3) -> f64 {
    let m = &transform.matrix;
    let sx = (m[0][0] * m[0][0] + m[1][0] * m[1][0] + m[2][0] * m[2][0]).sqrt();
    let sy = (m[0][1] * m[0][1] + m[1][1] * m[1][1] + m[2][1] * m[2][1]).sqrt();
    let sz = (m[0][2] * m[0][2] + m[1][2] * m[1][2] + m[2][2] * m[2][2]).sqrt();
    ((sx + sy + sz) / 3.0).max(1e-12)
}
/// Map a mesh's points and rotate + renormalise its normals.
///
/// Shared by the standalone `Mesh` arm and a body's display cache so the two
/// cannot drift.
///
/// Every other field is spelled out deliberately: `uvs`, `texture` and `pbr`
/// belong to the surface/material, not to the placement (ADR-0038 D1/D9,
/// ADR-0039 D1), so a move/rotate/mirror carries them unchanged — a mirror does
/// **not** flip U, which is the documented convention. Forgetting one would make a
/// textured/PBR mesh lose its material after any edit, so a new `Mesh` field must
/// be added here explicitly rather than inherited from a clone.
pub(crate) fn transform_mesh(mesh: &Mesh, transform: &Transform3) -> Mesh {
    Mesh {
        vertices: mesh
            .vertices
            .iter()
            .map(|p| transform.apply_point(*p))
            .collect(),
        normals: mesh
            .normals
            .iter()
            .map(|n| normalize(apply_vector(transform, *n)))
            .collect(),
        triangles: mesh.triangles.clone(),
        face_sources: mesh.face_sources.clone(),
        colors: mesh.colors.clone(),
        uvs: mesh.uvs.clone(),
        texture: mesh.texture.clone(),
        pbr: mesh.pbr.clone(),
    }
}
/// Compose a similarity transform onto a body's placement.
///
/// A placement is `y = s·B·p + t` with `B = Mᵀ` (the ACIS row-vector
/// convention). For a similarity `L = σ·R` (`R` orthogonal, possibly a
/// reflection) the composition `L·(s·B·p + t) + u` is `s'·B'·p + t'` with
/// `s' = s·σ`, `B' = R·B`, `t' = L·t + u`, i.e. `M' = M·Rᵀ` and the shell data
/// stays untouched. The caller has already established that the transform is a
/// similarity.
///
/// Tolerances are **model-space** lengths and the model coordinates are not
/// touched here (only the placement that maps them to world), so they stay put:
/// scaling them here as well would scale them twice, because baking the composed
/// placement into a record scales geometry *and* tolerance by `s'`. Only
/// [`cad_kernel_solidcore`'s `bake`] scales them.
pub(crate) fn transform_brep(brep: &BrepData, transform: &Transform3) -> BrepData {
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    BrepData {
        shells: brep.shells.clone(),
        // Composition lives in `cad-domain` so the geometry engine and the
        // database path cannot drift.
        placement: Some(placement.composed_with(transform)),
        tolerance: brep.tolerance,
        kernel_record: None,
    }
}
pub(crate) fn mapped_normal(transform: &Transform3, normal: Point3) -> Point3 {
    let mapped = apply_vector(transform, normal);
    if length(mapped) < 1e-12 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    } else {
        normalize(mapped)
    }
}
/// Free function so the Arc arm can reconstruct the source start point from the
/// stored parameter without duplicating the frame convention.
pub(crate) fn arc_point(center: Point3, radius: f64, angle: f64, u: Point3, v: Point3) -> Point3 {
    add(
        center,
        add(
            scale(u, radius * angle.cos()),
            scale(v, radius * angle.sin()),
        ),
    )
}
