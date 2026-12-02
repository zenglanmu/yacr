#![allow(unused_imports, unused_macros)]
use super::*;

/// One measured region before it is formatted into diagnostics.
pub(crate) struct MassRegion {
    pub(crate) kind: &'static str,
    /// The region's exact area (a magnitude: every kind is a positive region; a
    /// hatch's holes have already been subtracted inside its own loops).
    pub(crate) area: f64,
    /// `(value, approximate)`; the ellipse perimeter is the only approximate
    /// value in v1 (Ramanujan's second approximation).
    pub(crate) perimeter: (f64, bool),
    pub(crate) min: Point3,
    pub(crate) max: Point3,
    pub(crate) centroid: Point3,
    /// The region's own plane normal (unit) and one point on that plane.
    pub(crate) normal: Point3,
    pub(crate) plane_point: Point3,
    /// The region's own in-plane orthonormal basis. `plane_point` is its origin
    /// and `moments` is integrated in it, so `(u, v, plane_point)` is the frame
    /// every second moment below is expressed in.
    pub(crate) u: Point3,
    pub(crate) v: Point3,
    /// `∫x² dA`, `∫y² dA`, `∫xy dA` (plus the area/first moments) about
    /// `plane_point` in the `(u, v)` frame, in the geometric convention (a
    /// clockwise winding is normalised away). `area` repeats the value above.
    pub(crate) moments: PlanarMoments,
    /// Whether `moments` is a closed-form integral of the entity's own geometry.
    /// A sampled kind (a closed SPLINE's sample ring, an imported HATCH boundary
    /// the importer flattened) is `false`: its second moments are the sample
    /// polygon's, exactly like its area and perimeter.
    pub(crate) exact: bool,
    /// The region's boundary loops in world space (vertices or a sample), used
    /// by `SECTIONPROPS` for extreme-fibre distances and plastic modulus.
    pub(crate) outline: Vec<Vec<Point3>>,
    /// Per-loop sign from the hatch nesting parity: `+1` outer, `-1` hole.
    pub(crate) outline_signs: Vec<f64>,
    /// Whether `outline` is the exact boundary (`true` only for straight polygons).
    pub(crate) outline_exact: bool,
    /// Extra per-object diagnostics, emitted right after `massprop.object`.
    ///
    /// Only the sampled/loop-derived kinds carry notes: a closed SPLINE's values
    /// come from an adaptive sample ring, and an imported HATCH's boundary may be
    /// a sampled approximation. The exact analytic kinds (circle, full ellipse,
    /// closed bulged polyline) leave this empty.
    pub(crate) notes: Vec<(&'static str, String)>,
}
impl Application {
    /// `MASSPROP`: read-only area/perimeter/bounding-box/centroid report of the
    /// selected closed planar regions.
    ///
    /// Every refusal happens before any diagnostic is produced, so a refused
    /// command leaves the session, drawing, history and selection untouched.
    pub(crate) fn mass_prop(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(CadError::InvalidInput(
                "massprop.invalid_payload: MASSPROP takes no payload; the selection is the input"
                    .into(),
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(CadError::InvalidInput(
                "massprop.selection: MASSPROP measures the selected closed planar regions or \
                 exact 3D solid bodies; select at least one"
                    .into(),
            ));
        }
        // Route by geometry without cloning a whole row: a body is measured from
        // its exact B-rep, a planar row by `mass_region`. The helper owns the
        // face-ref rule (a body face resolves to its owning body, once).
        let routed = body::route(self, command.document, &references)?;
        // A 3D body and a planar region have different reports (`volume` versus
        // `area`), so one MASSPROP run measures one kind of object rather than
        // printing a summary whose `massprop.solid_unsupported` line would
        // contradict the body rows beside it.
        if !routed.bodies.is_empty() {
            body::require_single_kind(routed.bodies.len(), &routed.regions)?;
            return self.mass_prop_bodies(session, command, &routed.bodies);
        }
        let mut regions = Vec::with_capacity(routed.regions.len());
        for entity in &routed.regions {
            regions.push((entity.id, self.mass_region(entity)?));
        }
        self.ensure_coplanar(&regions)?;

        // --- 2D mass properties -------------------------------------------
        //
        // One common frame for the whole selection: the first selected region's
        // plane origin and the AutoCAD arbitrary axis of its (unit) normal. Every
        // region's moments were integrated in *its own* plane basis — which is
        // what makes a bulge's sign mean the right thing — so they are
        // re-expressed in the selection frame here, exactly (a rotation or
        // reflection plus the parallel-axis translation). The per-region lines
        // and the selection line are therefore directly comparable.
        let frame = selection_frame(&regions[0].1);
        let mut resolved = Vec::with_capacity(regions.len());
        for (entity, region) in &regions {
            let moments = cad_geometry::reexpress(
                region.moments,
                WorkPlane {
                    origin: region.plane_point,
                    u: region.u,
                    v: region.v,
                },
                frame,
            )
            .ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "massprop.inertia_degenerate: entity {}'s region frame is not an orthonormal \
                     basis of the selection plane, so its second moments cannot be placed in the \
                     selection frame; no value is reported",
                    entity.0
                ))
            })?
            .with_positive_area();
            let inertia = moments.centroidal().ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "massprop.degenerate: entity {}'s area is zero or underflowed, so it has no \
                     centroid to shift its second moments onto",
                    entity.0
                ))
            })?;
            if !inertia.is_finite_and_valid() {
                return Err(mass_inertia_degenerate(
                    "the region's second-moment tensor is not finite or not positive \
                     semi-definite, so it cannot be a real region's inertia",
                ));
            }
            resolved.push((moments, inertia));
        }

        let mut diagnostics = Vec::with_capacity(regions.len() * 3 + 3);
        let mut total_moments = PlanarMoments::ZERO;
        for ((entity, region), (moments, inertia)) in regions.iter().zip(&resolved) {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.0)),
                code: "massprop.object".into(),
                message: format!(
                    "MASSPROP: entity {} ({}) area={:.6} perimeter={}{:.6} bbox min={} max={} \
                     centroid={}",
                    entity.0,
                    region.kind,
                    region.area,
                    if region.perimeter.1 { "~" } else { "" },
                    region.perimeter.0,
                    format_point(region.min),
                    format_point(region.max),
                    format_point(region.centroid),
                ),
            });
            for (code, message) in &region.notes {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(entity.0)),
                    code: (*code).into(),
                    message: message.clone(),
                });
            }
            // `Ix` is the second moment about the centroidal axis parallel to the
            // frame's `u` direction, i.e. `∫v² dA` in the frame's own
            // coordinates, and `Iy = ∫u² dA`; both are exact for every analytic
            // kind and the sample ring's for a sampled one.
            let (kx, ky) = match (inertia.gyration_x(), inertia.gyration_y()) {
                (Some(kx), Some(ky)) => (kx, ky),
                _ => {
                    return Err(mass_inertia_degenerate(
                        "the region's radii of gyration are not finite",
                    ))
                }
            };
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.0)),
                code: "massprop.inertia".into(),
                message: format!(
                    "MASSPROP: entity {} ({}) second moments about its own centroid in the \
                     selection frame: Ix={:.6} Iy={:.6} Ixy={:.6} J={:.6} kx={:.6} ky={:.6} \
                     (Ix=∫v²dA, Iy=∫u²dA, Ixy=∫uv dA; {})",
                    entity.0,
                    region.kind,
                    inertia.inertia_x,
                    inertia.inertia_y,
                    inertia.product_xy,
                    inertia.polar(),
                    kx,
                    ky,
                    if region.exact {
                        "exact closed form"
                    } else {
                        "the sample polygon's values, not closed-form"
                    },
                ),
            });
            total_moments = total_moments + *moments;
        }

        let total_area: f64 = regions.iter().map(|(_, region)| region.area).sum();
        let total_perimeter: f64 = regions.iter().map(|(_, region)| region.perimeter.0).sum();
        let approximate = regions.iter().any(|(_, region)| region.perimeter.1);
        let mut min = regions[0].1.min;
        let mut max = regions[0].1.max;
        for (_, region) in &regions[1..] {
            min = min_point(min, region.min);
            max = max_point(max, region.max);
        }
        // The selection's centroidal tensor: the summed raw moments are about the
        // selection frame origin, so one parallel-axis shift moves them to the
        // combined centroid — the same `A = Σaᵢ`, `c = Σaᵢcᵢ/A` combination the
        // area line reports.
        let total_inertia = total_moments.centroidal().ok_or_else(|| {
            CadError::InvalidInput(
                "massprop.degenerate: the summed area is not a positive finite value, so no \
                 centroid can be derived"
                    .into(),
            )
        })?;
        if !total_inertia.is_finite_and_valid() {
            return Err(mass_inertia_degenerate(
                "the selection's summed second-moment tensor is not finite or not positive \
                 semi-definite",
            ));
        }
        let (kx, ky, kz) = match (
            total_inertia.gyration_x(),
            total_inertia.gyration_y(),
            total_inertia.gyration_polar(),
        ) {
            (Some(kx), Some(ky), Some(kz)) => (kx, ky, kz),
            _ => {
                return Err(mass_inertia_degenerate(
                    "the selection's radii of gyration are not finite",
                ))
            }
        };
        let principal = total_inertia.principal().ok_or_else(|| {
            mass_inertia_degenerate("the selection's principal axes cannot be derived")
        })?;
        let centroid = camera::add(
            frame.origin,
            camera::add(
                camera::scale3(frame.u, total_inertia.centroid[0]),
                camera::scale3(frame.v, total_inertia.centroid[1]),
            ),
        );
        // A principal axis is a direction in the plane: lift it back to world.
        let axis_major = camera::add(
            camera::scale3(frame.u, principal.major_axis[0]),
            camera::scale3(frame.v, principal.major_axis[1]),
        );
        let minor_axis = principal.minor_axis();
        let axis_minor = camera::add(
            camera::scale3(frame.u, minor_axis[0]),
            camera::scale3(frame.v, minor_axis[1]),
        );
        let normal = camera::normalize3(camera::cross(frame.u, frame.v))
            .ok_or_else(|| mass_inertia_degenerate("the selection frame has no normal"))?;

        diagnostics.push(Diagnostic {
            object: None,
            code: "massprop.summary_inertia".into(),
            message: format!(
                "MASSPROP: {} region(s) about the combined centroid {}: Ix={:.6} Iy={:.6} \
                 Ixy={:.6} J={:.6} kx={:.6} ky={:.6} kz={:.6} principal I1={:.6} axis1={} \
                 I2={:.6} axis2={} principal_angle_deg={:.6}; frame origin={} u={} v={} n={} \
                 (the first selected region's plane; Ix is about the u-parallel axis, Iy about \
                 the v-parallel one, and principal_angle_deg is measured from u in the plane)",
                regions.len(),
                format_point(centroid),
                total_inertia.inertia_x,
                total_inertia.inertia_y,
                total_inertia.product_xy,
                total_inertia.polar(),
                kx,
                ky,
                kz,
                principal.major,
                format_point(axis_major),
                principal.minor,
                format_point(axis_minor),
                principal.angle.to_degrees(),
                format_point(frame.origin),
                format_point(frame.u),
                format_point(frame.v),
                format_point(normal),
            ),
        });
        diagnostics.push(Diagnostic {
            object: None,
            code: "massprop.solid_unsupported".into(),
            message: "MASSPROP: volume, mass, density and 3D moments of inertia are NOT REPORTED \
                      for a planar-region report (a region has no volume); select exact 3D solid \
                      bodies for body mass properties, and no value is computed or invented here"
                .into(),
        });
        diagnostics.push(Diagnostic {
            object: None,
            code: "massprop.not_implemented".into(),
            message: "MASSPROP: Add/Subtract region composition and .mpr output are NOT \
                      IMPLEMENTED; the reported values are the area-weighted combination of the \
                      selected regions, not a CSG union"
                .into(),
        });
        diagnostics.push(Diagnostic {
            object: None,
            code: "massprop.summary".into(),
            message: format!(
                "MASSPROP: {} region(s) area={:.6} perimeter={}{:.6} bbox min={} max={} centroid={} \
                 (area-weighted combination of the per-object results; not a CSG union)",
                regions.len(),
                total_area,
                if approximate { "~" } else { "" },
                total_perimeter,
                format_point(min),
                format_point(max),
                format_point(centroid),
            ),
        });

        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
