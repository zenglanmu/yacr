//! The nominal logical-pixel click geometry of the P5f phases.
//!
//! The phase runs after the camera has been panned, so world targets cannot be
//! authored here; every click is a logical pixel scaled onto the live
//! `.native-input` rect, and the chain geometry itself is derived by the
//! command from the created base dimension. Kept in one place so the two chain
//! phases pick the **same** base line.

/// Base dimension's first extension-line origin, nominal logical px.
///
/// The two origins share one screen row so `DIMLINEAR` sees a purely vertical
/// location offset and resolves a **horizontal** dimension (rotation 0, measures
/// X) — the orientation both chain commands below assume.
pub(super) const BC_ORIGIN1: (f64, f64) = (250.0, 337.0);
/// Base dimension's second extension-line origin, nominal logical px.
pub(super) const BC_ORIGIN2: (f64, f64) = (370.0, 337.0);
/// Base dimension-line location, nominal logical px: 22 px above the origins,
/// so the drawn dimension line is the horizontal segment from x = 250 to x = 370
/// at y = 315.
pub(super) const BC_LOCATION: (f64, f64) = (310.0, 315.0);
/// The base pick for both chain commands: a point on that dimension line, 30 px
/// left of the text's midpoint so the click is on the line itself (the text is
/// offset above the line by `DIMGAP + DIMTXT/2`, whatever the resolved style).
pub(super) const BC_BASE_PICK: (f64, f64) = (280.0, 315.0);
/// The three measured points for `DIMBASELINE` (one row each). They sit below the
/// base line and their X projections differ from the base's first origin, which
/// is what the command requires of every row.
pub(super) const BC_BASELINE_POINTS: [(f64, f64); 3] =
    [(450.0, 330.0), (530.0, 330.0), (610.0, 330.0)];
/// The three chained points for `DIMCONTINUE`: strictly increasing X, all to the
/// right of the base's second origin (px 370), so every segment advances along
/// the base direction instead of folding back.
pub(super) const BC_CONTINUE_POINTS: [(f64, f64); 3] =
    [(450.0, 325.0), (530.0, 325.0), (610.0, 325.0)];
/// Informational select click: real ink of the created dimensions.
pub(super) const BC_SELECT: (f64, f64) = (280.0, 315.0);
/// Click-free pointer park so the viewport-spanning crosshair leaves the phase's
/// ink (the P7c precedent).
pub(super) const BC_PARK: (f64, f64) = (10.0, 337.0);
