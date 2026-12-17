//! The Linux host's request-carrying read seam (`cad_bim_query`, ADR-0042 D11).
//!
//! The request kind, its refusals and the seam shape are shared
//! ([`cad_ui_core::host_read`]); this carrier only injects its hop. The `!Send`
//! [`CadSession`] lives on the GTK main thread, so the closure marshals there
//! through [`crate::main_thread`] and runs [`CadSession::host_read`].
//!
//! The one platform-specific kind is `fullCapture`: the native CAD frame is
//! read from the session and the UI layer from WebKitGTK's own
//! `WebView::snapshot`, then both are composited by
//! [`crate::gtk_bridge::full_capture_png`]. No system screenshot is involved.
//!
//! Nothing here decides what a read means: the session's own `host_read` calls
//! the backend (`cad_query::bim` for the one BIM kind), and a refusal (an unknown
//! filter value kind, an over-budget filter, a stale document) travels back
//! unchanged. `dom-canvas` (X11/XWayland) has no native session by design — the
//! wasm session inside the page owns the document — so this side refuses with the
//! kind's own marker instead of an empty page that would read as "this document
//! has no BIM data".
//!
//! [`CadSession`]: cad_ui_core::session::CadSession

use std::sync::Arc;

use cad_desktop_shell::state::HostReadFn;
use cad_ui_core::capture::{CaptureResponse, FULL_CAPTURE_UNSUPPORTED};
use cad_ui_core::host_read::{HostReadAnswer, HostReadRequest};

use super::CAD;

/// One host-read closure bound to the app handle (installed once at startup).
pub(super) fn host_read_host(
    app: tauri::AppHandle,
    shared: Arc<std::sync::Mutex<super::Shared>>,
) -> Arc<HostReadFn> {
    HostReadFn::new(move |request| {
        let app = app.clone();
        let request = request.clone();
        let shared = shared.clone();
        crate::main_thread::on_main_thread(&app, move || {
            if matches!(request, HostReadRequest::FullCapture) {
                return full_capture(&shared);
            }
            with_session(&request, |session| session.host_read(&request))
        })
    })
}

/// CAD frame + WebKitGTK WebView snapshot, composited into one PNG.
///
/// This is the Linux `native-below` implementation of `cad_capture_full`: the
/// CAD half is the native render session's readback, the UI half is WebKitGTK's
/// own `WebView::snapshot` (no system screenshot), and the two are alpha-merged
/// in `gtk_bridge::capture`. `dom-canvas` has no native session behind the
/// WebView and answers the stable refusal; Windows/macOS/Android currently keep
/// the shared session refusal (their WebView snapshot APIs are not wired yet).
fn full_capture(shared: &Arc<std::sync::Mutex<super::Shared>>) -> Result<HostReadAnswer, String> {
    let (width, height, png) = complete_capture_png(shared)?;
    Ok(HostReadAnswer::FullCapture(CaptureResponse::from_png(
        width, height, &png,
    )))
}

/// Decide whether a full capture has a CAD half.
///
/// A live session with no open drawing answers `capture.no_document`: that is
/// the start page, where the opaque full-workspace start surface is the whole
/// image and the WebView snapshot alone is the honest full-window capture. Any
/// other failure (`capture.no_frame`, a render failure) is still a refusal and
/// is never downgraded to a UI-only image.
fn split_document_capture(
    cad: Result<CaptureResponse, String>,
) -> Result<Option<CaptureResponse>, String> {
    match cad {
        Ok(cad) => Ok(Some(cad)),
        Err(error) if error.starts_with("capture.no_document") => Ok(None),
        Err(error) => Err(error),
    }
}

/// The shared Linux implementation of the full-window composite.
///
/// Called by both the `cad_capture_full` host-read and the
/// `YACR_PROBE_CAPTURE_FULL` evidence driver, so the API and the on-disk
/// evidence path cannot disagree. Must run on the GTK main thread.
pub(crate) fn complete_capture_png(
    shared: &Arc<std::sync::Mutex<super::Shared>>,
) -> Result<(u32, u32, Vec<u8>), String> {
    if crate::backend::surface_mode() == crate::backend::SurfaceMode::DomCanvas {
        return Err(FULL_CAPTURE_UNSUPPORTED.to_string());
    }
    let cad = CAD
        .with(|cad| cad.borrow().as_ref().map(|session| session.capture_frame()))
        .ok_or_else(|| FULL_CAPTURE_UNSUPPORTED.to_string())?;
    let Some(cad) = split_document_capture(cad)? else {
        // The start page has a live session but no document: its opaque
        // full-workspace surface is the whole image, so the WebView snapshot is
        // the honest full-window capture (never an invented CAD half).
        return crate::gtk_bridge::full_capture_ui_png();
    };
    let cad_png = cad.png_bytes()?;
    // The CAD viewport is a rect inside the WebView, not necessarily its
    // top-left: the desktop layout insets it below the ribbon. `CadMetrics` is
    // CSS px; the WebView snapshot and the CAD target are physical px, so the
    // origin is scaled by the DOM's own dpr.
    let metrics = {
        let state = shared
            .lock()
            .map_err(|_| "fullCapture.no_layout: the host state lock is poisoned".to_string())?;
        state.layout.metrics()
    };
    let origin = metrics
        .map(|metrics| {
            let dpr = f64::from(metrics.dpr).max(1.0);
            (
                (f64::from(metrics.x) * dpr).round() as u32,
                (f64::from(metrics.y) * dpr).round() as u32,
            )
        })
        .unwrap_or((0, 0));
    crate::gtk_bridge::full_capture_png(&cad_png, origin)
}

/// Run one read on the session's own (main) thread.
///
/// Before the native session exists (created on the first tick after the page
/// reports its canvas rect), on `dom-canvas`, and after a failed creation there is
/// no document to read: the honest answer is the request kind's own named refusal.
fn with_session<T>(
    request: &HostReadRequest,
    read: impl FnOnce(&cad_ui_core::session::CadSession) -> Result<T, String>,
) -> Result<T, String> {
    if crate::backend::surface_mode() == crate::backend::SurfaceMode::DomCanvas {
        return Err(cad_ui_core::host_read::no_seam_refusal(request));
    }
    CAD.with(|cad| match cad.borrow().as_ref() {
        Some(session) => read(session),
        None => Err(cad_ui_core::host_read::no_seam_refusal(request)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_ui_core::bim::{BimFilterWire, BIM_UNSUPPORTED};
    use cad_ui_core::host_read::HostReadRequest;
    use cad_ui_core::param::PARAM_LIST_UNSUPPORTED;

    fn bim_request() -> HostReadRequest {
        HostReadRequest::BimQuery {
            filter: BimFilterWire::default(),
            offset: 0,
            limit: 10,
        }
    }

    /// The carrier's "no live session" answer is the kind's shared marker, never
    /// an empty page: the chrome keys on it to hide the BIM table.
    #[test]
    fn a_missing_session_refuses_with_the_stable_marker() {
        let error = with_session(&bim_request(), |_| Ok::<(), String>(()))
            .expect_err("a fresh thread has no CAD session");
        assert_eq!(error, BIM_UNSUPPORTED);
    }

    #[test]
    fn a_missing_session_refuses_a_full_capture_by_its_own_word() {
        let error = with_session(&HostReadRequest::FullCapture, |_| Ok::<(), String>(()))
            .expect_err("a fresh thread has no CAD session");
        assert_eq!(error, cad_ui_core::capture::FULL_CAPTURE_UNSUPPORTED);
    }

    #[test]
    fn the_start_page_uses_the_webview_only_while_other_capture_errors_refuse() {
        assert_eq!(
            split_document_capture(Err("capture.no_document".to_string())),
            Ok(None)
        );
        assert_eq!(
            split_document_capture(Err("capture.no_frame: not ready".to_string())),
            Err("capture.no_frame: not ready".to_string())
        );
        let captured = CaptureResponse::from_png(1, 1, &[1, 2, 3]);
        assert_eq!(
            split_document_capture(Ok(captured.clone())),
            Ok(Some(captured))
        );
    }

    /// Each request kind keeps its own word: a parameter list is not BIM.
    #[test]
    fn a_missing_session_refuses_a_parameter_list_by_its_own_word() {
        let error = with_session(&HostReadRequest::ParamList, |_| Ok::<(), String>(()))
            .expect_err("a fresh thread has no CAD session");
        assert_eq!(error, PARAM_LIST_UNSUPPORTED);
    }
}
