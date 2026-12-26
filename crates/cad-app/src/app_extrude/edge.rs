#![allow(unused_imports, unused_macros)]
use super::*;

/// One straight profile edge in the order it is traversed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Edge {
    pub(crate) start: Point3,
    pub(crate) end: Point3,
}
impl Application {
    /// `EXTRUDE`: extrude the selected closed profile into a new exact solid.
    pub(crate) fn extrude_selected_profile(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = match &command.payload {
            CommandPayload::ProfileRefs(refs) => refs.as_slice(),
            _ => {
                return Err(invalid(
                    "extrude.requires_profile",
                    "EXTRUDE takes the host-built ProfileRefs payload; it is started \
                     by its pre-selection tool or an explicit payload, never a bare typed line",
                ))
            }
        };
        let distance = validate_extrude_distance(
            session
                .tool_parameter(ToolParameter::ExtrudeDistance)
                .number()
                .unwrap_or(0.0),
        )?;
        let symmetric = extrude_symmetric(session)?;
        let profile = self.profile_from_refs(command.document, refs)?;

        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "extrude.kernel_busy: a solid boolean is running; wait for it to settle before \
                 extruding"
                    .into(),
            ));
        }
        let one_sided_direction = if distance > 0.0 {
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            }
        } else {
            Point3 {
                x: 0.0,
                y: 0.0,
                z: -1.0,
            }
        };
        let (curves, direction, extrusion_distance) =
            symmetric_extrusion(&profile.curves, one_sided_direction, distance, symmetric)?;
        let request = SolidRequest {
            stamp: TaskStamp::new(command.document, session.generation),
            operation: SolidOperation::ExtrudeProfile {
                profile: &curves,
                direction,
                distance: extrusion_distance,
            },
        };
        let result = execute_solid(modeler.as_ref(), &request, &|| false)?;
        let (brep, kernel_diagnostics) = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => (brep, diagnostics),
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "extrude.unexpected_mass: the modeler answered an extrusion with mass \
                     properties"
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
                    crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                )))
            }
        };

        let body = crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
        let mut outcome = self.commit_new_entity_typed(
            session,
            command,
            SemanticGeometry::Body3d(Box::new(body)),
            crate::app_drawing::solids::SOLID_TYPE_KEY,
            "extrude profile",
        )?;
        outcome.diagnostics.extend(kernel_diagnostics);
        if let Some(object) = outcome.objects.first() {
            let inputs: Vec<cad_domain::EntityId> =
                refs.iter().map(|reference| reference.entity).collect();
            if symmetric {
                crate::feature_history::record_symmetric(
                    &mut session.feature_history,
                    cad_db::FeatureOperation::Extrude,
                    cad_domain::EntityId(object.0),
                    inputs,
                    Some(distance.abs()),
                    true,
                );
            } else {
                crate::feature_history::record(
                    &mut session.feature_history,
                    cad_db::FeatureOperation::Extrude,
                    cad_domain::EntityId(object.0),
                    inputs,
                    Some(distance),
                );
            }
        }
        let message = if symmetric {
            format!(
                "EXTRUDE: extruded the selected {} profile by {} symmetrically about the \
                 profile plane along the work plane normal",
                profile.description,
                distance.abs()
            )
        } else {
            format!(
                "EXTRUDE: extruded the selected {} profile by {distance} along the work plane \
                 normal",
                profile.description
            )
        };
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "extrude.applied".into(),
            message,
        });
        Ok(outcome)
    }

    /// Whether the selected top-level rows are one closed XY-parallel profile.
    ///
    /// This is [`Self::profile_from_refs`]'s predicate, exposed read-only so the
    /// host can start **Push/Pull** on a drawn rectangle or circle the way
    /// SketchUp does (there is no face to pick before the first extrusion) and
    /// route it to `EXTRUDE`. It builds nothing, opens no transaction and bumps
    /// no revision; the command validates the same rows again at execute time,
    /// so a document that changed between start and Enter still refuses by name.
    ///
    /// A sub-element or block-instance reference is never a profile: those name
    /// existing geometry, not the loop the user drew.
    pub fn closed_profile_selection(&self, document: DocumentId, refs: &[SelectionRef]) -> bool {
        !refs.is_empty() && self.profile_from_refs(document, refs).is_ok()
    }

    /// Build the one closed XY-parallel profile the selected rows describe.
    pub(crate) fn profile_from_refs(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
    ) -> CadResult<ExtrudeProfile> {
        let drawing = self
            .workspace
            .documents
            .get(&document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        let mut seen: Vec<EntityId> = Vec::new();
        let mut edges: Vec<Edge> = Vec::new();
        let mut circle: Option<(Point3, Point3, f64)> = None;
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "extrude.selection_changed",
                    "the selected row belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "extrude.not_addressable",
                    "EXTRUDE reads whole top-level entities, never a block member or a \
                     sub-element",
                ));
            }
            if seen.contains(&reference.entity) {
                continue;
            }
            seen.push(reference.entity);
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "extrude.selection_changed",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "extrude.not_model_space",
                    format!("entity {} is not in model space", entity.id.0),
                ));
            }
            // Construction geometry never contributes to a feature profile: it is
            // skipped exactly like an unselected row, so a closed loop with one
            // construction edge refuses as not closed (and a fully-construction
            // selection has no profile edge at all).
            if drawing.entity_render_attributes(entity.id).construction {
                continue;
            }
            match &entity.geometry {
                SemanticGeometry::Line { start, end } => edges.push(Edge {
                    start: *start,
                    end: *end,
                }),
                SemanticGeometry::Circle {
                    center,
                    normal,
                    radius,
                } => {
                    if circle.is_some() {
                        return Err(invalid(
                            "extrude.profile_unsupported",
                            "EXTRUDE accepts one circle at a time",
                        ));
                    }
                    circle = Some((*center, *normal, *radius));
                }
                SemanticGeometry::Polyline {
                    points,
                    bulges,
                    closed,
                    ..
                } => {
                    if !closed {
                        return Err(invalid(
                            "extrude.profile_not_closed",
                            format!("polyline {} is open", entity.id.0),
                        ));
                    }
                    if points.len() < 3 {
                        return Err(invalid(
                            "extrude.profile_unsupported",
                            format!(
                                "polyline {} has {} vertices; a closed profile needs at least 3",
                                entity.id.0,
                                points.len()
                            ),
                        ));
                    }
                    if bulges.iter().any(|bulge| bulge.abs() > 1e-12) {
                        return Err(invalid(
                            "extrude.profile_unsupported",
                            format!(
                                "polyline {} has arc segments; this build extrudes straight \
                                 LWPOLYLINE profiles only",
                                entity.id.0
                            ),
                        ));
                    }
                    for index in 0..points.len() {
                        edges.push(Edge {
                            start: points[index],
                            end: points[(index + 1) % points.len()],
                        });
                    }
                }
                other => {
                    return Err(invalid(
                        "extrude.profile_unsupported",
                        format!(
                            "entity {} is {} ({}); EXTRUDE accepts LINE, a closed straight \
                             LWPOLYLINE or one CIRCLE",
                            entity.id.0,
                            entity.object.type_key,
                            geometry_name(other)
                        ),
                    ))
                }
            }
        }
        if let Some((center, normal, radius)) = circle {
            if !edges.is_empty() {
                return Err(invalid(
                    "extrude.profile_unsupported",
                    "a circle profile must be the only selected row",
                ));
            }
            let normal = if normal.z.abs() >= 1.0 - 1e-9 {
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: normal.z.signum(),
                }
            } else {
                return Err(invalid(
                    "extrude.not_planar",
                    "the selected circle is not parallel to the XY work plane",
                ));
            };
            return Ok(ExtrudeProfile {
                curves: vec![BrepCurve::Circle {
                    center,
                    normal,
                    u_dir: Point3 {
                        x: 1.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    radius,
                }],
                description: "circle".into(),
            });
        }
        let ordered = close_chain(edges)?;
        let z = ordered[0].start.z;
        if ordered
            .iter()
            .any(|edge| (edge.start.z - z).abs() > 1e-7 || (edge.end.z - z).abs() > 1e-7)
        {
            return Err(invalid(
                "extrude.not_planar",
                "the selected profile leaves one plane parallel to the XY work plane",
            ));
        }
        let count = ordered.len();
        Ok(ExtrudeProfile {
            curves: ordered
                .into_iter()
                .map(|edge| BrepCurve::Line {
                    start: edge.start,
                    end: edge.end,
                })
                .collect(),
            description: format!("{count}-segment"),
        })
    }
}
