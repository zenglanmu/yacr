#![allow(unused_imports, unused_macros)]
use super::*;

/// A DIVIDE refusal: `InvalidInput` carrying its stable code.
pub(crate) fn refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// The name a refused target kind is reported under (ASCII, no class prefix).
pub(crate) fn kind_name(geometry: &SemanticGeometry) -> &'static str {
    match geometry {
        SemanticGeometry::Spline { .. } => "SPLINE",
        SemanticGeometry::Ellipse { .. } => "ELLIPSE",
        SemanticGeometry::Point(_) => "POINT",
        SemanticGeometry::Text { .. } => "TEXT",
        SemanticGeometry::Shape { .. } => "SHAPE",
        SemanticGeometry::Insert { .. } => "INSERT",
        SemanticGeometry::Hatch(_) => "HATCH",
        SemanticGeometry::MultiLeader(_) => "MULTILEADER",
        SemanticGeometry::Polyline { .. } => "LWPOLYLINE",
        SemanticGeometry::Line { .. } => "LINE",
        SemanticGeometry::Arc { .. } => "ARC",
        SemanticGeometry::Circle { .. } => "CIRCLE",
        _ => "that entity",
    }
}
/// What the command should insert at each division point.
pub(crate) enum DivideMarks {
    Points,
    Block { name: String },
}
impl Application {
    /// `DIVIDE` the one selected curve into equal arc-length parts.
    ///
    /// The marks are POINT entities on the active layer in model space (or
    /// independent INSERTs for the block option); the source curve is retained.
    /// One transaction / one undo step, and every refusal happens before it is
    /// opened (no revision bump, no `ChangeSet`, no undo entry).
    pub(crate) fn divide_curve(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (refs, marks_kind) = match &command.payload {
            CommandPayload::Divide { refs } => (refs.clone(), DivideMarks::Points),
            // The block option's name channel (see the module docs).
            CommandPayload::InsertBlock {
                insertion, name, ..
            } => {
                if !is_finite_point(*insertion) {
                    return Err(refusal(
                        "divide.invalid_point",
                        "the DIVIDE block placeholder point must be finite",
                    ));
                }
                (
                    session.selection.refs().to_vec(),
                    DivideMarks::Block { name: name.clone() },
                )
            }
            other => {
                return Err(refusal(
                    "divide.invalid_payload",
                    format!(
                        "DIVIDE needs a Divide payload or an InsertBlock name, got {} point(s)",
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
                "divide.needs_one",
                format!(
                    "DIVIDE needs exactly one selected curve, got {}",
                    refs.len()
                ),
            ));
        };
        // 2. Directly addressable model-space entities only. The check runs
        //    before the drawing is read so a block-instance member or a
        //    sub-element is never mistaken for a whole selectable curve.
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(refusal(
                "divide.not_addressable",
                format!(
                    "DIVIDE target {} is a block-instance member or sub-element; only \
                     directly addressable model-space entities can be divided",
                    reference.entity.0
                ),
            ));
        }
        let segments = divide_segments(session)?;

        let document_id = command.document;
        let (source_id, marks, closed) = {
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
                "divide",
                "DIVIDE",
                "divide",
                false,
            )
            .map_err(|error| {
                refusal(
                    "divide.target_missing",
                    format!(
                        "DIVIDE target {} does not resolve: {}",
                        reference.entity.0,
                        error_detail(error)
                    ),
                )
            })?;
            let source = sources.into_iter().next().ok_or_else(|| {
                refusal(
                    "divide.target_missing",
                    format!("DIVIDE target {} does not resolve", reference.entity.0),
                )
            })?;
            if source.space != SpaceId::Model {
                return Err(refusal(
                    "divide.not_addressable",
                    format!(
                        "DIVIDE target {} is not a model-space entity; only model space is \
                         supported",
                        source.id.0
                    ),
                ));
            }
            let (marks, closed) = division_points(&source.geometry, segments)?;
            (source.id, marks, closed)
        };

        let mark_count = marks.len();
        let (geometries, message) = match marks_kind {
            DivideMarks::Points => (
                marks
                    .into_iter()
                    .map(|(insertion, _tangent)| SemanticGeometry::Point(insertion))
                    .collect(),
                format!(
                    "DIVIDE: source {} split into {segments} equal arc-length parts ({mark_count} \
                     POINT(s) on the {} curve)",
                    source_id.0,
                    if closed { "closed" } else { "open" }
                ),
            ),
            DivideMarks::Block { name } => {
                let (block, block_name, base_point) = resolve_divide_block(
                    self.workspace
                        .documents
                        .get(&document_id)
                        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
                        .drawing
                        .as_ref(),
                    &name,
                )?;
                let align = matches!(
                    session.tool_parameter(ToolParameter::DivideAlignBlock),
                    ToolValue::Flag(true)
                );
                let to_origin = Transform3::translation(Point3 {
                    x: -base_point.x,
                    y: -base_point.y,
                    z: -base_point.z,
                });
                let attributes = self
                    .workspace
                    .documents
                    .get(&document_id)
                    .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
                    .drawing
                    .default_attribute_values(block);
                let geometries = marks
                    .into_iter()
                    .map(|(insertion, tangent)| {
                        // "Align block with object? [Yes/No]": yes rotates each
                        // block to the curve's local tangent at its division point;
                        // no keeps rotation 0. Uniform scale is 1 either way.
                        let rotation = if align { tangent } else { 0.0 };
                        let rotate = rotation_transform(
                            Point3 {
                                x: 0.0,
                                y: 0.0,
                                z: 0.0,
                            },
                            rotation,
                        );
                        SemanticGeometry::Insert {
                            block,
                            transform: Transform3::translation(insertion)
                                .matrix_mul(&rotate)
                                .matrix_mul(&to_origin),
                            attributes: attributes.clone(),
                        }
                    })
                    .collect();
                (
                    geometries,
                    format!(
                        "DIVIDE: source {} split into {segments} equal arc-length parts \
                         ({mark_count} INSERT(s) of block '{block_name}' on the active layer, \
                         uniform scale 1, rotation {})",
                        source_id.0,
                        if align {
                            "aligned to the curve tangent"
                        } else {
                            "0"
                        }
                    ),
                )
            }
        };
        let mut outcome = self.commit_new_entities(session, command, geometries, "divide curve")?;
        outcome.diagnostics.push(Diagnostic {
            object: Some(ObjectId(source_id.0)),
            code: "drawing.divide".into(),
            message,
        });
        Ok(outcome)
    }
}
/// Resolve the named block and its base point for the block option.
pub(crate) fn resolve_divide_block(
    drawing: &cad_db::DrawingDatabase,
    name: &str,
) -> CadResult<(cad_domain::BlockId, String, Point3)> {
    let name = name.trim();
    if name.is_empty() {
        return Err(refusal(
            "divide.invalid_name",
            "DIVIDE needs a non-empty block name",
        ));
    }
    if name.contains('\r') || name.contains('\n') {
        return Err(refusal(
            "divide.invalid_name",
            "the DIVIDE block name must be a single line",
        ));
    }
    let characters = name.chars().count();
    if characters > MAX_TOOL_TEXT_CHARS {
        return Err(refusal(
            "divide.invalid_name",
            format!("DIVIDE allows at most {MAX_TOOL_TEXT_CHARS} characters, got {characters}"),
        ));
    }
    let definition = drawing.block_by_name(name).ok_or_else(|| {
        refusal(
            "divide.unknown_block",
            format!("no block named '{name}' in this drawing"),
        )
    })?;
    let metadata = drawing.block_metadata(definition.id).ok_or_else(|| {
        refusal(
            "divide.block_metadata_missing",
            format!("block {:?} has no stored name/base point", definition.id),
        )
    })?;
    Ok((definition.id, metadata.name.clone(), metadata.base_point))
}
/// The channel error's inner message (a named refusal keeps its own text).
pub(crate) fn error_detail(error: CadError) -> String {
    match error {
        CadError::InvalidInput(message) | CadError::Unsupported(message) => message,
        other => format!("{other:?}"),
    }
}
/// Read and defensively re-validate the DIVIDE segment count.
///
/// The typed channel already refuses an out-of-range value at set time; this is
/// the defense in depth for a value injected past the channel. It is a named
/// refusal (`divide.invalid_segments`), never a clamp.
pub(crate) fn divide_segments(session: &SessionState) -> CadResult<usize> {
    let parameter = ToolParameter::DivideSegments;
    let value = session.tool_parameter(parameter);
    parameter.validate(value).map_err(|_| {
        refusal(
            "divide.invalid_segments",
            format!("DIVIDE needs an integer segment count in 2..=1024, got {value:?}"),
        )
    })?;
    match value {
        ToolValue::Number(number) => Ok(number as usize),
        // `validate` accepted the value, so this arm is unreachable; refuse
        // instead of inventing a count.
        other => Err(refusal(
            "divide.invalid_segments",
            format!("DIVIDE needs a numeric segment count, got {other:?}"),
        )),
    }
}
