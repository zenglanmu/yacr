//! `YACR_PROBE_DRAW_EVIDENCE` P7c `MLEADER` creation phase.
//!
//! Split out as a sibling module for the same reason as
//! [`super::draw_hatch`]: every evidence file stays well under the 1000-line
//! code-file gate (`scripts/check-file-size.py`, no whitelist). This is the same
//! evidence-only, default-OFF, env-gated driver: it starts the **real**
//! `MLEADER` selector through the normal `cad_command` funnel, feeds the arrow
//! and landing picks as synthetic DOM pointer events on `.native-input`, submits
//! the annotation text through the **real** `cad_set_tool_text` IPC (the
//! `admit_tool_text` admission onto the shared `cad_tool_texts` queue the host
//! tick drains), and reads the **real** `cad_status` before/after each step.
//!
//! This is the **pixel criterion** ADR 0019 decision J owes for P7c: a
//! real-display run must show that the leader the command creates actually
//! renders, in a frame where a wrong leader (a missing arrowhead, a missing
//! dogleg, a detached or invisible text) would be obvious.
//!
//! ## What the phase drives
//!
//! 1. Start the real `MLEADER` selector (two points, then the text; ADR 0019
//!    decision C: `PointArity::Exact(2)` plus the text step).
//! 2. Click the **arrowhead** point, then the **landing** point. Both are given
//!    in nominal logical pixels and scaled onto the live `.native-input` rect
//!    (the P6b hatch precedent), so the layout is frame-relative instead of
//!    derived from `cad_status.camera`. The summary logs the real camera, because
//!    which furniture sits under these pixels depends on it; the layout below is
//!    authored against the measured frame and is not presented as
//!    camera-independent.
//! 3. Submit a short ASCII string (`LEAD`) through `cad_set_tool_text` —
//!    the dedicated IPC that calls `admit_tool_text` on the shared
//!    `cad_tool_texts` queue. The driver never writes into tool state directly.
//!    Text is **terminal** for `MLEADER`: submitting it completes the command, so
//!    there is no second `CONFIRM` (and `CONFIRM` would be refused while
//!    `awaiting_text` is set).
//! 4. Read `cad_status` and compare: the tool cleared (`tool: null`, hence
//!    `awaiting_text: false`), `entityCount` rose by **exactly one**, and `error`
//!    is `null`. Those three are derived into `mleader_pass` in the summary; none
//!    of them is asserted by omission.
//! 5. Click-select the leader on its own ink and log the resulting
//!    `selection.rows` — the real `style`/`roots`/`lines`/`display` rows the
//!    single-selection projection returns. That is the only geometric channel
//!    this status shape has (`selection.text` is populated only for a `Text`
//!    entity, so the submitted string is **not** observable here).
//!
//! ## Why the leader sits in the ring↔hatch corridor, slanted
//!
//! The first layout put the leader flat in the bottom band at y = 292 px and the
//! bounded real-display run falsified that choice: the frame carries a
//! full-width horizontal stroke on y ≈ 291.5, so the leader was drawn on top of
//! it, both picks shared one screen y (the elbow degenerated into a collinear
//! continuation of the leader), the annotation text landed over the hatched
//! rectangle and the select click resolved **two** entities. Every number of
//! that run is in its report; the layout below is authored against the frame
//! that run captured (926 × 341, camera `(1.5, 0.5)`, scale `0.005032`
//! world/px), whose measured furniture is: full-width strokes on y ≈ 269.5 and
//! y ≈ 291.5, a full-height stroke on x ≈ 559.5, the hatch rectangle
//! x 339..600 / y 39..250, the ring centred (140, 180) r ≈ 81 and the disc
//! centred (790, 180) r ≈ 80.
//!
//! The clear corridor between the ring (ends x ≈ 221) and the hatch (starts
//! x ≈ 339) is where everything goes, and the two picks get **different y** so
//! the dogleg is a real elbow:
//!
//! * arrowhead at px (270, 240) — 49 px right of the ring, 69 px left of the
//!   hatch, 29 px above the y ≈ 269.5 stroke; even its ≈ 36 px arrowhead box
//!   (±18 px ⇒ y ≈ 258) keeps 11 px clear of that stroke;
//! * landing at px (255, 90) — 9 px above the ring's top (y ≈ 99) and 304 px left
//!   of the full-height stroke;
//! * the domain derives the dogleg start as `landing − dogleg_length` toward the
//!   text side (`landing.x < arrow.x` ⇒ side `−1`), so with the pinned
//!   `Standard` style (`dogleg_length = 0.36` world ≈ 72 px) the elbow is at
//!   px ≈ (326.5, 90) and the dogleg is drawn leftward to
//!   `landing + landing_gap` ≈ px (273, 90); the leader line is therefore a
//!   ≈ 160 px **slanted** segment from (270, 240) to (326.5, 90), not a
//!   horizontal continuation, and the elbow is visible as a turn;
//! * the text is anchored at the landing point and, with attachment point `2`,
//!   is horizontally centred there — the glyphs are ≈ 82 px wide for the 4-letter
//!   string, i.e. x ≈ 214..296, 43 px clear of the hatch; vertically the created
//!   leader uses the style's `left_attachment = 1` (`TextAlignV::Top`), which
//!   `cad-representation`'s `finalize_text` implements as a one-text-height
//!   baseline shift, so the glyphs sit ≈ 37..62 px **above** the landing:
//!   y ≈ 28..53, clear of the ring (top y ≈ 99) and of the viewport top.
//!
//! The whole leader therefore lives inside x 214..327 / y 28..258, touching no
//! stroke, no ring, no disc and no hatch. The select click is the midpoint of
//! the **displayed** arrow→dogleg segment, px (298, 165): it is 41 px from the
//! nearest hatch border, 78 px from the ring and >100 px from every full-width
//! stroke, so the pick cannot resolve to anything but the new leader — which is
//! what the strict `selection.count == 1` gate then proves. The summary states
//! that isolation in `mleader_select_isolation` so a reviewer does not have to
//! re-derive it from the frame.
//!
//! ## What attachment code `2` actually means
//!
//! `CREATED_TEXT_ATTACHMENT_POINT` (`cad-domain`, DXF group `1`) is the
//! **horizontal** attachment only: `2` ⇒ `TextAlignH::Center`, i.e. the text is
//! centred on the landing point in x. The vertical attachment is *not* part of
//! that code: a created leader stores the resolved style's `left_attachment`
//! (`1` for the pinned `Standard` row), which maps to `TextAlignV::Top`
//! (`MLeaderText::v_align`). `cad-representation`'s `finalize_text` implements
//! `Top` as a **one-text-height baseline shift**, so the glyphs are drawn one
//! line height *above* the landing point — exactly the ≈ 37..62 px the captured
//! frame shows. The created annotation is therefore **top-centre**, not
//! middle-centre; the earlier description of it as "centre" was wrong. This is a
//! description fix only: the behaviour is the committed creation path and is
//! pinned by its tests, so nothing here changes it.
//!
//! ## Honest limits
//!
//! Synthetic input, **not a real mouse**: the events are DOM `PointerEvent`
//! dispatches from Rust through `webview.eval`, never the kernel/evdev/XInput
//! path — the CAD surface is input-transparent by design. `cad_status` has **no
//! per-entity geometry channel**: it exposes no leader vertices, no arrowhead and
//! no annotation string. This driver therefore proves "two points captured, a
//! real text admission completed the command, one entity added, tool cleared, no
//! error, the new entity selects", and the pixel read of the captured frame
//! proves "leader ink and text are on screen where the picks say". The exact
//! geometry (vertices, dogleg, attachment, DXF round trip) is pinned by the
//! `cad-domain`/`cad-app` contract tests, not by this channel. The screenshot is
//! the application window's own drawable only, from one bounded local run;
//! nothing here is a cross-platform, vendor or precision claim.
//!
//! ## Failure behaviour
//!
//! A step that fails its expectation sets `window.__yacr_draw.mleader_abort` and
//! logs `[probe] draw evidence mleader abort: …` immediately. Every later
//! dispatch (click, text, select) checks that flag and **skips** instead of
//! pretending the step ran; only the read-only `cad_status` reads continue. The
//! summary reports `mleader_aborted_at=` and `mleader_pass=0`, so a run that
//! stopped early cannot read as a pass.

#![allow(unused_imports, unused_macros)]
use std::time::Instant;

use super::draw::{draw_command_js, schedule_draw_ms};

// Nominal CAD surface size the pixel layout is authored against: 926 x 341
// logical pixels (the live `.native-input` rect). The click template scales the
// nominal pixel onto the live rect, so a rect a pixel or two different keeps the
// same proportional layout; the summary carries both the logical pixel and the
// rect fraction each event actually hit.

mod ml_arrow;
mod ml_text_template;
pub(crate) use ml_arrow::{
    ml_click_px_js, ml_expect_js, ml_move_px_js, ml_status_js, ml_summary_js, ml_text_js,
    schedule_mleader_phases, ML_ARROW, ML_CLICK_TEMPLATE, ML_LANDING, ML_MOVE_TEMPLATE, ML_PARK,
    ML_SELECT, ML_STATUS_TEMPLATE, ML_TEXT,
};
pub(crate) use ml_text_template::{ML_EXPECT_TEMPLATE, ML_SUMMARY_TEMPLATE, ML_TEXT_TEMPLATE};
