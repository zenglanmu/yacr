//! The [`DirectReads`] seam: the argument-less control projections plus the
//! request-carrying reads, served from the live session on this thread.

use cad_ui_core::session::wire::ControlReads;
use cad_ui_core::session::{CadApiSnapshot, CadFonts, CadLayers, CadSession, CadSettings};

/// The read seam this dispatcher needs: the argument-less control projections
/// ([`ControlReads`]) **plus** the request-carrying reads
/// ([`cad_ui_core::host_read::HostReads`]).
///
/// The shared registry has rows for both families, so the one dispatcher
/// parameter must satisfy both. The blanket impl makes every reads struct that
/// implements the two traits qualify (the desktop mirror `QueueReads` forwards to
/// its host seam, [`DirectReads`] reads the live session).
pub trait WireReads: ControlReads + cad_ui_core::host_read::HostReads {}

impl<T: ControlReads + cad_ui_core::host_read::HostReads + ?Sized> WireReads for T {}

/// The [`ControlReads`] of a host that owns its session on this thread.
///
/// Every answer is the session's own; there is no mirror to keep in step and no
/// `None` state (a synchronous carrier has a session whenever it can answer at
/// all). `layers()`/`fonts()` relay the session's own projection refusal
/// unchanged.
///
/// The plugin-API snapshot is read **once**, when the reads struct is built
/// (i.e. at the start of one `invoke`): [`ControlReads::api_snapshot`] borrows
/// from `self`, so the value must live in the struct rather than be a temporary.
/// That is the same instant the desktop's mirror would be read. A live session
/// always has a snapshot (it is the document manager); `document: None` inside it
/// is the real "no document is open".
pub struct DirectReads<'a> {
    session: &'a CadSession,
    /// The live session's reflected snapshot (`document: None` = no document).
    snapshot: CadApiSnapshot,
}

impl<'a> DirectReads<'a> {
    pub fn new(session: &'a CadSession) -> Self {
        Self {
            session,
            snapshot: session.api_snapshot(),
        }
    }
}

impl ControlReads for DirectReads<'_> {
    fn settings(&self) -> Option<CadSettings> {
        let mut settings = self.session.settings();
        // This carrier has no local font directory: the field is **omitted**, not
        // reported as an empty path or a fabricated one, so the Options dialog
        // shows a disabled row (the carrier-omits-it pattern) instead of implying
        // the page uses a directory it cannot read.
        settings.fonts_dir = None;
        settings.fonts_dir_override = None;
        Some(settings)
    }

    fn layers(&self) -> Option<Result<CadLayers, String>> {
        Some(self.session.layers())
    }

    fn fonts(&self) -> Option<Result<CadFonts, String>> {
        Some(self.session.fonts())
    }

    fn api_snapshot(&self) -> Option<&CadApiSnapshot> {
        Some(&self.snapshot)
    }
}

/// Request-carrying reads have their own seam ([`cad_ui_core::host_read::HostReads`])
/// instead of the argument-less [`ControlReads`]: the live session is on this
/// thread, so the answer is the session's own — no mirror, no thread hop, and one
/// call for the page plus its facet summary.
impl cad_ui_core::host_read::HostReads for DirectReads<'_> {
    fn host_read(
        &self,
        request: &cad_ui_core::host_read::HostReadRequest,
    ) -> Result<cad_ui_core::host_read::HostReadAnswer, String> {
        self.session.host_read(request)
    }
}
