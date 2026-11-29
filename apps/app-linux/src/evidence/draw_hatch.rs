//! `YACR_PROBE_DRAW_EVIDENCE` P6b `HATCH` creation phases.
//!
//! Split out of [`super::draw`] as a sibling module so every evidence file stays
//! well under the 1000-line code-file gate (`scripts/check-file-size.py`, no
//! whitelist). This is the same evidence-only, default-OFF, env-gated driver: it
//! dispatches the **real** `HATCH` selector through the normal `cad_command`
//! funnel, sets the real typed parameters through `cad_set_tool_parameter`, and
//! sends synthetic DOM pointer events to `.native-input`; then it reads the
//! **real** `cad_status` before/after each commit. Every reported number is a
//! real `cad_status` read, and every reported `*_px` is the pixel the synthetic
//! event was actually dispatched at.
//!
//! `HATCH` is a **pre-selection** tool (ADR 0018 decision D): it captures no
//! points (`PointArity::Exact(0)` plus `requires_selection()`), so the boundary
//! is the selection snapshot taken when the tool starts. Each phase therefore
//! draws its boundary first, selects it, then starts `HATCH` and `CONFIRM`s.
//!
//! Phases, each chosen so the frame would look **wrong** if the fill rule were
//! wrong:
//! 1. **Solid with a hole.** Two concentric `CIRCLE`s (outer r = 80 logical px,
//!    inner r = 34), both window-selected, `HATCH` with the defaults (solid,
//!    `Normal`), `CONFIRM`. Expected: **one** new entity; the fill covers the
//!    annulus and leaves the inner disc **empty**. A wrong hole rule fills the
//!    inner disc and is visible immediately.
//! 2. **User-defined pattern.** A closed `RECTANG`, selected, pattern type `1`
//!    with spacing `0.05` and angle `30`, `CONFIRM`. Expected: diagonal parallel
//!    line families inside the boundary, not a solid wash.
//! 3. **Style dispatch on screen.** The phase-1 geometry again (same radii, same
//!    solid fill) with style `2` (`Ignore`). Expected: the inner disc is filled
//!    too, because `Ignore` keeps only the depth-1 ring. `Outer` is deliberately
//!    **not** used here: on a two-ring donut `Outer` and `Normal` produce the
//!    same area (ADR 0018 §0.2 — `Outer` only differs at nesting depth >= 3), so
//!    it would add no visual signal; its numerics are pinned by the contract
//!    tests.
//!
//! ## Why the view is panned first
//!
//! The earlier phases of this driver fill the visible extent with ~70 entities,
//! and a hatch frame is only readable if the measured regions contain nothing
//! but the hatch. The driver therefore performs two **middle-button drags**
//! (a real 2D pan: [`crate::evidence::pan`] and the host's pointer arbitration
//! both use the same gesture) that move the camera two viewport widths to the
//! right, into empty world space. The pan is not assumed: `s_hatch_pan_before`
//! and `s_hatch_pan_after` read the real `cad_status.camera` and the report
//! prints both, so a pan that did not happen is visible in the evidence instead
//! of silently producing a contaminated frame.
//!
//! All hatch-phase coordinates are **logical-pixel** positions on the CAD
//! surface, not world points: after a pan the driver does not know the camera,
//! and the pixel read of the captured frame is the measurement. Every click
//! records both the fraction it dispatched at and the integer pixel inside
//! `.native-input`, so a reviewer can reproduce it from the report alone.
//!
//! ## Honest limits
//!
//! Synthetic input, **not a real mouse**: the events are DOM `PointerEvent`
//! dispatches from Rust through `webview.eval`, never the kernel/evdev/XInput
//! path. `cad_status` has **no geometry channel**: it exposes no fill area, no
//! loop count and no per-entity geometry, so this driver proves "committed, one
//! entity added, tool cleared, no error", and the pixel read of the captured
//! frame proves "ink present / absent where the rule says". The style *numerics*
//! (`Normal={1,3}`, `Outer={1}`, `Ignore={1,2,3}`) and the DXF export are pinned
//! by the `cad-app`/`cad-domain` contract tests, not by this channel. The
//! screenshot is the application window's own drawable only, from one bounded
//! local run (GNOME/Mutter + XWayland, scale 1); nothing here is a
//! cross-platform or vendor claim.
//!
//! ## What the captured frame shows, and one finding it exposed
//!
//! Every phase commits exactly one hatch entity and the pixel read agrees with
//! the rule (see the run report). The frames also show, around each **circular**
//! hatch, four large arcs plus four straight overshoot segments that are neither
//! the fill (measured 100 % inside the annulus, 0 % inside the hole) nor the
//! boundary circles (analytic conics at r = 80 px / 34 px, unchanged). The
//! rectangular hatch, whose boundary polyline carries **no bulges**, has no such
//! artifact. Replaying `cad_geometry`'s bulge-arc construction in screen space
//! reproduces the observed petals (76 of 96 sampled points land on that ink,
//! bounding box matching), while the mirrored construction used by the hatch
//! fill sampler reproduces the circle. That points at the display of the derived
//! **bulged boundary polyline** rather than at the fill or at hatch creation.
//! This driver does **not** fix it (it is a renderer change outside P6b's
//! scope, with its own blast radius) and does not measure it further; it is
//! reported as a finding so it is not mistaken for expected hatch ink.
//!
//! ## Control path for the parameters
//!
//! Pattern type, spacing, angle and style travel through
//! `cad_set_tool_parameter` — the **same** IPC the status-bar steppers call, and
//! the same path the FILLET/CHAMFER/ARRAY phases already use. Two of the values
//! are not reachable by clicking a stepper: `hatchSpacing` steps by `0.5` with a
//! minimum of `0.5` (the pattern would be a single line), so the driver sets
//! `0.05`; and the driver never clicks the stepper widgets themselves, because
//! the status bar renders them at whatever position the layout gives them and a
//! blind pixel click would be a guess. The stepper's own admission path and
//! range check are what is exercised (`accepted=true` means queued; the applied
//! value is read back from `cad_status.tool.params`).

#![allow(unused_imports, unused_macros)]
use std::time::Instant;

use super::draw::{
    draw_command_js, draw_confirm_js, draw_set_parameter_number_js, draw_status_js,
    schedule_draw_ms,
};

// Nominal CAD surface size the pixel layout is authored against: 926 x 341
// logical pixels (the real `.native-input` rect this window reports). The click
// and drag templates scale these nominal pixels onto the live rect, so a rect a
// pixel or two different keeps the same proportional layout; the report carries
// both the real rect and the integer pixel each event actually hit.

mod hatch_click_px_js;
mod p1_center;
mod schedule_hatch_phases;
pub(crate) use hatch_click_px_js::{
    hatch_click_free_px_js, hatch_click_px_js, hatch_drag_px_js, hatch_summary_js,
    HATCH_CLICK_TEMPLATE, HATCH_DRAG_TEMPLATE, HATCH_MOVE_TEMPLATE, HATCH_SUMMARY_TEMPLATE,
};
pub(crate) use p1_center::{P1_CENTER, P1_INNER_R, P1_OUTER_R, P2_RECT, P3_CENTER};
pub(crate) use schedule_hatch_phases::schedule_hatch_phases;
