//! Typed `POINTCLOUDATTACH` / `-POINTCLOUDATTACH` session handler.
//!
//! The split mirrors `ATTIN` / `HATCH PATTERNFILE`: the session owns the
//! grammar, the extension admission and the authorization gate, and asks the
//! host strategy ([`cad_host::HostResources::read_named_file`]) for the bytes.
//! The payload carries the host-read bytes to the command layer; the session
//! never touches a filesystem (it is compiled to wasm too) and a carrier with
//! no bridge refuses by name instead of pretending.

use std::path::Path;

use cad_app::{CommandId, CommandPayload, ExtendedCommandId, PointCloudAttachCommand};
use cad_platform::NamedFileError;

use super::commands::{
    invalid_pointcloudattach_argument_reason, parse_pointcloudattach_argument,
    pointcloudattach_format_reason, pointcloudattach_no_document_reason,
    pointcloudattach_read_failed_reason, pointcloudattach_unsupported_runtime_reason,
    DASH_POINTCLOUDATTACH_SELECTOR,
};
use super::diagnostics::cad_error_text;
use super::CadSession;
use super::HostSurfaceMode;

impl CadSession {
    /// Apply one typed `POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]` line
    /// (also the `-POINTCLOUDATTACH` spelling).
    pub(super) fn pointcloud_attach_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(parsed) = parse_pointcloudattach_argument(argument) else {
            return self.refuse_argument(invalid_pointcloudattach_argument_reason(text));
        };
        let id = if selector == DASH_POINTCLOUDATTACH_SELECTOR {
            ExtendedCommandId::DashPointCloudAttach
        } else {
            ExtendedCommandId::PointCloudAttach
        };
        // `dom-canvas` has no point-cloud attach path: refuse by name before any
        // host read or command dispatch (never an inline synchronous exception).
        if self.surface_mode() == HostSurfaceMode::DomCanvas {
            return self.refuse_argument(pointcloudattach_unsupported_runtime_reason());
        }
        // Viewer is refused **before** the host read, through the same gate the
        // command layer uses.
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(id))
        {
            return self.refuse_argument(cad_error_text(&error));
        }
        // The extension must name a supported decoder before any host read.
        let Some(format) = cad_app::point_cloud::point_cloud_format_from_path(&parsed.path) else {
            return self.refuse_argument(pointcloudattach_format_reason(&parsed.path));
        };
        // No document means no resource slot: refuse before reading the file and
        // before any resource insert can happen.
        if self.core.controller.borrow().drawing().is_none() {
            return self.refuse_argument(pointcloudattach_no_document_reason());
        }
        let bytes = match self.core.resources.read_named_file(Path::new(&parsed.path)) {
            Ok(bytes) => bytes,
            Err(NamedFileError::Unavailable) => {
                return self.refuse_argument(pointcloudattach_unsupported_runtime_reason())
            }
            Err(NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason)) => {
                return self
                    .refuse_argument(pointcloudattach_read_failed_reason(&parsed.path, &reason))
            }
        };
        let payload = CommandPayload::PointCloudAttach(Box::new(PointCloudAttachCommand {
            path: parsed.path,
            format,
            bytes,
            origin: parsed.origin,
            scale: parsed.scale,
        }));
        // Echo the admitted selector name, never the typed path.
        self.core.record_command(selector);
        match self.core.command(CommandId::Extended(id), payload) {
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
