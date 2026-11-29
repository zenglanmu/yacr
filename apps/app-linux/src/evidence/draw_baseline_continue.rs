//! `YACR_PROBE_DRAW_EVIDENCE` P5f baseline/continue dimension phases
//! (`DIMBASELINE` / `DIMCONTINUE`).
//!
//! Split out as a sibling module for the same reason as
//! [`super::draw_mleader`]: every evidence file stays well under the 1000-line
//! code-file gate (`scripts/check-file-size.py`, no whitelist). This is the same
//! evidence-only, default-OFF, env-gated driver: it dispatches the **real**
//! `DIMLINEAR`/`DIMBASELINE`/`DIMCONTINUE` selectors through the normal
//! `cad_command` funnel, feeds every pick as synthetic DOM pointer events on
//! `.native-input`, and reads the **real** `cad_status` before/after each commit.
//! Every reported number is a real `cad_status` read; nothing here is synthesized.
//!
//! ## What the phase drives (ADR 0017 decision C, P5f)
//!
//! 1. Create the **linear base dimension** the chain commands need. `DIMLINEAR`
//!    is the same command the P5c phase ([`super::draw_dimension`]) drives — two
//!    extension-line origins, then the dimension-line location, `CONFIRM`. Its
//!    three click positions are recorded so the base pick lands exactly on the
//!    dimension line the synthesis draws (`q1..q2` at the location's own Y for a
//!    horizontal dimension: the line is emitted unconditionally by
//!    `cad_domain::linear_synthesis`).
//! 2. **DIMBASELINE**: start the real selector, click the base dimension's
//!    dimension line (the leading entity pick), assert the pick advanced the
//!    capture (`points` 0 → 1, tool still `draw.dimbaseline`, no `error`), click
//!    **three measured points**, `CONFIRM`, and read `entityCount` **+3** (one
//!    row per measured point, all in one transaction) with `tool` `null` and no
//!    `error`.
//! 3. **DIMCONTINUE**: the same shape against the **same** base dimension —
//!    start, base pick (assert the capture advanced), **three chained points**
//!    that advance along the base's direction, `CONFIRM`, read `entityCount`
//!    **+3**.
//! 4. Click-select the created ink and log the real `selection.rows` the
//!    single-selection projection returns. Only the read itself is gated: the
//!    selected **identity** (`count`/`rows`) is reported verbatim and is not part
//!    of `bc_pass`, because several created dimensions share that band and which
//!    one `pick_closest` returns is not what this phase claims.
//!
//! ## Why the picks are logical pixels, not world points
//!
//! The P5c/P5d/P5e phases target **world** points because they run before the
//! view moves. This phase runs after the P6b hatch phase, which pans the camera
//! twice (see [`super::draw_hatch`]); the camera at this instant is run data, not
//! something this file can author against. The three base clicks, the base pick
//! and the six measured points are therefore given in **nominal logical pixels**
//! and scaled onto the live `.native-input` rect (the P6b/P7c template), and the
//! summary prints the real camera plus every `*_px`/`*_frac` each event hit.
//! The chain geometry itself is derived by the command from the **created**
//! base's own definition points (rotation, origins, dimension line), so this
//! driver never has to know their world values:
//!
//! * the base origins are clicked on one screen row and the location pick is
//!   offset only vertically, so `DIMLINEAR` resolves `rotation = 0` (measures X);
//! * `DIMBASELINE` stacks row `i` at `base.location + n̂ · (i · DIMDLI)` with `n̂`
//!   the base normal pointing away from that row's measured geometry;
//! * `DIMCONTINUE` chains from `base.second` along the base direction, so the
//!   chained points are clicked to the **right** of the base's second origin and
//!   strictly increasing in X (a non-advancing segment is a named refusal).
//!
//! All clicks land in the **bottom band** of the panned frame (below the
//! full-width strokes the P7c run measured at y ≈ 269.5/291.5), which carries no
//! fixture or earlier-phase ink in either the panned or the un-panned view.
//!
//! ## Honest limits
//!
//! Synthetic input, **not a real mouse**: the events are DOM `PointerEvent`
//! dispatches from Rust through `webview.eval`, never the kernel/evdev/XInput
//! path. `cad_status` has **no per-entity geometry channel** — it exposes no
//! dimension vertices, no dimension-row list and no `DIMDLI` — so this driver
//! proves
//! "base pick captured, N measured points captured, one transaction added N
//! entities, tool cleared, no error". The row/segment geometry (and every named
//! refusal) is pinned by the `cad-app` crate contract tests
//! (`tests/drawing/dimension_chain.rs`), not by this channel.
//!
//! The stacked rows are also **expected to leave the frame**: with the pinned
//! `Standard` row's `DIMDLI` (3.75 world, ≈745 logical px at the ≈0.005032
//! world/px the earlier phases log) the first row already sits ≈745 px from the
//! base's dimension line inside a 341-px canvas. The driver therefore asserts the
//! real count and says so in the summary; it does **not** claim the stacked rows
//! are visible. If the fixture carries a different `Standard` row the spacing
//! changes, which is exactly why the number is not asserted here.
//!
//! ## Failure behaviour
//!
//! A step that fails its expectation sets `window.__yacr_draw.baseline_continue_abort`
//! and logs
//! `[probe] draw evidence baseline_continue abort: <step> expected=<…> got=<…>`
//! immediately. Every later **state-changing** dispatch (command, click) checks
//! that flag and **skips** instead of pretending the step ran; only the
//! read-only `cad_status` reads continue, so the summary can still report the
//! real final state. The summary reports `bc_aborted_at=` and `bc_pass=0`, so a
//! run that stopped early cannot read as a pass.
//!
//! The four phases live in sibling modules ([`base`], [`baseline`], [`chain`],
//! [`select`]) with the shared click geometry in [`geometry`]; this file keeps
//! the driver doc and the one entry point.

mod base;
mod baseline;
mod chain;
mod geometry;
mod select;

use std::time::Instant;

/// Schedule the P5f baseline/continue phases relative to the driver start.
///
/// They start at driver t=213.2 s (after the P7c `MLEADER` phase, which ends at
/// t=212.4 s) and step every 400 ms; the combined single-line report is scheduled
/// after them at t=236 s (see [`super::draw_edit::schedule_draw_report`]). The
/// timeline:
///
/// * t=213.2 s..218.4 s: `DIMLINEAR` base — start, status, origin 1, origin 2,
///   location, `CONFIRM`, status;
/// * t=218.8 s: gate (the base added exactly one entity, tool cleared, no error);
/// * t=219.2 s..221.2 s: `DIMBASELINE` — start, status, base pick on the
///   dimension line, status, gate (the pick advanced the capture);
/// * t=221.6 s..224.8 s: three measured points, one status + gate each, then the
///   last gate requires `points = 4` and `ready = true`;
/// * t=225.2 s..226 s: `CONFIRM`, status, gate (`entityCount` **+3**, tool
///   `null`, no error);
/// * t=226.4 s..228.4 s: `DIMCONTINUE` — start, status, base pick, status, gate;
/// * t=228.8 s..232 s: three chained points, one status + gate each, then the
///   last gate requires `points = 4` and `ready = true`;
/// * t=232.4 s..233.2 s: `CONFIRM`, status, gate (`entityCount` **+3**);
/// * t=233.6 s..234.4 s: informational click-select, status, gate (the read
///   completed; count/rows are reported verbatim, not asserted);
/// * t=234.8 s: click-free pointer move to (10, 337).
///
/// The report fragment is built at t=235.2 s by the script module
/// [`super::draw_baseline_continue_js`].
pub(super) fn schedule_baseline_continue_phases(webview: &tauri::Webview, start: &Instant) {
    base::schedule_base(webview, start);
    baseline::schedule_baseline(webview, start);
    chain::schedule_continue(webview, start);
    select::schedule_select_and_park(webview, start);
}
