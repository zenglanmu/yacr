//! The typed argument lines of the layer batch:
//! `LAYERSTATE <option>`, `LAYWALK <names>`, `LTSCALE <value>`,
//! `LAYERPMODE [ON|OFF]` and `LAYFRZ VP [<index>,...]`.
//!
//! These are **argument forms of their own selectors**, not new commands and not
//! a second IPC: the session parses one line, dispatches the corresponding
//! [`cad_app::CommandPayload`] through [`cad_app::CommandId`] and returns the
//! application's real refusal verbatim. A bare selector keeps the name-only
//! funnel: `LAYERPMODE` reports, `LAYFRZ` freezes at drawing level, the other
//! three are refused by the application for their missing argument.
//!
//! Kept in its own module only to keep `session/mod.rs` inside the file-size
//! budget (the `point_style` / `pedit` split pattern).

use cad_app::{
    CommandId, CommandPayload, DashLayerOps, ExtendedCommandId, LayerStateCommand,
    SelectionToolPayload,
};

use super::commands::{
    invalid_layerstatesave_argument_reason, parse_dash_layer_argument,
    parse_layerstatesave_argument, DASH_LAYER_SELECTOR, LAYERSTATESAVE_SELECTOR,
};
use super::diagnostics::cad_error_text;
use super::{
    invalid_dash_layer_argument_reason, invalid_layerpmode_argument_reason,
    invalid_layerstate_argument_reason, invalid_layfrz_argument_reason,
    invalid_laywalk_argument_reason, invalid_ltscale_argument_reason, parse_layerpmode_argument,
    parse_layerstate_argument, parse_layfrz_argument, parse_laywalk_argument,
    parse_ltscale_argument, CadSession, LAYERPMODE_SELECTOR, LAYERSTATE_SELECTOR, LAYFRZ_SELECTOR,
    LAYWALK_SELECTOR, LTSCALE_SELECTOR,
};

impl CadSession {
    /// Apply one typed `LAYERSTATE <option>` line.
    pub(super) fn layer_state_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(option) = parse_layerstate_argument(argument) else {
            return self.refuse_argument(invalid_layerstate_argument_reason(text));
        };
        let payload = match option {
            super::LayerStateOption::Save(name) => LayerStateCommand::Save(name),
            super::LayerStateOption::SaveWithMetadata {
                name,
                description,
                restore_mask,
            } => LayerStateCommand::SaveWithMetadata {
                name,
                description,
                restore_mask,
            },
            super::LayerStateOption::Update {
                name,
                description,
                restore_mask,
            } => LayerStateCommand::Update {
                name,
                description,
                restore_mask,
            },
            super::LayerStateOption::Rename { old, new } => LayerStateCommand::Rename { old, new },
            super::LayerStateOption::Restore(name) => LayerStateCommand::Restore(name),
            super::LayerStateOption::RestoreWithMask { name, restore_mask } => {
                LayerStateCommand::RestoreWithMask { name, restore_mask }
            }
            super::LayerStateOption::List => LayerStateCommand::List,
            super::LayerStateOption::Delete(name) => LayerStateCommand::Delete(name),
            super::LayerStateOption::Export { name, path } => {
                return self.layer_state_export(&name, &path)
            }
            super::LayerStateOption::Import { path, replace } => {
                return self.layer_state_import(&path, replace)
            }
        };
        self.dispatch_typed_argument(
            LAYERSTATE_SELECTOR,
            CommandId::LayerState,
            CommandPayload::LayerState(payload),
        )
    }

    /// Apply one typed `LAYERSTATESAVE [<name>|?]` line.
    ///
    /// The dialog spelling is a thin route to the **same** session layer-state
    /// store as `LAYERSTATE SAVE`/`LIST` (`CommandId::Extended(LayerStateSave)`);
    /// no second store, no drawing write and no persistence. A bare
    /// `LAYERSTATESAVE` never reaches here: it keeps the missing-dialog report.
    pub(super) fn layerstatesave_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(option) = parse_layerstatesave_argument(argument) else {
            return self.refuse_argument(invalid_layerstatesave_argument_reason(text));
        };
        let payload = match option {
            super::LayerStateOption::Save(name) => LayerStateCommand::Save(name),
            super::LayerStateOption::List => LayerStateCommand::List,
            // The grammar above can only produce these two variants.
            super::LayerStateOption::Restore(_)
            | super::LayerStateOption::RestoreWithMask { .. }
            | super::LayerStateOption::SaveWithMetadata { .. }
            | super::LayerStateOption::Update { .. }
            | super::LayerStateOption::Rename { .. }
            | super::LayerStateOption::Delete(_)
            | super::LayerStateOption::Export { .. }
            | super::LayerStateOption::Import { .. } => {
                return self.refuse_argument(invalid_layerstatesave_argument_reason(text))
            }
        };
        self.dispatch_typed_argument(
            LAYERSTATESAVE_SELECTOR,
            CommandId::Extended(ExtendedCommandId::LayerStateSave),
            CommandPayload::LayerState(payload),
        )
    }

    /// Apply one typed `LAYWALK <name>[,<name>...]` line.
    pub(super) fn layer_walk_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(names) = parse_laywalk_argument(argument) else {
            return self.refuse_argument(invalid_laywalk_argument_reason(text));
        };
        self.dispatch_typed_argument(
            LAYWALK_SELECTOR,
            CommandId::LayWalk,
            CommandPayload::LayerWalk(names),
        )
    }

    /// Apply one typed `LTSCALE <value>` line.
    pub(super) fn linetype_scale_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(scale) = parse_ltscale_argument(argument) else {
            return self.refuse_argument(invalid_ltscale_argument_reason(text));
        };
        self.dispatch_typed_argument(
            LTSCALE_SELECTOR,
            CommandId::SetLinetypeScale,
            CommandPayload::LinetypeScale(scale),
        )
    }

    /// Apply one typed `LAYERPMODE ON|OFF` line.
    pub(super) fn layer_pmode_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(enabled) = parse_layerpmode_argument(argument) else {
            return self.refuse_argument(invalid_layerpmode_argument_reason(text));
        };
        self.dispatch_typed_argument(
            LAYERPMODE_SELECTOR,
            CommandId::LayerPmode,
            CommandPayload::LayerPmode(enabled),
        )
    }

    /// Apply one typed `LAYFRZ VP [<index>,...]` line: the Viewports scope.
    ///
    /// The current selection is still the whole input (it names the layers); only
    /// the viewport scope is typed. It dispatches the ordinary
    /// [`CommandId::LayFrz`] with the [`SelectionToolPayload::LayFrzViewports`]
    /// scope, so the application owns every refusal (`layfrz.paper_space_required`,
    /// `layfrz.unknown_viewport`, `layfrz.current_layer`, …) and the write stays
    /// one transaction / one undo step. A bare `LAYFRZ` never reaches here: it
    /// keeps the drawing-level freeze.
    pub(super) fn layfrz_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(indices) = parse_layfrz_argument(argument) else {
            return self.refuse_argument(invalid_layfrz_argument_reason(text));
        };
        self.dispatch_typed_argument(
            LAYFRZ_SELECTOR,
            CommandId::LayFrz,
            CommandPayload::SelectionTool(Box::new(SelectionToolPayload::LayFrzViewports(indices))),
        )
    }

    /// Apply one typed `-LAYER <option> …` line.
    ///
    /// The bare selector never reaches here (it is the read-only report). `?` is
    /// the explicit report spelling: it dispatches the extended `DashLayer`
    /// command, which stays Viewer-legal, while every write option rides the
    /// Work-only `SetLayerProperty` carrier (see [`cad_app::DashLayerOps`] for
    /// why). A malformed argument is refused before IPC and changes nothing.
    pub(super) fn dash_layer_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(ops) = parse_dash_layer_argument(argument) else {
            return self.refuse_argument(invalid_dash_layer_argument_reason(text));
        };
        // `? [pattern]` is the Viewer-legal report; every other variant writes
        // through the Work-only carrier.
        let (id, payload) = match ops {
            DashLayerOps::List { .. } => (
                CommandId::Extended(ExtendedCommandId::DashLayer),
                CommandPayload::DashLayer(ops),
            ),
            _ => (CommandId::SetLayerProperty, CommandPayload::DashLayer(ops)),
        };
        self.dispatch_typed_argument(DASH_LAYER_SELECTOR, id, payload)
    }

    /// Echo the admitted selector (never the typed argument) and dispatch one
    /// payload, recording the real refusal for `cad_status.error`.
    pub(super) fn dispatch_typed_argument(
        &self,
        selector: &'static str,
        id: CommandId,
        payload: CommandPayload,
    ) -> Result<(), String> {
        self.core.record_command(selector);
        match self.core.command(id, payload) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }
}
