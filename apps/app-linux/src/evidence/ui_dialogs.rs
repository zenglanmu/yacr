//! `YACR_PROBE_UI_DIALOGS`: drives the **React chrome** through the same JS the
//! UI itself runs, so an external window grab can photograph the Options dialog,
//! the populated Properties palette and the command-line echo.
//!
//! ## Why this driver exists
//!
//! OS-level input injection (uinput/XTest) does not reach this Wayland/XWayland
//! session, so a real mouse or keyboard cannot be used to produce evidence. The
//! repo's sanctioned path is a synthetic `Webview::eval` script through the real
//! webview — the same technique as [`super::input`] (`SYNTHETIC_INPUT_JS`) and
//! [`super::tool`] (public `cad_status`/`cad_command` calls plus synthetic DOM
//! pointer events).
//!
//! What is different here: the keyboard and the command line are driven through
//! the **handlers the production chrome installs**, not by calling the IPC
//! directly.
//!
//! * `Ctrl+1` is a real `KeyboardEvent('keydown')` on `window`; the app's global
//!   handler (`apps/desktop-ui/src/App.tsx`, `if (event.ctrlKey && event.key
//!   === '1') { … setPropertiesOpen(…) }`) toggles the docked palette.
//! * `DIST`/`OPTIONS` are typed into `#cad-command` through the
//!   `HTMLInputElement.prototype` value setter plus the `input` event its
//!   `onChange` listens to, then submitted with the `KeyboardEvent('keydown')`
//!   `Enter` that `CommandLine.jsx`'s own `onKeyDown` (`handleCommandKey`) turns
//!   into `shell.submitCommand`. `OPTIONS` is therefore intercepted by the chrome
//!   (`apps/desktop-ui/src/options.ts` `isOptionsCommand`) and never reaches
//!   the router — the same path a user's Enter takes.
//! * The two `DIST` picks and the selection click are synthetic `PointerEvent`s
//!   on `.native-input` using [`super::tool::tool_click_world_js`].
//!
//! ## Files
//!
//! * this module: env parsing, the timeline, the scheduler and the eval/read
//!   plumbing;
//! * [`super::ui_dialogs_js`]: the JS blobs and their source assertions;
//! * [`super::ui_dialogs_steps`]: one function per scheduled second;
//! * [`super::ui_dialogs_report`]: the accumulated reads, the log-line bodies and
//!   the summary.
//!
//! ## Timeline (seconds after driver start; `YACR_PROBE_UI_DIALOGS_AT`, default 3)
//!
//! * `at`: read the main window's native handle (X11 XID / Wayland surface), wait
//!   for the chrome to be mounted, then dispatch the `Ctrl+1` keydown.
//! * `at+2`: read `.properties` / `.native-input` back from the DOM and log
//!   whether the palette is really mounted.
//! * `at+5`: synthetic click on the canvas at a **world** point of the opened
//!   drawing (`fixtures/dwg/synthetic-four-lines.dwg`'s LINE at `x = 1`, hit at
//!   its midpoint `(1.0, 0.5)`), gated on the real `cad_status` (a drawing that
//!   is still loading is reported, not clicked into).
//! * `at+7`: read the real `cad_status.selection` and log `count` plus the
//!   `id`/`type`/`layer`/`color`/`linetype`/`lineweight`/`transparency` row
//!   key/value pairs and the row groups, after the click template's own
//!   read-back (`window.__yacr_tool`).
//! * `at+12`: type `DIST` + Enter through the command field.
//! * `at+15` and `at+17`: the two measurement picks (`(0,0)` and `(3,1)`).
//! * `at+20`: read the real `cad_status.commandLog` and log its newest entries
//!   (sequence, kind, command, measurement algorithm/value/unit/precision, the
//!   picked points).
//! * `at+24`: type `OPTIONS` + Enter through the same command field; the chrome
//!   opens the dialog over the real `cad_open_popup` path.
//! * `at+27` (and one retry at `at+30`): log the popup's in-DOM overlay identity
//!   with [`super::popup::log_popup_overlay_handle`]
//!   (`handle=dom_overlay xid=-`: the overlay has no window of its own) plus the
//!   real `cad_status.popup` block.
//! * `at+24+hold`: close the dialog through the same host path `cad_close_popup`
//!   runs ([`crate::host::close_popup_for_probe`]) and log its ack. `hold` is
//!   `YACR_PROBE_UI_DIALOGS_HOLD` seconds (default **30**, floored at
//!   [`MIN_HOLD_SECONDS`]) so an external whole-window capture has a window
//!   while the overlay is open.
//! * `+2` and `+4`: read `cad_status.popup` back (must be `-`) and print one
//!   summary line.
//!
//! Every line starts with `[probe] ui-dialogs:` so external scripts can grep one
//! prefix. `t=<n>s` is the **scheduled** second of the step, not a measurement.
//!
//! ## Honest limits
//!
//! * The **trigger** of every step is the probe driver's synthetic event, not a
//!   real mouse or keyboard; the summary says
//!   `ui_dialogs_trigger=probe_driver_not_a_real_click` and
//!   `ui_dialogs_synthetic=1`. Everything downstream (palette mount, command
//!   funnel, overlay, popup close) is the production path.
//! * The pick coordinate is chosen for `fixtures/dwg/synthetic-four-lines.dwg`
//!   and the log prints the real `documentLabel` next to it; if a different
//!   drawing is open the click simply lands wherever that world point is, and
//!   the selection read reports what actually got selected (never the guess).
//! * The popup XID line exists only on X11/XWayland. On native Wayland the popup
//!   is a compositor-owned toplevel, so the handle line reports its `wl_surface`
//!   pointer and no X11 grab is claimed.
//! * A screenshot is only the window's own pixels. Nothing here is a
//!   visual-correctness, precision, vendor or cross-platform claim.
//! * The driver leaves the drawing unchanged (a `DIST` measurement creates no
//!   entity) but leaves a **selection** behind (the click-select in step 2), and
//!   the command echo it produced stays in `cad_status.commandLog`.
//!
//! ## Failure behaviour
//!
//! A step that cannot do what it says logs `[probe] ui-dialogs: t=<n>s FAILED:
//! …` at once and records itself in the summary's `ui_dialogs_failed` list. The
//! summary always prints, with only the parts that really happened in
//! `ui_dialogs_verified` — a run that stopped early can never read as a pass.

#![allow(unused_imports, unused_macros)]
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::ui_dialogs_report::Evidence;
use super::{ui_dialogs_js, ui_dialogs_steps as steps};

mod default_start_seconds;
mod run;
#[cfg(test)]
mod tests;
pub(crate) use default_start_seconds::{
    enabled_value, eval_wait, log, parse_hold_seconds, parse_start_seconds, schedule_step,
    step_line, wait_for_chrome, Timeline, DEFAULT_HOLD_SECONDS, DEFAULT_START_SECONDS,
    EVAL_TIMEOUT, L_CLOSE, L_CLOSE_READ, L_COMMAND_DIST, L_COMMAND_LOG, L_COMMAND_OPTIONS,
    L_MAIN_HANDLE, L_PICK_A, L_PICK_B, L_POPUP_HANDLE, L_POPUP_RETRY, L_PROPERTIES_KEY,
    L_PROPERTIES_READ, L_SELECT_CLICK, L_SELECT_READ, L_SUMMARY, MIN_HOLD_SECONDS, MOUNT_ATTEMPTS,
    MOUNT_INTERVAL,
};
pub use default_start_seconds::{maybe_spawn_ui_dialogs, ui_dialogs_enabled};
pub(crate) use run::run;
