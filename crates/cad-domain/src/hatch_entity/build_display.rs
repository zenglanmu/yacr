#![allow(unused_imports, unused_macros)]
use super::*;

impl HatchGeometry {
    /// Derive the display from `loops + style + fill + plane` (ADR A.3/A.4).
    ///
    /// Boundary polylines are **always** present (all loops, so every boundary
    /// vertex stays a snap point and the pick parity matches a compound); style
    /// only filters the loop set fed to the fill / pattern / gradient. Returns
    /// the display and the honest reasons for any fill that could not be
    /// generated.
    pub(crate) fn build_display(&self) -> (Vec<SemanticGeometry>, Vec<String>) {
        let mut display = self.boundary_display();
        let mut reasons = Vec::new();
        let filtered = self.filtered_loops();
        let sampled: Vec<Vec<[f64; 2]>> = filtered.iter().map(|loop_| sample_loop(loop_)).collect();
        match &self.fill {
            HatchFill::Solid => match self.fill_mesh(&sampled) {
                Ok(mesh) => display.push(self.mesh_geometry(mesh, Vec::new())),
                Err(error) => reasons.push(format!(
                    "solid hatch could not be filled: {}",
                    error.reason()
                )),
            },
            HatchFill::Pattern(pattern) => {
                let families = self.pattern_families(pattern);
                if families.is_empty() {
                    reasons.push("hatch pattern has no line families".to_string());
                } else {
                    for line in pattern_polylines(&sampled, &families) {
                        if line.len() >= 2 {
                            display.push(SemanticGeometry::Polyline {
                                points: line.iter().map(|p| self.plane.to_world(*p)).collect(),
                                bulges: Vec::new(),
                                closed: false,
                                width: 0.0,
                            });
                        }
                    }
                }
            }
            HatchFill::Gradient(gradient) => match gradient.definition() {
                None => {
                    let code = if gradient.kind().is_some() {
                        "gradient_definition_unusable"
                    } else {
                        "gradient_kind_not_supported"
                    };
                    reasons.push(format!(
                        "gradient hatch not rendered ({code}); boundary only"
                    ));
                }
                Some(def) => match self.fill_mesh(&sampled) {
                    Ok(fill) => {
                        let colors = gradient_vertex_colors(&fill, &def);
                        if colors.len() != fill.vertices.len() {
                            reasons.push(
                                "gradient hatch could not be baked; boundary only".to_string(),
                            );
                        } else {
                            display.push(self.mesh_geometry(fill, colors));
                        }
                    }
                    Err(error) => reasons.push(format!(
                        "gradient hatch could not be filled: {}",
                        error.reason()
                    )),
                },
            },
        }
        (display, reasons)
    }

    /// The pattern line families in the hatch-plane frame with the stored
    /// pattern-origin displacement applied.
    ///
    /// [`HatchPattern::families`] composes the raw definition rows into the plane
    /// frame (`R(angle) · scale · row`); the displacement is added to each
    /// family's base point afterwards, which moves both the family's `k = 0` line
    /// and its dash phase origin, exactly like moving a pattern's base point in
    /// AutoCAD. An empty family list stays empty (the caller reports it).
    fn pattern_families(&self, pattern: &HatchPattern) -> Vec<PatternLine> {
        let [dx, dy] = self.pattern_origin;
        let mut families = pattern.families();
        if dx != 0.0 || dy != 0.0 {
            for family in &mut families {
                family.base = [family.base[0] + dx, family.base[1] + dy];
            }
        }
        families
    }

    /// The accepted loops for this style (ADR A.3, 1-based depth).
    fn filtered_loops(&self) -> Vec<&HatchLoop> {
        let depths = loop_depths(&self.loops);
        self.loops
            .iter()
            .zip(depths)
            .filter(|(_, depth)| match self.style {
                HatchStyle::Normal => true,
                // Drop depth >= 3, i.e. two or more enclosing loops.
                HatchStyle::Outer => *depth < 2,
                // Drop depth >= 2, i.e. any enclosing loop.
                HatchStyle::Ignore => *depth == 0,
            })
            .map(|(loop_, _)| loop_)
            .collect()
    }

    /// Even-odd fill of the (already filtered) sampled loops, simplified to keep
    /// the triangulation bounded exactly like the pre-P6a importer.
    fn fill_mesh(&self, sampled: &[Vec<[f64; 2]>]) -> Result<crate::hatch::FillMesh, FillError> {
        let tolerance = fill_tolerance(sampled);
        let simplified: Vec<Vec<[f64; 2]>> = sampled
            .iter()
            .filter_map(|loop_| {
                let mut closed = loop_.clone();
                if closed.is_empty() {
                    return None;
                }
                closed.push(closed[0]);
                let mut simplified = simplify(&closed, tolerance);
                if simplified.len() > 1 && simplified.last() == simplified.first() {
                    simplified.pop();
                }
                (simplified.len() >= 3).then_some(simplified)
            })
            .collect();
        fill_rings(&simplified)
    }

    fn mesh_geometry(
        &self,
        fill: crate::hatch::FillMesh,
        colors: Vec<[u8; 3]>,
    ) -> SemanticGeometry {
        let normal = normalize3(self.plane.normal);
        let vertices: Vec<Point3> = fill
            .vertices
            .iter()
            .map(|p| self.plane.to_world(*p))
            .collect();
        let normals = vec![normal; vertices.len()];
        SemanticGeometry::Mesh(Mesh {
            vertices,
            triangles: fill.triangles,
            normals,
            face_sources: Vec::new(),
            colors,
            // The gradient is baked into per-vertex colours; a hatch fill has no
            // texture parameterisation.
            uvs: Vec::new(),
            texture: None,
            // A hatch fill declares no PBR material (ADR-0039 D1).
            pbr: None,
        })
    }
}
/// Transform analytic source edges into the new hatch-plane frame.
///
/// A similarity keeps a circular arc circular and an elliptic arc elliptic, so
/// this re-expresses the edges exactly: centres/endpoints are mapped, lengths
/// scale and the in-plane angles rotate by `delta`. Spline control points keep
/// their weights (the `z` component) and knot vector; only the 2D location and
/// the tangents move.
pub(crate) fn transform_edges(
    edges: &[BoundaryEdge],
    map_point: &impl Fn([f64; 2]) -> [f64; 2],
    delta: f64,
    scale: f64,
) -> Vec<BoundaryEdge> {
    let rotate = |v: [f64; 2]| {
        let (sin, cos) = delta.sin_cos();
        [cos * v[0] - sin * v[1], sin * v[0] + cos * v[1]]
    };
    edges
        .iter()
        .map(|edge| match edge {
            BoundaryEdge::Line { start, end } => BoundaryEdge::Line {
                start: map_point(*start),
                end: map_point(*end),
            },
            BoundaryEdge::CircularArc {
                center,
                radius,
                start_angle,
                end_angle,
                ccw,
            } => BoundaryEdge::CircularArc {
                center: map_point(*center),
                radius: radius * scale,
                start_angle: start_angle + delta,
                end_angle: end_angle + delta,
                ccw: *ccw,
            },
            BoundaryEdge::EllipticArc {
                center,
                major_axis,
                ratio,
                start_angle,
                end_angle,
                ccw,
            } => {
                let axis = rotate([major_axis[0] * scale, major_axis[1] * scale]);
                BoundaryEdge::EllipticArc {
                    center: map_point(*center),
                    major_axis: axis,
                    ratio: *ratio,
                    start_angle: start_angle + delta,
                    end_angle: end_angle + delta,
                    ccw: *ccw,
                }
            }
            BoundaryEdge::Spline {
                degree,
                rational,
                periodic,
                knots,
                control_points,
                fit_points,
                start_tangent,
                end_tangent,
            } => BoundaryEdge::Spline {
                degree: *degree,
                rational: *rational,
                periodic: *periodic,
                knots: knots.clone(),
                control_points: control_points
                    .iter()
                    .map(|p| {
                        let mapped = map_point([p[0], p[1]]);
                        [mapped[0], mapped[1], p[2]]
                    })
                    .collect(),
                fit_points: fit_points.iter().map(|p| map_point(*p)).collect(),
                start_tangent: rotate(*start_tangent),
                end_tangent: rotate(*end_tangent),
            },
        })
        .collect()
}
