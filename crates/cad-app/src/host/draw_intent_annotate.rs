//! Annotation and parameter-only intent mapping for [`HostController::command_for_draw_intent`].
//!
//! Split out of `host/draw_intent_map.rs` so each intent family stays in a file
//! below the line limit. These are the same inherent `HostController` methods;
//! no public path changed.

use super::*;

impl HostController {
    pub(super) fn annotate_intent_payload(
        &self,
        intent: DrawIntent,
        selection: &[SelectionRef],
    ) -> CadResult<(crate::CommandId, crate::CommandPayload)> {
        Ok(match intent {
            // DIMLINEAR/DIMALIGNED: the two captured origins and the
            // dimension-line location travel in click order as `Points` (the
            // construction input the create path already reads, exactly like
            // ELLIPSE/RECTANG); the handler decides horizontal vs vertical
            // (DIMLINEAR) and builds the dimension.
            DrawIntent::DimLinear {
                first,
                second,
                location,
            } => (
                crate::CommandId::DimLinear,
                crate::CommandPayload::Points(vec![first, second, location]),
            ),
            DrawIntent::DimAligned {
                first,
                second,
                location,
            } => (
                crate::CommandId::DimAligned,
                crate::CommandPayload::Points(vec![first, second, location]),
            ),
            // DIMROTATED: the same three clicked points travel in the dedicated
            // payload together with the **radians** value of the session
            // `dimRotation` parameter (degrees on the channel, converted exactly
            // once here). Any finite angle is legal; the handler validates it and
            // every point again before writing.
            DrawIntent::DimRotated {
                first,
                second,
                location,
            } => {
                let degrees = self
                    .session
                    .tool_parameter(crate::ToolParameter::DimRotation)
                    .number()
                    .unwrap_or(0.0);
                (
                    crate::CommandId::DimRotated,
                    crate::CommandPayload::RotatedLinearDimension(Box::new(
                        crate::RotatedLinearDimensionCommand::Points {
                            first,
                            second,
                            location,
                            rotation: degrees.to_radians(),
                            text_override: None,
                        },
                    )),
                )
            }
            // DIMRADIUS/DIMDIAMETER: the picked ref and the location point travel
            // on the boxed `DimRadial` payload; the handler resolves the entity and
            // builds the dimension. The radius/diameter choice comes from the
            // command id, so the payload carries no kind.
            DrawIntent::DimRadius { target, location } => (
                crate::CommandId::DimRadius,
                crate::CommandPayload::DimRadial(Box::new(crate::RadialDimensionCommand {
                    target,
                    location,
                })),
            ),
            DrawIntent::DimDiameter { target, location } => (
                crate::CommandId::DimDiameter,
                crate::CommandPayload::DimRadial(Box::new(crate::RadialDimensionCommand {
                    target,
                    location,
                })),
            ),
            // DIMCENTER: the picked ref travels on the payload; the handler reads
            // the resolved `DIMCEN` and inserts plain geometry.
            DrawIntent::DimCenter { target } => (
                crate::CommandId::DimCenter,
                crate::CommandPayload::DimCenter(target),
            ),
            // DIMANGULAR: both capture forms travel on the boxed payload. The
            // two-line form carries the two picked refs plus the arc-location
            // point; the three-point form carries the vertex, the two side points
            // and the same location. The handler resolves the lines (when they are
            // the input) and derives the vertex and the measured angle either way.
            DrawIntent::DimAngular(picks) => (
                crate::CommandId::DimAngular,
                crate::CommandPayload::DimAngular(Box::new(match picks {
                    crate::draw_tool::AngularPicks::TwoLine {
                        first,
                        second,
                        location,
                    } => crate::AngularDimensionInput::TwoLine {
                        first,
                        second,
                        location,
                    },
                    crate::draw_tool::AngularPicks::ThreePoint {
                        vertex,
                        first,
                        second,
                        location,
                    } => crate::AngularDimensionInput::ThreePoint {
                        vertex,
                        first,
                        second,
                        location,
                    },
                })),
            ),
            // DIMORDINATE: the feature and leader points travel on the payload;
            // the interactive form never forces an axis (`axis = None`).
            DrawIntent::DimOrdinate { feature, leader } => (
                crate::CommandId::DimOrdinate,
                crate::CommandPayload::DimOrdinate(Box::new(crate::OrdinateDimensionCommand {
                    feature,
                    leader,
                    axis: None,
                })),
            ),
            // DIMBASELINE/DIMCONTINUE: the base ref resolved at pick time plus the
            // measured points travel on the boxed `DimChain` payload; the handler
            // resolves the base again and builds one dimension per point. The
            // baseline/continue choice comes from the command id, so the payload
            // carries no kind.
            DrawIntent::DimBaseline { base, points } => (
                crate::CommandId::DimBaseline,
                crate::CommandPayload::DimChain(Box::new(crate::DimensionChainCommand {
                    base,
                    points,
                })),
            ),
            DrawIntent::DimContinue { base, points } => (
                crate::CommandId::DimContinue,
                crate::CommandPayload::DimChain(Box::new(crate::DimensionChainCommand {
                    base,
                    points,
                })),
            ),
            // DIVIDE/LENGTHEN: the selection snapshot is the whole input (the
            // default capture is zero-point); the segment count / mode+amount are
            // the session typed channel the command layer reads, so they never ride
            // the payload.
            DrawIntent::Divide => (
                crate::CommandId::Divide,
                crate::CommandPayload::Divide {
                    refs: selection.to_vec(),
                },
            ),
            // The DIVIDE block option reuses the existing `InsertBlock` payload as
            // the name channel; `insertion` is a finite placeholder because the
            // real insertions are the division points, and the curve selection is
            // read from the session by the command.
            DrawIntent::DivideBlock { name } => (
                crate::CommandId::Divide,
                crate::CommandPayload::InsertBlock {
                    insertion: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    name,
                    scale: [1.0, 1.0, 1.0],
                    rotation_deg: 0.0,
                },
            ),
            // LENGTHEN DE/PER/TOT: the one captured pick travels through the
            // existing one-point `Points` shape and chooses the end that moves; the
            // legacy no-pick form keeps the `Lengthen { refs }` payload. The mode
            // and amount are the session typed channel.
            DrawIntent::Lengthen { pick } => (
                crate::CommandId::Lengthen,
                match pick {
                    Some(pick) => crate::CommandPayload::Points(vec![pick]),
                    None => crate::CommandPayload::Lengthen {
                        refs: selection.to_vec(),
                    },
                },
            ),
            // LENGTHEN DY: the two captured picks travel as the existing two-point
            // `Points` shape the command reads (the object pick and the new end);
            // the command projects the second and moves the nearer end.
            DrawIntent::LengthenDynamic { pick, new_end } => (
                crate::CommandId::Lengthen,
                crate::CommandPayload::Points(vec![pick, new_end]),
            ),
            // SCALETEXT: the selection snapshot is the whole input (the tool
            // captures no points); the factor is the session typed channel the
            // command layer reads, so it never rides the payload.
            DrawIntent::ScaleText => (
                crate::CommandId::ScaleText,
                crate::CommandPayload::ScaleText {
                    refs: selection.to_vec(),
                },
            ),
            // BLOCK: the selection snapshot taken at tool start, the one captured
            // base point and the terminal name travel on the payload; the command
            // validates the whole set and commits one atomic transaction.
            DrawIntent::BlockDefine { base, name } => (
                crate::CommandId::DefineBlock,
                crate::CommandPayload::DefineBlock {
                    refs: selection.to_vec(),
                    base,
                    name,
                },
            ),
            _ => {
                return Err(CadError::Invariant(
                    "draw intent routed to the wrong annotation mapper".into(),
                ))
            }
        })
    }
}
