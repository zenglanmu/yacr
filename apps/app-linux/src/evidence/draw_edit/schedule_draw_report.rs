#![allow(unused_imports, unused_macros)]
use super::*;

/// Schedule the combined single-line report relative to the driver start.
///
/// It lands after every phase (default t=236 s), so the arrays, the EXPLODE
/// result, the P5c dimensions (DIMLINEAR/DIMALIGNED, [`super::super::draw_dimension`],
/// which end at t=144.5 s), the P5d radial dimensions (DIMRADIUS/DIMDIAMETER/
/// DIMCENTER, [`super::super::draw_dimension_radial`], which end at t=163 s), the P5e
/// angular/ordinate dimensions (DIMANGULAR/DIMORDINATE,
/// [`super::super::draw_dimension_angular_ordinate`], which end at t=177.5 s), the P6b
/// `HATCH` phases ([`super::super::draw_hatch`], which end at t=204.5 s), the P7c
/// `MLEADER` phase ([`super::super::draw_mleader`], which ends at t=212.4 s) and the P5f
/// `DIMBASELINE`/`DIMCONTINUE` phases ([`super::super::draw_baseline_continue`], which
/// end at t=235.2 s) are already committed; the report carries the real
/// before/after reads and the real refusals, and it appends the `hatch_*`
/// fragment [`super::super::draw_hatch`] builds into `window.__yacr_hatch_summary`, the
/// `mleader_*` fragment [`super::super::draw_mleader`] builds into
/// `window.__yacr_mleader_summary` and the `bc_*` fragment
/// [`super::super::draw_baseline_continue`] builds into
/// `window.__yacr_baseline_continue_summary`, so the whole pass stays one line.
pub(crate) fn schedule_draw_report(webview: &tauri::Webview, start: &Instant) {
    schedule_draw_ms(start, 236_000, "draw evidence report", || {
        webview.eval_with_callback(DRAW_REPORT_JS, |payload| {
            eprintln!(
                "[probe] draw evidence report: {}",
                decode_draw_report(&payload)
            );
        })
    });
}
/// Decode the JSON-quoted eval-callback payload into the raw report string.
pub(crate) fn decode_draw_report(payload: &str) -> String {
    let trimmed = payload.trim();
    if trimmed.starts_with('"') {
        if let Ok(decoded) = serde_json::from_str::<String>(trimmed) {
            return decoded;
        }
    }
    trimmed.to_string()
}
