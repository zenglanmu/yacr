#![allow(unused_imports, unused_macros)]
use super::*;

/// The minimum spacing/extent used by the degeneracy guards (the same order as
/// the other dimension commands).
pub(crate) const MIN_DIMSPACE_EXTENT: f64 = 1e-9;
/// A named, non-capability refusal (bad input or selection).
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("dimspace.{code}: {detail}"))
}
/// A named capability-gap refusal (nothing is written).
pub(crate) fn unsupported(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(format!("dimspace.{code}: {detail}"))
}
/// The resolved base/target values of one selected dimension.
pub(crate) enum DimensionBase {
    /// A rotated `Linear { rotation }` or `Aligned` dimension.
    Linear {
        /// Group 13: the first extension-line origin.
        first: Point3,
        /// Group 14: the second extension-line origin.
        second: Point3,
        /// Group 10: the dimension-line location.
        location: Point3,
        /// Group 50 (or the aligned measured direction), radians about `+Z`.
        rotation: f64,
        /// The resolved style text height (`DIMTXT` snapshot).
        style_height: f64,
    },
    /// An angular dimension with an explicit or intersected vertex.
    Angular {
        vertex: Point3,
        /// Unit radial direction from the vertex through `arc_point`.
        direction: Point3,
        /// `|arc_point − vertex|`.
        radius: f64,
        /// Group 10/16: the dimension-arc location (kept for the no-op check).
        arc_point: Point3,
        /// The resolved style text height (`DIMTXT` snapshot).
        style_height: f64,
    },
}
impl DimensionBase {
    fn family(&self) -> u8 {
        match self {
            DimensionBase::Linear { .. } => 0,
            DimensionBase::Angular { .. } => 1,
        }
    }

    fn style_height(&self) -> f64 {
        match self {
            DimensionBase::Linear { style_height, .. }
            | DimensionBase::Angular { style_height, .. } => *style_height,
        }
    }
}
/// One target that will move, with its before/after entity captured for the
/// undo patch.
pub(crate) struct SpaceTarget {
    before: DbEntity,
    after: DbEntity,
}
impl Application {
    /// `DIMSPACE`: re-space the selected linear/aligned or angular dimensions
    /// from the first selected one, aligning them or using an explicit/Auto
    /// spacing.
    ///
    /// The selection is the object input; [`CommandPayload::DimSpace`] supplies
    /// the spacing rule (`None` = Auto). Every shape requirement is checked
    /// before the drawing transaction starts; a refusal changes no revision and
    /// records no history.
    pub(crate) fn dim_space(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let requested_spacing = match &command.payload {
            CommandPayload::None => None,
            CommandPayload::DimSpace(spacing) => *spacing,
            _ => {
                return Err(invalid(
                    "payload",
                    "DIMSPACE takes no payload (Auto) or DimSpace(Option<f64>); the current \
                     selection is the object input",
                ))
            }
        };
        let references = session.selection.refs();
        if references.len() < 2 {
            return Err(invalid(
                "selection",
                format!(
                    "DIMSPACE needs at least two selected dimensions, got {}",
                    references.len()
                ),
            ));
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let drawing = document.drawing.as_ref();

        // Resolve every selected object before staging anything: one wrong
        // object refuses the whole command (no partial write).
        let mut bases: Vec<(DbEntity, DimensionBase)> = Vec::with_capacity(references.len());
        for reference in references {
            bases.push(resolve_dimension(drawing, command, reference)?);
        }
        // Mixing the linear and angular families is not a spacing operation;
        // AutoCAD spaces only dimensions of the same type together.
        let family = bases[0].1.family();
        if bases.iter().any(|(_, base)| base.family() != family) {
            return Err(unsupported(
                "kind",
                "every selected dimension must be in the same family (linear/aligned or \
                 angular); mixing families cannot be spaced together",
            ));
        }
        let base = &bases[0].1;

        // Auto = twice the base dimension's style text height (DIMTXT), never
        // the measurement. An explicit 0 aligns; any other value must be finite
        // and non-negative.
        let spacing = match requested_spacing {
            Some(distance) => {
                if !distance.is_finite() || distance < 0.0 {
                    return Err(invalid(
                        "bad_spacing",
                        format!(
                            "the explicit spacing must be finite and non-negative (0 aligns), \
                             got {distance}"
                        ),
                    ));
                }
                distance
            }
            None => {
                let height = base.style_height();
                if !height.is_finite() || height <= 0.0 {
                    return Err(invalid(
                        "style_height",
                        format!(
                            "Auto spacing needs the base dimension's style text height \
                             (DIMTXT) to be finite and positive, got {height}"
                        ),
                    ));
                }
                2.0 * height
            }
        };
        let align = spacing <= MIN_DIMSPACE_EXTENT;

        let mut targets: Vec<SpaceTarget> = Vec::with_capacity(bases.len() - 1);
        match base {
            DimensionBase::Linear {
                location, rotation, ..
            } => {
                let away = if align {
                    None
                } else {
                    Some(stacking_normal(*location, *rotation, &bases)?)
                };
                for (index, (entity, target)) in bases.iter().enumerate().skip(1) {
                    let DimensionBase::Linear {
                        first,
                        second,
                        location: target_location,
                        ..
                    } = target
                    else {
                        return Err(CadError::Invariant(
                            "dimspace: the family check admitted a non-linear target".into(),
                        ));
                    };
                    let target_line = match away {
                        Some(away) => Point3 {
                            x: location.x + away.x * index as f64 * spacing,
                            y: location.y + away.y * index as f64 * spacing,
                            z: location.z + away.z * index as f64 * spacing,
                        },
                        None => *location,
                    };
                    if points_equal(target_line, *target_location) {
                        continue;
                    }
                    let dimension = expect_dimension(entity)?;
                    let definition = DimensionDefinition {
                        // The target keeps its own subtype: a rotated `Linear`
                        // keeps its rotation and an `Aligned` dimension stays
                        // aligned (only the dimension line moves).
                        kind: dimension.kind(),
                        points: DimensionPoints::Linear {
                            first: *first,
                            second: *second,
                            dimension_line: target_line,
                        },
                        // Group 11/53 stay at the derive-from-the-line sentinel;
                        // the target's own text override, style snapshot and
                        // rotation are the only target-owned values carried
                        // across.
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
                    };
                    let next = DimensionGeometry::synthesized(
                        definition,
                        dimension.style_name().to_string(),
                        dimension.style().clone(),
                        dimension.text_override().map(str::to_string),
                    )?;
                    // R60: keep the jog / break line decorations across the
                    // row shift: the jog and a dimension-line gap move with the
                    // shifted dimension line; extension-line gaps stay on their
                    // (unchanged infinite) extension lines.
                    let translation = Transform3::translation(Point3 {
                        x: target_line.x - target_location.x,
                        y: target_line.y - target_location.y,
                        z: target_line.z - target_location.z,
                    });
                    let jog = dimension
                        .jog()
                        .map(|jog| jog.transformed(&translation, 1.0));
                    let breaks: Vec<DimensionBreak> = dimension
                        .breaks()
                        .iter()
                        .map(|gap| {
                            if gap.target() == DimensionBreakTarget::DimensionLine {
                                gap.transformed(&translation)
                            } else {
                                gap.clone()
                            }
                        })
                        .collect();
                    let next = next.with_line_decorations(jog, breaks)?;
                    let mut after = entity.clone();
                    after.geometry = SemanticGeometry::Dimension(Box::new(next));
                    targets.push(SpaceTarget {
                        before: entity.clone(),
                        after,
                    });
                }
            }
            DimensionBase::Angular {
                vertex: base_vertex,
                radius: base_radius,
                ..
            } => {
                for (index, (entity, target)) in bases.iter().enumerate().skip(1) {
                    let DimensionBase::Angular {
                        vertex,
                        direction,
                        arc_point,
                        ..
                    } = target
                    else {
                        return Err(CadError::Invariant(
                            "dimspace: the family check admitted a non-angular target".into(),
                        ));
                    };
                    if !points_equal_xy(*vertex, *base_vertex) {
                        return Err(unsupported(
                            "not_concentric",
                            format!(
                                "entity {} is not concentric with the base angular dimension's \
                                 vertex",
                                entity.id.0
                            ),
                        ));
                    }
                    let radius = if align {
                        *base_radius
                    } else {
                        *base_radius + index as f64 * spacing
                    };
                    let new_arc = Point3 {
                        x: vertex.x + direction.x * radius,
                        y: vertex.y + direction.y * radius,
                        z: arc_point.z,
                    };
                    if points_equal(new_arc, *arc_point) {
                        continue;
                    }
                    let dimension = expect_dimension(entity)?;
                    let mut definition = dimension.definition().clone();
                    match &mut definition.points {
                        DimensionPoints::Angular2Ln { arc_point, .. }
                        | DimensionPoints::Angular3Pt { arc_point, .. } => *arc_point = new_arc,
                        other => {
                            return Err(CadError::Invariant(format!(
                                "dimspace: an angular dimension carried non-angular points \
                                 {other:?}"
                            )))
                        }
                    }
                    let next = DimensionGeometry::synthesized(
                        definition,
                        dimension.style_name().to_string(),
                        dimension.style().clone(),
                        dimension.text_override().map(str::to_string),
                    )?;
                    let mut after = entity.clone();
                    after.geometry = SemanticGeometry::Dimension(Box::new(next));
                    targets.push(SpaceTarget {
                        before: entity.clone(),
                        after,
                    });
                }
            }
        }

        if targets.is_empty() {
            // Nothing moved: no transaction, no ChangeSet and no history entry.
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "dimspace.unchanged".into(),
                    message: format!(
                        "DIMSPACE: every selected dimension already sits on its {} spacing row \
                         (no transaction)",
                        spacing
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        // Re-read the drawing mutably through a candidate clone (the same single
        // funnel the other entity edits use).
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("dimspace", transaction)?;
            for target in &targets {
                staged.update_entity(target.after.clone())?;
            }
            staged.commit()?
        };
        // Read the committed entities back so the undo patches carry the exact
        // stored value, never a re-derivation.
        let mut patches = Vec::with_capacity(targets.len());
        let mut objects = Vec::with_capacity(targets.len());
        for target in &mut targets {
            target.after = candidate.entity(target.before.id).cloned().ok_or_else(|| {
                CadError::Invariant("DIMSPACE: a target vanished after commit".into())
            })?;
            patches.push(drawing_patch(
                target.before.id,
                Some(target.before.clone()),
                Some(target.after.clone()),
            ));
            objects.push(ObjectId(target.before.id.0));
        }
        let count = objects.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "dimspace".to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "dimspace.applied".into(),
                message: format!(
                    "DIMSPACE: spaced {count} dimension(s) at {}",
                    match requested_spacing {
                        Some(_) if align => "the explicit 0 (aligned) spacing".to_string(),
                        Some(_) => format!("the explicit {spacing} spacing"),
                        None => format!("the Auto (2 x base style text height) {spacing} spacing"),
                    }
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
