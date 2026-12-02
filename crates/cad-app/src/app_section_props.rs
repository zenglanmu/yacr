//! `SECTIONPROPS`: section properties of the selected closed planar profiles.
//!
//! Read-only, like `MASSPROP`, but **profile-only**: a 3D body is refused by name
//! rather than routed to the mass-properties report. The arithmetic reuses the
//! `MASSPROP` region builder ([`crate::app_massprop`]) and `cad_geometry`'s exact
//! planar moments, then reports the section's area, centroid, centroidal second
//! moments, principal axes and radii of gyration in one common selection frame.
//!
//! Section and plastic moduli need the extreme fibre distance along the
//! centroidal and principal axes. A selection made **only of CIRCLE / full
//! ELLIPSE regions** (one or many disjoint/overlapping profiles) uses the exact
//! closed forms: the extreme fibre is the maximum conic support offset from the
//! combined centroid, and the plastic modulus is the exact `∫|q| dA` about the
//! equal-area axis (bisected with the exact conic cap area/moment). Its S/Z are
//! exact and carry no approximation note. The same integrator accepts **HATCH**
//! rows whose boundary loops are lines/circular arcs, **closed polylines with
//! bulge arcs**, and **analytic source edges** (`Line`/`CircularArc`/`EllipticArc`,
//! partial or full, including loops that mix circular and elliptical arcs): the
//! exact area/first/second moments come from the same line/arc boundary integrals,
//! and equal-area S/Z queries split those arcs analytically. Circles/ellipses,
//! closed polylines and arc/ellipse hatch loops can be **mixed** in one selection
//! (`sectionprops.exact`, labels `conic union`, `arc-bounded hatch`,
//! `line/arc boundary regions` or the mixed labels). Hole loops subtract by
//! nesting parity.
//! Every other selection walks the projected outline: straight polygons are
//! exact, while spline/sampled outlines keep the sampling and the summary labels
//! S/Z approximate instead of printing a guessed exact value.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_section_props_arc as seat;
use crate::app_section_props_spline as spline_seat;
use cad_domain::BoundaryEdge;
use cad_geometry::{
    arbitrary_axis, bulged_ring_moments, reexpress, PlanarInertia, PlanarMoments, PrincipalAxes,
};

use crate::app_massprop::selection_frame;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

impl Application {
    /// `SECTIONPROPS`: read the section properties of the selected profiles.
    pub(crate) fn section_props(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "sectionprops.invalid_payload",
                "SECTIONPROPS takes no payload; the selection is the input",
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(invalid(
                "sectionprops.selection",
                "SECTIONPROPS measures the selected closed planar profiles; select at least one",
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let mut entities = Vec::with_capacity(references.len());
        for reference in &references {
            if reference.document != command.document {
                return Err(invalid(
                    "sectionprops.foreign_document",
                    "the selected profile belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "sectionprops.not_addressable",
                    "SECTIONPROPS reads whole closed profile rows, never a block member or a face/edge",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "sectionprops.missing",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            let supported = matches!(
                entity.geometry,
                SemanticGeometry::Circle { .. }
                    | SemanticGeometry::Ellipse { .. }
                    | SemanticGeometry::Polyline { .. }
                    | SemanticGeometry::Spline { .. }
                    | SemanticGeometry::Hatch(_)
            );
            if !supported {
                return Err(invalid(
                    "sectionprops.not_profile",
                    format!(
                        "entity {} is not a closed planar profile (circle, ellipse, closed \
                         polyline, closed spline or hatch)",
                        entity.id.0
                    ),
                ));
            }
            entities.push(entity.clone());
        }
        let mut regions = Vec::with_capacity(entities.len());
        for entity in &entities {
            // Reuse MASSPROP's region arithmetic, but keep this command's stable
            // marker: an open or zero-area row is `sectionprops.not_profile`.
            let region = self
                .mass_region(entity)
                .map_err(|error| invalid("sectionprops.not_profile", error))?;
            regions.push((entity.id, region));
        }
        self.ensure_coplanar(&regions)?;

        let frame = selection_frame(&regions[0].1);
        let mut total = PlanarMoments::ZERO;
        let mut frame_loops: Vec<(Vec<[f64; 2]>, f64)> = Vec::new();
        let mut outline_exact = true;
        let mut diagnostics = Vec::with_capacity(regions.len() + 1);
        for (entity, region) in &regions {
            let moments = reexpress(
                region.moments,
                WorkPlane {
                    origin: region.plane_point,
                    u: region.u,
                    v: region.v,
                },
                frame,
            )
            .ok_or_else(|| {
                invalid(
                    "sectionprops.inertia_degenerate",
                    format!(
                        "entity {}'s region frame is not an orthonormal basis of the selection \
                         plane, so its second moments cannot be placed in the selection frame",
                        entity.0
                    ),
                )
            })?
            .with_positive_area();
            let centroid = moments.centroid().ok_or_else(|| {
                invalid(
                    "sectionprops.degenerate",
                    format!("entity {}'s area is zero or underflowed", entity.0),
                )
            })?;
            for (index, loop_points) in region.outline.iter().enumerate() {
                let sign = region.outline_signs.get(index).copied().unwrap_or(1.0);
                let mut projected = Vec::with_capacity(loop_points.len());
                for point in loop_points {
                    let d = Point3 {
                        x: point.x - frame.origin.x,
                        y: point.y - frame.origin.y,
                        z: point.z - frame.origin.z,
                    };
                    projected.push([
                        d.x * frame.u.x + d.y * frame.u.y + d.z * frame.u.z,
                        d.x * frame.v.x + d.y * frame.v.y + d.z * frame.v.z,
                    ]);
                }
                frame_loops.push((projected, sign));
            }
            outline_exact &= region.outline_exact;
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.0)),
                code: "sectionprops.object".into(),
                message: format!(
                    "SECTIONPROPS: entity {} ({}) area={:.6} centroid=({:.6}, {:.6})",
                    entity.0, region.kind, region.area, centroid[0], centroid[1]
                ),
            });
            total = total + moments;
        }
        let exact = exact_selection(&entities, &regions, frame, &total);
        let working_total = exact.as_ref().map(|entry| entry.1).unwrap_or(total);
        let inertia = working_total.centroidal().ok_or_else(|| {
            invalid(
                "sectionprops.degenerate",
                "the selection's area is zero or underflowed",
            )
        })?;
        if !inertia.is_finite_and_valid() {
            return Err(invalid(
                "sectionprops.inertia_degenerate",
                "the selection's second-moment tensor is not finite or not positive semi-definite",
            ));
        }
        let principal = inertia.principal().ok_or_else(|| {
            invalid(
                "sectionprops.inertia_degenerate",
                "the selection's principal axes cannot be derived",
            )
        })?;
        let (Some(kx), Some(ky), Some(kz)) = (
            inertia.gyration_x(),
            inertia.gyration_y(),
            inertia.gyration_polar(),
        ) else {
            return Err(invalid(
                "sectionprops.inertia_degenerate",
                "the selection's radii of gyration are not finite",
            ));
        };
        let [cx, cy] = inertia.centroid;
        let minor_axis = principal.minor_axis();
        let major_axis = principal.major_axis;
        // Exact closed-form extreme fibres / plastic moduli for the supported
        // closed regions; any other selection falls back to the polygon outline.
        let exact_moduli = exact.as_ref().and_then(|(regions, total, _)| {
            exact_union_props(regions, &inertia, &principal, total)
        });
        let exact_label = exact.as_ref().map(|entry| entry.2);
        let (sx, sy, s_major, s_minor, plastic, exact_closed) = match exact_moduli {
            Some((sx, sy, s_major, s_minor, zx, zy, z1, z2)) => (
                sx,
                sy,
                s_major,
                s_minor,
                format!(" Zx={zx:.6} Zy={zy:.6} Z1={z1:.6} Z2={z2:.6}"),
                true,
            ),
            None => {
                let mut c_x = 0.0f64; // extreme fibre along the v axis (bending about u)
                let mut c_y = 0.0f64; // extreme fibre along the u axis (bending about v)
                let mut c_major = 0.0f64;
                let mut c_minor = 0.0f64;
                for (loop_, _) in &frame_loops {
                    for [x, y] in loop_ {
                        let du = x - cx;
                        let dv = y - cy;
                        c_x = c_x.max(dv.abs());
                        c_y = c_y.max(du.abs());
                        c_major = c_major.max((du * minor_axis[0] + dv * minor_axis[1]).abs());
                        c_minor = c_minor.max((du * major_axis[0] + dv * major_axis[1]).abs());
                    }
                }
                if c_x <= 1e-12 || c_y <= 1e-12 || c_major <= 1e-12 || c_minor <= 1e-12 {
                    return Err(invalid(
                        "sectionprops.degenerate",
                        "the outline has no extreme fibre away from the centroid",
                    ));
                }
                let sx = inertia.inertia_x / c_x;
                let sy = inertia.inertia_y / c_y;
                let s_major = principal.major / c_major;
                let s_minor = principal.minor / c_minor;
                // Plastic modulus about the u/v and principal axes: split each loop
                // on the equal-area axis and sum the first moments of the two halves.
                let zx = plastic_modulus(&frame_loops, [0.0, 1.0]);
                let zy = plastic_modulus(&frame_loops, [1.0, 0.0]);
                let z1 = plastic_modulus(&frame_loops, minor_axis);
                let z2 = plastic_modulus(&frame_loops, major_axis);
                let plastic = match (zx, zy, z1, z2) {
                    (Some(zx), Some(zy), Some(z1), Some(z2)) => {
                        format!(" Zx={zx:.6} Zy={zy:.6} Z1={z1:.6} Z2={z2:.6}")
                    }
                    _ => " Z is NOT IMPLEMENTED for this outline set (holes or negative \
                          loop winding)"
                        .to_string(),
                };
                (sx, sy, s_major, s_minor, plastic, false)
            }
        };
        let exact_label = if exact_closed { exact_label } else { None };
        let approximate = if outline_exact || exact_closed {
            ""
        } else {
            " (S and Z are approximate: sampled outline)"
        };
        diagnostics.push(Diagnostic {
            object: None,
            code: "sectionprops.summary".into(),
            message: format!(
                "SECTIONPROPS: area={:.6} centroid=({:.6}, {:.6}) Ix={:.6} Iy={:.6} Ixy={:.6} \
                 J={:.6} principal=(major {:.6}, minor {:.6}) angle={:.2} deg kx={:.6} ky={:.6} \
                 kz={:.6} Sx={:.6} Sy={:.6} S1={:.6} S2={:.6}{plastic}{approximate}",
                inertia.area,
                inertia.centroid[0],
                inertia.centroid[1],
                inertia.inertia_x,
                inertia.inertia_y,
                inertia.product_xy,
                inertia.polar(),
                principal.major,
                principal.minor,
                principal.angle.to_degrees(),
                kx,
                ky,
                kz,
                sx,
                sy,
                s_major,
                s_minor
            ),
        });
        if let Some(label) = exact_label {
            diagnostics.push(Diagnostic {
                object: None,
                code: "sectionprops.exact".into(),
                message: format!(
                    "SECTIONPROPS: exact closed-form S/Z path ({label}); no sampled outline was \
                     used"
                ),
            });
        }
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}

/// One exact conic boundary in the selection frame.
///
/// Only a single selected CIRCLE or full ELLIPSE uses this closed-form path; the
/// sampled 64/48-gon is the fallback outline for every other selection.
struct ConicSection {
    kind: ConicKind,
}

enum ConicKind {
    Circle {
        radius: f64,
    },
    Ellipse {
        major: f64,
        minor: f64,
        /// Major/minor unit axes projected into the selection frame.
        e1: [f64; 2],
        e2: [f64; 2],
    },
}

/// Exact `(Sx, Sy, S1, S2, Zx, Zy, Z1, Z2)` for a conic union.
type SectionModuli = (f64, f64, f64, f64, f64, f64, f64, f64);

/// One selected conic plus its centre in the selection frame.
struct ConicRegion {
    conic: ConicSection,
    center: [f64; 2],
}

impl ConicSection {
    /// Semi-axes `(a, b)` of the conic.
    fn semi_axes(&self) -> (f64, f64) {
        match &self.kind {
            ConicKind::Circle { radius } => (*radius, *radius),
            ConicKind::Ellipse { major, minor, .. } => (*major, *minor),
        }
    }

    /// Exact area `π·a·b`.
    fn area(&self) -> f64 {
        let (a, b) = self.semi_axes();
        std::f64::consts::PI * a * b
    }

    /// Exact planar moments about the selection-frame origin.
    fn planar_moments(&self, center: [f64; 2]) -> PlanarMoments {
        let area = self.area();
        let (central_x, central_y, central_xy) = match &self.kind {
            ConicKind::Circle { radius } => {
                let value = std::f64::consts::FRAC_PI_4 * radius.powi(4);
                (value, value, 0.0)
            }
            ConicKind::Ellipse {
                major,
                minor,
                e1,
                e2,
            } => {
                let ax = major * e1[0];
                let ay = major * e1[1];
                let bx = minor * e2[0];
                let by = minor * e2[1];
                let k = area * 0.25;
                (
                    k * (ax * ax + bx * bx),
                    k * (ay * ay + by * by),
                    k * (ax * ay + bx * by),
                )
            }
        };
        let [cx, cy] = center;
        PlanarMoments {
            area,
            first_x: area * cx,
            first_y: area * cy,
            second_x: central_x + area * cx * cx,
            second_y: central_y + area * cy * cy,
            second_xy: central_xy + area * cx * cy,
        }
    }

    /// Distance from the centre to the boundary along a unit in-plane direction.
    fn support(&self, direction: [f64; 2]) -> f64 {
        match &self.kind {
            ConicKind::Circle { radius } => *radius,
            ConicKind::Ellipse {
                major,
                minor,
                e1,
                e2,
            } => {
                let a = major * (e1[0] * direction[0] + e1[1] * direction[1]);
                let b = minor * (e2[0] * direction[0] + e2[1] * direction[1]);
                (a * a + b * b).sqrt()
            }
        }
    }

    /// Area of the part of the conic with `(p − center)·direction >= split`.
    fn area_above(&self, center: [f64; 2], direction: [f64; 2], split: f64) -> f64 {
        let center_d = center[0] * direction[0] + center[1] * direction[1];
        let support = self.support(direction);
        if support <= 0.0 {
            return 0.0;
        }
        let h = ((split - center_d) / support).clamp(-1.0, 1.0);
        let unit = h.acos() - h * (1.0 - h * h).max(0.0).sqrt();
        self.area() / std::f64::consts::PI * unit
    }

    /// `∫ (q − center·direction) dA` over the part with
    /// `q = (p − center)·direction >= split`.
    fn first_moment_above(&self, center: [f64; 2], direction: [f64; 2], split: f64) -> f64 {
        let center_d = center[0] * direction[0] + center[1] * direction[1];
        let support = self.support(direction);
        if support <= 0.0 {
            return 0.0;
        }
        let h = ((split - center_d) / support).clamp(-1.0, 1.0);
        let unit = (1.0 - h * h).max(0.0).powf(1.5);
        self.area() / std::f64::consts::PI * support * (2.0 / 3.0) * unit
    }
}

/// One exact region in the unified integrator: a conic or one arc-bounded hatch
/// loop.
enum ExactRegion {
    Conic {
        conic: ConicSection,
        center: [f64; 2],
        sign: f64,
    },
    Arc(seat::ArcLoop),
    Spline(spline_seat::SplineLoop),
}

impl ExactRegion {
    fn area_above(&self, direction: [f64; 2], split: f64) -> f64 {
        match self {
            Self::Conic {
                conic,
                center,
                sign,
            } => *sign * conic.area_above(*center, direction, split),
            Self::Arc(loop_) => loop_.area_above(direction, split),
            Self::Spline(loop_) => loop_.area_above(direction, split),
        }
    }

    fn moment_above(&self, direction: [f64; 2], split: f64) -> f64 {
        match self {
            Self::Conic {
                conic,
                center,
                sign,
            } => {
                let center_d = center[0] * direction[0] + center[1] * direction[1];
                *sign
                    * (center_d * conic.area_above(*center, direction, split)
                        + conic.first_moment_above(*center, direction, split))
            }
            Self::Arc(loop_) => loop_.moment_above(direction, split),
            Self::Spline(loop_) => loop_.moment_above(direction, split),
        }
    }

    fn extreme(&self, direction: [f64; 2], centroid: [f64; 2]) -> f64 {
        match self {
            Self::Conic { conic, center, .. } => {
                let center_d = center[0] * direction[0] + center[1] * direction[1];
                let centroid_d = centroid[0] * direction[0] + centroid[1] * direction[1];
                (center_d - centroid_d).abs() + conic.support(direction)
            }
            Self::Arc(loop_) => loop_.extreme(direction, centroid),
            Self::Spline(loop_) => loop_.extreme(direction, centroid),
        }
    }

    fn bounds(&self, direction: [f64; 2]) -> (f64, f64) {
        match self {
            Self::Conic { conic, center, .. } => {
                let center_d = center[0] * direction[0] + center[1] * direction[1];
                let support = conic.support(direction);
                (center_d - support, center_d + support)
            }
            Self::Arc(loop_) => loop_.bounds(direction),
            Self::Spline(loop_) => loop_.bounds(direction),
        }
    }
}

/// Exact plastic modulus of the unified region set about the equal-area axis
/// perpendicular to `direction`.
fn union_plastic(
    regions: &[ExactRegion],
    direction: [f64; 2],
    total_area: f64,
    total_moment: f64,
) -> Option<f64> {
    if !(total_area.is_finite() && total_area > 0.0) {
        return None;
    }
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for region in regions {
        let (min, max) = region.bounds(direction);
        low = low.min(min);
        high = high.max(max);
    }
    if !(low.is_finite() && high.is_finite() && high > low) {
        return None;
    }
    for _ in 0..100 {
        let mid = (low + high) * 0.5;
        let above: f64 = regions
            .iter()
            .map(|region| region.area_above(direction, mid))
            .sum();
        if above > total_area * 0.5 {
            low = mid;
        } else {
            high = mid;
        }
    }
    let split = (low + high) * 0.5;
    let area_above: f64 = regions
        .iter()
        .map(|region| region.area_above(direction, split))
        .sum();
    let moment_above: f64 = regions
        .iter()
        .map(|region| region.moment_above(direction, split))
        .sum();
    let z = 2.0 * moment_above + split * (total_area - 2.0 * area_above) - total_moment;
    (z.is_finite() && z > 0.0).then_some(z)
}

/// Exact `(Sx, Sy, S1, S2, Zx, Zy, Z1, Z2)` for the unified exact regions.
fn exact_union_props(
    regions: &[ExactRegion],
    inertia: &PlanarInertia,
    principal: &PrincipalAxes,
    total: &PlanarMoments,
) -> Option<SectionModuli> {
    let minor_axis = principal.minor_axis();
    let major_axis = principal.major_axis;
    let extreme = |direction: [f64; 2]| {
        regions
            .iter()
            .map(|region| region.extreme(direction, inertia.centroid))
            .fold(0.0f64, f64::max)
    };
    let c_x = extreme([0.0, 1.0]);
    let c_y = extreme([1.0, 0.0]);
    let c_major = extreme(minor_axis);
    let c_minor = extreme(major_axis);
    if c_x <= 1e-12 || c_y <= 1e-12 || c_major <= 1e-12 || c_minor <= 1e-12 {
        return None;
    }
    let moment = |direction: [f64; 2]| total.first_x * direction[0] + total.first_y * direction[1];
    Some((
        inertia.inertia_x / c_x,
        inertia.inertia_y / c_y,
        principal.major / c_major,
        principal.minor / c_minor,
        union_plastic(regions, [0.0, 1.0], total.area, moment([0.0, 1.0]))?,
        union_plastic(regions, [1.0, 0.0], total.area, moment([1.0, 0.0]))?,
        union_plastic(regions, minor_axis, total.area, moment(minor_axis))?,
        union_plastic(regions, major_axis, total.area, moment(major_axis))?,
    ))
}

/// Build the unified exact path for a selection of conics and line/arc HATCH
/// loops. Any other entity (polyline, spline, sampled hatch edge) returns `None`.
fn exact_selection(
    entities: &[cad_db::DbEntity],
    regions: &[(EntityId, crate::app_massprop::MassRegion)],
    frame: WorkPlane,
    total: &PlanarMoments,
) -> Option<(Vec<ExactRegion>, PlanarMoments, &'static str)> {
    if entities.len() != regions.len() || entities.is_empty() {
        return None;
    }
    let mut exact = Vec::new();
    let mut exact_total = *total;
    let mut has_conic = false;
    let mut has_hatch = false;
    let mut has_polyline = false;
    let mut has_spline = false;
    for (entity, (_, region)) in entities.iter().zip(regions) {
        match &entity.geometry {
            SemanticGeometry::Circle { .. } | SemanticGeometry::Ellipse { .. } => {
                let region = conic_region(entity, frame)?;
                exact.push(ExactRegion::Conic {
                    conic: region.conic,
                    center: region.center,
                    sign: 1.0,
                });
                has_conic = true;
            }
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed: true,
                ..
            } => {
                let mut flat = Vec::with_capacity(points.len());
                for point in points {
                    let d = Point3 {
                        x: point.x - frame.origin.x,
                        y: point.y - frame.origin.y,
                        z: point.z - frame.origin.z,
                    };
                    flat.push([dot3(d, frame.u), dot3(d, frame.v)]);
                }
                exact.push(ExactRegion::Arc(seat::arc_loop(&flat, bulges, 1.0)?));
                has_polyline = true;
            }
            SemanticGeometry::Hatch(hatch) => {
                let source = hatch.loops();
                if source.len() != region.outline_signs.len() {
                    return None;
                }
                let plane = hatch.plane();
                let (plane_u, plane_v, _) = arbitrary_axis(plane.normal);
                let hatch_plane = WorkPlane {
                    origin: plane.world_origin(),
                    u: plane_u,
                    v: plane_v,
                };
                for (loop_, sign) in source.iter().zip(&region.outline_signs) {
                    if let Some(edges) = &loop_.source_edges {
                        if edges
                            .iter()
                            .any(|edge| matches!(edge, BoundaryEdge::Spline { .. }))
                        {
                            return None;
                        }
                        let mut exact_loop = seat::from_edges(edges, *sign)?;
                        let plane = hatch.plane();
                        exact_loop.map(
                            |point| hatch_frame_point(plane, frame, point),
                            |vector| hatch_frame_vector(plane, frame, vector),
                        );
                        exact_loop.set_parity(*sign)?;
                        if edges
                            .iter()
                            .any(|edge| matches!(edge, BoundaryEdge::EllipticArc { .. }))
                        {
                            // Elliptical source edges were sampled into the
                            // stored points; replace those moments exactly.
                            let sampled = sampled_loop_moments(loop_, hatch_plane, frame)?;
                            let exact = exact_loop.planar_moments()?;
                            exact_total = exact_total + sampled.scaled(-*sign) + exact;
                        }
                        exact.push(ExactRegion::Arc(exact_loop));
                        has_hatch = true;
                        continue;
                    }
                    let mut points = Vec::with_capacity(loop_.points.len());
                    for point in &loop_.points {
                        let world = hatch.plane().to_world(*point);
                        let d = Point3 {
                            x: world.x - frame.origin.x,
                            y: world.y - frame.origin.y,
                            z: world.z - frame.origin.z,
                        };
                        points.push([dot3(d, frame.u), dot3(d, frame.v)]);
                    }
                    exact.push(ExactRegion::Arc(seat::arc_loop(
                        &points,
                        &loop_.bulges,
                        *sign,
                    )?));
                    has_hatch = true;
                }
            }
            SemanticGeometry::Spline {
                degree,
                knots,
                control_points,
                weights,
                ..
            } => {
                let sampled = reexpress(
                    region.moments,
                    WorkPlane {
                        origin: region.plane_point,
                        u: region.u,
                        v: region.v,
                    },
                    frame,
                )?;
                if weights.iter().all(|weight| (weight - 1.0).abs() <= 1e-12) {
                    let loop_ =
                        spline_seat::spline_loop(*degree, knots, control_points, weights, frame)?;
                    let exact_moments = loop_.planar_moments()?;
                    exact_total = exact_total + sampled.scaled(-1.0) + exact_moments;
                    exact.push(ExactRegion::Spline(loop_));
                } else {
                    let region =
                        rational_spline_conic(*degree, knots, control_points, weights, frame)?;
                    let exact_moments = region.conic.planar_moments(region.center);
                    exact_total = exact_total + sampled.scaled(-1.0) + exact_moments;
                    exact.push(ExactRegion::Conic {
                        conic: region.conic,
                        center: region.center,
                        sign: 1.0,
                    });
                }
                has_spline = true;
            }
            _ => return None,
        }
    }
    if exact.is_empty() {
        return None;
    }
    let label = if has_spline {
        if has_conic || has_hatch || has_polyline {
            "mixed exact boundary regions"
        } else {
            "spline boundary regions"
        }
    } else {
        match (has_conic, has_hatch, has_polyline) {
            (true, true, false) => "conic and arc-boundary regions",
            (true, false, true) => "conic and line/arc boundary regions",
            (true, true, true) => "conic and mixed boundary regions",
            (true, false, false) => "conic union",
            (false, true, false) => "arc-bounded hatch",
            (false, false, true) => "line/arc boundary regions",
            (false, true, true) => "line/arc boundary regions",
            (false, false, false) => return None,
        }
    };
    Some((exact, exact_total, label))
}

fn hatch_frame_point(plane: cad_domain::HatchPlane, frame: WorkPlane, point: [f64; 2]) -> [f64; 2] {
    let world = plane.to_world(point);
    let d = Point3 {
        x: world.x - frame.origin.x,
        y: world.y - frame.origin.y,
        z: world.z - frame.origin.z,
    };
    [dot3(d, frame.u), dot3(d, frame.v)]
}

fn hatch_frame_vector(
    plane: cad_domain::HatchPlane,
    frame: WorkPlane,
    vector: [f64; 2],
) -> [f64; 2] {
    let origin = plane.to_world([0.0, 0.0]);
    let u3 = plane.to_world([1.0, 0.0]);
    let v3 = plane.to_world([0.0, 1.0]);
    let world = Point3 {
        x: (u3.x - origin.x) * vector[0] + (v3.x - origin.x) * vector[1],
        y: (u3.y - origin.y) * vector[0] + (v3.y - origin.y) * vector[1],
        z: (u3.z - origin.z) * vector[0] + (v3.z - origin.z) * vector[1],
    };
    [dot3(world, frame.u), dot3(world, frame.v)]
}

fn sampled_loop_moments(
    loop_: &cad_domain::HatchLoop,
    hatch_plane: WorkPlane,
    frame: WorkPlane,
) -> Option<PlanarMoments> {
    let bulges = if loop_.bulges.is_empty() {
        vec![0.0; loop_.points.len()]
    } else if loop_.bulges.len() == loop_.points.len() {
        loop_.bulges.clone()
    } else {
        return None;
    };
    let moments = bulged_ring_moments(&loop_.points, &bulges)?.with_positive_area();
    reexpress(moments, hatch_plane, frame)
}

/// Project one selected CIRCLE/full ELLIPSE into the selection frame.
fn conic_region(entity: &cad_db::DbEntity, frame: WorkPlane) -> Option<ConicRegion> {
    let center = match &entity.geometry {
        SemanticGeometry::Circle { center, .. } | SemanticGeometry::Ellipse { center, .. } => {
            let d = Point3 {
                x: center.x - frame.origin.x,
                y: center.y - frame.origin.y,
                z: center.z - frame.origin.z,
            };
            [dot3(d, frame.u), dot3(d, frame.v)]
        }
        _ => return None,
    };
    let conic = match &entity.geometry {
        SemanticGeometry::Circle { radius, .. } if radius.is_finite() && *radius > 0.0 => {
            ConicSection {
                kind: ConicKind::Circle { radius: *radius },
            }
        }
        SemanticGeometry::Ellipse {
            normal,
            major_axis,
            ratio,
            sweep,
            ..
        } if sweep.abs() >= std::f64::consts::TAU - 1e-6 && ratio.is_finite() && *ratio > 0.0 => {
            let major = length3(*major_axis);
            if !(major.is_finite() && major > 0.0) {
                return None;
            }
            let major_unit = unit3(*major_axis)?;
            let normal = unit3(*normal)?;
            let minor_unit = unit3(cross3(normal, major_unit))?;
            let e1 = [dot3(major_unit, frame.u), dot3(major_unit, frame.v)];
            let e2 = [dot3(minor_unit, frame.u), dot3(minor_unit, frame.v)];
            ConicSection {
                kind: ConicKind::Ellipse {
                    major,
                    minor: major * ratio,
                    e1,
                    e2,
                },
            }
        }
        _ => return None,
    };
    Some(ConicRegion { conic, center })
}

/// Fit an ellipse to 5 exact points of a rational quadratic spline.
///
/// The standard rational quadratic circle/ellipse NURBS is exactly a conic; the
/// fit is verified against 20 further exact curve points before it is trusted.
fn rational_spline_conic(
    degree: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
    frame: WorkPlane,
) -> Option<ConicRegion> {
    if !(2..=7).contains(&degree)
        || control_points.len() != weights.len()
        || weights
            .iter()
            .any(|weight| !weight.is_finite() || *weight <= 0.0)
    {
        return None;
    }
    let flat: Vec<Point3> = control_points
        .iter()
        .map(|point| {
            let d = Point3 {
                x: point.x - frame.origin.x,
                y: point.y - frame.origin.y,
                z: point.z - frame.origin.z,
            };
            Point3 {
                x: dot3(d, frame.u),
                y: dot3(d, frame.v),
                z: 0.0,
            }
        })
        .collect();
    let curve = match cad_geometry::NurbsCurve::new(
        degree as usize,
        flat,
        knots.to_vec(),
        weights.to_vec(),
    ) {
        Ok(curve) => curve,
        Err(_) => return None,
    };
    let (start, end) = curve.domain();
    if !(start.is_finite() && end.is_finite() && end > start) {
        return None;
    }
    let first = curve.evaluate(start);
    let last = curve.evaluate(end);
    if (first.x - last.x).hypot(first.y - last.y) > 1e-6 {
        return None;
    }
    let fit_points: [[f64; 2]; 5] = std::array::from_fn(|index| {
        let t = start + (end - start) * (index as f64 + 0.5) / 5.0;
        let point = curve.evaluate(t);
        [point.x, point.y]
    });
    let coefficients = fit_conic(&fit_points)?;
    // Verify against further exact curve points.
    for index in 0..20 {
        let t = start + (end - start) * (index as f64 + 0.25) / 20.0;
        let point = curve.evaluate(t);
        let residual = conic_residual(coefficients, point.x, point.y);
        let scale = 1.0 + point.x.abs() + point.y.abs();
        if residual.abs() > 1e-6 * scale * scale {
            return None;
        }
    }
    conic_from_coefficients(coefficients)
}

fn conic_residual(coefficients: [f64; 6], x: f64, y: f64) -> f64 {
    coefficients[0] * x * x
        + coefficients[1] * x * y
        + coefficients[2] * y * y
        + coefficients[3] * x
        + coefficients[4] * y
        + coefficients[5]
}

fn fit_conic(points: &[[f64; 2]; 5]) -> Option<[f64; 6]> {
    for fixed in 0..6 {
        let mut matrix = [[0.0f64; 5]; 5];
        let mut rhs = [0.0f64; 5];
        for (row, point) in points.iter().enumerate() {
            let [x, y] = *point;
            let basis = [x * x, x * y, y * y, x, y, 1.0];
            let mut column = 0;
            for (coefficient, value) in basis.iter().enumerate() {
                if coefficient == fixed {
                    continue;
                }
                matrix[row][column] = *value;
                column += 1;
            }
            rhs[row] = -basis[fixed];
        }
        if let Some(solution) = solve5(matrix, rhs) {
            let mut coefficients = [0.0f64; 6];
            let mut column = 0;
            for (coefficient, value) in coefficients.iter_mut().enumerate() {
                if coefficient == fixed {
                    *value = 1.0;
                } else {
                    *value = solution[column];
                    column += 1;
                }
            }
            return Some(coefficients);
        }
    }
    None
}

fn solve5(mut matrix: [[f64; 5]; 5], mut rhs: [f64; 5]) -> Option<[f64; 5]> {
    for column in 0..5 {
        let mut pivot = column;
        for row in column + 1..5 {
            if matrix[row][column].abs() > matrix[pivot][column].abs() {
                pivot = row;
            }
        }
        if matrix[pivot][column].abs() <= 1e-12 {
            return None;
        }
        matrix.swap(column, pivot);
        rhs.swap(column, pivot);
        let pivot_row = matrix[column];
        for row in column + 1..5 {
            let factor = matrix[row][column] / pivot_row[column];
            if factor == 0.0 {
                continue;
            }
            for (entry, value) in matrix[row].iter_mut().enumerate().skip(column) {
                *value -= factor * pivot_row[entry];
            }
            rhs[row] -= factor * rhs[column];
        }
    }
    let mut solution = [0.0f64; 5];
    for row in (0..5).rev() {
        let mut value = rhs[row];
        for (column, coefficient) in matrix[row].iter().enumerate().skip(row + 1) {
            value -= coefficient * solution[column];
        }
        solution[row] = value / matrix[row][row];
    }
    Some(solution)
}

fn conic_from_coefficients(coefficients: [f64; 6]) -> Option<ConicRegion> {
    let [a, b, c, d, e, f] = coefficients;
    let q11 = a;
    let q12 = b * 0.5;
    let q22 = c;
    let det = q11 * q22 - q12 * q12;
    if !det.is_finite() || det <= 1e-12 {
        return None;
    }
    let center = [
        -(q22 * d - q12 * e) / (2.0 * det),
        -(-q12 * d + q11 * e) / (2.0 * det),
    ];
    let [cx, cy] = center;
    let constant = a * cx * cx + b * cx * cy + c * cy * cy + d * cx + e * cy + f;
    if !(constant.is_finite() && constant < 0.0) {
        return None;
    }
    let mean = (q11 + q22) * 0.5;
    let diff = (q11 - q22) * 0.5;
    let radius = diff.hypot(q12);
    let l1 = mean + radius;
    let l2 = mean - radius;
    if !(l1.is_finite() && l2.is_finite() && l1 > 0.0 && l2 > 0.0) {
        return None;
    }
    let axis1 = if q12.abs() <= 1e-15 {
        [1.0, 0.0]
    } else {
        let direction = [q12, l1 - q11];
        let length = direction[0].hypot(direction[1]);
        [direction[0] / length, direction[1] / length]
    };
    let axis2 = [-axis1[1], axis1[0]];
    let semi1 = (-constant / l1).sqrt();
    let semi2 = (-constant / l2).sqrt();
    let (major, e1, minor, e2) = if semi1 >= semi2 {
        (semi1, axis1, semi2, axis2)
    } else {
        (semi2, axis2, semi1, axis1)
    };
    if !(major.is_finite() && minor.is_finite() && major > 0.0 && minor > 0.0) {
        return None;
    }
    Some(ConicRegion {
        conic: ConicSection {
            kind: ConicKind::Ellipse {
                major,
                minor,
                e1,
                e2,
            },
        },
        center,
    })
}

fn dot3(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross3(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn length3(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}

fn unit3(v: Point3) -> Option<Point3> {
    let length = length3(v);
    (length.is_finite() && length > 1e-12).then(|| Point3 {
        x: v.x / length,
        y: v.y / length,
        z: v.z / length,
    })
}

/// Signed shoelace area of one projected loop.
fn signed_area(loop_: &[[f64; 2]]) -> f64 {
    let mut sum = 0.0;
    for index in 0..loop_.len() {
        let a = loop_[index];
        let b = loop_[(index + 1) % loop_.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum * 0.5
}

/// `∫ t dA` for a CCW loop, with `t = p · direction`.
fn first_moment(loop_: &[[f64; 2]], direction: [f64; 2]) -> f64 {
    let mut sum = 0.0;
    for index in 0..loop_.len() {
        let a = loop_[index];
        let b = loop_[(index + 1) % loop_.len()];
        let cross = a[0] * b[1] - b[0] * a[1];
        let ta = a[0] * direction[0] + a[1] * direction[1];
        let tb = b[0] * direction[0] + b[1] * direction[1];
        sum += (ta + tb) * cross;
    }
    sum / 6.0
}

/// Clip one CCW loop by `t >= offset` or `t <= offset`.
fn clip_loop(
    loop_: &[[f64; 2]],
    direction: [f64; 2],
    offset: f64,
    keep_above: bool,
) -> Vec<[f64; 2]> {
    let mut out = Vec::with_capacity(loop_.len() + 1);
    if loop_.len() < 3 {
        return out;
    }
    let coordinate = |p: [f64; 2]| p[0] * direction[0] + p[1] * direction[1];
    let inside = |p: [f64; 2]| {
        let t = coordinate(p);
        if keep_above {
            t >= offset
        } else {
            t <= offset
        }
    };
    for index in 0..loop_.len() {
        let current = loop_[index];
        let next = loop_[(index + 1) % loop_.len()];
        let current_in = inside(current);
        let next_in = inside(next);
        if current_in {
            out.push(current);
        }
        if current_in != next_in {
            let tc = coordinate(current);
            let tn = coordinate(next);
            let denominator = tn - tc;
            if denominator.abs() > 1e-15 {
                let fraction = (offset - tc) / denominator;
                out.push([
                    current[0] + (next[0] - current[0]) * fraction,
                    current[1] + (next[1] - current[1]) * fraction,
                ]);
            }
        }
    }
    out
}

/// Area of the sign-weighted loops above `offset` along `direction`.
fn area_above(loops: &[(Vec<[f64; 2]>, f64)], direction: [f64; 2], offset: f64) -> f64 {
    loops
        .iter()
        .map(|(loop_, sign)| *sign * signed_area(&clip_loop(loop_, direction, offset, true)))
        .sum()
}

/// Plastic section modulus about the axis at `direction`'s perpendicular.
///
/// `direction` is the distance coordinate (the extreme-fibre direction): for
/// bending about the u axis it is `[0, 1]`, and the equal-area axis is the line
/// `t = s` where `t = p · direction`. Every loop must be positively wound; holes
/// and mixed winding return `None` instead of a guessed value.
fn plastic_modulus(loops: &[(Vec<[f64; 2]>, f64)], direction: [f64; 2]) -> Option<f64> {
    // Normalise every loop to CCW; its parity sign (outer `+1`, hole `-1`) keeps
    // the hole's area and first moment subtractive.
    let mut normalised: Vec<(Vec<[f64; 2]>, f64)> = Vec::with_capacity(loops.len());
    for (loop_, sign) in loops {
        if !sign.is_finite() || *sign == 0.0 {
            return None;
        }
        let area = signed_area(loop_);
        let ccw: Vec<[f64; 2]> = if area < 0.0 {
            loop_.iter().rev().copied().collect()
        } else {
            loop_.clone()
        };
        let positive = signed_area(&ccw);
        if !(positive.is_finite() && positive > 0.0) {
            return None;
        }
        normalised.push((ccw, *sign));
    }
    let area: f64 = normalised
        .iter()
        .map(|(loop_, sign)| *sign * signed_area(loop_))
        .sum();
    if !(area.is_finite() && area > 0.0) {
        return None;
    }
    let mut min_t = f64::INFINITY;
    let mut max_t = f64::NEG_INFINITY;
    for (loop_, _) in &normalised {
        for point in loop_ {
            let t = point[0] * direction[0] + point[1] * direction[1];
            min_t = min_t.min(t);
            max_t = max_t.max(t);
        }
    }
    if max_t <= min_t {
        return None;
    }
    let mut low = min_t;
    let mut high = max_t;
    for _ in 0..80 {
        let mid = (low + high) * 0.5;
        if area_above(&normalised, direction, mid) > area * 0.5 {
            low = mid;
        } else {
            high = mid;
        }
    }
    let split = (low + high) * 0.5;
    let mut above = 0.0;
    let mut below = 0.0;
    for (loop_, sign) in &normalised {
        above += sign * first_moment(&clip_loop(loop_, direction, split, true), direction);
        below += sign * first_moment(&clip_loop(loop_, direction, split, false), direction);
    }
    let z = above - below;
    (z.is_finite() && z > 0.0).then_some(z)
}
