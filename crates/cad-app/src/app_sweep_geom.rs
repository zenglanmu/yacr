//! Shared `SWEEP` geometry: one selection plan to a placed section ring and the
//! exact B-rep the command and the applied-history rebuild both consume.
//!
//! The `SWEEP` command (`app_sweep.rs`) and the history rebuild
//! (`feature_rebuild.rs` through [`place`]) read the profile/path/guide the same
//! way: `app_sweep_guide::plan` classifies the selection refs, [`place`] checks
//! the profile plane and path and places the section at the path start, and the
//! twist degrees and law number are validated with the command's own rules
//! (`sweep.twist_range`, `sweep.twist_law`). The command passes the session
//! parameters; the rebuild passes the row's `sweep_twist` and `sweep_twist_law`
//! so a replayed sweep produces the same B-rep.
//!
//! A single straight segment with no twist and no guide is extruded by the
//! solid modeler (`ExtrudeProfile`); every path with more than two points, a
//! sampled curved path, a non-zero twist, or a guide uses the analytic station
//! chain and needs no modeler. The history path builds its refs from the row's
//! whole-entity ids only, so a face sub-element profile cannot be restored: the
//! plan's own stable `sweep.*` refusal fires instead of rebuilding a different
//! geometry.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::solids::kernel_failure_message;
use crate::app_follow_me::{
    add, align, check_path, check_planar, check_simple, cross, dot, length, mul, normalize,
    place_ring, plane_basis, profile_plane, sub, SweepInput,
};
use crate::app_sweep_guide::{TwistLaw, SweepPlan};
use crate::draw_tool::SWEEP_TWIST_MAX_DEGREES;
use cad_db::DrawingDatabase;
use cad_domain::{
    BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell, BrepSurface, DocumentId, Mesh, Point3,
    SelectionRef, TaskStamp,
};
use cad_kernel_adapter::{
    execute_solid, SolidModeler, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
};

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

/// One resolved sweep: the validated chain, the placed base ring and the twist
/// settings that decide between the kernel single-segment path and the analytic
/// station chain.
pub(crate) struct PlacedSweep {
    pub(crate) input: SweepInput,
    pub(crate) sampled_path: bool,
    pub(crate) guide: Option<Vec<Point3>>,
    pub(crate) ring: Vec<Point3>,
    pub(crate) direction: Point3,
    pub(crate) distance: f64,
    pub(crate) tangent: Point3,
    pub(crate) twist_degrees: f64,
    pub(crate) twist: f64,
    pub(crate) law: TwistLaw,
    pub(crate) law_number: f64,
}

/// Resolve the selection, validate the profile/path chain and the twist
/// settings, and place the profile ring at the path start.
///
/// The checks run in the command's historical order: plan, profile
/// simple/plane, path, ring placement, twist range, then the twist law. The
/// `twist_degrees` and `law_number` come from the session in the command and
/// from the recorded row in the rebuild.
pub(crate) fn place(
    drawing: &DrawingDatabase,
    document: DocumentId,
    refs: &[SelectionRef],
    twist_degrees: f64,
    law_number: f64,
) -> CadResult<PlacedSweep> {
    let SweepPlan {
        input,
        sampled_path,
        guide,
    } = crate::app_sweep_guide::plan(drawing, document, refs)?;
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
    let law = TwistLaw::from_number(law_number)?;
    Ok(PlacedSweep {
        input,
        sampled_path,
        guide,
        ring,
        direction,
        distance,
        tangent,
        twist_degrees,
        twist,
        law,
        law_number,
    })
}

impl PlacedSweep {
    /// Whether the geometry needs the multi-station analytic chain rather than
    /// the single-segment kernel extrusion.
    pub(crate) fn is_multi(&self) -> bool {
        self.input.path.len() > 2
            || self.sampled_path
            || self.twist != 0.0
            || self.guide.is_some()
    }

    /// Extrude the placed ring along the first straight segment via the kernel.
    pub(crate) fn single_brep(
        &self,
        modeler: &dyn SolidModeler,
        stamp: TaskStamp,
    ) -> CadResult<(BrepData, Vec<Diagnostic>)> {
        let curves: Vec<BrepCurve> = (0..self.ring.len())
            .map(|index| BrepCurve::Line {
                start: self.ring[index],
                end: self.ring[(index + 1) % self.ring.len()],
            })
            .collect();
        let request = SolidRequest {
            stamp,
            operation: SolidOperation::ExtrudeProfile {
                profile: &curves,
                direction: self.direction,
                distance: self.distance,
            },
        };
        let result = execute_solid(modeler, &request, &|| false)?;
        match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => {
                Ok((brep, diagnostics))
            }
            SolidOutcome::Success(SolidProduct::Mass(_)) => Err(CadError::Invariant(
                "sweep.unexpected_mass: the modeler answered a sweep with mass properties".into(),
            )),
            SolidOutcome::Unsupported { reason } => Err(CadError::Unsupported(format!(
                "{}: {}",
                reason.code, reason.detail
            ))),
            SolidOutcome::Failed { diagnostics } => Err(CadError::Unsupported(format!(
                "solid.kernel_failed: {}",
                kernel_failure_message(&diagnostics)
            ))),
        }
    }

    /// Build the translated/twisted/guided station chain into one exact B-rep.
    pub(crate) fn multi_brep(&self) -> CadResult<(BrepData, Mesh)> {
        let stations =
            crate::app_sweep_guide::stations(&self.input.path, self.twist, self.tangent, self.law)?;
        let rings = crate::app_sweep_guide::rings(
            &self.ring,
            &self.input.path,
            &stations,
            self.guide.as_deref(),
        )?;
        brep_from_rings(
            rings,
            self.tangent,
            self.twist != 0.0 || self.guide.is_some(),
        )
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
