//! Trackpad pinch: turn WebKitGTK's **UI-process** two-finger pinch into a CAD
//! zoom instead of a page zoom.
//!
//! # Why this is not a DOM problem
//!
//! On WebKitGTK a trackpad pinch is handled in the UI process: `WebKitWebViewBase`
//! owns a private `GtkGestureZoom` (`ViewGestureControllerGtk`) that feeds
//! `pageScaleFactor`. That produces **no DOM event**, and `preventDefault()` in
//! the page cannot stop it — the frontend's `ctrl`+wheel / `gesture*` guards are a
//! safety net for the engines that do deliver a DOM event (Chromium/WebView2,
//! Safari/WKWebView), not the Linux fix. No `WebKitSettings` disables it either.
//!
//! # The two routes (chosen once, at webview creation)
//!
//! 1. **`WebKitWebView:magnification`** — the public property from WebKitGTK
//!    **>= 2.54**. Pin it at `1.0` and forward the observed incremental ratio as
//!    a centred CAD pinch ([`PinchPlan::PinMagnification`]).
//! 2. **The private gesture object** — on 2.52 (this host) WebKit stashes its
//!    zoom gesture as GObject data under the private key
//!    `"wk-view-zoom-gesture"`. Two steps, both public API:
//!    * set the gesture's propagation phase to `NONE` so WebKit's controller
//!      never sees a pinch (its own `dispose` still owns the object);
//!    * intercept `GdkEventTouchpadPinch` on the widget's **`event` signal**,
//!      queue the incremental `scale` + position, and return `Stop` so WebKit's
//!      vfunc never runs and `pageScaleFactor` cannot change
//!      ([`PinchPlan::NeutraliseAndOwn`]).
//!
//!    Why the signal and not a second `GtkGestureZoom`: measured on this host,
//!    a gesture attached to the same `WebKitWebView` never fired (`begin=0`) —
//!    GTK's gesture group still consumes the touchpad sequence. The `event`
//!    signal runs **before** the widget vfunc and returning `Stop` both takes the
//!    sample and blocks the page zoom, with no handler destruction and no
//!    controller-ordering assumptions.
//! 3. Neither object exists: WebKit still owns the pinch
//!    ([`PinchPlan::Unavailable`]). That is reported once, and **nothing** is
//!    attached — the page keeps zooming, which is the honest state rather than a
//!    claim that it does not.
//!
//! The sample itself is a [`NativePinch`] in **widget-local GTK logical px**
//! queued on the owner state; only the tick knows the CAD partition rect and the
//! CSS↔GTK ratio, so the conversion (and the one-publication input batch) stays
//! there (`host::pinch_intake`).
//!
//! # Evidence boundary
//!
//! The `event`-signal route was measured end to end on a real Wayland session
//! with a **synthetic** `GdkEventTouchpadPinch` (`YACR_PROBE_PINCH`): the handler
//! saw all four phases, the page scale stayed `1.0`, and the CAD camera scale
//! changed by the accumulated pinch factor (2.0x for 1.25 x 1.6). That bypasses
//! the kernel/libinput/compositor gesture source, so a **real trackpad** run is
//! still the product verdict. The chosen route logs its own token
//! (`[probe] pinch: …`) once, at webview creation, so a human run can say which
//! one was actually installed.

#![allow(unused_imports, unused_macros)]
use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use gtk::prelude::*;
use gtk::PropagationPhase;

use cad_desktop_shell::state::{lock, NativePinch, Shared};

thread_local! {
    /// Set once the sample queue overflowed, so the drop is reported once.
    static PINCH_OVERFLOW_LOGGED: Cell<bool> = const { Cell::new(false) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_public_magnification_property_wins_over_the_private_gesture() {
        // Supported API first: it keeps the page at 1.0 even if a future WebKit
        // re-adds its own default gesture.
        assert_eq!(pinch_plan(true, true), PinchPlan::PinMagnification);
        assert_eq!(pinch_plan(true, false), PinchPlan::PinMagnification);
    }

    #[test]
    fn the_private_gesture_is_the_route_below_webkitgtk_2_54() {
        // webkit2gtk-4.1 2.52.6 (this host) has no `magnification` property, so
        // the wry#544 neutralisation is the route it intends to take.
        assert_eq!(pinch_plan(false, true), PinchPlan::NeutraliseAndOwn);
    }

    #[test]
    fn neither_route_is_named_as_unavailable_never_as_a_silent_success() {
        assert_eq!(pinch_plan(false, false), PinchPlan::Unavailable);
    }

    #[test]
    fn every_plan_has_its_own_stable_evidence_token() {
        assert_eq!(
            pinch_note(PinchPlan::PinMagnification),
            "[probe] pinch: magnification-pinned"
        );
        assert_eq!(
            pinch_note(PinchPlan::NeutraliseAndOwn),
            "[probe] pinch: webkit-gesture-neutralised"
        );
        assert!(
            pinch_note(PinchPlan::Unavailable).starts_with("[probe] pinch: gesture_unavailable")
        );
        assert_ne!(
            pinch_note(PinchPlan::PinMagnification),
            pinch_note(PinchPlan::NeutraliseAndOwn)
        );
    }
}
mod webkit_zoom_gesture_key;
pub(crate) use webkit_zoom_gesture_key::{
    find_widget_with_data, find_widget_with_property, install_on_widget, object_has_data,
    own_gesture, pin_magnification, pinch_note, push_sample, silence_webkit_zoom, walk_widgets,
    webkit_zoom_gesture, widget_centre, MAGNIFICATION_PROPERTY, PINCH_NOTE_MAGNIFICATION,
    PINCH_NOTE_NEUTRALISED, PINCH_NOTE_NO_INTAKE, PINCH_NOTE_UNAVAILABLE, WEBKIT_ZOOM_GESTURE_KEY,
    WIDGET_SEARCH_DEPTH,
};
pub use webkit_zoom_gesture_key::{install_pinch_gesture, pinch_plan, PinchPlan};
