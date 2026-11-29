#![allow(unused_imports, unused_macros)]
use super::*;

/// Default timeline start (seconds after driver start). Small, because this
/// driver only needs an already opened drawing; configurable because other
/// drivers may share the evidence session.
pub(crate) const DEFAULT_START_SECONDS: u64 = 3;
/// Default hold (seconds) between the Options dialog opening and its close. The
/// hold is for the **external** grab; it is not an internal sleep to optimise
/// away.
pub(crate) const DEFAULT_HOLD_SECONDS: u64 = 30;
/// Floor for `YACR_PROBE_UI_DIALOGS_HOLD`: the popup handle is read at `at+27`
/// and retried at `at+30` after the open at `at+24`, so a shorter hold could
/// close the dialog before the handle was ever read.
pub(crate) const MIN_HOLD_SECONDS: u64 = 10;
/// How long one `eval_wait` waits for the webview to deliver its callback.
pub(crate) const EVAL_TIMEOUT: Duration = Duration::from_millis(2_000);
/// Chrome-mount wait: 8 attempts × 200 ms = 1.6 s, which is shorter than the
/// 2 s gap to the palette read, so a slow start cannot reorder the timeline.
pub(crate) const MOUNT_ATTEMPTS: u32 = 8;
pub(crate) const MOUNT_INTERVAL: Duration = Duration::from_millis(200);
/// Step labels. Every emitted line is `[probe] ui-dialogs: t=<n>s <label> …`, so
/// these constants are the grep anchors and are asserted in the tests.
pub(crate) const L_PROPERTIES_KEY: &str = "properties ctrl+1 keydown";
pub(crate) const L_PROPERTIES_READ: &str = "properties";
pub(crate) const L_MAIN_HANDLE: &str = "main window handle";
pub(crate) const L_SELECT_CLICK: &str = "select click";
pub(crate) const L_SELECT_READ: &str = "selection";
pub(crate) const L_COMMAND_DIST: &str = "command echo DIST";
pub(crate) const L_COMMAND_OPTIONS: &str = "command echo OPTIONS";
pub(crate) const L_PICK_A: &str = "pick 1";
pub(crate) const L_PICK_B: &str = "pick 2";
pub(crate) const L_COMMAND_LOG: &str = "commandlog";
pub(crate) const L_POPUP_HANDLE: &str = "options popup handle";
pub(crate) const L_POPUP_RETRY: &str = "options popup handle retry";
pub(crate) const L_CLOSE: &str = "options close";
pub(crate) const L_CLOSE_READ: &str = "options popup after close";
pub(crate) const L_SUMMARY: &str = "summary";
/// Whether the UI-dialogs driver is enabled (`YACR_PROBE_UI_DIALOGS`).
///
/// Evidence-only, default OFF, independent of every other probe driver.
pub fn ui_dialogs_enabled() -> bool {
    enabled_value(std::env::var("YACR_PROBE_UI_DIALOGS").ok().as_deref())
}
/// The env-value predicate, split out so it is testable without touching the
/// process environment.
pub(crate) fn enabled_value(raw: Option<&str>) -> bool {
    matches!(raw, Some("1") | Some("true") | Some("yes"))
}
/// The scheduled seconds of one run. Pure so the whole timeline is testable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Timeline {
    start: u64,
    hold: u64,
}
impl Timeline {
    pub(crate) const fn new(start: u64, hold: u64) -> Self {
        Self { start, hold }
    }

    pub(super) fn properties_key(&self) -> u64 {
        self.start
    }

    pub(super) fn properties_read(&self) -> u64 {
        self.start + 2
    }

    pub(super) fn select_click(&self) -> u64 {
        self.start + 5
    }

    pub(super) fn select_read(&self) -> u64 {
        self.start + 7
    }

    pub(super) fn command_dist(&self) -> u64 {
        self.start + 12
    }

    pub(super) fn pick_a(&self) -> u64 {
        self.start + 15
    }

    pub(super) fn pick_b(&self) -> u64 {
        self.start + 17
    }

    pub(super) fn command_log_read(&self) -> u64 {
        self.start + 20
    }

    pub(super) fn options(&self) -> u64 {
        self.start + 24
    }

    pub(super) fn popup_handle(&self) -> u64 {
        self.start + 27
    }

    pub(super) fn popup_handle_retry(&self) -> u64 {
        self.start + 30
    }

    pub(super) fn close(&self) -> u64 {
        self.start + 24 + self.hold
    }

    pub(super) fn close_read(&self) -> u64 {
        self.close() + 2
    }

    pub(super) fn summary(&self) -> u64 {
        self.close() + 4
    }

    pub(super) fn hold(&self) -> u64 {
        self.hold
    }

    /// One whitespace-free line naming every scheduled second, so the runtime
    /// log states the timeline the run actually used (the env vars override it).
    pub(crate) fn describe(&self) -> String {
        format!(
            "properties_key={}s properties_read={}s select_click={}s select_read={}s \
             command_DIST={}s pick1={}s pick2={}s commandlog={}s options={}s popup_handle={}s \
             popup_handle_retry={}s options_close={}s options_popup_after_close={}s \
             summary={}s hold={}s",
            self.properties_key(),
            self.properties_read(),
            self.select_click(),
            self.select_read(),
            self.command_dist(),
            self.pick_a(),
            self.pick_b(),
            self.command_log_read(),
            self.options(),
            self.popup_handle(),
            self.popup_handle_retry(),
            self.close(),
            self.close_read(),
            self.summary(),
            self.hold,
        )
    }
}
/// Parse `YACR_PROBE_UI_DIALOGS_AT`. An unset/blank value uses the default; an
/// unparseable value is reported (never silently accepted) and falls back to the
/// default. `0` is legal: the first step then fires immediately.
pub(crate) fn parse_start_seconds(raw: Option<&str>) -> (u64, Option<String>) {
    match raw.map(str::trim) {
        None | Some("") => (DEFAULT_START_SECONDS, None),
        Some(text) => match text.parse::<u64>() {
            Ok(seconds) => (seconds, None),
            Err(_) => (
                DEFAULT_START_SECONDS,
                Some(format!(
                    "YACR_PROBE_UI_DIALOGS_AT={text:?} is not an integer number of seconds; \
                     using {DEFAULT_START_SECONDS}"
                )),
            ),
        },
    }
}
/// Parse `YACR_PROBE_UI_DIALOGS_HOLD`, floored at [`MIN_HOLD_SECONDS`] so the
/// popup handle and the external grab always have a window.
pub(crate) fn parse_hold_seconds(raw: Option<&str>) -> (u64, Option<String>) {
    match raw.map(str::trim) {
        None | Some("") => (DEFAULT_HOLD_SECONDS, None),
        Some(text) => match text.parse::<u64>() {
            Ok(seconds) if seconds < MIN_HOLD_SECONDS => (
                MIN_HOLD_SECONDS,
                Some(format!(
                    "hold {seconds}s is below the {MIN_HOLD_SECONDS}s floor (the popup handle \
                     read and the external grab need the dialog open); using {MIN_HOLD_SECONDS}s"
                )),
            ),
            Ok(seconds) => (seconds, None),
            Err(_) => (
                DEFAULT_HOLD_SECONDS,
                Some(format!(
                    "YACR_PROBE_UI_DIALOGS_HOLD={text:?} is not an integer number of seconds; \
                     using {DEFAULT_HOLD_SECONDS}"
                )),
            ),
        },
    }
}
/// Schedule the UI-dialogs driver if enabled. Never panics on spawn failure (a
/// failed spawn is logged; the run continues unchanged).
///
/// The thread only dispatches `Webview::eval` scripts and reads the real
/// `cad_status`/popup state on the main thread. It changes no command, session
/// or render logic.
pub fn maybe_spawn_ui_dialogs(app: &tauri::AppHandle, webview: Option<&tauri::Webview>) {
    if !ui_dialogs_enabled() {
        return;
    }
    let (start_at, start_notice) =
        parse_start_seconds(std::env::var("YACR_PROBE_UI_DIALOGS_AT").ok().as_deref());
    let (hold, hold_notice) =
        parse_hold_seconds(std::env::var("YACR_PROBE_UI_DIALOGS_HOLD").ok().as_deref());
    for notice in start_notice.into_iter().chain(hold_notice) {
        eprintln!("[probe] ui-dialogs: {notice}");
    }
    let Some(webview) = webview else {
        eprintln!(
            "[probe] ui-dialogs: no child webview; the Options/Properties/command-echo pass is \
             skipped (nothing faked)"
        );
        return;
    };
    let timeline = Timeline::new(start_at, hold);
    eprintln!(
        "[probe] ui-dialogs: enabled (YACR_PROBE_UI_DIALOGS); synthetic DOM/keyboard events \
         through the real webview, NOT a real mouse or keyboard; every step line is \
         `[probe] ui-dialogs: t=<n>s …`"
    );
    eprintln!("[probe] ui-dialogs: timeline {}", timeline.describe());
    let app = app.clone();
    let webview = webview.clone();
    if let Err(error) = std::thread::Builder::new()
        .name("probe-ui-dialogs".into())
        .spawn(move || run(app, webview, timeline))
    {
        eprintln!("[probe] ui-dialogs: failed to spawn: {error}");
    }
}
/// One line with the driver's distinctive prefix and the scheduled second.
pub(crate) fn step_line(second: u64, detail: &str) -> String {
    format!("[probe] ui-dialogs: t={second}s {detail}")
}
pub(crate) fn log(second: u64, detail: &str) {
    eprintln!("{}", step_line(second, detail));
}
/// Sleep until `second` after `start`, then run `action`. A failure is logged
/// here as `t=<n>s FAILED: …`; a successful step logs its own line.
pub(crate) fn schedule_step(
    start: &Instant,
    second: u64,
    action: impl FnOnce() -> Result<(), String>,
) {
    let target = Duration::from_secs(second);
    let elapsed = start.elapsed();
    if target > elapsed {
        std::thread::sleep(target - elapsed);
    }
    if let Err(error) = action() {
        log(second, &format!("FAILED: {error}"));
    }
}
/// Evaluate `js` in the real webview and wait for its returned string.
///
/// `eval_with_callback` serializes the script's return value into a JSON string;
/// the wait is bounded by [`EVAL_TIMEOUT`] so a page that never answers cannot
/// hang the evidence run. Blocking here (rather than logging from the callback)
/// keeps the steps in timeline order, which is what the external grabs rely on.
pub(crate) fn eval_wait(webview: &tauri::Webview, js: &str) -> Result<String, String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    webview
        .eval_with_callback(js, move |payload| {
            let _ = sender.send(payload);
        })
        .map_err(|error| format!("eval failed: {error}"))?;
    let payload = receiver
        .recv_timeout(EVAL_TIMEOUT)
        .map_err(|error| format!("the webview did not answer within {EVAL_TIMEOUT:?}: {error}"))?;
    Ok(super::super::ui_dialogs_report::decode_payload(&payload))
}
/// Wait (bounded) until the React chrome has rendered its command field, so the
/// `Ctrl+1` keydown cannot be dispatched into a page with no listener yet.
pub(crate) fn wait_for_chrome(webview: &tauri::Webview) -> Result<(), String> {
    for attempt in 1..=MOUNT_ATTEMPTS {
        match eval_wait(webview, ui_dialogs_js::MOUNTED_JS) {
            Ok(state) if state == "mounted" => return Ok(()),
            Ok(state) => {
                if attempt == MOUNT_ATTEMPTS {
                    return Err(format!(
                        "the React chrome is not mounted after {MOUNT_ATTEMPTS} attempts \
                         (last={state})"
                    ));
                }
                std::thread::sleep(MOUNT_INTERVAL);
            }
            Err(error) => {
                if attempt == MOUNT_ATTEMPTS {
                    return Err(format!("the webview never answered: {error}"));
                }
                std::thread::sleep(MOUNT_INTERVAL);
            }
        }
    }
    Err("the React chrome never mounted".to_string())
}
