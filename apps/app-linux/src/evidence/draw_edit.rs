//! `YACR_PROBE_DRAW_EVIDENCE` P4 edit-command phases (ARRAYRECT / ARRAYPOLAR /
//! ALIGN / STRETCH / EXPLODE) and the combined single-line draw report.
//!
//! Split out of [`super::draw`] at the 1000-line code-file gate. This is the same
//! evidence-only, default-OFF, env-gated driver: it dispatches the **real**
//! selectors through the normal `cad_command`/`cad_set_tool_parameter` funnel and
//! synthetic DOM pointer events on `.native-input`, then reads the **real**
//! `cad_status` before/after each commit. Every reported number is a real
//! `cad_status` read; nothing here is synthesized.
//!
//! What each phase proves:
//! * **ARRAYRECT**: click-select one entity, set `arrayRows`/`arrayColumns` through
//!   the real IPC, start `ARRAYRECT`, `CONFIRM`, read `entityCount` **+5**
//!   (`rows × columns − 1`; the source is retained).
//! * **ARRAYPOLAR**: click-select one entity, set `arrayItems`, start
//!   `ARRAYPOLAR`, click the centre, `CONFIRM`, read `entityCount` **+3**
//!   (`items − 1`).
//! * **ALIGN**: draw a LINE, click-select it, start `ALIGN`, capture the four
//!   points (source pair, destination pair) with `alignScale` left at its default
//!   `false`, `CONFIRM`. This is an **in-place** transform, so `entityCount` must
//!   be **unchanged**; the honest observables are "accepted, no error, count
//!   unchanged" plus the screenshot — the report says that plainly and never
//!   implies a geometry delta.
//! * **STRETCH**: draw a LINE, start `STRETCH`, capture a crossing window that
//!   encloses **one** endpoint, then the base and displacement points, `CONFIRM`.
//!   Also in-place: `entityCount` unchanged.
//! * **EXPLODE**: draw a closed polyline (`RECTANG`), click-select it, then
//!   dispatch the payload-free `EXPLODE` selector: the polyline is deleted and
//!   four LINEs are inserted ⇒ `entityCount` **+3**.
//!
//! Synthetic input, **not a real mouse**: the events are dispatched on
//! `.native-input` and never touch the kernel/evdev/XInput path. `cad_status`
//! exposes no per-entity geometry, so the array/align/stretch geometry is not
//! observable through the status channel; only `entityCount` (plus the surfaced
//! technical `error`) is reported as the honest change observable.
//!
//! The phases are sub-second-stepped ([`super::draw::schedule_draw_ms`]) so the
//! whole pass finishes inside the bounded evidence timeout; the report lands last.

#![allow(unused_imports, unused_macros)]
use std::time::Instant;

use super::draw::{
    draw_click_world_js, draw_command_js, draw_confirm_js, draw_set_parameter_number_js,
    draw_status_js, schedule_draw_ms,
};

mod draw_report_js;
mod schedule_draw_edit_phases;
mod schedule_draw_report;
pub(crate) use draw_report_js::DRAW_REPORT_JS;
pub(crate) use schedule_draw_edit_phases::schedule_draw_edit_phases;
pub(crate) use schedule_draw_report::{decode_draw_report, schedule_draw_report};
