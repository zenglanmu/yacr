#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether the **new drawing-command evidence** driver is enabled
/// (`YACR_PROBE_DRAW_EVIDENCE`).
///
/// Evidence-only, default OFF, independent of every other probe driver.
///
/// Synthetic input, **not a real mouse**: the events are DOM pointer dispatches
/// on `.native-input`; the kernel/evdev/XInput path is never touched.
pub fn draw_evidence_enabled() -> bool {
    matches!(
        std::env::var("YACR_PROBE_DRAW_EVIDENCE").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    )
}
/// Schedule the new drawing-command evidence driver if enabled. Never panics on
/// spawn failure (a failed spawn is logged; the run continues unchanged).
///
/// The thread only dispatches `Webview::eval` scripts that call the public
/// `cad_status`/`cad_command`/`cad_set_tool_parameter` commands and dispatch
/// synthetic DOM pointer events. No command/session logic is changed and no GPU
/// state is touched.
///
/// The host-init entry point lives in [`super::super::tool`] (the evidence subsystem is
/// self-contained this round, so no file outside `src/evidence/` is touched
/// except the module declaration in `evidence.rs`).
pub fn maybe_spawn_draw_evidence(webview: Option<&tauri::Webview>) {
    if !draw_evidence_enabled() {
        return;
    }
    let Some(webview) = webview else {
        eprintln!("[probe] draw evidence: no child webview; draw pass skipped (nothing faked)");
        return;
    };
    eprintln!(
        "[probe] draw evidence: enabled (YACR_PROBE_DRAW_EVIDENCE); synthetic DOM pointer events, NOT a real mouse; \
         phases: LINE pair + FILLET(radius, deliberate miss) + LINE pair + CHAMFER(a/b) + PLINE(3pt+CONFIRM) \
         POLYGON(sides=6, out-of-range=2) POINT(visible) RECTANG + P4 edit commands \
         ARRAYRECT(rows=2,cols=3) ARRAYPOLAR(items=4) ALIGN(4pt) STRETCH(4pt) EXPLODE \
         + P5c dimensions DIMLINEAR(3pt) DIMALIGNED(3pt) \
         + P5d radial dimensions DIMRADIUS(circle+pick+loc) DIMDIAMETER(circle+pick+loc) DIMCENTER(circle+pick) \
         + P5e dimensions DIMANGULAR(2 lines+2 picks+arc loc) DIMORDINATE(feature+leader) \
         + P6b hatch: 2 pan drags, HATCH(solid annulus), HATCH(user-defined pattern), \
         HATCH(style 2 Ignore annulus) \
         + P7c MLEADER(arrow+landing picks, text through cad_set_tool_text, select) \
         + P5f dimensions DIMBASELINE(base pick+3pt) DIMCONTINUE(same base+3pt)"
    );
    let webview = webview.clone();
    if let Err(error) = std::thread::Builder::new()
        .name("probe-draw-evidence".into())
        .spawn(move || run_draw_evidence(webview))
    {
        eprintln!("[probe] draw evidence: failed to spawn: {error}");
    }
}
