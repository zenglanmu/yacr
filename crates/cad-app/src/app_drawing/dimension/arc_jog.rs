//! DIMARC (arc-length) and DIMJOGGED (jogged large-radius) creation.
//!
//! Both commands share the dimension create funnel: resolve the input to plain
//! data first, synthesize through the domain builder (the single display
//! authority), then insert one `Dimension` entity on the active layer in one
//! transaction / one undo step. Every refusal happens before the funnel and
//! writes nothing.
//!
//! * `DIMARC`: payload-free reads the one selected `ARC` entity; the typed
//!   payload is `DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>`.
//! * `DIMJOGGED`: the typed selection form is
//!   `DIMJOGGED <center_x> <center_y> <jog_x> <jog_y> [<angle_deg>]` and reads
//!   the one selected `CIRCLE`/`ARC`; the explicit form is
//!   `DIMJOGGED <def_x> <def_y> <chord_x> <chord_y> <jog_x> <jog_y> <center_x>
//!   <center_y> [<angle_deg>]` and consumes no selection. The bare selector
//!   (payload `None`) keeps a named refusal: the interactive centre/jog
//!   prompts are not implemented.

#![allow(unused_imports, unused_macros)]
use super::*;

/// The radius/angle tolerances shared with the other dimension creators.
const ARC_EPSILON: f64 = 1e-9;

impl Application {
    /// DIMARC: create one arc-length dimension.
    pub(crate) fn dim_arc(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (definition, source) = match &command.payload {
            CommandPayload::None => {
                let (source, geometry) =
                    self.selected_geometry(session, command, "dimarc", "DIMARC")?;
                (arc_definition_from_geometry(&geometry)?, Some(source))
            }
            CommandPayload::DimArc(input) => (arc_definition_from_input(input)?, None),
            _ => {
                return Err(CadError::InvalidInput(
                    "dimarc.argument: DIMARC needs a DimArc { center, radius, start_angle, \
                     end_angle } payload or one selected ARC; nothing was written"
                        .into(),
                ));
            }
        };
        let document_id = command.document;
        let (style_name, style) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            super::super::helpers::current_dim_style(document.drawing.as_ref(), session)?
        };
        let dimension = DimensionGeometry::synthesized(definition, style_name, style, None)
            .map_err(|_| {
                CadError::InvalidInput(
                    "dimarc.degenerate: the arc has no positive sweep to measure; nothing was \
                     written"
                        .into(),
                )
            })?;
        if !dimension.measurement().is_finite() || dimension.measurement() <= MIN_DIMENSION_EXTENT {
            return Err(CadError::InvalidInput(
                "dimarc.degenerate: the arc-length measurement is zero; nothing was written".into(),
            ));
        }
        // R58: the selected-ARC form records the source ARC (centre + radius +
        // start/sweep anchor) so later source edits rebuild the dimension in the
        // same transaction; the typed payload form stays non-associative. R59:
        // only `DIMASSOC = 2` records that association.
        let dimension = match source {
            Some(source) if session.dim_assoc_creation_associates() => dimension
                .with_associativity(Some(DimensionAssociativity::new(
                    source,
                    DimensionAssocAnchor::CenterRadiusAngles,
                )))?,
            None => dimension,
            Some(_) => dimension,
        };
        let mut outcome = self.commit_new_entity(
            session,
            command,
            SemanticGeometry::Dimension(Box::new(dimension)),
            "create dimarc",
        )?;
        if source.is_some() {
            note_dim_assoc_creation_skipped(session, &mut outcome);
        }
        Ok(outcome)
    }

    /// DIMJOGGED: create one jogged large-radius dimension.
    pub(crate) fn dim_jogged(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::DimJogged(input) = &command.payload else {
            return Err(CadError::InvalidInput(
                "dimjogged.argument: DIMJOGGED needs the typed form DIMJOGGED <center_x> \
                 <center_y> <jog_x> <jog_y> [<angle_deg>] with one selected CIRCLE/ARC, or the \
                 explicit DIMJOGGED <def_x> <def_y> <chord_x> <chord_y> <jog_x> <jog_y> \
                 <center_x> <center_y> [<angle_deg>]; the interactive prompts are not available \
                 and nothing was written"
                    .into(),
            ));
        };
        if !is_finite_point(input.override_center)
            || !is_finite_point(input.jog_point)
            || !input.jog_angle.is_finite()
        {
            return Err(CadError::InvalidInput(
                "dimjogged.argument: the typed jog point, centre and angle must be finite".into(),
            ));
        }
        let mut source: Option<EntityId> = None;
        let (definition_point, chord_point, override_center, jog_point, normal) =
            match (input.definition, input.chord) {
                (Some(definition), Some(chord)) => {
                    if !is_finite_point(definition) || !is_finite_point(chord) {
                        return Err(CadError::InvalidInput(
                            "dimjogged.argument: the explicit definition and chord points must be \
                             finite"
                                .into(),
                        ));
                    }
                    (
                        definition,
                        chord,
                        input.override_center,
                        input.jog_point,
                        Point3 {
                            x: 0.0,
                            y: 0.0,
                            z: 1.0,
                        },
                    )
                }
                (None, None) => {
                    let (selected, geometry) =
                        self.selected_geometry(session, command, "dimjogged", "DIMJOGGED")?;
                    source = Some(selected);
                    let frame = resolve_arc_or_circle(&geometry, "DIMJOGGED").map_err(|_| {
                        CadError::Unsupported(format!(
                            "dimjogged.not_circle_or_arc: DIMJOGGED needs one selected CIRCLE or \
                             ARC; {} is not supported; nothing was written",
                            geometry_kind(&geometry)
                        ))
                    })?;
                    if frame.normal.x.abs() > 1e-9 || frame.normal.y.abs() > 1e-9 {
                        return Err(CadError::InvalidInput(
                            "dimjogged.plane: DIMJOGGED needs a CIRCLE/ARC in the XY plane; \
                             off-plane dimension creation is not implemented; nothing was written"
                                .into(),
                        ));
                    }
                    if !frame.radius.is_finite() || frame.radius <= MIN_DIMENSION_EXTENT {
                        return Err(CadError::InvalidInput(
                            "dimjogged.degenerate: DIMJOGGED needs a CIRCLE/ARC with a positive \
                             finite radius; nothing was written"
                                .into(),
                        ));
                    }
                    let center = frame.center;
                    let dx = input.jog_point.x - center.x;
                    let dy = input.jog_point.y - center.y;
                    let len = dx.hypot(dy);
                    let (ux, uy) = if !len.is_finite() || len <= ARC_EPSILON {
                        (1.0, 0.0)
                    } else {
                        (dx / len, dy / len)
                    };
                    let chord = Point3 {
                        x: center.x + ux * frame.radius,
                        y: center.y + uy * frame.radius,
                        z: center.z,
                    };
                    let override_center = Point3 {
                        x: input.override_center.x,
                        y: input.override_center.y,
                        z: center.z,
                    };
                    let jog_point = Point3 {
                        x: input.jog_point.x,
                        y: input.jog_point.y,
                        z: center.z,
                    };
                    (center, chord, override_center, jog_point, frame.normal)
                }
                _ => {
                    return Err(CadError::InvalidInput(
                        "dimjogged.argument: the explicit form needs both a definition point and \
                         a chord point; nothing was written"
                            .into(),
                    ));
                }
            };
        let measurement = distance(definition_point, chord_point);
        if !measurement.is_finite() || measurement <= MIN_DIMENSION_EXTENT {
            return Err(CadError::InvalidInput(
                "dimjogged.degenerate: the definition and chord points measure zero; nothing was \
                 written"
                    .into(),
            ));
        }
        let definition = DimensionDefinition {
            kind: DimensionKind::LargeRadial {
                jog_angle: input.jog_angle,
            },
            points: DimensionPoints::LargeRadial {
                definition: definition_point,
                chord: chord_point,
                override_center,
                jog: jog_point,
            },
            text_middle: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            text_rotation: 0.0,
            normal,
        };
        let document_id = command.document;
        let (style_name, style) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            super::super::helpers::current_dim_style(document.drawing.as_ref(), session)?
        };
        let dimension = DimensionGeometry::synthesized(definition, style_name, style, None)
            .map_err(|_| {
                CadError::InvalidInput(
                    "dimjogged.degenerate: the jogged dimension cannot be synthesized; nothing \
                     was written"
                        .into(),
                )
            })?;
        // R58: the selected-CIRCLE/ARC form records the source (centre + radius +
        // jog/chord direction anchor); the explicit point form stays
        // non-associative. R59: only `DIMASSOC = 2` records that association.
        let dimension = match source {
            Some(source) if session.dim_assoc_creation_associates() => dimension
                .with_associativity(Some(DimensionAssociativity::new(
                    source,
                    DimensionAssocAnchor::CenterRadiusChord,
                )))?,
            None => dimension,
            Some(_) => dimension,
        };
        let mut outcome = self.commit_new_entity(
            session,
            command,
            SemanticGeometry::Dimension(Box::new(dimension)),
            "create dimjogged",
        )?;
        if source.is_some() {
            note_dim_assoc_creation_skipped(session, &mut outcome);
        }
        Ok(outcome)
    }

    /// Resolve the one selected top-level entity for the payload-free forms.
    fn selected_geometry(
        &self,
        session: &SessionState,
        command: &Command,
        prefix: &str,
        name: &str,
    ) -> CadResult<(EntityId, SemanticGeometry)> {
        let refs = session.selection.refs();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "{prefix}.selection: {name} needs exactly one selected entity; the selection is \
                 empty and nothing was written"
            )));
        }
        if refs.len() != 1 {
            return Err(CadError::InvalidInput(format!(
                "{prefix}.selection: {name} needs exactly one selected entity, got {}; nothing \
                 was written",
                refs.len()
            )));
        }
        let reference = &refs[0];
        if reference.document != command.document {
            return Err(CadError::InvalidInput(format!(
                "{prefix}.selection: the selected entity belongs to another document; nothing \
                 was written"
            )));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(CadError::Unsupported(format!(
                "{prefix}.selection: block-instance and sub-element references are not \
                 addressable; nothing was written"
            )));
        }
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let entity = document.drawing.entity(reference.entity).ok_or_else(|| {
            CadError::InvalidInput(format!(
                "{prefix}.selection: entity {} is not in the drawing; nothing was written",
                reference.entity.0
            ))
        })?;
        Ok((reference.entity, entity.geometry.clone()))
    }
}

/// Build the arc-length definition from the typed centre/radius/angle input.
fn arc_definition_from_input(input: &crate::DimArcCommand) -> CadResult<DimensionDefinition> {
    let center = input.center;
    if !is_finite_point(center)
        || !input.radius.is_finite()
        || !input.start_angle.is_finite()
        || !input.end_angle.is_finite()
    {
        return Err(CadError::InvalidInput(
            "dimarc.argument: the centre, radius and angles must all be finite".into(),
        ));
    }
    if input.radius <= MIN_DIMENSION_EXTENT {
        return Err(CadError::InvalidInput(
            "dimarc.degenerate: the typed radius must be positive; nothing was written".into(),
        ));
    }
    let raw = input.end_angle - input.start_angle;
    if raw.rem_euclid(std::f64::consts::TAU) <= 1e-12 && raw.abs() <= 1e-12 {
        return Err(CadError::InvalidInput(
            "dimarc.degenerate: the start and end angles are equal; nothing was written".into(),
        ));
    }
    let sweep = raw.rem_euclid(std::f64::consts::TAU);
    let radius = input.radius;
    let center_x = center.x;
    let center_y = center.y;
    let center_z = center.z;
    let point_at = |angle: f64| Point3 {
        x: center_x + radius * angle.cos(),
        y: center_y + radius * angle.sin(),
        z: center_z,
    };
    let first_extension = point_at(input.start_angle);
    let second_extension = point_at(input.end_angle);
    let arc_point = point_at(input.start_angle + sweep / 2.0);
    Ok(DimensionDefinition {
        kind: DimensionKind::ArcLength {
            radius,
            start_angle: input.start_angle,
            end_angle: input.end_angle,
            is_partial: false,
            has_leader: false,
        },
        points: DimensionPoints::ArcLength {
            center,
            first_extension,
            second_extension,
            arc_point,
            first_leader: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            second_leader: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        },
        text_middle: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        text_rotation: 0.0,
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    })
}

/// Build the arc-length definition from one selected `ARC` entity.
fn arc_definition_from_geometry(geometry: &SemanticGeometry) -> CadResult<DimensionDefinition> {
    let SemanticGeometry::Arc {
        center,
        normal,
        radius,
        start,
        sweep,
    } = geometry
    else {
        return Err(CadError::Unsupported(format!(
            "dimarc.not_arc: DIMARC needs one selected ARC; {} is not supported; nothing was \
             written",
            geometry_kind(geometry)
        )));
    };
    if normal.x.abs() > 1e-9 || normal.y.abs() > 1e-9 {
        return Err(CadError::InvalidInput(
            "dimarc.plane: DIMARC needs an ARC in the XY plane; off-plane dimension creation is \
             not implemented; nothing was written"
                .into(),
        ));
    }
    if !radius.is_finite() || *radius <= MIN_DIMENSION_EXTENT || !sweep.is_finite() {
        return Err(CadError::InvalidInput(
            "dimarc.degenerate: the selected ARC has no positive finite radius/sweep; nothing \
             was written"
                .into(),
        ));
    }
    if sweep.abs() <= 1e-12 {
        return Err(CadError::InvalidInput(
            "dimarc.degenerate: the selected ARC has zero sweep; nothing was written".into(),
        ));
    }
    let start = *start;
    let sweep = *sweep;
    let radius = *radius;
    let end = start + sweep;
    let point_at = |angle: f64| Point3 {
        x: center.x + radius * angle.cos(),
        y: center.y + radius * angle.sin(),
        z: center.z,
    };
    let middle = start + sweep / 2.0;
    Ok(DimensionDefinition {
        kind: DimensionKind::ArcLength {
            radius,
            start_angle: start,
            end_angle: end,
            is_partial: false,
            has_leader: false,
        },
        points: DimensionPoints::ArcLength {
            center: *center,
            first_extension: point_at(start),
            second_extension: point_at(end),
            arc_point: point_at(middle),
            first_leader: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            second_leader: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        },
        text_middle: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        text_rotation: 0.0,
        normal: *normal,
    })
}
