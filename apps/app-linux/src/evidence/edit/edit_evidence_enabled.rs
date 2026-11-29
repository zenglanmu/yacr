#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether the **TRIM/EXTEND edit evidence** driver is enabled
/// (`YACR_PROBE_EDIT_EVIDENCE`).
///
/// Evidence-only, default OFF, independent of every other probe driver.
///
/// Synthetic input, **not a real mouse**: the events are DOM pointer dispatches
/// on `.native-input`; the kernel/evdev/XInput path is never touched.
pub fn edit_evidence_enabled() -> bool {
    matches!(
        std::env::var("YACR_PROBE_EDIT_EVIDENCE").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    )
}
/// Schedule the TRIM/EXTEND edit evidence driver if enabled. Never panics on
/// spawn failure (a failed spawn is logged; the run continues unchanged).
///
/// The thread only dispatches `Webview::eval` scripts that call the public
/// `cad_status`/`cad_command` commands and dispatch synthetic DOM pointer
/// events. No command/session logic is changed and no GPU state is touched.
///
/// The host-init entry point lives in [`super::super::tool`] (the evidence subsystem is
/// self-contained this round, so no file outside `src/evidence/` is touched
/// except the module declaration in `evidence.rs`).
pub fn maybe_spawn_edit_evidence(webview: Option<&tauri::Webview>) {
    if !edit_evidence_enabled() {
        return;
    }
    let Some(webview) = webview else {
        eprintln!(
            "[probe] edit evidence: no child webview; TRIM/extend pass skipped (nothing faked)"
        );
        return;
    };
    eprintln!(
        "[probe] edit evidence: enabled (YACR_PROBE_EDIT_EVIDENCE); synthetic DOM pointer events, NOT a real mouse; \
         fixture note: four parallel vertical LINEs x=0,1,2,3 y=0..1 (no horizontal boundary, no below-y=0 segment)"
    );
    let webview = webview.clone();
    if let Err(error) = std::thread::Builder::new()
        .name("probe-edit-evidence".into())
        .spawn(move || run_edit_evidence(webview))
    {
        eprintln!("[probe] edit evidence: failed to spawn: {error}");
    }
}
/// Run the edit evidence sequence relative to driver start:
///
/// * t=10s read the real `cad_status` baseline (`entityCount`, `tool`,
///   `selection.count`, `camera`);
/// * t=12s start the real `TRIM` selector through `cad_command`;
/// * t=13s read `cad_status` (capture must be `draw.trim` with 0 points);
/// * t=14s click **empty space** at world (0.5, 0.5): the capture-time entity
///   pick must refuse it immediately and **not** advance the capture;
/// * t=15s read `cad_status` (points unchanged, refusal in `error`);
/// * t=16s click the target vertical at world (0, 0.5);
/// * t=17s read `cad_status` (points = 1);
/// * t=18s click the boundary vertical at world (1, 0.5);
/// * t=19s read `cad_status` (points = 2, ready = true);
/// * t=20s dispatch `CONFIRM` (drawing tools never auto-commit);
/// * t=22s read `cad_status` after the command layer's real outcome;
/// * t=23s `CANCEL` so a refused capture is cleared;
/// * t=24s read `cad_status` (idle);
/// * t=25s primary-click select the LINE at x = 3 (world (3, 0.5)); no tool is
///   active, so the click is a real replace-selection;
/// * t=26s read `cad_status` (`erase_before`: `entityCount`,
///   `selection.count`);
/// * t=27s dispatch the real `ERASE` selector through `cad_command`;
/// * t=28s read `cad_status` (`erase_after`: `entityCount`, `selection.count`);
/// * t=29s log one single-line report via the eval callback.
///
/// Everything is bounded so an external `--capture-at 30` still lands on an
/// idle host (now after the ERASE), exactly as it did before the phase existed.
///
/// Every step is a dispatch only; the **real** outcome is the `cad_status`
/// snapshot read from the host, never a value synthesized here. Pointer
/// positions are computed from the **app's own** `cad_status.camera` (centre +
/// world-per-logical-pixel) and the live `.native-input` rect, not from
/// hardcoded screen pixels.
pub(crate) fn run_edit_evidence(webview: tauri::Webview) {
    let start = Instant::now();

    schedule_edit(&start, 10, "baseline cad_status", || {
        webview.eval(edit_status_js("s_base"))
    });

    schedule_edit(&start, 12, "cad_command TRIM", || {
        webview.eval(edit_start_js("TRIM"))
    });
    schedule_edit(&start, 13, "trim-started cad_status", || {
        webview.eval(edit_status_js("s_trim_started"))
    });

    let miss = edit_click_world_js(0.5, 0.5, "miss");
    schedule_edit(
        &start,
        14,
        "miss click at world (0.5, 0.5) during the target step",
        || webview.eval(miss),
    );
    schedule_edit(
        &start,
        15,
        "miss cad_status (capture must not advance)",
        || webview.eval(edit_status_js("s_miss")),
    );

    let target = edit_click_world_js(0.0, 0.5, "target");
    schedule_edit(
        &start,
        16,
        "target click at world (0, 0.5) (LINE x=0)",
        || webview.eval(target),
    );
    schedule_edit(&start, 17, "target cad_status", || {
        webview.eval(edit_status_js("s_target"))
    });

    let boundary = edit_click_world_js(1.0, 0.5, "boundary");
    schedule_edit(
        &start,
        18,
        "boundary click at world (1, 0.5) (LINE x=1)",
        || webview.eval(boundary),
    );
    schedule_edit(&start, 19, "boundary cad_status", || {
        webview.eval(edit_status_js("s_boundary"))
    });

    schedule_edit(&start, 20, "cad_command CONFIRM", || {
        webview.eval(EDIT_CONFIRM_JS)
    });
    schedule_edit(&start, 22, "confirmed cad_status", || {
        webview.eval(edit_status_js("s_confirmed"))
    });

    schedule_edit(&start, 23, "cad_command CANCEL", || {
        webview.eval(EDIT_CANCEL_JS)
    });
    schedule_edit(&start, 24, "cancelled cad_status", || {
        webview.eval(edit_status_js("s_cancelled"))
    });

    // ERASE phase: prove a real committed document change. The TRIM phase left
    // the tool idle; an idle primary click is a replace-selection, so this uses
    // the same synthetic pointer convention as the TRIM picks.
    let erase_select = edit_click_world_js(3.0, 0.5, "erase_select");
    schedule_edit(
        &start,
        25,
        "erase select click at world (3, 0.5) (LINE x=3)",
        || webview.eval(erase_select),
    );
    schedule_edit(&start, 26, "erase-before cad_status", || {
        webview.eval(edit_status_js("s_erase_before"))
    });
    schedule_edit(&start, 27, "cad_command ERASE", || {
        webview.eval(EDIT_ERASE_JS)
    });
    schedule_edit(&start, 28, "erase-after cad_status", || {
        webview.eval(edit_status_js("s_erase_after"))
    });

    // The report is logged from Rust through the eval callback; the JS also
    // `console.log`s it. A dispatch that merely posts is not a pass — the report
    // carries the real before/after reads and the real refusals.
    schedule_edit(&start, 29, "edit evidence report", || {
        webview.eval_with_callback(EDIT_REPORT_JS, |payload| {
            eprintln!(
                "[probe] edit evidence report: {}",
                decode_edit_report(&payload)
            );
        })
    });
}
/// Decode the JSON-quoted eval-callback payload into the raw report string.
pub(crate) fn decode_edit_report(payload: &str) -> String {
    let trimmed = payload.trim();
    if trimmed.starts_with('"') {
        if let Ok(decoded) = serde_json::from_str::<String>(trimmed) {
            return decoded;
        }
    }
    trimmed.to_string()
}
/// Sleep until `seconds` after `start`, run `action`, and log the dispatch
/// result under the edit evidence prefix. Only the **dispatch** is reported
/// here; the observable outcome comes from the `cad_status` reads.
pub(crate) fn schedule_edit(
    start: &Instant,
    seconds: u64,
    label: &str,
    action: impl FnOnce() -> tauri::Result<()>,
) {
    let target = Duration::from_secs(seconds);
    let elapsed = start.elapsed();
    if target > elapsed {
        std::thread::sleep(target - elapsed);
    }
    match action() {
        Ok(()) => eprintln!("[probe] edit evidence step: {label} -> dispatched"),
        Err(error) => eprintln!("[probe] edit evidence step: {label} -> dispatch error: {error}"),
    }
}
/// Build the start script for one tool selector (`TRIM` / `EXTEND`).
pub(crate) fn edit_start_js(tool: &str) -> String {
    EDIT_START_TEMPLATE.replace("__TOOL__", tool)
}
/// Build the named status-read script (`base`, `miss`, `target`, …).
pub(crate) fn edit_status_js(name: &str) -> String {
    EDIT_STATUS_TEMPLATE.replace("__NAME__", name)
}
/// Build one synthetic click at a **world** point: the script reads the real
/// `cad_status.camera` and the live `.native-input` rect and converts the world
/// point to rect fractions before dispatching the pointer events. Synthetic,
/// **not a real mouse**.
pub(crate) fn edit_click_world_js(wx: f64, wy: f64, label: &str) -> String {
    EDIT_CLICK_TEMPLATE
        .replace("__WX__", &wx.to_string())
        .replace("__WY__", &wy.to_string())
        .replace("__LABEL__", label)
}
/// Read the real `cad_status` and record it under `__NAME__`.
///
/// `points` is the tool's captured-point count, `ready` its confirmability and
/// `error` the real technical error string (the surfaced refusal, if any).
pub(crate) const EDIT_STATUS_TEMPLATE: &str = r#"
(function () {
  var e = window.__yacr_edit = window.__yacr_edit || {};
  var name = '__NAME__';
  try {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      e[name + '_failed'] = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_status').then(function (s) {
      e[name + '_done'] = true;
      e[name + '_count'] = s.entityCount;
      e[name + '_tool'] = s.tool ? s.tool.key : null;
      e[name + '_points'] = s.tool ? s.tool.points : -1;
      e[name + '_ready'] = s.tool ? !!s.tool.ready : false;
      e[name + '_selection'] = s.selection ? s.selection.count : null;
      e[name + '_error'] = s.error;
      if (s.camera && s.camera.center && s.camera.center.length === 2) {
        e.camera = [s.camera.center[0], s.camera.center[1], s.camera.scale];
      }
    }).catch(function (err) { e[name + '_failed'] = String(err); });
    return name + '-dispatched';
  } catch (err) {
    try { e[name + '_failed'] = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
/// Start the real interactive edit tool through the public `cad_command`
/// command. `__TOOL__` is the canonical selector (`TRIM` / `EXTEND`).
pub(crate) const EDIT_START_TEMPLATE: &str = r#"
(function () {
  var e = window.__yacr_edit = window.__yacr_edit || {};
  try {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      e.start_failed = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_command', { command: '__TOOL__' }).then(function (ack) {
      e.start_ack = (ack && typeof ack.accepted !== 'undefined')
        ? 'accepted=' + ack.accepted
        : String(JSON.stringify(ack));
    }).catch(function (err) { e.start_failed = String(err); });
    return 'start-dispatched';
  } catch (err) {
    try { e.start_failed = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
/// Confirm the started edit tool through the public `cad_command` command.
///
/// Only `CONFIRM` asks the command layer to commit the captured picks; the two
/// clicks alone leave the database untouched. Synthetic input, **not a real
/// mouse**.
pub(crate) const EDIT_CONFIRM_JS: &str = r#"
(function () {
  var e = window.__yacr_edit = window.__yacr_edit || {};
  try {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      e.confirm_failed = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_command', { command: 'CONFIRM' }).then(function (ack) {
      e.confirm_ack = (ack && typeof ack.accepted !== 'undefined')
        ? 'accepted=' + ack.accepted
        : String(JSON.stringify(ack));
    }).catch(function (err) { e.confirm_failed = String(err); });
    return 'confirm-dispatched';
  } catch (err) {
    try { e.confirm_failed = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
/// Cancel the edit tool through the public `cad_command` command so a refused
/// capture does not leak into the rest of the run.
pub(crate) const EDIT_CANCEL_JS: &str = r#"
(function () {
  var e = window.__yacr_edit = window.__yacr_edit || {};
  try {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      e.cancel_failed = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_command', { command: 'CANCEL' }).then(function (ack) {
      e.cancel_ack = (ack && typeof ack.accepted !== 'undefined')
        ? 'accepted=' + ack.accepted
        : String(JSON.stringify(ack));
    }).catch(function (err) { e.cancel_failed = String(err); });
    return 'cancel-dispatched';
  } catch (err) {
    try { e.cancel_failed = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
/// Erase the current selection through the public `cad_command` command.
///
/// `ERASE` is a non-interactive command: it consumes the session selection that
/// the preceding idle click established. A real removal is observable as an
/// `entityCount` drop of one.
pub(crate) const EDIT_ERASE_JS: &str = r#"
(function () {
  var e = window.__yacr_edit = window.__yacr_edit || {};
  try {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      e.erase_failed = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_command', { command: 'ERASE' }).then(function (ack) {
      e.erase_ack = (ack && typeof ack.accepted !== 'undefined')
        ? 'accepted=' + ack.accepted
        : String(JSON.stringify(ack));
    }).catch(function (err) { e.erase_failed = String(err); });
    return 'erase-dispatched';
  } catch (err) {
    try { e.erase_failed = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
