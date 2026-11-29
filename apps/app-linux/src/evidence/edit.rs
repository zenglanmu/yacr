//! `YACR_PROBE_EDIT_EVIDENCE`: the TRIM/EXTEND entity-pick evidence driver.
//!
//! Evidence-only, default OFF, and independent of every other probe driver
//! (setting only this one does not trigger the input/tool/hover/lifecycle/box
//! passes). It drives the **real** interactive edit path against a real running
//! host: start `TRIM` through the normal `cad_command` selector, click an empty
//! point (the capture-time entity pick must refuse it without advancing), click
//! the target and the boundary entities through **synthetic DOM pointer events**
//! on `.native-input`, dispatch `CONFIRM`, and read the **real** `cad_status`
//! before and after.
//!
//! After the TRIM phase it proves a **committed document change** with the one
//! change observable the status channel exposes: a primary click selects one
//! real entity (idle selection through the same synthetic DOM convention), then
//! the real `ERASE` selector removes it. A working path must drop `entityCount`
//! by exactly one and leave the selection empty; if it does not, the report says
//! so plainly.
//!
//! Synthetic input, **not a real mouse**: the events are dispatched on
//! `.native-input` and never touch the kernel/evdev/XInput path. Every reported
//! number is a real `cad_status` read. `cad_status` exposes **no** per-entity
//! geometry and no drawing revision, so the only honest change observables are
//! `entityCount`, the capture state (`tool`), the selection count and the
//! surfaced technical `error`. The report says so instead of inventing a
//! geometry channel.
//!
//! Fixture note (verified against `fixtures/dwg/synthetic-four-lines.dwg`
//! through the importer contract): the drawing is **four mutually parallel
//! vertical LINEs** at world x = 0, 1, 2, 3 spanning y = 0..1. There is **no**
//! horizontal boundary and **no** below-y=0 segment. A TRIM boundary is
//! therefore parallel to every candidate target (explicit no-intersection
//! refusal, nothing changes) and EXTEND has no non-parallel boundary to reach.
//! The driver reports exactly that; it does not tune the run to look successful.

#![allow(unused_imports, unused_macros)]
use std::time::{Duration, Instant};

mod edit_click_template;
mod edit_evidence_enabled;
pub(crate) use edit_click_template::{EDIT_CLICK_TEMPLATE, EDIT_REPORT_JS};
pub(crate) use edit_evidence_enabled::{
    decode_edit_report, edit_click_world_js, edit_start_js, edit_status_js, run_edit_evidence,
    schedule_edit, EDIT_CANCEL_JS, EDIT_CONFIRM_JS, EDIT_ERASE_JS, EDIT_START_TEMPLATE,
    EDIT_STATUS_TEMPLATE,
};
pub use edit_evidence_enabled::{edit_evidence_enabled, maybe_spawn_edit_evidence};
