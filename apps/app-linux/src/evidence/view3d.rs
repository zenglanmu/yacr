//! `YACR_PROBE_VIEW3D`: the 3D-view evidence driver.
//!
//! Evidence-only, default OFF, and independent of every other probe driver
//! (setting only this one does not trigger the input/lifecycle/pan/tool/box/
//! hover/edit/draw/popup passes). It proves the ACIS solid is genuinely
//! three-dimensional against a **real running host**:
//!
//! 1. read the real `cad_status` (the 2D view reports a `camera` block);
//! 2. dispatch the payload-free `SWITCH2D3D` selector through the real
//!    `cad_command` funnel (the host switches the session view mode to the
//!    perspective 3D camera, so `cad_status.camera` becomes `null`);
//! 3. run a synthetic **primary drag** on `.native-input`, which the host
//!    arbitrates as an orbit in 3D (the same drag is a box selection in 2D);
//! 4. read the real `cad_status` again and print one report line carrying only
//!    real reads plus the driver's own synthetic-event counters.
//!
//! ## `YACR_PROBE_VIEW3D_PICK=1`: the picking phase (default OFF)
//!
//! The picking phase **clicks**, and the last click **selects** the solid, so
//! its captured frame carries the selection tint over the whole body and the
//! face fills are unreadable. It is therefore a separate opt-in:
//!
//! * `YACR_PROBE_VIEW3D=1` alone → **orbit only**, no click at all. The final
//!   frame is a clean oblique solid with distinct face fills;
//! * `YACR_PROBE_VIEW3D=1 YACR_PROBE_VIEW3D_PICK=1` → the orbit **plus** a 2D
//!   control click (same canvas fraction, before the switch), a 3D empty-space
//!   click (the deselect control: a real click must clear the selection left
//!   over from the 2D control), and a 3D click on the solid, reading the real
//!   `cad_status` selection after each click.
//!
//! The orbit-only path never clicks — it is not "click then deselect": the point
//! is a clean capture, and an extra click would add behaviour the run does not
//! need. Each report line states which mode produced the frame
//! (`pick_phase:"off"|"on"` plus a `click_channel` note).
//!
//! With picking on, the click is a press and a release **at the same point**
//! (the input lane classifies exactly that as a click; any move past the drag
//! threshold makes it a gesture, which never selects). A preceding idle
//! `pointermove` lets the host resolve its hover state first.
//!
//! ## `YACR_PROBE_VIEW3D_STANDARD=<view>`: the typed-IPC proof
//!
//! A second, separately env-gated phase (`YACR_PROBE_VIEW3D_STANDARD`) proves the
//! **`cad_standard_view`** IPC end to end with **no synthetic input at all**: it
//! reads `cad_status`, invokes the typed command once with the named view,
//! reads `cad_status` again and reports the ack, the real error string and
//! whether the camera block became absent (3D). Nothing here drags, clicks or
//! types, so an isometric frame from this phase can only come from the IPC. The
//! phase is independent: with only `YACR_PROBE_VIEW3D` set the run is exactly the
//! drag-orbit sequence above.
//!
//! Nothing here is a product behaviour change, and no number is synthesized:
//! `camera_before` / `camera_after_switch` / `camera_after_orbit` are the real
//! presence of `cad_status.camera`, the `error` fields are the real technical
//! status strings (`null` when there is none), `selection_2d` / `selection_3d`
//! are the real `cad_status.selection` blocks, and the drag/click counters count
//! events this driver really dispatched on the live DOM.
//!
//! Honesty boundary: `cad_status` exposes **no** 3D camera (yaw/pitch/distance),
//! no view revision and **no hovered-entity field**, so an orbit can only be
//! corroborated by its own drag counters plus a screenshot of the running window,
//! and hover by `hoverPreview`/`snapKind` only. The report states that instead of
//! claiming a measured orbit angle or a hovered id. Face-fill separation is a
//! property of the captured frame, not of `cad_status`, so the report never
//! claims it; the frame is the evidence.
//!
//! A negative result is reported as it is: if the 3D click selects nothing, the
//! report carries `selection_count_3d=0` with the exact coordinates — the driver
//! never retries other fractions to manufacture a hit and never synthesizes a
//! selection.
//!
//! Synthetic input, **not a real mouse**: the events are dispatched on
//! `.native-input` and never touch the kernel/evdev/XInput path.

#![allow(unused_imports, unused_macros)]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests {
    use super::{decode_view3d_report, standard_view_invoke_js, view3d_report_js};

    #[test]
    fn decodes_a_json_quoted_eval_payload() {
        let payload = r#""{\"camera_before\":\"present\"}""#;
        assert_eq!(
            decode_view3d_report(payload),
            r#"{"camera_before":"present"}"#
        );
    }

    #[test]
    fn passes_a_raw_marker_through_unchanged() {
        assert_eq!(decode_view3d_report("  not-ready\n"), "not-ready");
    }

    #[test]
    fn report_script_states_the_pick_mode_and_substitutes_its_placeholder() {
        let off = view3d_report_js(false);
        assert!(off.contains("var PICK = false;"), "{off}");
        assert!(off.contains("pick_phase"), "{off}");
        assert!(!off.contains("__PICK__"), "{off}");

        let on = view3d_report_js(true);
        assert!(on.contains("var PICK = true;"), "{on}");
        assert!(!on.contains("__PICK__"), "{on}");
    }

    #[test]
    fn standard_view_invoke_carries_the_requested_key_verbatim() {
        let script = standard_view_invoke_js("isometric");
        assert!(script.contains("var view = 'isometric';"), "{script}");
        assert!(
            script.contains("invoke('cad_standard_view', { view: view })"),
            "{script}"
        );
        assert!(
            !script.contains("__VIEW__"),
            "the placeholder is substituted"
        );
    }
}
mod schedule_view3d;
mod view3d_enabled;
pub(crate) use schedule_view3d::{
    schedule_view3d, view3d_click_js, view3d_report_js, view3d_status_js, VIEW3D_CLICK_TEMPLATE,
    VIEW3D_ORBIT_JS, VIEW3D_REPORT_TEMPLATE, VIEW3D_STATUS_TEMPLATE,
};
pub(crate) use view3d_enabled::{
    decode_view3d_report, run_standard_view, run_view3d, standard_view_invoke_js,
    STANDARD_VIEW_INVOKE_TEMPLATE, STANDARD_VIEW_REPORT_JS,
};
pub use view3d_enabled::{
    maybe_spawn_view3d, standard_view_request, view3d_enabled, view3d_pick_enabled,
};
