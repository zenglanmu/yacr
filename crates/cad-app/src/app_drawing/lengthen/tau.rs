#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const TAU: f64 = std::f64::consts::TAU;
/// The internal mode tag for the typed `Points` dynamic form (never written to
/// the session channel, whose closed set is `0..=2`).
pub(crate) const MODE_DYNAMIC: f64 = 4.0;
/// A LENGTHEN refusal: `InvalidInput` carrying its stable code.
pub(crate) fn refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// The name a refused target kind is reported under (ASCII, no class prefix).
pub(crate) fn kind_name(geometry: &SemanticGeometry) -> &'static str {
    match geometry {
        SemanticGeometry::Circle { .. } => "CIRCLE",
        SemanticGeometry::Polyline { .. } => "LWPOLYLINE",
        SemanticGeometry::Spline { .. } => "SPLINE",
        SemanticGeometry::Ellipse { .. } => "ELLIPSE",
        SemanticGeometry::Line { .. } => "LINE",
        SemanticGeometry::Arc { .. } => "ARC",
        _ => "that entity",
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LengthenMode {
    Delta,
    Percent,
    Total,
    Dynamic,
}
impl LengthenMode {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Delta => "Delta",
            Self::Percent => "Percent",
            Self::Total => "Total",
            Self::Dynamic => "Dynamic",
        }
    }
}
/// The LENGTHEN mode and amount read from the session typed channel (or the
/// dynamic `Points` payload).
pub(crate) struct LengthenSettings {
    pub(crate) mode: LengthenMode,
    pub(crate) value: f64,
}
impl Application {
    /// `LENGTHEN` the one selected curve (see the module docs).
    ///
    /// The same entity id is updated in one transaction / one undo step; every
    /// refusal leaves the drawing untouched.
    pub(crate) fn lengthen_curve(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (refs, settings, dynamic, pick) = match &command.payload {
            CommandPayload::Lengthen { refs } => {
                (refs.clone(), lengthen_settings(session)?, None, None)
            }
            // The static modes' nearest-endpoint pick: one typed point chooses the
            // end that moves. The object itself is the session selection.
            CommandPayload::Points(points) if points.len() == 1 => {
                if !is_finite_point(points[0]) {
                    return Err(refusal(
                        "lengthen.invalid_point",
                        "the LENGTHEN pick point must be finite",
                    ));
                }
                let settings = lengthen_settings(session)?;
                if settings.mode == LengthenMode::Dynamic {
                    return Err(refusal(
                        "lengthen.invalid_payload",
                        "the dynamic LENGTHEN mode needs two picked points (object pick and new \
                         end), got one",
                    ));
                }
                (
                    session.selection.refs().to_vec(),
                    settings,
                    None,
                    Some(points[0]),
                )
            }
            CommandPayload::Points(points) if points.len() == 2 => {
                if !is_finite_point(points[0]) || !is_finite_point(points[1]) {
                    return Err(refusal(
                        "lengthen.invalid_point",
                        "the dynamic LENGTHEN points must be finite",
                    ));
                }
                (
                    session.selection.refs().to_vec(),
                    LengthenSettings {
                        mode: LengthenMode::Dynamic,
                        value: MODE_DYNAMIC,
                    },
                    Some([points[0], points[1]]),
                    None,
                )
            }
            other => {
                return Err(refusal(
                    "lengthen.invalid_payload",
                    format!(
                        "LENGTHEN needs a Lengthen payload, one static pick point or two typed \
                         dynamic points, got {} point(s)",
                        match other {
                            CommandPayload::Points(points) => points.len(),
                            _ => 0,
                        }
                    ),
                ))
            }
        };
        // 1. Exactly one selected curve.
        let [reference] = refs.as_slice() else {
            return Err(refusal(
                "lengthen.needs_one",
                format!(
                    "LENGTHEN needs exactly one selected curve, got {}",
                    refs.len()
                ),
            ));
        };
        // 2. Directly addressable model-space entities only.
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(refusal(
                "lengthen.not_addressable",
                format!(
                    "LENGTHEN target {} is a block-instance member or sub-element; only \
                     directly addressable model-space entities can be lengthened",
                    reference.entity.0
                ),
            ));
        }

        let document_id = command.document;
        // 3./4./5./6. Resolve the target and build the new geometry as plain data,
        //    before any transaction exists.
        let (before, after_geometry, old_length, new_length, changed) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let drawing = document.drawing.as_ref();
            let (sources, _diagnostics) = Self::resolve_selection(
                drawing,
                document_id,
                &refs,
                "lengthen",
                "LENGTHEN",
                "lengthen",
                false,
            )
            .map_err(|error| {
                refusal(
                    "lengthen.target_missing",
                    format!(
                        "LENGTHEN target {} does not resolve: {}",
                        reference.entity.0,
                        error_detail(error)
                    ),
                )
            })?;
            let before = sources.into_iter().next().ok_or_else(|| {
                refusal(
                    "lengthen.target_missing",
                    format!("LENGTHEN target {} does not resolve", reference.entity.0),
                )
            })?;
            if before.space != SpaceId::Model {
                return Err(refusal(
                    "lengthen.not_addressable",
                    format!(
                        "LENGTHEN target {} is not a model-space entity; only model space is \
                         supported",
                        before.id.0
                    ),
                ));
            }
            let (after_geometry, old_length, new_length, changed) =
                lengthen_geometry(&before.geometry, &settings, dynamic, pick)?;
            (before, after_geometry, old_length, new_length, changed)
        };

        // A result that leaves the stored curve exactly as it was is the named
        // no-op: no transaction, no revision bump, no undo entry.
        if !changed {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: Some(ObjectId(before.id.0)),
                    code: "lengthen.unchanged".into(),
                    message: format!(
                        "LENGTHEN: {} leaves entity {} at length {old_length}; nothing changed",
                        settings.mode.name(),
                        before.id.0
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let source_id = before.id;
        let mut after = before.clone();
        after.geometry = after_geometry;

        // 7. One transaction on the **same** entity (identity, layer, space, draw
        //    order and type key preserved; only the geometry changes).
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref()
            .clone();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("lengthen curve", transaction)?;
            staged.update_entity(after)?;
            staged.commit()?
        };
        // Read the committed row back so the undo patch's `after` is the exact
        // stored value, never a re-derivation.
        let after = candidate
            .entity(source_id)
            .cloned()
            .ok_or_else(|| CadError::Invariant("lengthened entity vanished after commit".into()))?;
        let object = ObjectId(source_id.0);
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "lengthen curve".into(),
                patches: vec![drawing_patch(source_id, Some(before), Some(after))],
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
            objects: vec![object],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(object),
                code: "drawing.lengthen".into(),
                message: format!(
                    "LENGTHEN: source {} mode {} ({}), old length {old_length}, new length \
                     {new_length}; the selected end moved",
                    source_id.0,
                    settings.mode.name(),
                    settings.value as i64
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
/// The channel error's inner message (a named refusal keeps its own text).
pub(crate) fn error_detail(error: CadError) -> String {
    match error {
        CadError::InvalidInput(message) | CadError::Unsupported(message) => message,
        other => format!("{other:?}"),
    }
}
/// Read and defensively re-validate the LENGTHEN mode and amount.
///
/// The channel refuses a zero amount and a mode outside `{0, 1, 2}` at set time;
/// this is the defense in depth for a value injected past the channel. Percent
/// and Total additionally require a **positive** amount here (Delta is signed).
pub(crate) fn lengthen_settings(session: &SessionState) -> CadResult<LengthenSettings> {
    let mode_parameter = ToolParameter::LengthenMode;
    let mode_value = session.tool_parameter(mode_parameter);
    mode_parameter.validate(mode_value).map_err(|_| {
        refusal(
            "lengthen.invalid_value",
            format!(
                "LENGTHEN mode must be 0 (Delta), 1 (Percent) or 2 (Total), got {mode_value:?}"
            ),
        )
    })?;
    let value_parameter = ToolParameter::LengthenValue;
    let value = session.tool_parameter(value_parameter);
    value_parameter.validate(value).map_err(|_| {
        refusal(
            "lengthen.invalid_value",
            format!("LENGTHEN amount must be finite and non-zero, got {value:?}"),
        )
    })?;
    let (mode, value) = match (mode_value, value) {
        (ToolValue::Number(mode), ToolValue::Number(value)) => (mode, value),
        // `validate` accepted both values, so this arm is unreachable; refuse
        // instead of inventing a mode or an amount.
        other => {
            return Err(refusal(
                "lengthen.invalid_value",
                format!("LENGTHEN needs a numeric mode and amount, got {other:?}"),
            ))
        }
    };
    let mode = if mode == 0.0 {
        LengthenMode::Delta
    } else if mode == 1.0 {
        LengthenMode::Percent
    } else if mode == 2.0 {
        LengthenMode::Total
    } else if mode == crate::draw_tool::LENGTHEN_MODE_DYNAMIC {
        // The dynamic shape is resolved from its points, not a scalar setting;
        // this arm is only reachable for a static `Lengthen { refs }` payload,
        // which the geometry builder then refuses by name.
        LengthenMode::Dynamic
    } else {
        return Err(refusal(
            "lengthen.invalid_value",
            format!(
                "LENGTHEN mode must be 0 (Delta), 1 (Percent), 2 (Total) or 3 (Dynamic), got \
                 {mode}"
            ),
        ));
    };
    if (mode == LengthenMode::Percent || mode == LengthenMode::Total) && value <= 0.0 {
        return Err(refusal(
            "lengthen.invalid_value",
            format!(
                "LENGTHEN {} needs a positive amount, got {value}",
                mode.name()
            ),
        ));
    }
    Ok(LengthenSettings { mode, value })
}
