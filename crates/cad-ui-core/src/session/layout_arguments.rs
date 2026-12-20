//! The typed argument forms of the 2026-11-07 layout / viewport batch.
//!
//! Each selector's grammar lives in
//! [`super::commands::layout`](super::commands); this module only dispatches the
//! parsed [`cad_app::LayoutPayload`] (or the `MVIEW` corner pair) to its
//! [`CommandId`]. The selector name, never the typed value, is echoed in the
//! command log, exactly like the other typed-argument paths.
//!
//! A bare selector (`LAYOUT`, `VPORTS`, …) is admitted by name and refused by
//! the application for a missing payload; an argument outside the grammar is
//! refused here with the parser's stable sentence and changes nothing. A bare
//! `PAGESETUP`/`-PAGESETUP` keeps the read-only page-setup report; bare
//! `PSETUPIN` and `MVIEW` are refused by the application for the missing
//! payload.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::commands::{
    parse_alignspace_argument, parse_layout_argument, parse_layoutmerge_argument,
    parse_layoutwizard_argument, parse_layvpi_argument, parse_mview_command,
    parse_pagesetup_argument, parse_psetupin_argument, parse_vpclip_argument,
    parse_vports_argument, parse_vpscale_argument, parse_vpsync_argument, MViewCommandArgument,
    ALIGNSPACE_SELECTOR, DASH_PAGESETUP_SELECTOR, DASH_PSETUPIN_SELECTOR, LAYOUTMERGE_SELECTOR,
    LAYOUTWIZARD_SELECTOR, LAYOUT_SELECTOR, LAYVPI_SELECTOR, MVIEW_SELECTOR, PAGESETUP_SELECTOR,
    PSETUPIN_SELECTOR, VPCLIP_SELECTOR, VPORTS_SELECTOR, VPSCALE_SELECTOR, VPSYNC_SELECTOR,
};
use super::CadSession;

impl CadSession {
    /// Dispatch one typed layout/viewport/page-setup argument line.
    pub(super) fn layout_argument(
        &self,
        selector: &'static str,
        argument: &str,
        _text: &str,
    ) -> Result<(), String> {
        // `ALIGNSPACE <model_a> <paper_a> <model_b> <paper_b>` rides the ordinary
        // four-point [`CommandPayload::Points`] channel, so it is not a
        // `LayoutPayload` and takes its own arm.
        if selector == ALIGNSPACE_SELECTOR {
            let points = match parse_alignspace_argument(argument) {
                Ok(points) => points,
                Err(reason) => return self.refuse_argument(reason),
            };
            self.core.record_command(selector);
            return self.dispatch_payload(
                CommandId::Extended(ExtendedCommandId::AlignSpace),
                CommandPayload::Points(points),
            );
        }
        // `VPSYNC <master>`: the optional zero-based master viewport index rides
        // its own payload; a bare `VPSYNC` keeps the default master `0`.
        if selector == VPSYNC_SELECTOR {
            let master = match parse_vpsync_argument(argument) {
                Ok(master) => master,
                Err(reason) => return self.refuse_argument(reason),
            };
            self.core.record_command(selector);
            return self.dispatch_payload(
                CommandId::Extended(ExtendedCommandId::VpSync),
                CommandPayload::VpSyncMaster(master),
            );
        }
        let (id, payload) = match selector {
            LAYOUT_SELECTOR => (CommandId::Layout, parse_layout_argument(argument)),
            LAYOUTMERGE_SELECTOR => (CommandId::LayoutMerge, parse_layoutmerge_argument(argument)),
            LAYOUTWIZARD_SELECTOR => (
                CommandId::LayoutWizard,
                parse_layoutwizard_argument(argument),
            ),
            PAGESETUP_SELECTOR => (
                CommandId::Extended(ExtendedCommandId::PageSetup),
                parse_pagesetup_argument(argument),
            ),
            DASH_PAGESETUP_SELECTOR => (
                CommandId::Extended(ExtendedCommandId::DashPageSetup),
                parse_pagesetup_argument(argument),
            ),
            PSETUPIN_SELECTOR => (
                CommandId::Extended(ExtendedCommandId::PageSetupIn),
                parse_psetupin_argument(argument),
            ),
            DASH_PSETUPIN_SELECTOR => (
                CommandId::Extended(ExtendedCommandId::DashPageSetupIn),
                parse_psetupin_argument(argument),
            ),
            VPORTS_SELECTOR => (CommandId::Vports, parse_vports_argument(argument)),
            VPCLIP_SELECTOR => (CommandId::VpClip, parse_vpclip_argument(argument)),
            VPSCALE_SELECTOR => (CommandId::VpScale, parse_vpscale_argument(argument)),
            _ => {
                debug_assert_eq!(selector, LAYVPI_SELECTOR);
                (CommandId::LayVpi, parse_layvpi_argument(argument))
            }
        };
        let payload = match payload {
            Ok(payload) => payload,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.core.record_command(selector);
        self.dispatch_payload(id, CommandPayload::Layout(Box::new(payload)))
    }

    /// Dispatch one typed `MVIEW` line.
    ///
    /// The rectangle corners and `MVIEW POLY` points ride the ordinary
    /// [`CommandPayload::Points`] channel the other two-corner commands use;
    /// `MVIEW LOCK|UNLOCK` and `MVIEW HIDEPLOT ON|OFF` ride a
    /// `LayoutPayload::ViewportState` on the same `MVIEW` command. The
    /// application validates paper space, the viewport target and the
    /// geometry again before writing one viewport/row.
    pub(super) fn mview_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        let parsed = match parse_mview_command(argument) {
            Ok(parsed) => parsed,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.core.record_command(MVIEW_SELECTOR);
        let payload = match parsed {
            MViewCommandArgument::Points(points) => CommandPayload::Points(points),
            MViewCommandArgument::Layout(payload) => CommandPayload::Layout(Box::new(payload)),
        };
        self.dispatch_payload(CommandId::Extended(ExtendedCommandId::MView), payload)
    }
}
