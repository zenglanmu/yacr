//! WebView snapshot + CAD/UI composite for `cad_capture_full`.
//!
//! The CAD layer is rendered by the native session; the UI layer is rendered by
//! WebKitGTK itself through `WebView::snapshot(Visible, TRANSPARENT_BACKGROUND)`.
//! Neither half is a system screen capture, so the composite works without an OS
//! screenshot tool and does not read the desktop framebuffer.
//!
//! The two surfaces are composited with the CAD image as the opaque base and the
//! WebView pixels as straight-alpha source-over on top. A size mismatch (logical
//! vs. physical scale on a host that reports it late) is resolved by nearest
//! sampling the UI to the CAD target, never by cropping or inventing pixels.
//!
//! ## Freshness contract (why the WebView is forced to paint first)
//!
//! `WebView::snapshot` renders whatever WebKit has **painted**; it is not a
//! re-run of the DOM. A window this compositor is not currently rendering (a
//! toplevel behind another window, a blanked session, a stalled frame clock) can
//! leave WebKit's last paint arbitrarily old, and then the snapshot silently
//! omits DOM that is mounted and measured — measured on this host: an open
//! `OPTIONS` dialog (`cad_status.popup.kind=options`, `.options-shell` present,
//! correct `getBoundingClientRect`) missing from a composite whose CAD half was
//! current, while the run's own log showed the parent commit 19.2 s late.
//!
//! The same stalled window has a second, subtler effect: the chrome reveals a
//! floating window from a frame-driven update (`requestAnimationFrame` applies a
//! class, then a short CSS transition runs), so a single forced paint can land
//! while that window is still at `opacity: 0` even though its
//! `getBoundingClientRect` is already correct. That state was measured too: one
//! run in twenty shipped a composite without the QuickCalc float after the
//! paint wait had succeeded.
//!
//! So the capture **requires a painted and settled page** before it snapshots:
//! it asks GTK for a draw and waits for the widget's own `draw` to be dispatched
//! (bounded; on no draw it raises its own window once and retries), and then it
//! only accepts an image once two consecutive snapshots differ in at most
//! `SETTLE_MAX_CHANGED_FRACTION` of their pixels. A capture that cannot reach
//! that state fails with the stable `fullCapture.snapshot_stalled` marker
//! instead of writing a stale image: hiding a floating window is worse evidence
//! than an honest refusal.

use std::cell::Cell;
use std::cell::RefCell;
use std::io::Cursor;
use std::rc::Rc;
use std::time::Duration;

use cad_render_wgpu::capture::{encode_png, RgbaImage};
use gtk::cairo;
use gtk::prelude::*;
use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebView, WebViewExt};
include!("paint_wait.rs");
include!("opaque_ui.rs");
