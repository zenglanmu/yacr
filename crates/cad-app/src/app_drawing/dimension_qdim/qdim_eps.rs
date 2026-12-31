#![allow(unused_imports, unused_macros)]
use super::*;

/// The minimum world extent for a QDIM origin/segment (the same order as the
/// other create commands' degeneracy guards).
pub(crate) const QDIM_EPS: f64 = 1e-9;
/// A named input refusal for QDIM.
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// One selected radial target (a circle or an arc) in world space.
pub(crate) struct RadialTarget {
    pub(crate) center: Point3,
    pub(crate) normal: Point3,
    pub(crate) radius: f64,
    /// The in-plane start angle (arcs) or `0` (circles).
    pub(crate) start_angle: f64,
}
impl Application {
    /// `QDIM`: generate the requested dimension mode from the current selection.
    pub(crate) fn qdim(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let request = match &command.payload {
            CommandPayload::None => QDimCommand::default(),
            CommandPayload::Dimension(payload) => match payload.as_ref() {
                DimensionBatchPayload::QDim(request) => request.clone(),
                _ => {
                    return Err(invalid(
                        "qdim.payload",
                        "QDIM takes a QDIM option payload; the selection is the input",
                    ))
                }
            },
            _ => {
                return Err(invalid(
                    "qdim.payload",
                    "QDIM takes a QDIM option payload; the selection is the input",
                ))
            }
        };
        let references = session.selection.refs();
        if references.is_empty() {
            return Err(invalid(
                "qdim.selection",
                "QDIM needs at least one selected object",
            ));
        }
        let drawing = drawing_of(self, command)?;
        let (_, style) = super::super::helpers::current_dim_style(drawing.as_ref(), session)?;
        let spacing = style.dim_line_increment;
        if !spacing.is_finite() || spacing <= QDIM_EPS {
            return Err(invalid(
                "qdim.bad_spacing",
                format!(
                    "the current dimension style's DIMDLI must be finite and positive, got                      {spacing}"
                ),
            ));
        }
        let increment = request.increment.unwrap_or(spacing);
        if !increment.is_finite() || increment <= QDIM_EPS {
            return Err(invalid(
                "qdim.bad_increment",
                format!(
                    "the QDIM STAGGERED increment must be finite and positive, got {increment}"
                ),
            ));
        }

        // 1. Classify every reference before any geometry is planned. Unsupported
        //    kinds are per-item skips; addressability/space problems are refusals.
        let mut seen = std::collections::BTreeSet::new();
        let mut skipped = Vec::new();
        let mut lines = Vec::new();
        let mut dimension_origins = Vec::new();
        let mut direction_hint = None;
        let mut radial = Vec::new();
        for reference in references {
            if !seen.insert(reference.entity) {
                return Err(invalid(
                    "qdim.duplicate",
                    format!("entity {} is selected twice", reference.entity.0),
                ));
            }
            if reference.document != command.document {
                return Err(invalid(
                    "qdim.not_addressable",
                    "the selected object belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "qdim.not_addressable",
                    "a block-instance member or sub-element cannot be measured; select the \
                     entity itself",
                ));
            }
            let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                invalid(
                    "qdim.target_missing",
                    format!(
                        "the selected entity {} no longer exists",
                        reference.entity.0
                    ),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "qdim.space",
                    "QDIM creates dimensions in model space only",
                ));
            }
            match (&entity.geometry, request.mode) {
                (SemanticGeometry::Line { start, end }, QDimMode::Continuous)
                | (SemanticGeometry::Line { start, end }, QDimMode::Staggered)
                | (SemanticGeometry::Line { start, end }, QDimMode::Baseline)
                | (SemanticGeometry::Line { start, end }, QDimMode::Ordinate) => {
                    if distance(*start, *end) <= QDIM_EPS {
                        skipped.push(skip(reference.entity, "the LINE has no measurable length"));
                        continue;
                    }
                    if direction_hint.is_none() {
                        direction_hint = Some(normalize_xy(sub(*end, *start)));
                    }
                    lines.push((reference.entity, *start, *end));
                }
                (SemanticGeometry::Dimension(dimension), mode) if is_linear_mode(mode) => {
                    if request.snap == QDimSnap::Intersections {
                        skipped.push(skip(
                            reference.entity,
                            "an existing dimension does not contribute under SETTINGS \
                             INTERSECTIONS",
                        ));
                        continue;
                    }
                    match dimension.kind() {
                        DimensionKind::Linear { rotation } => {
                            if direction_hint.is_none() {
                                direction_hint = Some(Point3 {
                                    x: rotation.cos(),
                                    y: rotation.sin(),
                                    z: 0.0,
                                });
                            }
                            if let DimensionPoints::Linear { first, second, .. } =
                                dimension.definition().points
                            {
                                dimension_origins.push(first);
                                dimension_origins.push(second);
                            }
                        }
                        DimensionKind::Aligned => {
                            if let DimensionPoints::Linear { first, second, .. } =
                                dimension.definition().points
                            {
                                if direction_hint.is_none() {
                                    direction_hint = Some(normalize_xy(sub(second, first)));
                                }
                                dimension_origins.push(first);
                                dimension_origins.push(second);
                            }
                        }
                        DimensionKind::Ordinate { .. } => {
                            if let DimensionPoints::Ordinate { feature, .. } =
                                dimension.definition().points
                            {
                                dimension_origins.push(feature);
                            }
                        }
                        DimensionKind::Radius | DimensionKind::Diameter => {
                            if let DimensionPoints::Radial { point_on_arc, .. } =
                                dimension.definition().points
                            {
                                dimension_origins.push(point_on_arc);
                            }
                        }
                        DimensionKind::Angular2Ln | DimensionKind::Angular3Pt => skipped.push(
                            skip(reference.entity, "an angular dimension is not a QDIM input"),
                        ),
                        DimensionKind::ArcLength { .. } => skipped.push(skip(
                            reference.entity,
                            "an arc-length dimension is not a QDIM input",
                        )),
                        DimensionKind::LargeRadial { .. } => skipped.push(skip(
                            reference.entity,
                            "a jogged large-radius dimension is not a QDIM input",
                        )),
                    }
                }
                (
                    SemanticGeometry::Circle {
                        center,
                        normal,
                        radius,
                    },
                    mode,
                ) if is_radial_mode(mode) => {
                    if !radius.is_finite() || *radius <= QDIM_EPS {
                        skipped.push(skip(reference.entity, "the CIRCLE has no radius"));
                        continue;
                    }
                    radial.push(RadialTarget {
                        center: *center,
                        normal: *normal,
                        radius: *radius,
                        start_angle: 0.0,
                    });
                }
                (
                    SemanticGeometry::Arc {
                        center,
                        normal,
                        radius,
                        start,
                        ..
                    },
                    mode,
                ) if is_radial_mode(mode) => {
                    if !radius.is_finite() || *radius <= QDIM_EPS {
                        skipped.push(skip(reference.entity, "the ARC has no radius"));
                        continue;
                    }
                    radial.push(RadialTarget {
                        center: *center,
                        normal: *normal,
                        radius: *radius,
                        start_angle: *start,
                    });
                }
                (geometry, mode) => skipped.push(skip(
                    reference.entity,
                    &format!(
                        "{} is not a {} QDIM input",
                        geometry_kind(geometry),
                        mode_name(mode)
                    ),
                )),
            }
        }

        let planned = if is_radial_mode(request.mode) {
            radial_plan(&request, radial, &style, spacing, &mut skipped)?
        } else {
            linear_plan(
                &request,
                &lines,
                dimension_origins,
                direction_hint,
                &style,
                spacing,
                increment,
                &mut skipped,
            )?
        };
        if planned.is_empty() {
            return Err(invalid(
                "qdim.no_targets",
                format!(
                    "QDIM {} found no usable target in the selection",
                    mode_name(request.mode)
                ),
            ));
        }
        let mut dimensions = Vec::with_capacity(planned.len());
        for definition in planned {
            dimensions.push(SemanticGeometry::Dimension(Box::new(
                DimensionGeometry::synthesized(
                    definition,
                    "Standard".to_string(),
                    style.clone(),
                    None,
                )?,
            )));
        }
        let mut outcome = self.commit_new_entities(session, command, dimensions, "qdim")?;
        outcome.diagnostics.extend(skipped);
        Ok(outcome)
    }
}
pub(crate) fn is_linear_mode(mode: QDimMode) -> bool {
    matches!(
        mode,
        QDimMode::Continuous | QDimMode::Staggered | QDimMode::Baseline | QDimMode::Ordinate
    )
}
pub(crate) fn is_radial_mode(mode: QDimMode) -> bool {
    matches!(mode, QDimMode::Radius | QDimMode::Diameter)
}
pub(crate) fn mode_name(mode: QDimMode) -> &'static str {
    match mode {
        QDimMode::Continuous => "CONTINUOUS",
        QDimMode::Staggered => "STAGGERED",
        QDimMode::Baseline => "BASELINE",
        QDimMode::Ordinate => "ORDINATE",
        QDimMode::Radius => "RADIUS",
        QDimMode::Diameter => "DIAMETER",
    }
}
/// One stable per-item skip diagnostic (the item is not dimensioned).
pub(crate) fn skip(entity: EntityId, reason: &str) -> Diagnostic {
    Diagnostic {
        object: Some(ObjectId(entity.0)),
        code: "qdim.skipped".into(),
        message: format!("QDIM skipped entity {}: {reason}", entity.0),
    }
}
