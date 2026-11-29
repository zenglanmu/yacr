#![allow(unused_imports, unused_macros)]
use super::*;

/// A spherical face: only a full sphere is mapped, as a loop-less face.
///
/// The axis needs no check here: [`surface::to_brep`] only returns a
/// `BrepSurface::Sphere` from a record frame whose `z = x × y` is a unit axis
/// (the same check the kernel makes), so `pole` is already usable.
pub(crate) fn sphere_loops(
    record: &Record,
    face: &Face,
    center: Point3,
    radius: f64,
    pole: Point3,
) -> Result<Vec<BrepLoop>, LiftRefusal> {
    if !radius.is_finite() || radius <= 0.0 {
        return Err(LiftRefusal::unsupported(format!(
            "a sphere record with radius {radius} cannot be mapped"
        )));
    }
    let axis = normalize(pole);
    let north = add(center, mul(axis, radius));
    let south = sub(center, mul(axis, radius));
    let limit = tolerance(radius);
    let uses = EdgeUses::of(record, face)?;
    for (_, edge, _) in &uses.edges {
        for &vertex in &edge.vertices {
            let stored = record.vertices.get(vertex as usize).ok_or_else(|| {
                LiftRefusal::unsupported(format!("an edge references missing vertex {vertex}"))
            })?;
            let p = point(stored.point);
            if length(sub(p, north)) > limit && length(sub(p, south)) > limit {
                return Err(LiftRefusal::unsupported(
                    "a trimmed spherical face is not mapped in P1; only a full sphere is",
                ));
            }
        }
    }
    Ok(Vec::new())
}
/// A toroidal face: only a **ring** torus (`major > minor > 0`) is mapped, as a
/// loop-less face.
///
/// The neutral torus is sampled as a ring; a record whose tube reaches or
/// crosses its axis (`major <= minor`) is a spindle/horn torus, a different
/// shape, so it is refused instead of being drawn as a ring.
pub(crate) fn torus_loops(
    record: &Record,
    face: &Face,
    major_radius: f64,
    minor_radius: f64,
) -> Result<Vec<BrepLoop>, LiftRefusal> {
    if !(major_radius.is_finite()
        && minor_radius.is_finite()
        && minor_radius > 0.0
        && major_radius > minor_radius)
    {
        return Err(LiftRefusal::unsupported(format!(
            "a torus with major radius {major_radius} and minor radius {minor_radius} is not a \
             ring torus; the neutral model cannot draw it"
        )));
    }
    let uses = EdgeUses::of(record, face)?;
    for (_, edge, _) in &uses.edges {
        if !curve::closed(edge) {
            return Err(LiftRefusal::unsupported(
                "a trimmed toroidal face is not mapped in P1; only a full torus is",
            ));
        }
    }
    Ok(Vec::new())
}
