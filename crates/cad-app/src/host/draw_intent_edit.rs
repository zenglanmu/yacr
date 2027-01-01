//! Selection-edit intent mapping for [`HostController::command_for_draw_intent`].
//!
//! Split out of `host/draw_intent_map.rs` so each intent family stays in a file
//! below the line limit. These are the same inherent `HostController` methods;
//! no public path changed.

use super::*;

/// The host-built payload of one `CHAMFEREDGE` / `FILLETEDGE` capture.
///
/// A one-edge capture keeps the historical `SolidEdgeSeed { body, seed }` shape
/// verbatim (same fields, same command path); two or more seeds ride the
/// ordered `SolidEdgeSeeds { body, seeds }` list. The command layer accepts both
/// and applies the seeds in order as one transaction.
fn solid_edge_payload(body: SelectionRef, seeds: Vec<Point3>) -> crate::CommandPayload {
    if seeds.len() == 1 {
        crate::CommandPayload::SolidEdgeSeed {
            body,
            seed: seeds[0],
        }
    } else {
        crate::CommandPayload::SolidEdgeSeeds { body, seeds }
    }
}

impl HostController {
    pub(super) fn edit_intent_payload(
        &self,
        intent: DrawIntent,
        selection: &[SelectionRef],
    ) -> CadResult<(crate::CommandId, crate::CommandPayload)> {
        Ok(match intent {
            DrawIntent::Move { delta } => (
                crate::CommandId::MoveEntities,
                crate::CommandPayload::Move {
                    refs: selection.to_vec(),
                    delta,
                },
            ),
            DrawIntent::MoveArray { delta, count, mode } => (
                crate::CommandId::MoveArray,
                crate::CommandPayload::MoveArray {
                    refs: selection.to_vec(),
                    delta,
                    count,
                    mode,
                },
            ),
            DrawIntent::Copy { delta } => (
                crate::CommandId::CopyEntities,
                crate::CommandPayload::Copy {
                    refs: selection.to_vec(),
                    delta,
                },
            ),
            DrawIntent::Trim {
                target,
                boundary,
                pick_point,
            } => (
                crate::CommandId::TrimEntity,
                crate::CommandPayload::Trim {
                    target,
                    boundary: vec![boundary],
                    pick_point,
                },
            ),
            DrawIntent::Extend {
                target,
                boundary,
                pick_point,
            } => (
                crate::CommandId::ExtendEntity,
                crate::CommandPayload::Extend {
                    target,
                    boundary: vec![boundary],
                    pick_point,
                },
            ),
            // BREAK: the ref resolved at capture time plus the two raw clicks
            // (the first click is both the entity pick and the first break
            // point). The projection onto the target's parameter space and the
            // complementary piece construction live in the command layer.
            DrawIntent::Break {
                target,
                first,
                second,
            } => (
                crate::CommandId::Break,
                crate::CommandPayload::Break {
                    target,
                    first,
                    second,
                },
            ),
            // BREAKATPOINT: the ref resolved at the entity pick plus the break
            // point. The command projects the point, refuses closed objects and
            // SPLINEs by name and keeps the source as the first piece.
            DrawIntent::BreakAtPoint { target, point } => (
                crate::CommandId::BreakAtPoint,
                crate::CommandPayload::BreakAtPoint { target, point },
            ),
            DrawIntent::Rotate { base, angle } => (
                crate::CommandId::RotateEntities,
                crate::CommandPayload::Rotate {
                    refs: selection.to_vec(),
                    base,
                    angle,
                },
            ),
            DrawIntent::Scale { base, factor } => (
                crate::CommandId::ScaleEntities,
                crate::CommandPayload::Scale {
                    refs: selection.to_vec(),
                    base,
                    factor,
                },
            ),
            DrawIntent::Mirror { p1, p2 } => {
                let options = self.session.modify_options;
                if options.mirror_is_default() {
                    (
                        crate::CommandId::MirrorEntities,
                        crate::CommandPayload::Mirror {
                            refs: selection.to_vec(),
                            axis_start: p1,
                            axis_end: p2,
                        },
                    )
                } else {
                    (
                        crate::CommandId::MirrorEntities,
                        crate::CommandPayload::MirrorOptions(Box::new(MirrorOptions {
                            refs: selection.to_vec(),
                            axis_start: p1,
                            axis_end: p2,
                            mirrortext: options.mirrortext(),
                            erase_source: options.mirror_erase(),
                        })),
                    )
                }
            }
            DrawIntent::Offset { side_point } => {
                let options = self.session.modify_options;
                // The Measurements distance is the explicit per-capture input and
                // wins over the stored `OFFSET <distance>` default; `0`/unset
                // leaves the stored mode (fixed distance or `Through`) intact.
                // Either way the side point only selects the side, because the
                // atomic payload carries the distance itself.
                let typed = self
                    .session
                    .tool_parameter(crate::ToolParameter::OffsetDistance)
                    .number()
                    .filter(|distance| distance.is_finite() && *distance > 0.0);
                let mode = typed.or(options.offset_distance());
                if mode.is_none() && !options.offset_erase() && !options.offset_current_layer() {
                    (
                        crate::CommandId::OffsetEntity,
                        crate::CommandPayload::Offset {
                            refs: selection.to_vec(),
                            side_point,
                        },
                    )
                } else {
                    (
                        crate::CommandId::OffsetEntity,
                        crate::CommandPayload::OffsetOptions(Box::new(OffsetOptions {
                            refs: selection.to_vec(),
                            side_points: vec![side_point],
                            mode: match mode {
                                Some(distance) => OffsetMode::Distance(distance),
                                None => OffsetMode::Through,
                            },
                            erase_source: options.offset_erase(),
                            layer: if options.offset_current_layer() {
                                OffsetLayer::Current(self.session.active_layer)
                            } else {
                                OffsetLayer::Source
                            },
                            gap: OffsetGapType::Sharp,
                        })),
                    )
                }
            }
            // COPYBASE/CUTBASE: the same capture shape, mapped to two different
            // commands and payloads. The choice is the **active command** recorded
            // by the session when the tool started (never a guess from the kind):
            // COPYBASE is a read-only capture, CUTBASE additionally deletes exactly
            // these refs after the capture succeeded.
            DrawIntent::CopyBase { base } => match self.session.draw_command() {
                Some(crate::CommandId::CutToClipboardBase) => (
                    crate::CommandId::CutToClipboardBase,
                    crate::CommandPayload::CutBase {
                        refs: selection.to_vec(),
                        base,
                    },
                ),
                _ => (
                    crate::CommandId::CopyToClipboardBase,
                    crate::CommandPayload::CopyBase {
                        refs: selection.to_vec(),
                        base,
                    },
                ),
            },
            // PASTECLIP: the captured insertion point travels on the payload; the
            // clipboard (entries + base) is the command layer's input.
            DrawIntent::PasteClip { insertion } => (
                crate::CommandId::PasteFromClipboard,
                crate::CommandPayload::PasteClip { insertion },
            ),
            // PASTEBLOCK: the captured insertion point travels on the payload; the
            // clipboard becomes a new auto-named block definition in the command
            // layer.
            DrawIntent::PasteBlock { insertion } => (
                crate::CommandId::PasteBlock,
                crate::CommandPayload::PasteBlock { insertion },
            ),
            // CHAMFER/FILLET: the two captured refs and pick points travel on the
            // payload; the distances/radius are the session typed channel the
            // command layer reads, so they never ride the payload.
            DrawIntent::Chamfer {
                first,
                second,
                pick_first,
                pick_second,
            } => (
                crate::CommandId::ChamferLines,
                crate::CommandPayload::Chamfer(Box::new(crate::TwoLineCommand {
                    first,
                    second,
                    pick_first,
                    pick_second,
                })),
            ),
            DrawIntent::Fillet {
                first,
                second,
                pick_first,
                pick_second,
            } => (
                crate::CommandId::FilletLines,
                crate::CommandPayload::Fillet(Box::new(crate::TwoLineCommand {
                    first,
                    second,
                    pick_first,
                    pick_second,
                })),
            ),
            // CHAMFEREDGE: the selected body (resolved at pick time) and every
            // pixel pick hit point travel on the host-built payload; the kernel
            // resolves its nearest edge from each seed and the two distances are
            // the session typed channel, so they never ride the payload. A
            // one-click capture keeps the old single-seed payload verbatim; a
            // multi-click capture carries the ordered seed list.
            DrawIntent::ChamferEdge { body, seeds } => (
                crate::CommandId::Extended(crate::ExtendedCommandId::ChamferEdge),
                solid_edge_payload(body, seeds),
            ),
            // FILLETEDGE: the same body+seeds payload; the radius is the session
            // typed channel read by the command layer.
            DrawIntent::FilletEdge { body, seeds } => (
                crate::CommandId::Extended(crate::ExtendedCommandId::FilletEdge),
                solid_edge_payload(body, seeds),
            ),
            // PRESSPULL: the same body+seed payload; the signed distance is the
            // session typed channel read by the command layer.
            DrawIntent::PressPull { body, seed } => {
                // Ctrl on the pick marks the capture as a face copy; the flag is
                // session state set by `capture_solid_face_pick`, so the intent
                // stays a pure description of the click.
                let copy = self.session.press_pull_copy;
                (
                    crate::CommandId::Extended(crate::ExtendedCommandId::PressPull),
                    crate::CommandPayload::PressPullFace { body, seed, copy },
                )
            }
            // ALIGN: one pair is a pure move and three pairs a rigid planar transform;
            // both use the existing typed `Points` shape the command already
            // accepts (2 and 6 points). The command reads the selection from the
            // session for that shape, so the snapshot is the same refs the tool
            // started with. Two pairs keep the dedicated `Align` payload with the
            // snapshot refs explicitly. The `AlignScale` flag is the session typed
            // channel the command layer reads, so it never rides the payload.
            DrawIntent::Align(pairs) => match pairs {
                crate::AlignPairSet::One { source, dest } => (
                    crate::CommandId::AlignEntities,
                    crate::CommandPayload::Points(vec![source, dest]),
                ),
                crate::AlignPairSet::Two {
                    source1,
                    dest1,
                    source2,
                    dest2,
                } => (
                    crate::CommandId::AlignEntities,
                    crate::CommandPayload::Align {
                        refs: selection.to_vec(),
                        source1,
                        dest1,
                        source2,
                        dest2,
                    },
                ),
                // The six-point payload groups the three sources and then the
                // three destinations (the order `align_input` reads), while the
                // capture prompts interleave source/destination per pair.
                crate::AlignPairSet::Three { sources, dests } => (
                    crate::CommandId::AlignEntities,
                    crate::CommandPayload::Points(vec![
                        sources[0], sources[1], sources[2], dests[0], dests[1], dests[2],
                    ]),
                ),
            },
            // 3DALIGN: the six captured points in AutoCAD's interleaved order
            // regroup into the three-sources-then-three-destinations `Points`
            // payload the 3DALIGN command reads. The selection refs travel in
            // the session (the same `Points` shape the 2D ALIGN six-point form
            // uses), so the payload is the pure point description.
            DrawIntent::Align3D { sources, dests } => (
                crate::CommandId::Extended(crate::ExtendedCommandId::ThreeDAlign),
                crate::CommandPayload::Points(vec![
                    sources[0], sources[1], sources[2], dests[0], dests[1], dests[2],
                ]),
            ),
            // STRETCH: the two captured window corners are mapped back to canvas
            // logical coordinates (the `BoxSelect` convention the payload uses),
            // and the base/displacement points travel as world coordinates. The
            // command maps the logical corners through the orthographic plan view
            // and recomputes the enclosure classification.
            DrawIntent::Stretch { rect, base, delta } => (
                crate::CommandId::StretchEntities,
                crate::CommandPayload::Stretch {
                    rect_logical: self.world_rect_to_logical(rect)?,
                    base,
                    delta,
                },
            ),
            // STRETCH inside a crossing polygon/lasso: the closed boundary ring is
            // mapped back to canvas logical pixels with the same projection the
            // two-corner window uses, and travels on the existing
            // `StretchPolygon` payload (one containment rule, one planner). A
            // degenerate ring is refused by the command layer by name, never
            // widened or resampled here.
            DrawIntent::StretchPolygon { ring, base, delta } => (
                crate::CommandId::StretchEntities,
                crate::CommandPayload::StretchPolygon(Box::new(crate::StretchPolygonCommand {
                    polygon_logical: self.world_polygon_to_logical(&ring)?,
                    base,
                    delta,
                })),
            ),
            _ => {
                return Err(CadError::Invariant(
                    "draw intent routed to the wrong edit mapper".into(),
                ))
            }
        })
    }
}
