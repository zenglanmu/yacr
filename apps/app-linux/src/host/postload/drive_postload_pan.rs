#![allow(unused_imports, unused_macros)]
use super::*;

/// Bounded post-load pan evidence driver (env-gated, default OFF). Runs on the
/// main-thread tick: waits for the **requested** drawing (never the demo
/// placeholder) to be imported/presented with an actual render at the current
/// view/device, starts one synthetic DOM pan gesture, waits for its **structured
/// completion report** (RUNID-tracked; a view change alone is not completion),
/// then waits (bounded) for the final rendered+presented frame and exits
/// naturally. Any timeout, missing moves/up, or a concurrent resize is an
/// explicit bounded failure, never a fake pass.
pub(crate) fn drive_postload_pan(
    shared: &Arc<Mutex<Shared>>,
    telemetry: &Arc<Mutex<RenderTelemetry>>,
) {
    let now = Instant::now();
    let Some((
        phase,
        overall_deadline,
        final_deadline,
        poll_at,
        start_view_revision,
        end_render_seq,
        admitted_moves,
        admitted_ups,
        concurrent_resize,
        report,
    )) = ({
        let telemetry = lock_telemetry(telemetry);
        telemetry.postload_pan.as_ref().map(|pan| {
            (
                pan.phase,
                pan.overall_deadline,
                pan.final_deadline,
                pan.poll_at,
                pan.start_view_revision,
                pan.end_render_seq,
                pan.admitted_moves,
                pan.admitted_ups,
                pan.concurrent_resize,
                pan.report,
            )
        })
    })
    else {
        return;
    };

    // The driver cannot gate without a requested drawing: fail boundedly instead
    // of running on whatever the app happens to show.
    let requested = lock(shared).launch.drawing.clone();
    if requested.is_none() && phase == PostloadPanPhase::WaitingReady {
        eprintln!(
            "[probe] postload-pan FAILED (no requested drawing from --open/YACR_TEST_DWG); explicit failure, no fake pass"
        );
        if let Some(pan) = lock_telemetry(telemetry).postload_pan.as_mut() {
            pan.phase = PostloadPanPhase::Failed;
        }
        exit_postload_pan(telemetry, 3);
        return;
    }
    let requested_file_name = requested
        .as_ref()
        .and_then(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();

    // The session status (already computed this tick) shows the imported document.
    let status = lock(shared).shell.cad_status.clone();
    let import_ready = status.as_ref().is_some_and(|status| {
        postload_pan_import_ready(
            status.loading,
            status.error.as_deref(),
            status.document_label.as_deref(),
            status.import_count,
            &requested_file_name,
        )
    });

    // Readiness facts are main-thread engine state.
    let (presented, view_revision, device_epoch) = CAD.with(|cell| {
        let borrowed = cell.borrow();
        let Some(session) = borrowed.as_ref() else {
            return (false, 0, 0);
        };
        let handle = session.render_session();
        (
            handle.current_drawing_presented(),
            handle.view_revision(),
            handle.device_epoch(),
        )
    });
    let actual = lock_telemetry(telemetry).last_actual_render;

    // Structured report poll (RUNID-tracked marker via the eval response).
    if phase == PostloadPanPhase::Gesture && poll_at.is_some_and(|at| now >= at) {
        if let Some(pan) = lock_telemetry(telemetry).postload_pan.as_mut() {
            pan.poll_at = Some(now + POSTLOAD_PAN_POLL);
        }
        run_postload_pan_report(telemetry);
    }

    let ready = import_ready
        && presented
        && actual.is_some_and(|actual| {
            actual.view_revision == view_revision && actual.device_epoch == device_epoch
        });
    let gesture_complete =
        postload_pan_gesture_complete(report.as_ref(), admitted_moves, admitted_ups);
    let final_ok = postload_pan_final_ok(
        presented,
        actual.as_ref(),
        start_view_revision,
        end_render_seq,
    );
    let action = postload_pan_step(
        phase,
        ready,
        gesture_complete,
        final_ok,
        concurrent_resize,
        now >= overall_deadline,
        final_deadline.is_some_and(|deadline| now >= deadline),
    );
    match action {
        PostloadPanAction::None | PostloadPanAction::PollReport => {}
        PostloadPanAction::StartGesture => {
            eprintln!(
                "[probe] postload-pan start view_rev={view_revision} device_epoch={device_epoch} presented={presented} actual_render_seq={:?} document={:?} import_count={:?} (synthetic DOM gesture; NOT a real mouse)",
                actual.map(|actual| actual.render_seq),
                status.as_ref().and_then(|status| status.document_label.clone()),
                status.as_ref().map(|status| status.import_count),
            );
            run_postload_pan_gesture(telemetry);
            let mut state = lock_telemetry(telemetry);
            if let Some(pan) = state.postload_pan.as_mut() {
                pan.phase = PostloadPanPhase::Gesture;
                pan.start_view_revision = view_revision;
                pan.poll_at = Some(now + POSTLOAD_PAN_POLL);
                // Per-gesture accounting (identical to the historical single-gesture
                // run, where these start at 0 anyway).
                pan.admitted_moves = 0;
                pan.admitted_ups = 0;
            }
        }
        PostloadPanAction::BeginFinal => {
            // The gesture is proven complete. Require the pan to have actually
            // changed the camera (a concurrent resize would have been caught by
            // `concurrent_resize`).
            if !postload_pan_camera_changed(actual.as_ref(), start_view_revision) {
                eprintln!(
                    "[probe] postload-pan FAILED (gesture completed but the camera did not change; start_view_rev={start_view_revision}) — explicit failure, no fake pass"
                );
                if let Some(pan) = lock_telemetry(telemetry).postload_pan.as_mut() {
                    pan.phase = PostloadPanPhase::Failed;
                }
                exit_postload_pan(telemetry, 3);
                return;
            }
            let report_text = report
                .map(|report| {
                    format!(
                        "run={} moves={} downs={} ups={} elapsed_ms={} failed={}",
                        report.run_id,
                        report.moves,
                        report.downs,
                        report.ups,
                        report.elapsed_ms,
                        report.failed
                    )
                })
                .unwrap_or_else(|| "-".to_string());
            eprintln!(
                "[probe] postload-pan gesture-complete {report_text} admitted_moves={admitted_moves} admitted_ups={admitted_ups} view_rev={view_revision}"
            );
            let mut state = lock_telemetry(telemetry);
            if let Some(pan) = state.postload_pan.as_mut() {
                pan.phase = PostloadPanPhase::AwaitingFinal;
                pan.end_render_seq = actual.map(|actual| actual.render_seq).unwrap_or(0);
                pan.final_deadline = Some(now + POSTLOAD_PAN_FINAL_GRACE);
            }
        }
        PostloadPanAction::Finish => {
            // Repeated-drag evidence: re-arm instead of exiting while gestures
            // remain. `gestures_target == 1` (the default) never takes this branch,
            // so the historical semantics are unchanged.
            let (done, target) = {
                let state = lock_telemetry(telemetry);
                state
                    .postload_pan
                    .as_ref()
                    .map_or((1, 1), |pan| (pan.gestures_done + 1, pan.gestures_target))
            };
            if done < target {
                eprintln!(
                    "[probe] postload-pan settle {done}/{target} view_rev={view_revision} device_epoch={device_epoch} actual_render_seq={:?} settled; re-arming for the next gesture",
                    actual.map(|actual| actual.render_seq)
                );
                if let Some(pan) = lock_telemetry(telemetry).postload_pan.as_mut() {
                    pan.gestures_done = done;
                    pan.phase = PostloadPanPhase::WaitingReady;
                    pan.poll_at = None;
                    pan.final_deadline = None;
                    pan.report = None;
                    pan.end_render_seq = 0;
                    pan.start_view_revision = 0;
                    pan.admitted_moves = 0;
                    pan.admitted_ups = 0;
                }
                return;
            }
            let elapsed_ms = lock_telemetry(telemetry)
                .postload_pan
                .as_ref()
                .map(|pan| pan.started.elapsed().as_millis())
                .unwrap_or(0);
            eprintln!(
                "[probe] postload-pan end view_rev={view_revision} device_epoch={device_epoch} actual_render_seq={:?} start_view_rev={start_view_revision} elapsed_ms={elapsed_ms} natural_exit=0",
                actual.map(|actual| actual.render_seq)
            );
            if let Some(pan) = lock_telemetry(telemetry).postload_pan.as_mut() {
                pan.phase = PostloadPanPhase::Finished;
            }
            exit_postload_pan(telemetry, 0);
        }
        PostloadPanAction::Fail => {
            let reason = if concurrent_resize {
                "concurrent resize during the pan invalidated the report"
            } else if phase == PostloadPanPhase::Gesture {
                "gesture did not complete (no moves/up or not enough progress) before the bound"
            } else if phase == PostloadPanPhase::WaitingReady {
                "requested drawing was not imported+presented+rendered before the bound"
            } else {
                "final rendered+presented frame did not land before the bound"
            };
            eprintln!(
                "[probe] postload-pan FAILED (bounded) phase={phase:?} reason={reason} presented={presented} view_rev={view_revision} device_epoch={device_epoch} concurrent_resize={concurrent_resize} admitted_moves={admitted_moves} admitted_ups={admitted_ups} — explicit failure, no fake pass"
            );
            if let Some(pan) = lock_telemetry(telemetry).postload_pan.as_mut() {
                pan.phase = PostloadPanPhase::Failed;
            }
            exit_postload_pan(telemetry, 3);
        }
    }
}
/// Exit the process for the post-load driver.
///
/// The requested status is **recorded** in [`RenderTelemetry`] so the entry point can
/// propagate it to the OS exit status after the event loop returns
/// (`AppHandle::exit` alone was observed to leave the OS status 0); the handle's
/// `exit` is still called to stop the loop promptly. `0` only on a proven pass.
pub(crate) fn exit_postload_pan(telemetry: &Arc<Mutex<RenderTelemetry>>, code: i32) {
    let app = {
        let mut state = lock_telemetry(telemetry);
        state.postload_pan_exit = Some(code);
        state.app_handle.clone()
    };
    if let Some(app) = app {
        app.exit(code);
    }
}
/// The process exit status the entry point must use after the event loop
/// returns, if the bounded post-load driver requested one.
pub fn requested_exit_code(telemetry: &Arc<Mutex<RenderTelemetry>>) -> Option<i32> {
    lock_telemetry(telemetry).postload_pan_exit
}
/// The OS exit status implied by a recorded requested code (pure): an absent
/// request is a normal `0`, so a manual/default run and a passing driver both
/// exit 0 and only an explicit failure propagates non-zero.
pub(crate) fn resolve_process_exit(requested: Option<i32>) -> i32 {
    requested.unwrap_or(0)
}
/// Dispatch the synthetic DOM pan gesture through the real webview (`eval`).
pub(crate) fn run_postload_pan_gesture(telemetry: &Arc<Mutex<RenderTelemetry>>) {
    let telemetry = telemetry.clone();
    WEBVIEW.with(|cell| {
        if let Some(webview) = cell.borrow().as_ref() {
            let result =
                webview.eval_with_callback(crate::evidence::POSTLOAD_PAN_JS, move |json| {
                    eprintln!("[probe] postload-pan gesture: {json}");
                    if let Some(run_id) = parse_pan_run_id(&json) {
                        if let Some(pan) = lock_telemetry(&telemetry).postload_pan.as_mut() {
                            pan.expected_run_id = Some(run_id);
                        }
                    }
                });
            if let Err(error) = result {
                eprintln!("[probe] postload-pan gesture dispatch failed: {error}");
            }
        } else {
            eprintln!("[probe] postload-pan: no webview handle; gesture skipped");
        }
    });
}
/// Poll the structured gesture report and store the parsed RUNID/counts.
///
/// The callback payload is JSON-encoded by Tauri/GTK; `parse_pan_report` decodes
/// it. A report whose run id does not match the gesture's unique id is rejected.
pub(crate) fn run_postload_pan_report(telemetry: &Arc<Mutex<RenderTelemetry>>) {
    let telemetry = telemetry.clone();
    WEBVIEW.with(|cell| {
        if let Some(webview) = cell.borrow().as_ref() {
            let result =
                webview.eval_with_callback(crate::evidence::POSTLOAD_PAN_REPORT_JS, move |json| {
                    eprintln!("[probe] postload-pan report: {json}");
                    let Some(report) = parse_pan_report(&json) else {
                        return;
                    };
                    let mut state = lock_telemetry(&telemetry);
                    if let Some(pan) = state.postload_pan.as_mut() {
                        if pan_report_matches_run(pan.expected_run_id, &report) {
                            pan.report = Some(report);
                        }
                    }
                });
            if let Err(error) = result {
                eprintln!("[probe] postload-pan report dispatch failed: {error}");
            }
        }
    });
}
