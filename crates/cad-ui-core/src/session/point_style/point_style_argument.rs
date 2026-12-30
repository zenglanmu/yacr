#![allow(unused_imports, unused_macros)]
use super::*;

impl CadSession {
    /// Apply one typed `PDMODE <n>` / `PDSIZE <n>` line.
    ///
    /// | argument | behaviour |
    /// | --- | --- |
    /// | `PDMODE` whole number in `i16` (`0`, `3`, `35`, `-1`) | store the **raw** `$PDMODE` in the drawing header |
    /// | `PDSIZE` finite decimal (`2.5`, `0`, `-20`) | store the **raw** `$PDSIZE` in the drawing header (`> 0` absolute, `0` viewport-relative, `< 0` percent of the viewport height) |
    /// | anything else (`PDMODE 3.5`, `PDMODE 40000`, `PDMODE abc`, `PDSIZE NaN`, `PDSIZE 2 3`) | the stable [`super::super::invalid_pdmode_argument_reason`] / [`super::super::invalid_pdsize_argument_reason`], recorded in [`CadSession`]'s error; nothing changes |
    ///
    /// A bare `PDMODE`/`PDSIZE` never reaches this method: it has no argument, so
    /// it keeps the name-only payload refusal of the application layer (an
    /// explicit "needs one numeric argument" error, never a fabricated default).
    pub(crate) fn point_style_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let payload = if selector == PDMODE_SELECTOR {
            match super::super::parse_pdmode_argument(argument) {
                Some(mode) => CommandPayload::PointDisplayMode(mode),
                None => {
                    return self.refuse_argument(super::super::invalid_pdmode_argument_reason(text))
                }
            }
        } else {
            match super::super::parse_pdsize_argument(argument) {
                Some(size) => CommandPayload::PointDisplaySize(size),
                None => {
                    return self.refuse_argument(super::super::invalid_pdsize_argument_reason(text))
                }
            }
        };
        let id = if selector == PDMODE_SELECTOR {
            CommandId::SetPointDisplayMode
        } else {
            CommandId::SetPointDisplaySize
        };
        // Echo the admitted selector name (never the typed value), exactly like
        // the name-only path.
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

    /// Apply one typed line of the 2026-11-07 extras batch.
    ///
    /// The parser is the authority for syntax and range; the application layer
    /// re-validates every payload it receives. A refusal is recorded in
    /// [`CadSession`]'s error and changes nothing.
    pub(crate) fn extras_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let (id, payload) = match selector {
            PAN_SELECTOR => (
                CommandId::Pan,
                parse_pan_argument(argument)
                    .ok_or_else(|| invalid_extras_argument_reason(selector, text)),
            ),
            TRACE_SELECTOR => (
                CommandId::Trace,
                parse_trace_argument(argument)
                    .ok_or_else(|| invalid_extras_argument_reason(selector, text)),
            ),
            MOCORO_SELECTOR => (CommandId::Mocoro, parse_mocoro_argument(argument)),
            VIEWRES_SELECTOR => (CommandId::ViewRes, parse_viewres_argument(argument)),
            DETAIL_SELECTOR => (
                CommandId::DetailLevel,
                parse_detail_level_argument(argument),
            ),
            VSCURRENT_SELECTOR => (CommandId::VisualStyle, parse_vscurrent_argument(argument)),
            IBL_SELECTOR => (CommandId::Ibl, parse_ibl_argument(argument)),
            WIPEOUTFRAME_SELECTOR => (
                CommandId::WipeoutFrame,
                parse_wipeoutframe_argument(argument),
            ),
            CVPORT_SELECTOR => (CommandId::Cvport, parse_cvport_argument(argument)),
            // `ELEV <height>` / `FSMODE ON|OFF`: the two session tokens of the
            // create funnel and of `FS`. Both bare selectors are read-only
            // reports, so only their argument forms reach this dispatch.
            ELEV_SELECTOR => (
                CommandId::Extended(ExtendedCommandId::Elev),
                parse_elev_argument(argument),
            ),
            FSMODE_SELECTOR => (
                CommandId::Extended(ExtendedCommandId::FsMode),
                parse_fsmode_argument(argument),
            ),
            // `MSTRETCH <base_x> <base_y> <delta_x> <delta_y> <x1> <y1> <x2> <y2> …`:
            // the typed line mirrors the payload the STRETCH planner already took.
            MSTRETCH_SELECTOR => (CommandId::MStretch, parse_mstretch_argument(argument)),
            // `COLOR <aci>|BYLAYER|BYBLOCK` (2026-11 Wave 10 token): one session
            // current-colour value, carried by the extended `Color` command. The
            // `-COLOR` prompt spelling is the same token, so both selectors ride
            // this one arm (only the echoed name differs, and it never carries
            // the typed value).
            COLOR_SELECTOR | DASH_COLOR_SELECTOR => (
                CommandId::Extended(ExtendedCommandId::Color),
                parse_color_argument(argument),
            ),
            _ => {
                debug_assert_eq!(selector, LINETYPE_SELECTOR);
                (CommandId::Linetype, parse_linetype_argument(argument))
            }
        };
        let payload = match payload {
            Ok(payload) => payload,
            Err(reason) => return self.refuse_argument(reason),
        };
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

    /// Record a stable argument refusal and return it (nothing changes).
    ///
    /// Shared by every typed-argument selector module (`point_style`, `space`).
    pub(crate) fn refuse_argument(&self, reason: String) -> Result<(), String> {
        *self.error.borrow_mut() = Some(reason.clone());
        Err(reason)
    }
}
/// The stable refusal for an argument outside an extras selector's grammar.
pub(crate) fn invalid_extras_argument_reason(selector: &str, text: &str) -> String {
    format!(
        "unsupported or malformed {selector} argument in `{}`: the typed form is documented in \
         the command contract; nothing was changed",
        text.trim()
    )
}
