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
use crate::app_section_props_geom::{
    conic_region, dot3, hatch_frame_point, hatch_frame_vector, plastic_modulus,
    rational_spline_conic, sampled_loop_moments,
};
use crate::app_section_props_spline as spline_seat;
use cad_domain::BoundaryEdge;
use cad_geometry::{arbitrary_axis, reexpress, PlanarInertia, PlanarMoments, PrincipalAxes};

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
pub(crate) struct ConicSection {
    pub(crate) kind: ConicKind,
}

pub(crate) enum ConicKind {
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
pub(crate) struct ConicRegion {
    pub(crate) conic: ConicSection,
    pub(crate) center: [f64; 2],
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
    pub(crate) fn planar_moments(&self, center: [f64; 2]) -> PlanarMoments {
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
