//! `POLAR`: polar tracking and PolarSnap (the status-bar `POLAR` switch, F10).
//!
//! Polar tracking restricts the **next point entry** to a ray from the tool's
//! previous captured point when the cursor's direction is close to one of the
//! tracked angles. The tracked angles are
//!
//! * the multiples of the session increment ([`crate::SessionState::polar_increment`],
//!   the `POLARANG` token, initial `90`), measured from a **base** direction;
//! * plus the session additional angles ([`crate::SessionState::polar_additional`],
//!   the `POLARADDANG` token, initially empty) when `POLARMODE` bit `4`
//!   ([`POLARMODE_ADDITIONAL_ANGLES`]) is set. Unlike the increment family, an
//!   additional angle does **not** repeat as a multiple.
//!
//! The **base** direction is `0°` (the UCS X axis, "absolute" measurement) unless
//! the session's `POLARMODE` bit `1` ([`POLARMODE_RELATIVE_TO_LAST_SEGMENT`])
//! selects the direction of the previous captured segment ("relative to the last
//! segment"). The session resolves that base; this module only consumes it.
//!
//! # The rule
//!
//! With previous point `p`, raw input `q`, the direction `θ = atan2(dy, dx)` and
//! the candidate angles above:
//!
//! 1. pick the tracked angle with the **smallest angular distance** to `θ`; a tie
//!    resolves to the smaller absolute angle (this build's deterministic choice);
//! 2. **acquire** only when that distance is at most the acquisition band
//!    ([`DEFAULT_POLAR_ACQUISITION_DEGREES`]) — this build's declared value, not a
//!    claim about another product's internal threshold;
//! 3. when acquired, the point is the **projection** of `q` onto that ray:
//!    `d = dx·cos α + dy·sin α` and the result is `p + d·(cos α, sin α)`. The
//!    cursor therefore slides along the tracking vector instead of being snapped
//!    to the nearest axis (that is `ORTHO`'s rule, see [`crate::ortho`]);
//! 4. `z` is always the raw input's `z` — polar tracking is a 2D drafting aid and
//!    never moves a point in Z (the same rule [`crate::snap`] and
//!    [`crate::ortho`] document).
//!
//! The acquired angle and the projected distance are the **tracking hint**
//! ([`PolarTrackingHint`]) the chrome paints next to the cursor. Nothing is
//! reported while nothing is acquired, so the hint can never advertise a tracking
//! vector the next click would not use.
//!
//! # PolarSnap
//!
//! With `SNAPTYPE = 1` (`PolarSnap`) and the grid-snap switch on, the distance
//! along the acquired ray is quantised to the nearest multiple of the session
//! polar distance ([`crate::SessionState::polar_distance`], the `POLARDIST`
//! token). A polar distance of `0` means "use the `SNAPUNIT` spacing", which is
//! the documented `POLARDIST` initial value. **PolarSnap replaces grid snap**
//! instead of stacking on it: the two snap types are one closed choice
//! (`SNAPTYPE`), and a point is never quantised twice. This module receives the
//! resolved spacing (or `None` while PolarSnap is inactive), so it cannot apply a
//! spacing the session did not select.
//!
//! # Mutual exclusion with `ORTHO`
//!
//! Polar tracking and `ORTHO` cannot be on at the same time: enabling either one
//! turns the other off ([`crate::SessionState::set_polar_tracking_enabled`] and
//! [`crate::SessionState::set_ortho_enabled`] own that rule, one authority each).
//! A session therefore never has to decide a precedence here, and the constraint
//! chain in [`crate::SessionState::constrained_point`] applies exactly one of
//! them.
//!
//! # What this module does not include
//!
//! Object snap tracking (OTRACK, `AUTOSNAP` bit `16`), the tracking acquisition
//! that follows object-snap points, and any 3D/Z tracking vector. Only the two
//! `AUTOSNAP` bits' storage and the polar half's behaviour are modelled; the
//! object-snap-tracking bit is stored and preserved verbatim. Nothing here writes
//! the drawing, a history entry, a ChangeSet or a persisted preference: polar
//! tracking is session/display state, allowed in Viewer and Work.

use cad_domain::Point3;
include!("polar_increment.rs");
include!("normalize_angular.rs");
