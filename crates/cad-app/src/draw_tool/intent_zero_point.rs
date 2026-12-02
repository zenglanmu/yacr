//! Zero-point intents: kinds whose commit is defined without captured points.
//!
//! Split out of `draw_tool/mod.rs`. These arms return before the shared
//! `points[0]` access because their whole input is the selection snapshot plus
//! the session typed channel (ARRAYRECT/HATCH/EXTRUDE/FOLLOWME/DIVIDE/
//! LENGTHEN/SCALETEXT/BLOCKDEFINE), or because their one point is the seed
//! (HATCHPOINT).

use super::*;

impl DrawTool {
    /// The zero-point intent for this kind, or `None` when it captures points.
    pub(super) fn zero_point_intent(&self) -> Option<DrawIntent> {
        // ARRAYRECT captures no points: its grid is defined entirely by the typed
        // session parameters plus the selection snapshot, so it is ready as soon as
        // the selection is non-empty. It must return **before** the `points[0]`
        // index below, which the zero-point arity model has nothing to supply.
        if self.kind == DrawToolKind::ArrayRect {
            return Some(DrawIntent::ArrayRect);
        }
        // HATCH has the same zero-point pre-selection shape: its boundary is the
        // selection snapshot and its parameters are the typed channel, so it is
        // ready as soon as the selection is non-empty and never reads a point.
        if self.kind == DrawToolKind::Hatch {
            return Some(DrawIntent::Hatch);
        }
        // EXTRUDE is the same zero-point pre-selection shape: the selected closed
        // profile is the input and the distance is the typed channel.
        if self.kind == DrawToolKind::Extrude {
            return Some(DrawIntent::Extrude);
        }
        if self.kind == DrawToolKind::Revolve {
            return Some(DrawIntent::Revolve);
        }
        if self.kind == DrawToolKind::WeldSymbol {
            return Some(DrawIntent::WeldSymbol);
        }
        if self.kind == DrawToolKind::DatumPlane {
            return Some(DrawIntent::DatumPlane);
        }
        if self.kind == DrawToolKind::DatumAxis {
            return Some(DrawIntent::DatumAxis);
        }
        if self.kind == DrawToolKind::DraftCheck {
            return Some(DrawIntent::DraftCheck);
        }
        if self.kind == DrawToolKind::Thicken {
            return Some(DrawIntent::Thicken);
        }
        if self.kind == DrawToolKind::Sweep {
            return Some(DrawIntent::Sweep);
        }
        if self.kind == DrawToolKind::Loft {
            return Some(DrawIntent::Loft);
        }
        // FOLLOWME is the same zero-point pre-selection shape: the selected
        // profile and path are the whole input and there is no parameter.
        if self.kind == DrawToolKind::FollowMe {
            return Some(DrawIntent::FollowMe);
        }
        // DIVIDE is the zero-point pre-selection shape by default. Its block
        // option adds a **terminal block name** (the `text_required_now` gate
        // above refuses a missing name) and the command inserts INSERTs at the
        // division points instead of POINTs.
        if self.kind == DrawToolKind::Divide {
            return Some(if self.text_required_now() {
                DrawIntent::DivideBlock {
                    name: self.text.clone().unwrap_or_default(),
                }
            } else {
                DrawIntent::Divide
            });
        }
        // LENGTHEN: a static pick chooses the moving end; `DY` captures two picks.
        if self.kind == DrawToolKind::Lengthen {
            return Some(if self.point_target == Some(2) {
                DrawIntent::LengthenDynamic {
                    pick: self.points[0],
                    new_end: self.points[1],
                }
            } else {
                DrawIntent::Lengthen {
                    pick: self.points.first().copied(),
                }
            });
        }
        // SCALETEXT is the same zero-point pre-selection shape: the selected text
        // entities are the input and the factor is the typed session parameter, so
        // it never reads a point (return **before** the `points[0]` index below).
        if self.kind == DrawToolKind::ScaleText {
            return Some(DrawIntent::ScaleText);
        }
        // BLOCK captures exactly one base point plus the block name from the
        // terminal text channel (the `requires_text` gate above refuses a missing
        // name). The selection snapshot travels separately through the confirmed
        // intent mapping, so the intent carries only the pick and the name.
        if self.kind == DrawToolKind::BlockDefine {
            return Some(DrawIntent::BlockDefine {
                base: self.points[0],
                name: self.text.clone().unwrap_or_default(),
            });
        }
        // HATCHPOINT captures exactly one internal point; the boundary discovery
        // and every refusal belong to the command layer, so the intent is just
        // that seed.
        if self.kind == DrawToolKind::HatchPoint {
            return Some(DrawIntent::HatchPoint {
                seed: self.points[0],
            });
        }
        None
    }
}
