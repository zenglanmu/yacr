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
//! The applied-history row records the whole-entity inputs and the actual
//! `sweepTwist`/`sweepTwistLaw` numbers (`record_sweep`); the rebuild chain
//! replays the same geometry through `app_sweep_geom::place`. A face sub-element
//! profile is recorded as its parent body's entity id only, so the history path
//! cannot restore that face and the shared plan refuses it with the plan's own
//! stable `sweep.*` error instead of rebuilding a different geometry.
//!
//! Deliberate subset (NOT IMPLEMENTED): a solved multi-guide surface (this guide
//! is a per-vertex linear morph, not a surface-constrained solve) and non-uniform
//! twist laws (the twist uses the three documented distributions only).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::solids::{solid_body, SOLID_MODELER_UNSUPPORTED, SOLID_TYPE_KEY};
use crate::app_follow_me::{length, sub};
use crate::draw_tool::SWEEP_TWIST_LAW_LINEAR;
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DocumentId, EntityId, Point3,
    Precision, SelectionRef,
};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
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
        let twist_degrees = session
            .tool_parameter(ToolParameter::SweepTwist)
            .number()
            .unwrap_or(0.0);
        let law_number = session
            .tool_parameter(ToolParameter::SweepTwistLaw)
            .number()
            .unwrap_or(SWEEP_TWIST_LAW_LINEAR);
        let placed = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| invalid("sweep.selection_changed", "document not open"))?;
            crate::app_sweep_geom::place(
                document.drawing.as_ref(),
                command.document,
                refs,
                twist_degrees,
                law_number,
            )?
        };
        if placed.is_multi() {
            return self.commit_multi_segment_sweep(session, command, refs, &placed);
        }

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
        let (brep, kernel_diagnostics) = placed.single_brep(
            modeler.as_ref(),
            TaskStamp::new(command.document, session.generation),
        )?;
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
            crate::feature_history::record_sweep(
                &mut session.feature_history,
                cad_domain::EntityId(object.0),
                inputs,
                Some(placed.distance),
                placed.twist_degrees,
                placed.law_number,
            );
        }
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "sweep.applied".into(),
            message: format!(
                "SWEEP: swept the selected {}-vertex profile along a straight path of length \
                 {distance} into an exact solid (the section keeps its initial orientation)",
                placed.ring.len(),
                distance = placed.distance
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
        placed: &crate::app_sweep_geom::PlacedSweep,
    ) -> CadResult<CommandOutcome> {
        let (brep, mesh) = placed.multi_brep()?;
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
            crate::feature_history::record_sweep(
                &mut session.feature_history,
                cad_domain::EntityId(object.0),
                inputs,
                Some(length(sub(
                    placed.input.path[placed.input.path.len() - 1],
                    placed.input.path[0],
                ))),
                placed.twist_degrees,
                placed.law_number,
            );
        }
        if placed.sampled_path {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "sweep.approx_path".into(),
                message: "SWEEP: the curved path was sampled into short straight segments; the \
                          result is a polygonal path approximation"
                    .into(),
            });
        }
        if placed.twist != 0.0 {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "sweep.approx_twist".into(),
                message: format!(
                    "SWEEP: the section was twisted {} degrees about the path direction using the \
                     {} law and each side band was split into two planar triangles; the twisted \
                     bands are a faceted approximation",
                    placed.twist.to_degrees(),
                    placed.law.label()
                ),
            });
        }
        if placed.guide.is_some() {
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
        if placed.sampled_path {
            notes.push("polygonal path approximation");
        }
        if placed.twist != 0.0 {
            notes.push("faceted twist approximation");
        }
        if placed.guide.is_some() {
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
                placed.ring.len(),
                placed.input.path.len() - 1,
            ),
        });
        Ok(outcome)
    }
}
