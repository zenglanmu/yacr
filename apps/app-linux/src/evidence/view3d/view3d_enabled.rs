#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether the **3D view evidence** driver is enabled (`YACR_PROBE_VIEW3D`).
///
/// Evidence-only, default OFF, independent of every other probe driver.
pub fn view3d_enabled() -> bool {
    matches!(
        std::env::var("YACR_PROBE_VIEW3D").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    )
}
/// Whether the **picking phase** of the 3D view driver is enabled
/// (`YACR_PROBE_VIEW3D_PICK`, default OFF).
///
/// The picking phase clicks, and its last click selects the solid, so the
/// captured frame carries the selection tint. It is therefore a separate opt-in:
/// with only `YACR_PROBE_VIEW3D` set the run is orbit-only and never dispatches
/// a pointer press, leaving a clean frame with readable face fills.
pub fn view3d_pick_enabled() -> bool {
    matches!(
        std::env::var("YACR_PROBE_VIEW3D_PICK").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    )
}
/// The standard view the typed-IPC phase must request
/// (`YACR_PROBE_VIEW3D_STANDARD=<view>`), or `None` when the phase is off.
///
/// The value is the wire name the `cad_standard_view` IPC expects (`top`,
/// `bottom`, `front`, `back`, `left`, `right`, `isometric`). It is passed through
/// verbatim: an unknown name is the IPC's own refusal and must be reported as
/// one, never silently replaced by a valid view.
pub fn standard_view_request() -> Option<String> {
    let raw = std::env::var("YACR_PROBE_VIEW3D_STANDARD").ok()?;
    let view = raw.trim().to_string();
    if view.is_empty() {
        eprintln!(
            "[probe] view3d-standard: YACR_PROBE_VIEW3D_STANDARD is empty; no standard-view phase (nothing faked)"
        );
        return None;
    }
    Some(view)
}
/// Schedule the 3D view evidence driver if enabled. Never panics on spawn
/// failure (a failed spawn is logged; the run continues unchanged).
///
/// The thread only dispatches `Webview::eval` scripts that call the public
/// `cad_status`/`cad_command`/`cad_standard_view` commands and dispatch synthetic
/// DOM pointer events. No command/session logic is changed and no GPU state is
/// touched.
pub fn maybe_spawn_view3d(webview: Option<&tauri::Webview>) {
    let orbit = view3d_enabled();
    let standard = standard_view_request();
    if !orbit && standard.is_none() {
        return;
    }
    let Some(webview) = webview else {
        eprintln!("[probe] view3d: no child webview; 3D-view pass skipped (nothing faked)");
        return;
    };
    if orbit {
        let pick = view3d_pick_enabled();
        if pick {
            eprintln!(
                "[probe] view3d: enabled (YACR_PROBE_VIEW3D, pick_phase=on via YACR_PROBE_VIEW3D_PICK); \
                 synthetic DOM pointer events, NOT a real mouse; steps: 2D control click + \
                 cad_status(after_click_2d) + cad_status(before) + cad_command SWITCH2D3D + \
                 cad_status(after_switch) + primary orbit drag + cad_status(after_orbit) + \
                 empty 3D click + solid 3D click + cad_status(after_click_3d) + one report line"
            );
        } else {
            eprintln!(
                "[probe] view3d: enabled (YACR_PROBE_VIEW3D, pick_phase=off); synthetic DOM pointer \
                 events, NOT a real mouse; steps: cad_status(before) + cad_command SWITCH2D3D + \
                 cad_status(after_switch) + primary orbit drag + cad_status(after_orbit) + one report \
                 line; NO click is dispatched, so the final frame carries no selection tint"
            );
        }
        let webview = webview.clone();
        if let Err(error) = std::thread::Builder::new()
            .name("probe-view3d".into())
            .spawn(move || run_view3d(webview, pick))
        {
            eprintln!("[probe] view3d: failed to spawn: {error}");
        }
    }
    if let Some(view) = standard {
        eprintln!(
            "[probe] view3d-standard: enabled (YACR_PROBE_VIEW3D_STANDARD={view}); one typed \
             `cad_standard_view` IPC and NO synthetic pointer input; steps: \
             cad_status(before) + cad_standard_view + cad_status(after) + one report line"
        );
        let webview = webview.clone();
        if let Err(error) = std::thread::Builder::new()
            .name("probe-view3d-standard".into())
            .spawn(move || run_standard_view(webview, view))
        {
            eprintln!("[probe] view3d-standard: failed to spawn: {error}");
        }
    }
}
/// Run the 3D view evidence sequence relative to driver start.
///
/// **Orbit only** (`YACR_PROBE_VIEW3D=1`, pick phase off — the default):
///
/// * t=3.1 s: read `cad_status` as `before` (a loaded drawing in the default 2D
///   view reports a `camera` block);
/// * t=3.3 s: dispatch `cad_command { command: "SWITCH2D3D" }`. The read above is
///   issued first so the host serves it before the switch is queued;
/// * t=4.0 s: read `cad_status` as `after_switch` (`camera` must be `absent`,
///   `error` must stay `null`);
/// * t=4.5 s: dispatch the synthetic primary drag script ([`VIEW3D_ORBIT_JS`]);
///   in the 3D view mode the host's primary-drag branch orbits instead of
///   starting a box selection;
/// * t=7.0 s: read `cad_status` as `after_orbit`;
/// * t=7.4 s (retried once at t=8.2 s): print **one** report line with
///   `pick_phase:"off"`. **No click is ever dispatched on this path**, so the
///   frame at capture time has no selection tint.
///
/// **With the picking phase** (`YACR_PROBE_VIEW3D_PICK=1`), the same orbit
/// timeline plus:
///
/// * t=2.4 s: **2D control click** at 50% width / 45% height of the
///   `.native-input` rect (the fraction the 3D phase reuses);
/// * t=2.8 s: read `cad_status` as `after_click_2d` (real selection count/rows);
/// * t=7.2 s: click **empty** 3D space at 95%/95% (the deselect control: a real
///   click must clear the selection the 2D control left behind, otherwise a
///   `selection_count_3d == 1` could be the stale 2D selection);
/// * t=7.6 s: read `cad_status` as `after_click_3d_empty`;
/// * t=7.8 s: click the **solid** at 50%/45% (the same fraction as the 2D
///   control);
/// * t=8.3 s: read `cad_status` as `after_click_3d`;
/// * t=8.7 s (retried once at t=9.5 s): print **one** report line with
///   `pick_phase:"on"`.
///
/// Every step is a dispatch only; the outcome is the **real** `cad_status`
/// snapshot read from the host, never a value synthesized here.
pub(crate) fn run_view3d(webview: tauri::Webview, pick: bool) {
    let start = Instant::now();

    if pick {
        // 2D control: the same canvas fraction the 3D phase clicks later, so a
        // selection failure can be attributed to the 3D view rather than to
        // picking in general.
        let click_2d = view3d_click_js("click_2d", 0.50, 0.45);
        schedule_view3d(
            &start,
            2_400,
            "2D control click at 50%/45% of .native-input (synthetic, NOT a real mouse)",
            || webview.eval(click_2d),
        );
        schedule_view3d(&start, 2_800, "after_click_2d cad_status", || {
            webview.eval(view3d_status_js("after_click_2d"))
        });
    }

    schedule_view3d(&start, 3_100, "before cad_status", || {
        webview.eval(view3d_status_js("before"))
    });
    // Payload-free selector through the same `cad_command` funnel the other
    // evidence drivers use; the ack lands in the shared draw-evidence store.
    schedule_view3d(&start, 3_300, "cad_command SWITCH2D3D", || {
        webview.eval(super::super::draw::draw_command_js(
            "SWITCH2D3D",
            "switch_2d3d",
        ))
    });
    schedule_view3d(&start, 4_000, "after_switch cad_status", || {
        webview.eval(view3d_status_js("after_switch"))
    });
    schedule_view3d(
        &start,
        4_500,
        "synthetic primary orbit drag on .native-input (NOT a real mouse)",
        || webview.eval(VIEW3D_ORBIT_JS),
    );
    schedule_view3d(&start, 7_000, "after_orbit cad_status", || {
        webview.eval(view3d_status_js("after_orbit"))
    });

    if pick {
        // Deselect control: a real click on empty 3D space must clear the
        // selection the 2D control left behind. Without it, a
        // `selection_count_3d == 1` could be the stale 2D selection rather than
        // evidence that the 3D click hit.
        let click_3d_empty = view3d_click_js("click_3d_empty", 0.95, 0.95);
        schedule_view3d(
            &start,
            7_200,
            "3D empty-space click at 95%/95% (deselect control)",
            || webview.eval(click_3d_empty),
        );
        schedule_view3d(&start, 7_600, "after_click_3d_empty cad_status", || {
            webview.eval(view3d_status_js("after_click_3d_empty"))
        });

        // The measurement: the same fraction the 2D control hit, clicked once in 3D.
        let click_3d = view3d_click_js("click_3d", 0.50, 0.45);
        schedule_view3d(
            &start,
            7_800,
            "3D click on the solid at 50%/45% (synthetic, NOT a real mouse)",
            || webview.eval(click_3d),
        );
        schedule_view3d(&start, 8_300, "after_click_3d cad_status", || {
            webview.eval(view3d_status_js("after_click_3d"))
        });
    }

    // The status reads are asynchronous (`invoke(...).then(...)`); the report is
    // assembled from what those promises really stored. One retry covers a slow
    // read without ever printing two lines. The orbit-only run reports as soon as
    // `after_orbit` has landed; only the picking phase waits for `after_click_3d`.
    let report_js = view3d_report_js(pick);
    let report_at = if pick { 8_700 } else { 7_400 };
    let reported = Arc::new(AtomicBool::new(false));
    for millis in [report_at, report_at + 800] {
        let webview = webview.clone();
        let reported = reported.clone();
        let report_js = report_js.clone();
        schedule_view3d(&start, millis, "view3d report", move || {
            webview.eval_with_callback(&report_js, move |payload| {
                if reported.load(Ordering::SeqCst) {
                    return;
                }
                let text = decode_view3d_report(&payload);
                if text.is_empty() || text == "not-ready" {
                    let awaited = if pick {
                        "after_click_3d"
                    } else {
                        "after_orbit"
                    };
                    eprintln!(
                        "[probe] view3d-report deferred ({text}); the {awaited} cad_status read has not landed yet"
                    );
                    return;
                }
                reported.store(true, Ordering::SeqCst);
                eprintln!("[probe] view3d-report {text}");
            })
        });
    }
    // Let the last eval callback land before deciding the report never arrived.
    std::thread::sleep(Duration::from_millis(600));
    if !reported.load(Ordering::SeqCst) {
        let awaited = if pick {
            "after_click_3d"
        } else {
            "after_orbit"
        };
        eprintln!(
            "[probe] view3d-report FAILED (no {awaited} cad_status read landed before the bound; nothing faked)"
        );
    }
}
/// Run the **typed-IPC** standard-view phase relative to driver start:
///
/// * t=2.4 s: read `cad_status` as `standard_before` (a loaded drawing in the
///   default 2D view reports a `camera` block);
/// * t=3.0 s: invoke the real `cad_standard_view` IPC once with `{view:<name>}`.
///   The ack (or the real refusal) is stored on `window.__yacr_view3d`;
/// * t=3.9 s: read `cad_status` as `standard_after` (`camera` must be absent for a
///   non-plan view, and `error` must stay `null`);
/// * t=4.6 s (retried once at t=5.4 s): print **one** report line through the
///   `eval_with_callback` idiom the other drivers use.
///
/// There is deliberately **no** click, drag or command-line input in this phase:
/// a 3D isometric frame after it can only come from the typed IPC.
pub(crate) fn run_standard_view(webview: tauri::Webview, view: String) {
    let start = Instant::now();
    schedule_view3d(&start, 2_400, "standard_before cad_status", || {
        webview.eval(view3d_status_js("standard_before"))
    });
    let invoke = standard_view_invoke_js(&view);
    schedule_view3d(
        &start,
        3_000,
        "cad_standard_view { view } (typed IPC, no synthetic input)",
        || webview.eval(invoke),
    );
    schedule_view3d(&start, 3_900, "standard_after cad_status", || {
        webview.eval(view3d_status_js("standard_after"))
    });

    let reported = Arc::new(AtomicBool::new(false));
    for millis in [4_600u64, 5_400] {
        let webview = webview.clone();
        let reported = reported.clone();
        schedule_view3d(&start, millis, "view3d standard report", move || {
            webview.eval_with_callback(STANDARD_VIEW_REPORT_JS, move |payload| {
                if reported.load(Ordering::SeqCst) {
                    return;
                }
                let text = decode_view3d_report(&payload);
                if text.is_empty() || text == "not-ready" {
                    eprintln!(
                        "[probe] view3d-standard-report deferred ({text}); the standard_after cad_status read has not landed yet"
                    );
                    return;
                }
                reported.store(true, Ordering::SeqCst);
                eprintln!("[probe] view3d-standard-report {text}");
            })
        });
    }
    // Let the last eval callback land before deciding the report never arrived.
    std::thread::sleep(Duration::from_millis(600));
    if !reported.load(Ordering::SeqCst) {
        eprintln!(
            "[probe] view3d-standard-report FAILED (no standard_after cad_status read landed before the bound; nothing faked)"
        );
    }
}
/// Build the script that invokes the real `cad_standard_view` IPC and stores the
/// ack (or the real refusal) on `window.__yacr_view3d`.
pub(crate) fn standard_view_invoke_js(view: &str) -> String {
    STANDARD_VIEW_INVOKE_TEMPLATE.replace("__VIEW__", view)
}
/// Invoke `cad_standard_view` with `{ view: "__VIEW__" }` (synthetic JS, real IPC).
pub(crate) const STANDARD_VIEW_INVOKE_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_view3d = window.__yacr_view3d || {};
  var view = '__VIEW__';
  d.standard_requested = view;
  d.standard_ack = null;
  d.standard_failed = null;
  try {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      d.standard_failed = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_standard_view', { view: view }).then(function (ack) {
      d.standard_ack = ack;
    }).catch(function (err) {
      d.standard_failed = String(err);
    });
    return 'cad_standard_view dispatched';
  } catch (err) {
    d.standard_failed = 'fatal:' + err;
    return 'error:' + err;
  }
})()
"#;
/// Assemble the single typed-IPC report line from the **real** stored reads.
///
/// `ack` is the raw `CadCommandAck` (`{accepted:true}` means *queued*, never
/// completion), `error_*` are the real technical `cad_status.error` strings, and
/// `camera_before`/`camera_after` are the real presence of the 2D camera block.
/// A missing read is `unread:<reason>` (never `absent`, which would be a claim).
pub(crate) const STANDARD_VIEW_REPORT_JS: &str = r#"
(function () {
  try {
    var d = window.__yacr_view3d;
    if (!d || !d.standard_after) { return 'not-ready'; }
    function cam(name) {
      var v = d[name];
      if (!v) { return 'unread:' + (d[name + '_failed'] || 'no-read'); }
      return v.camera ? 'present' : 'absent';
    }
    function err(name) {
      var v = d[name];
      if (!v) { return 'unread:' + (d[name + '_failed'] || 'no-read'); }
      return v.error;
    }
    var after = d.standard_after || {};
    var result = {
      requested: d.standard_requested || null,
      ack: d.standard_ack || null,
      ack_failed: d.standard_failed || null,
      camera_before: cam('standard_before'),
      camera_after: cam('standard_after'),
      error_before: err('standard_before'),
      error_after: err('standard_after'),
      center_after: after.center || null,
      scale_after: (typeof after.scale === 'number') ? after.scale : null,
      document: after.document || null,
      entity_count: (typeof after.entity_count === 'number') ? after.entity_count : null,
      tool: after.tool || null,
      synthetic_input: 'none (this phase sends no pointer input; the frame comes from the typed IPC)'
    };
    return JSON.stringify(result);
  } catch (e) { return 'error:' + e; }
})()
"#;
/// Decode the JSON-quoted eval-callback payload into the raw report string (the
/// `eval_with_callback` idiom, identical to the pan/box reports).
pub(crate) fn decode_view3d_report(payload: &str) -> String {
    let trimmed = payload.trim();
    if trimmed.starts_with('"') {
        if let Ok(decoded) = serde_json::from_str::<String>(trimmed) {
            return decoded;
        }
    }
    trimmed.to_string()
}
