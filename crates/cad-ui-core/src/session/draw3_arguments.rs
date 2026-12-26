//! Typed dispatch for `SLOT`, `SKETCHFILLET`, `SKETCHCHAMFER`, `MIRROR3D` and `ROTATE3D`.
//!
//! The grammars live in [`super::commands::draw3_grammar`]; this module maps an
//! admitted selector to its command id and payload. A line outside the grammar
//! is refused before any IPC with the stable reason and changes nothing.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::commands::{
    invalid_mirror3d_argument_reason, invalid_rotate3d_argument_reason,
    invalid_sketch_chamfer_argument_reason, invalid_sketch_fillet_argument_reason,
    invalid_slot_argument_reason, parse_mirror3d_argument, parse_rotate3d_argument,
    parse_sketch_chamfer_argument, parse_sketch_fillet_argument, parse_slot_argument,
    MIRROR3D_SELECTOR, ROTATE3D_SELECTOR, SKETCHCHAMFER_SELECTOR, SKETCHFILLET_SELECTOR,
    SLOT_SELECTOR,
};

impl super::CadSession {
    /// Apply one typed `SLOT`, `SKETCHFILLET`, `SKETCHCHAMFER`, `MIRROR3D` or `ROTATE3D` line.
    pub(super) fn draw3_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match selector {
            SLOT_SELECTOR => {
                let Some(input) = parse_slot_argument(argument) else {
                    return self.refuse_argument(invalid_slot_argument_reason(text));
                };
                self.dispatch_typed_argument(
                    SLOT_SELECTOR,
                    CommandId::Slot,
                    CommandPayload::Slot(input),
                )
            }
            SKETCHFILLET_SELECTOR => {
                let Some(radius) = parse_sketch_fillet_argument(argument) else {
                    return self.refuse_argument(invalid_sketch_fillet_argument_reason(text));
                };
                self.dispatch_typed_argument(
                    SKETCHFILLET_SELECTOR,
                    CommandId::SketchFillet,
                    CommandPayload::SketchFillet(radius),
                )
            }
            SKETCHCHAMFER_SELECTOR => {
                let Some(input) = parse_sketch_chamfer_argument(argument) else {
                    return self.refuse_argument(invalid_sketch_chamfer_argument_reason(text));
                };
                self.dispatch_typed_argument(
                    SKETCHCHAMFER_SELECTOR,
                    CommandId::SketchChamfer,
                    CommandPayload::SketchChamfer(input),
                )
            }
            MIRROR3D_SELECTOR => {
                let Some(input) = parse_mirror3d_argument(argument) else {
                    return self.refuse_argument(invalid_mirror3d_argument_reason(text));
                };
                self.dispatch_typed_argument(
                    MIRROR3D_SELECTOR,
                    CommandId::Extended(ExtendedCommandId::Mirror3D),
                    CommandPayload::Mirror3D(input),
                )
            }
            _ => {
                debug_assert_eq!(selector, ROTATE3D_SELECTOR);
                let Some(input) = parse_rotate3d_argument(argument) else {
                    return self.refuse_argument(invalid_rotate3d_argument_reason(text));
                };
                self.dispatch_typed_argument(
                    ROTATE3D_SELECTOR,
                    CommandId::Extended(ExtendedCommandId::Rotate3D),
                    CommandPayload::Rotate3D(input),
                )
            }
        }
    }
}
