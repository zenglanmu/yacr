#![allow(unused_imports, unused_macros)]
use super::*;

/// Dash length of a CROSSING box-selection edge, in logical pixels (ADR 0014 B.9).
pub(crate) const BOX_DASH_LOGICAL_PX: f64 = 5.0;
/// Gap between two dashes of a CROSSING edge, in logical pixels.
pub(crate) const BOX_GAP_LOGICAL_PX: f64 = 5.0;
/// Upper bound on the number of world-space segments one crossed rubber band
/// emits.
///
/// The CROSSING dash/gap step is derived from the rectangle's logical-pixel
/// perimeter so the count stays within this bound **without** truncating the
/// geometry (ADR 0014 B.9): a fixed dash pattern used to drop whole trailing
/// edges on a large window and draw an *open* rectangle. For a perimeter within
/// the bound the nominal 5 px dash / 5 px gap is preserved.
pub(crate) const BOX_MAX_SEGMENTS: usize = 512;
/// Minimum drag extent, in logical pixels, for a `ZOOM WINDOW` capture.
///
/// A drag thinner than this on either axis is a slip, not a window: it is
/// refused by name in `finish_zoom_window_gesture` and dispatches nothing. The
/// command layer refuses a degenerate rectangle too — this is the host's own
/// threshold, so a one-pixel twitch never even reaches it.
pub(crate) const ZOOM_WINDOW_MIN_DRAG_LOGICAL_PX: f64 = 2.0;
