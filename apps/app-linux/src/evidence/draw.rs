//! `YACR_PROBE_DRAW_EVIDENCE`: the new-drawing-command evidence driver.
//!
//! Evidence-only, default OFF, and independent of every other probe driver
//! (setting only this one does not trigger the input/tool/hover/lifecycle/box/
//! edit passes). It drives the **real** new drawing/edit selectors against a real
//! running host through the normal `cad_command` funnel and synthetic DOM
//! pointer events on `.native-input`, then reads the **real** `cad_status`
//! before/after each commit.
//!
//! What it proves, one phase per claim:
//! 1. **FILLET geometry**: draw two **intersecting** LINEs (a horizontal and a
//!    vertical that cross) with the real `LINE` selector — four synthetic
//!    clicks, two `CONFIRM`s — and read `cad_status`: `entityCount` must rise by
//!    exactly two. The four-parallel-line fixture cannot demonstrate FILLET, so
//!    the driver creates the geometry it needs through the drawing commands.
//! 2. **FILLET end to end**: set the radius through the real IPC
//!    `cad_set_tool_parameter { parameter: 'filletRadius', number: R }`, start
//!    `FILLET`, click one **empty** point (the capture-time entity pick must
//!    refuse it and not advance — a deliberate miss), pick the two lines, dispatch
//!    `CONFIRM`, and read `cad_status`: `entityCount` must rise by exactly one
//!    (the new tangent ARC; the two lines are modified, not added) and `tool` must
//!    return to `null`. The radius is also reported as visible while FILLET is
//!    active (`tool.params.filletRadius`).
//! 3. **CHAMFER geometry**: draw a second intersecting LINE pair (FILLET trims the
//!    first pair, so a fresh pair is drawn for CHAMFER) — `entityCount` +2.
//! 4. **CHAMFER end to end**: set `chamferDistanceA`/`chamferDistanceB` through
//!    the real IPC, start `CHAMFER`, pick the two lines, `CONFIRM`, and read
//!    `entityCount` +1 (the new joining LINE) and `tool` `null`.
//! 5. **POLYGON with a changed side count** (re-run with the new IPC): call the
//!    real IPC `cad_set_tool_parameter` with a non-default value (6) for
//!    `polygonSides` (the old `cad_set_polygon_sides` is gone), start `POLYGON`,
//!    click centre + radius, `CONFIRM`, and read `entityCount` +1 and `tool`
//!    `null`. Separately it asserts the side count is visible while the tool is
//!    active (`tool.params.sides == 6`), and that an out-of-range value (2) is
//!    **refused** with the real error text and leaves the visible value unchanged.
//! 6. **POINT visibility**: start `POINT`, click one point, `CONFIRM`, read
//!    `entityCount` +1, and leave the created POINT on screen.
//! 7. **RECTANG end to end** (same funnel): `entityCount` delta +1.
//! 8. **ARRAYRECT**: click-select one entity, set `arrayRows`/`arrayColumns`
//!    through the real IPC, start `ARRAYRECT`, `CONFIRM`, read `entityCount`
//!    **+5** (`rows × columns − 1` copies; the source is retained).
//! 9. **ARRAYPOLAR**: click-select one entity, set `arrayItems`, start
//!    `ARRAYPOLAR`, click the centre, `CONFIRM`, read `entityCount` **+3**
//!    (`items − 1` copies).
//! 10. **ALIGN**: draw a LINE, click-select it, start `ALIGN`, capture the four
//!     points (source pair, destination pair) with `alignScale` left at its
//!     default `false`, `CONFIRM`. This is an **in-place** transform, so
//!     `entityCount` is **unchanged**; the honest observables are "accepted, no
//!     error, count unchanged" plus the screenshot.
//! 11. **STRETCH**: draw a LINE, start `STRETCH`, capture a crossing window that
//!     encloses **one** endpoint, then the base and displacement points,
//!     `CONFIRM`. Also in-place: `entityCount` unchanged.
//! 12. **EXPLODE**: draw a closed polyline (`RECTANG`), click-select it, then
//!     dispatch the payload-free `EXPLODE` selector: the polyline is deleted and
//!     four LINEs are inserted ⇒ `entityCount` **+3**.
//! 13. **DIMLINEAR** (P5c, ADR 0017 decision C): start the real `DIMLINEAR`
//!     selector, feed three synthetic picks (two extension-line origins, then the
//!     dimension-line location), `CONFIRM`, and read `entityCount` **+1** and
//!     `tool` `null`.
//! 14. **DIMALIGNED** (P5c): the same three-pick funnel ⇒ `entityCount` **+1**.
//! 15. **DIMRADIUS** (P5d): create a `CIRCLE`, start the real `DIMRADIUS`
//!     selector, click the circle's **edge** (the leading entity pick), click the
//!     dimension-line location, `CONFIRM`, and read `entityCount` **+1** (the new
//!     `AcDbDimension`) and `tool` `null`.
//! 16. **DIMDIAMETER** (P5d): the same pick-then-location funnel ⇒ `entityCount`
//!     **+1**.
//! 17. **DIMCENTER** (P5d): create a `CIRCLE`, start the real `DIMCENTER`
//!     selector, click the circle's edge (its single pick), `CONFIRM`, and read
//!     the **real** `entityCount` delta. Its output is plain line geometry, not a
//!     `DIMENSION`; the committed line count follows the drawing's active
//!     `Standard` `DIMCEN`, which `cad_status` does **not** expose, so the report
//!     states the real delta and never asserts a count it cannot read.
//! 18. **DIMANGULAR** (P5e, two-line form): draw two non-parallel `LINE`s that
//!     share a vertex (`+2`), start the real `DIMANGULAR` selector, click **each
//!     line's body** (two entity picks), click the dimension-arc location inside
//!     the intended 0°..45° sector, `CONFIRM`, and read `entityCount` **+1** and
//!     `tool` `null`.
//! 19. **DIMORDINATE** (P5e): feature point, leader endpoint, `CONFIRM` ⇒
//!     `entityCount` **+1**.
//! 20. **HATCH** (P6b, pre-selection): draw two concentric `CIRCLE`s, window-box
//!     select both, `HATCH` (solid, `Normal`), `CONFIRM` ⇒ `entityCount` **+1**;
//!     then a `RECTANG` with a user-defined pattern (spacing 0.05, angle 30) ⇒
//!     **+1**; then the same two circles again with style `2` (`Ignore`) ⇒
//!     **+1**. Each phase reads the real `cad_status` before/after.
//!
//! The P4 edit-command phases (8–12) live in [`super::draw_edit`], the P5c
//! dimension-creation phases (13–14) in [`super::draw_dimension`], the P5d
//! radial-dimension phases (15–17) in [`super::draw_dimension_radial`], the P5e
//! angular/ordinate phases (18–19) in
//! [`super::draw_dimension_angular_ordinate`] and the P6b hatch phases (20) in
//! [`super::draw_hatch`] (this file was split at the 1000-line code-file gate).
//!
//! Synthetic input, **not a real mouse**: the events are dispatched on
//! `.native-input` and never touch the kernel/evdev/XInput path. Every reported
//! number is a real `cad_status` read. `cad_status` exposes **no** per-entity
//! geometry and **no** vertex count, so neither the polygon's real 6-sidedness
//! nor the FILLET/CHAMFER geometry is observable through the status channel; the
//! report says so plainly (`vertex_count_channel=none_...`) instead of claiming a
//! vertex/geometry count it cannot read. The one honest change observable is
//! `entityCount` (plus the surfaced technical `error`), reported verbatim.
//!
//! Fixture note (verified against `fixtures/dwg/synthetic-four-lines.dwg`
//! through the importer contract): the drawing is four mutually parallel
//! vertical LINEs at world x = 0, 1, 2, 3 spanning y = 0..1. The FILLET/CHAMFER
//! phases therefore draw their own crossing pairs first, **before** the
//! PLINE/POLYGON/POINT/RECTANG phases, so the picks resolve on an otherwise empty
//! canvas. Every synthetic click targets a world point inside the visible extent
//! (camera centre (1.5, 0.5), ~0.005032 world/logical-pixel), converted to
//! `.native-input` fractions through the app's own `cad_status.camera`.

#![allow(unused_imports, unused_macros)]
use std::time::{Duration, Instant};

pub(super) use super::draw_js::{
    draw_click_world_js, draw_command_js, draw_confirm_js, draw_move_world_js,
    draw_set_parameter_number_js, draw_start_js, draw_status_js,
};
mod draw_evidence_enabled;
mod run_draw_evidence;
mod schedule_draw;
pub use draw_evidence_enabled::{draw_evidence_enabled, maybe_spawn_draw_evidence};
pub(crate) use run_draw_evidence::run_draw_evidence;
pub(crate) use schedule_draw::{schedule_draw, schedule_draw_ms};
