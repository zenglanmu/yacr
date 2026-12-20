//! `INSERT <name>` / `BLOCK <name>`: start the capture with a pending block name.
//!
//! The bare selectors are point-then-name captures. The typed form supplies the
//! name up front: the session starts the same capture and records the name as
//! pending text, which is applied as the terminal text as soon as the point is
//! captured (one click then places/defines the named block). The create command
//! still owns every semantic refusal.

use cad_app::{CommandId, CommandPayload, DrawToolKind, ExtendedCommandId};
use cad_domain::Point3;

use super::commands::{
    invalid_block_name_argument_reason, invalid_dash_insert_argument_reason,
    parse_block_name_argument, parse_dash_insert_argument, BLOCK_SELECTOR, DASH_INSERT_SELECTOR,
    INSERT_SELECTOR,
};

impl super::CadSession {
    /// Apply one typed `INSERT <name>` line.
    pub(super) fn insert_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        self.block_capture_argument(INSERT_SELECTOR, DrawToolKind::InsertBlock, argument, text)
    }

    /// Apply one typed `-INSERT <name> <x> <y> [SCALE <s>] [ROTATE <deg>]` line.
    ///
    /// The parsed placement travels straight to the one `insert_block` handler
    /// (through the `-INSERT` alias id), so the command layer owns the block
    /// resolution, scale/rotation validation and the single transaction/undo.
    pub(super) fn dash_insert_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(parsed) = parse_dash_insert_argument(argument) else {
            return self.refuse_argument(invalid_dash_insert_argument_reason(
                DASH_INSERT_SELECTOR,
                text,
            ));
        };
        self.dispatch_typed_argument(
            DASH_INSERT_SELECTOR,
            CommandId::Extended(ExtendedCommandId::DashInsert),
            CommandPayload::InsertBlock {
                insertion: Point3 {
                    x: parsed.x,
                    y: parsed.y,
                    z: 0.0,
                },
                name: parsed.name,
                scale: parsed.scale,
                rotation_deg: parsed.rotation_deg,
            },
        )
    }

    /// Apply one typed `BLOCK <name>` line.
    pub(super) fn block_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        self.block_capture_argument(BLOCK_SELECTOR, DrawToolKind::BlockDefine, argument, text)
    }

    fn block_capture_argument(
        &self,
        selector: &str,
        kind: DrawToolKind,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(name) = parse_block_name_argument(argument) else {
            return self.refuse_argument(invalid_block_name_argument_reason(selector, text));
        };
        self.submit_interactions(vec![cad_app::interaction::InteractionRequest::BeginDraw(
            kind,
        )])?;
        // `begin_draw` clears any stale pending text, so record the chosen name
        // only after the capture really started.
        self.core
            .controller
            .borrow_mut()
            .session
            .set_pending_tool_text(Some(name));
        Ok(())
    }
}
