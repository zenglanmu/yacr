//! Grip handles drawn through the transient overlay.
//!
//! A selected entity exposes draggable handles (`crate::grips`). The model of
//! *what* a handle is and *how* a drag is committed lives there; this module is
//! only the visible marker: a screen-relative hollow square per handle, drawn in
//! overlay order so it is never lost under the selection tint.
//!
//! ## The list is host-fed
//!
//! [`grip_marker_overlay`] takes a plain `&[Point3]`: **one entry per grip**, in
//! whatever order the host enumerated the selected entities. It never scans the
//! database, so a host that has not resolved grips yet (nothing selected, a
//! build without grip editing) simply passes an empty slice and gets no batch —
//! an explicit empty overlay, never a fabricated one.
//!
//! Because the list is positional, the host also owns the marker preview: while
//! a `Stretch`/`Move` grip is being dragged it replaces that entry with the
//! current drag target, so the **moved marker is the preview**. The transformed
//! geometry ghost for every hot-session drag mode is a separate overlay input
//! (`OverlayInputs::grip_ghost`, built by `grip_ghost_overlay`); this module
//! still draws only hollow squares.
//!
//! **Grip interaction is not part of this module.** Hit testing, dragging,
//! snapping and the commit/transaction path belong to `crate::grips` and the
//! host; nothing here reads input, mutates the database or opens a transaction.
//!
//! ## Shape and size
//!
//! The marker is a **hollow square** (four short segments), deliberately *not*
//! the axis-aligned plus of the POINT marker
//! ([`point_marker_overlay`](super::point_marker_overlay)): a grip must never
//! read as a POINT entity marker, and the square silhouette is the AutoCAD grip
//! affordance.
//!
//! The square's side is the persisted grip size (`view.grip.size`, `GRIPSIZE`,
//! default `5` logical pixels) converted to world units through
//! [`grip_half_extent_world`] — the **one** derivation the press hit radius also
//! reads (`cad_host`'s `grip_at`). The marker is therefore exactly the region a
//! press can grab, and neither consumer owns a size rule of its own.

use super::preview::line_batch;
use super::*;
use crate::grips::grip_half_extent_world;
include!("grip_marker.rs");
include!("grip_marker_overlay.rs");
