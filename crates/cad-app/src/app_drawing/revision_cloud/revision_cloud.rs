#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `REVCLOUD`: convert, build or modify one revision cloud.
    pub(crate) fn revision_cloud(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let options = options(command)?;
        // The stored `REVCLOUDPROPERTIES` token is read once here and threaded to
        // every build path; the field's own `Arc Length` overrides it.
        let session_token = session.drafting_extras.revcloud_arc_length();
        match &options.mode {
            RevisionCloudMode::Style(style) => {
                validate_explicit_chord(options.arc_length)?;
                match style {
                    RevCloudStyle::Normal => Ok(CommandOutcome {
                        objects: Vec::new(),
                        changes: None,
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "revcloud.style".into(),
                            message: "REVCLOUD Style Normal: Normal is this build's only stored \
                                      style; nothing changes"
                                .into(),
                        }],
                        measurement: None,
                        point_report: None,
                    }),
                    RevCloudStyle::Calligraphy => Err(unsupported(
                        "style_unsupported",
                        "REVCLOUD Style Calligraphy: the calligraphy style is a brush-stroke \
                         rendering of the arcs, and this build's cloud is a polyline whose only \
                         per-segment shape parameter is the bulge (one circular arc); no stored \
                         field can carry the style, so the command is refused instead of being \
                         drawn as Normal (Normal remains the only cloud style)",
                    )),
                }
            }
            RevisionCloudMode::Object => self.revcloud_object(session, command, &options),
            RevisionCloudMode::Rectangular {
                first,
                second,
                reverse,
            } => {
                validate_build_points(&[*first, *second])?;
                let min_x = first.x.min(second.x);
                let max_x = first.x.max(second.x);
                let min_y = first.y.min(second.y);
                let max_y = first.y.max(second.y);
                if max_x - min_x <= 1e-12 || max_y - min_y <= 1e-12 {
                    return Err(invalid(
                        "degenerate",
                        "the two rectangle corners must span a positive width and height",
                    ));
                }
                let z = first.z;
                let points = vec![
                    Point3 {
                        x: min_x,
                        y: min_y,
                        z,
                    },
                    Point3 {
                        x: max_x,
                        y: min_y,
                        z,
                    },
                    Point3 {
                        x: max_x,
                        y: max_y,
                        z,
                    },
                    Point3 {
                        x: min_x,
                        y: max_y,
                        z,
                    },
                ];
                let (chord, source) = chord_length(
                    options.arc_length,
                    session_token,
                    bounding_diagonal(&points),
                )?;
                let geometry = resample_cloud(points, true, chord, *reverse)?;
                let mut outcome =
                    self.commit_new_entity(session, command, geometry, "revision cloud")?;
                outcome.diagnostics.push(Diagnostic {
                    object: outcome.objects.first().copied(),
                    code: "revcloud.applied".into(),
                    message: format!(
                        "REVCLOUD Rectangular: built a closed cloud with chord {chord} from the \
                         {} and reverse {reverse}",
                        source.label()
                    ),
                });
                Ok(outcome)
            }
            RevisionCloudMode::Polygonal {
                points,
                closed,
                reverse,
            }
            | RevisionCloudMode::Freehand {
                points,
                closed,
                reverse,
            } => {
                validate_build_points(points)?;
                let (chord, source) =
                    chord_length(options.arc_length, session_token, bounding_diagonal(points))?;
                let geometry = resample_cloud(points.clone(), *closed, chord, *reverse)?;
                let mut outcome =
                    self.commit_new_entity(session, command, geometry, "revision cloud")?;
                outcome.diagnostics.push(Diagnostic {
                    object: outcome.objects.first().copied(),
                    code: "revcloud.applied".into(),
                    message: format!(
                        "REVCLOUD {}: built a {} cloud with chord {chord} from the {} and reverse \
                         {reverse}",
                        if *closed { "closed path" } else { "open path" },
                        if *closed { "closed" } else { "open" },
                        source.label()
                    ),
                });
                Ok(outcome)
            }
            RevisionCloudMode::Modify {
                target,
                add_points,
                erase_side,
            } => self.revcloud_modify(
                command,
                target,
                add_points,
                *erase_side,
                &options,
                session_token,
            ),
        }
    }

    /// `REVCLOUD Object`: convert the one selected path entity.
    fn revcloud_object(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        options: &RevisionCloudOptions,
    ) -> CadResult<CommandOutcome> {
        let references = session.selection.refs().to_vec();
        let reference = match references.as_slice() {
            [] => {
                return Err(invalid(
                    "selection",
                    "REVCLOUD Object mode converts exactly one selected path, got none selected",
                ));
            }
            [one] => one.clone(),
            many => {
                return Err(invalid(
                    "selection",
                    format!(
                        "REVCLOUD Object mode converts exactly one selected path, got {} selected",
                        many.len()
                    ),
                ));
            }
        };
        if reference.document != command.document {
            return Err(invalid(
                "not_addressable",
                format!(
                    "the selected ref for entity {} belongs to another document",
                    reference.entity.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(unsupported(
                "not_addressable",
                format!(
                    "REVCLOUD needs an addressable model-space path; entity {} is referenced \
                     through a block instance or a sub-element",
                    reference.entity.0
                ),
            ));
        }
        let document_id = command.document;
        let entity = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .entity(reference.entity)
            .cloned()
            .ok_or_else(|| {
                invalid(
                    "target_missing",
                    format!(
                        "entity {} does not exist in this drawing",
                        reference.entity.0
                    ),
                )
            })?;
        if entity.space != SpaceId::Model {
            return Err(unsupported(
                "not_addressable",
                format!(
                    "REVCLOUD converts model-space paths only; entity {} is in another space",
                    entity.id.0
                ),
            ));
        }
        if !matches!(
            entity.geometry,
            SemanticGeometry::Polyline { .. }
                | SemanticGeometry::Circle { .. }
                | SemanticGeometry::Ellipse { .. }
                | SemanticGeometry::Spline { .. }
        ) {
            return Err(unsupported(
                "not_convertible",
                format!(
                    "REVCLOUD Object mode converts CIRCLE, ELLIPSE, LWPOLYLINE and SPLINE; {} is \
                     not supported",
                    class_name(&entity.geometry)
                ),
            ));
        }
        let (chord, source) = chord_length(
            options.arc_length,
            session.drafting_extras.revcloud_arc_length(),
            source_diagonal(&entity),
        )?;
        let (points, closed) = flatten_source(&entity, chord)?;
        let geometry = resample_cloud(points, closed, chord, false)?;
        let edges = match &geometry {
            SemanticGeometry::Polyline { points, .. } => points.len(),
            _ => 0,
        };
        commit_updated_cloud(
            self,
            document_id,
            entity,
            geometry,
            "revcloud",
            format!(
                "REVCLOUD Object: converted the selected path into a {} cloud with {edges} \
                 arc(s) of chord {chord} from the {}",
                if closed { "closed" } else { "open" },
                source.label()
            ),
        )
    }

    /// `REVCLOUD Modify`: add points and erase the picked side.
    fn revcloud_modify(
        &mut self,
        command: &Command,
        target: &cad_domain::SelectionRef,
        add_points: &[Point3],
        erase_side: Point3,
        options: &RevisionCloudOptions,
        session_token: f64,
    ) -> CadResult<CommandOutcome> {
        if target.document != command.document {
            return Err(invalid(
                "not_addressable",
                format!(
                    "the selected ref for entity {} belongs to another document",
                    target.entity.0
                ),
            ));
        }
        if !target.instance.0.is_empty() || target.sub_element.is_some() {
            return Err(unsupported(
                "not_addressable",
                format!(
                    "REVCLOUD Modify needs an addressable model-space cloud; entity {} is \
                     referenced through a block instance or a sub-element",
                    target.entity.0
                ),
            ));
        }
        let document_id = command.document;
        let entity = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .entity(target.entity)
            .cloned()
            .ok_or_else(|| {
                invalid(
                    "target_missing",
                    format!("entity {} does not exist in this drawing", target.entity.0),
                )
            })?;
        if entity.space != SpaceId::Model {
            return Err(unsupported(
                "not_addressable",
                format!(
                    "REVCLOUD Modify converts model-space clouds only; entity {} is in another \
                     space",
                    entity.id.0
                ),
            ));
        }
        if !matches!(entity.geometry, SemanticGeometry::Polyline { .. }) {
            return Err(unsupported(
                "not_polyline",
                format!(
                    "REVCLOUD Modify needs a POLYLINE cloud; {} is not supported",
                    class_name(&entity.geometry)
                ),
            ));
        }
        validate_build_points(add_points)?;
        if !is_finite_point(erase_side) {
            return Err(invalid("degenerate", "the erase-side pick is not finite"));
        }
        let (chord, source) =
            chord_length(options.arc_length, session_token, source_diagonal(&entity))?;
        let (mut points, closed) = flatten_source(&entity, chord)?;
        if !closed {
            return Err(invalid(
                "modify_open",
                "REVCLOUD Modify erases a side of a closed cloud; the selected polyline is open",
            ));
        }
        insert_add_points(&mut points, add_points);
        let cloud = resample_cloud(points, true, chord, false)?;
        let (points, bulges) = match cloud {
            SemanticGeometry::Polyline { points, bulges, .. } => (points, bulges),
            _ => {
                return Err(CadError::Invariant(
                    "REVCLOUD Modify: resampling did not produce a polyline".into(),
                ));
            }
        };
        let geometry = erase_nearest_segment(&points, &bulges, erase_side)?;
        let edges = match &geometry {
            SemanticGeometry::Polyline { points, .. } => points.len(),
            _ => 0,
        };
        commit_updated_cloud(
            self,
            document_id,
            entity,
            geometry,
            "revcloud",
            format!(
                "REVCLOUD Modify: inserted {} point(s) and erased the arc nearest the pick, \
                 leaving an open {edges}-vertex cloud with chord {chord} from the {}",
                add_points.len(),
                source.label()
            ),
        )
    }
}
