//! `SWEEP`: sweep one closed profile along one **straight** open path into an
//! exact solid through the kernel's profile-extrusion operation.
//!
//! The selected profile is placed at the path start, perpendicular to the first
//! segment. A single straight segment is extruded by the kernel into an exact
//! prism. A path with more straight segments translates that section along each
//! segment and stitches the translated rings into one exact solid (the section
//! keeps its initial orientation; there is no rotation or twist at the bends).
//! A path that moves backwards against the first segment is refused because the
//! translated section would fold. An ARC, an open SPLINE, or an open LWPOLYLINE
//! with bulges is sampled into short straight segments and fed to the same
//! translated-section chain: an arc spans 16 segments, a spline is adaptively
//! tessellated, and each bulge becomes a 16-segment in-plane arc. The result is
//! then a polygonal path approximation and the command emits `sweep.approx_path`.
//! A closed arc/spline is refused. The source profile and path rows stay exactly
//! as they are.
//!
//! The session `sweepTwist` parameter (degrees) rotates the section about each
//! station's path direction. `sweepTwistLaw` chooses how that total is
//! distributed: `0` linear (cumulative angle proportional to arc length, i.e.
//! constant per unit length), `1` an equal share per path segment, or `2` an
//! eased smoothstep in arc length. Each segment is subdivided so one band turns
//! at most 90 degrees, the twisted side quads are split into two planar
//! triangles, and the command emits `sweep.approx_twist`; a request that needs
//! more bands than the builder allows is refused by name (`sweep.twist_fold`)
//! because a coarser chain would fold the section. An unknown law is
//! `sweep.twist_law` (the channel itself already refuses it by parameter name).
//!
//! One extra open chain may be selected after the path as a **per-vertex guide**.
//! It must carry exactly one point per profile vertex (`sweep.guide_vertex_count`
//! otherwise) and be coplanar with the profile (`sweep.guide_not_coplanar`). At
//! each station every profile vertex is linearly morphed toward its corresponding
//! guide vertex, so the end section is the guide ring and intermediate sections
//! interpolate (`sweep.guide_mapped`). The guide also participates in a twisted
//! chain. A closed or degenerate guide is refused by name.
//!
//! The profile may instead be one **planar B-rep face** selected as a
//! sub-element (`brep:face:<shell>/<face>`): its single straight boundary loop is
//! the section ring and the source body stays as it is. A curved
//! (`sweep.face_curved`), non-planar (`sweep.face_not_planar`), compound
//! (`sweep.face_compound`) or non-B-rep (`sweep.face_unsupported`) face is
//! refused by name.
//!
//! Deliberate subset (NOT IMPLEMENTED): a solved multi-guide surface (this guide
//! is a per-vertex linear morph, not a surface-constrained solve) and non-uniform
//! twist laws (the twist uses the three documented distributions only).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::solids::{
    kernel_failure_message, solid_body, SOLID_MODELER_UNSUPPORTED, SOLID_TYPE_KEY,
};
use crate::app_follow_me::{
    add, align, check_path, check_planar, check_simple, close_line_ring, cross, dot, length, mul,
    normalize, place_ring, plane_basis, profile_plane, sample_circle, sub, SweepInput,
};
use crate::draw_tool::{SWEEP_TWIST_LAW_LINEAR, SWEEP_TWIST_MAX_DEGREES};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell,
    BrepSurface, Completeness, DocumentId, EntityId, Mesh, Point3, Precision, SelectionRef,
    SemanticGeometry,
};
use cad_geometry::{arbitrary_axis, bulge_arc_geometry, NurbsCurve, TessellationParams};
use cad_kernel_adapter::{execute_solid, SolidOperation, SolidOutcome, SolidProduct, SolidRequest};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Keep `SWEEP`'s stable marker even though the profile/path parser is shared
/// with FOLLOWME.
fn reframe(error: CadError) -> CadError {
    match error {
        CadError::InvalidInput(message) => {
            CadError::InvalidInput(message.replacen("followme.", "sweep.", 1))
        }
        other => other,
    }
}

/// One resolved sweep chain: the path, the placed base ring and the optional
/// guide (one point per path station).
struct SweepChain<'a> {
    path: &'a [Point3],
    ring: &'a [Point3],
    sampled_path: bool,
    guide: Option<&'a [Point3]>,
}

impl Application {
    /// `SWEEP`: sweep the selected profile along the selected path.
    pub(crate) fn sweep_selected_profile(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = match &command.payload {
            CommandPayload::SweepProfile(refs) => refs.as_slice(),
            _ => {
                return Err(invalid(
                    "sweep.requires_payload",
                    "SWEEP takes the host-built SweepProfile payload; it is started by its \
                     pre-selection tool",
                ))
            }
        };
        let plan = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| invalid("sweep.selection_changed", "document not open"))?;
            crate::app_sweep_guide::plan(document.drawing.as_ref(), command.document, refs)?
        };
        let input = plan.input;
        check_simple(&input.profile).map_err(reframe)?;
        let (normal, origin) = profile_plane(&input.profile).map_err(reframe)?;
        check_planar(&input.profile, normal, origin).map_err(reframe)?;
        check_path(&input.path).map_err(reframe)?;
        let (u, v) = plane_basis(normal);
        let local: Vec<[f64; 2]> = input
            .profile
            .iter()
            .map(|point| {
                let d = sub(*point, origin);
                [dot(d, u), dot(d, v)]
            })
            .collect();
        let direction = sub(input.path[1], input.path[0]);
        let distance = length(direction);
        let tangent = normalize(direction)
            .ok_or_else(|| invalid("sweep.path_degenerate", "the path has zero length"))?;
        let rotation = align(normal, tangent);
        let ring = place_ring(input.path[0], &rotation, u, v, &local);
        let twist_degrees = session
            .tool_parameter(ToolParameter::SweepTwist)
            .number()
            .unwrap_or(0.0);
        if !twist_degrees.is_finite() || twist_degrees.abs() > SWEEP_TWIST_MAX_DEGREES {
            return Err(invalid(
                "sweep.twist_range",
                format!(
                    "the sweep twist must be finite and within ±{SWEEP_TWIST_MAX_DEGREES} \
                     degrees, got {twist_degrees}"
                ),
            ));
        }
        let twist = twist_degrees.to_radians();
        if input.path.len() > 2 || plan.sampled_path || twist != 0.0 || plan.guide.is_some() {
            return self.commit_multi_segment_sweep(
                session,
                command,
                refs,
                SweepChain {
                    path: &input.path,
                    ring: &ring,
                    sampled_path: plan.sampled_path,
                    guide: plan.guide.as_deref(),
                },
            );
        }

        let curves: Vec<BrepCurve> = (0..ring.len())
            .map(|index| BrepCurve::Line {
                start: ring[index],
                end: ring[(index + 1) % ring.len()],
            })
            .collect();

        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(SOLID_MODELER_UNSUPPORTED.into()));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "sweep.kernel_busy: a solid boolean is running; wait for it to settle before \
                 sweeping"
                    .into(),
            ));
        }
        let request = SolidRequest {
            stamp: TaskStamp::new(command.document, session.generation),
            operation: SolidOperation::ExtrudeProfile {
                profile: &curves,
                direction,
                distance,
            },
        };
        let result = execute_solid(modeler.as_ref(), &request, &|| false)?;
        let (brep, kernel_diagnostics) = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => (brep, diagnostics),
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "sweep.unexpected_mass: the modeler answered a sweep with mass properties"
                        .into(),
                ))
            }
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )))
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    kernel_failure_message(&diagnostics)
                )))
            }
        };
        let body = solid_body(brep, self.solid_tessellator.as_deref())?;
        let mut outcome = self.commit_new_entity_typed(
            session,
            command,
            SemanticGeometry::Body3d(Box::new(body)),
            SOLID_TYPE_KEY,
            "sweep profile",
        )?;
        outcome.diagnostics.extend(kernel_diagnostics);
        if let Some(object) = outcome.objects.first() {
            let inputs: Vec<EntityId> = refs.iter().map(|reference| reference.entity).collect();
            crate::feature_history::record(
                &mut session.feature_history,
                cad_db::FeatureOperation::Sweep,
                cad_domain::EntityId(object.0),
                inputs,
                Some(distance),
            );
        }
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "sweep.applied".into(),
            message: format!(
                "SWEEP: swept the selected {}-vertex profile along a straight path of length \
                 {distance} into an exact solid (the section keeps its initial orientation)",
                ring.len()
            ),
        });
        Ok(outcome)
    }

    /// Multi-segment straight path: translate the placed section along each
    /// segment and stitch the translated rings into one exact solid.
    fn commit_multi_segment_sweep(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        refs: &[SelectionRef],
        chain: SweepChain<'_>,
    ) -> CadResult<CommandOutcome> {
        let twist = session
            .tool_parameter(ToolParameter::SweepTwist)
            .number()
            .unwrap_or(0.0)
            .to_radians();
        let law = crate::app_sweep_guide::TwistLaw::from_number(
            session
                .tool_parameter(ToolParameter::SweepTwistLaw)
                .number()
                .unwrap_or(SWEEP_TWIST_LAW_LINEAR),
        )?;
        let tangent = normalize(sub(chain.path[1], chain.path[0]))
            .ok_or_else(|| invalid("sweep.path_degenerate", "the path has zero length"))?;
        let stations = crate::app_sweep_guide::stations(chain.path, twist, tangent, law)?;
        let rings = crate::app_sweep_guide::rings(chain.ring, chain.path, &stations, chain.guide)?;
        let (brep, mesh) = brep_from_rings(rings, tangent, twist != 0.0 || chain.guide.is_some())?;
        let body = Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(brep)),
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        };
        let mut outcome = self.commit_new_entity_typed(
            session,
            command,
            SemanticGeometry::Body3d(Box::new(body)),
            SOLID_TYPE_KEY,
            "sweep profile",
        )?;
        if let Some(object) = outcome.objects.first() {
            let inputs: Vec<EntityId> = refs.iter().map(|reference| reference.entity).collect();
            crate::feature_history::record(
                &mut session.feature_history,
                cad_db::FeatureOperation::Sweep,
                cad_domain::EntityId(object.0),
                inputs,
                Some(length(sub(chain.path[chain.path.len() - 1], chain.path[0]))),
            );
        }
        if chain.sampled_path {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "sweep.approx_path".into(),
                message: "SWEEP: the curved path was sampled into short straight segments; the \
                          result is a polygonal path approximation"
                    .into(),
            });
        }
        if twist != 0.0 {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "sweep.approx_twist".into(),
                message: format!(
                    "SWEEP: the section was twisted {} degrees about the path direction using the \
                     {} law and each side band was split into two planar triangles; the twisted \
                     bands are a faceted approximation",
                    twist.to_degrees(),
                    law.label()
                ),
            });
        }
        if chain.guide.is_some() {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "sweep.guide_mapped".into(),
                message: "SWEEP guide approximation: each profile vertex is mapped toward its \
                          corresponding guide vertex as the sweep advances; intermediate \
                          sections are a linear interpolation between the profile and guide \
                          rings, not a solved guide constraint"
                    .into(),
            });
        }
        let mut notes: Vec<&str> = Vec::new();
        if chain.sampled_path {
            notes.push("polygonal path approximation");
        }
        if twist != 0.0 {
            notes.push("faceted twist approximation");
        }
        if chain.guide.is_some() {
            notes.push("per-vertex guide mapping");
        }
        let suffix = if notes.is_empty() {
            String::new()
        } else {
            format!(" ({})", notes.join("; "))
        };
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "sweep.applied".into(),
            message: format!(
                "SWEEP: translated the selected {}-vertex section along a {}-segment path into a \
                 solid{suffix}",
                chain.ring.len(),
                chain.path.len() - 1,
            ),
        });
        Ok(outcome)
    }
}

/// Build the solid from one ring per station.
///
/// `triangulate_bands` splits every side quad into two planar triangles, which is
/// the honest shape for a twisted (non-planar) band; the caller labels the result
/// as an approximation.
fn brep_from_rings(
    mut rings: Vec<Vec<Point3>>,
    tangent: Point3,
    triangulate_bands: bool,
) -> CadResult<(BrepData, Mesh)> {
    let count = rings[0].len();
    if count < 3 {
        return Err(invalid(
            "sweep.degenerate",
            "the swept section has fewer than three vertices",
        ));
    }
    let mut area = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for index in 0..count {
        area = add(area, cross(rings[0][index], rings[0][(index + 1) % count]));
    }
    if dot(area, tangent) < 0.0 {
        for ring_ in &mut rings {
            ring_.reverse();
        }
    }

    let bands = rings.len() - 1;
    let per_band = if triangulate_bands { 2 } else { 1 };
    let mut faces = Vec::with_capacity(2 + bands * count * per_band);
    let mut bottom = rings[0].clone();
    bottom.reverse();
    faces.push(plane_face(0, &bottom)?);
    faces.push(plane_face(1, &rings[rings.len() - 1])?);
    let mut id = 2u32;
    for band in 0..bands {
        for index in 0..count {
            let next = (index + 1) % count;
            let quad = [
                rings[band][index],
                rings[band][next],
                rings[band + 1][next],
                rings[band + 1][index],
            ];
            if triangulate_bands {
                faces.push(plane_face(id, &[quad[0], quad[1], quad[2]])?);
                id += 1;
                faces.push(plane_face(id, &[quad[0], quad[2], quad[3]])?);
                id += 1;
            } else {
                faces.push(plane_face(id, &quad)?);
                id += 1;
            }
        }
    }

    let mut vertices = Vec::with_capacity(rings.len() * count);
    for ring_ in &rings {
        vertices.extend(ring_.iter().copied());
    }
    let mut triangles = Vec::new();
    for index in 1..count - 1 {
        triangles.push([0, (index + 1) as u32, index as u32]);
    }
    let top = (bands * count) as u32;
    for index in 1..count - 1 {
        triangles.push([top, top + index as u32, top + (index + 1) as u32]);
    }
    for band in 0..bands {
        let low = (band * count) as u32;
        let up = ((band + 1) * count) as u32;
        for index in 0..count {
            let next = ((index + 1) % count) as u32;
            triangles.push([low + index as u32, low + next, up + next]);
            triangles.push([low + index as u32, up + next, up + index as u32]);
        }
    }
    Ok((
        BrepData {
            shells: vec![BrepShell { id: 0, faces }],
            placement: None,
            tolerance: None,
            kernel_record: None,
        },
        Mesh {
            vertices,
            triangles,
            ..Mesh::default()
        },
    ))
}

fn plane_face(id: u32, cycle: &[Point3]) -> CadResult<BrepFace> {
    let origin = cycle[0];
    let u_dir = normalize(sub(cycle[1], origin))
        .ok_or_else(|| invalid("sweep.degenerate", "a face edge has zero length"))?;
    let normal =
        normalize(cross(sub(cycle[1], origin), sub(cycle[2], origin))).ok_or_else(|| {
            invalid(
                "sweep.degenerate",
                "a face cycle is collinear or degenerate",
            )
        })?;
    Ok(BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop {
            edges: (0..cycle.len())
                .map(|index| BrepCurve::Line {
                    start: cycle[index],
                    end: cycle[(index + 1) % cycle.len()],
                })
                .collect(),
        }],
        tolerance: None,
        domain: None,
    })
}
