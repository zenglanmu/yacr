//! `DIMSPACE` — re-space selected **linear/aligned or angular** dimensions at an
//! equal row pitch (AutoCAD 2026).
//!
//! ## Input and spacing rule
//!
//! AutoCAD's `DIMSPACE` prompts "Select base dimension", "Select dimensions to
//! space", then "Enter value or [Auto] <Auto>". This build implements the
//! **selection-based** form (the first selected dimension is the base, the rest
//! are targets in **pick order**) plus the two spacing rules as a typed payload:
//!
//! * [`crate::CommandPayload::None`] or [`crate::CommandPayload::DimSpace`] with
//!   `None` is **Auto**: the row pitch is **twice the base dimension's style
//!   text height** (`DimensionGeometry::style().text_height`, i.e. the resolved
//!   `DIMTXT` snapshot). It is **not** the base measurement. A base whose style
//!   text height is not finite/positive is refused by name
//!   (`dimspace.style_height`); no value is invented.
//! * [`crate::CommandPayload::DimSpace`] with `Some(0.0)` **aligns** the
//!   targets: every target is placed on the base dimension line (linear) or at
//!   the base arc radius (angular).
//! * [`crate::CommandPayload::DimSpace`] with `Some(distance > 0)` is an
//!   **explicit** spacing. A negative/non-finite value is `dimspace.bad_spacing`.
//!
//! Only linear/aligned dimensions (one family) or angular dimensions (the other
//! family) can be spaced together; mixing the families, or selecting a
//! radial/ordinate dimension, is `dimspace.kind`. Angular targets must be
//! **concentric** with the base (same vertex) or the command refuses by name
//! (`dimspace.not_concentric`).
//!
//! The interactive prompts themselves are **NOT IMPLEMENTED**. The spacing
//! payload is the command-line input channel; the current selection is the whole
//! object input, exactly like `MATCHPROP`/`JOIN`. Associative reflow is **NOT
//! IMPLEMENTED** (no dimension is re-associated with its measured geometry), and
//! the interactive live preview is absent.
//!
//! ## Construction
//!
//! ### Linear/aligned family
//!
//! The base's measured geometry and dimension line define the stacking normal
//! exactly as `DIMBASELINE` does: `n̂ = ±rot90(base.rotation)`, signed **away from
//! the base's measured geometry** (`dot(base.location − midpoint(base.first,
//! base.second), n̂) > 0`). A zero dot product leaves the side **undecidable**, and
//! the command refuses (`dimspace.undecidable_normal`) instead of guessing. For
//! an **aligned** base the rotation is derived from its measured segment
//! (`atan2(second − first)`, the same direction `DimensionGeometry::synthesized`
//! uses); a degenerate segment keeps the fixture's `+X` rotation.
//!
//! Target `i` (`i = 1..=N` in pick order) keeps its **own** `first`, `second`,
//! kind (rotated `Linear { rotation }` or `Aligned`), rotation/style snapshot and
//! text override; only its dimension line moves to
//! `base.location + n̂ · (i · spacing)` (or exactly `base.location` when aligning),
//! and the whole entity is re-synthesized through the shared
//! [`DimensionGeometry::synthesized`] (so the measurement, the formatted text and
//! the display are recomputed — there is no second geometry path). The base
//! itself is never rewritten.
//!
//! ### Angular family
//!
//! The base vertex is the explicit `Angular3Pt` vertex, or the intersection of
//! the two infinite lines for `Angular2Ln`. The base radius is
//! `|arc_point − vertex|`; the radial direction is `normalize(arc_point − vertex)`.
//! Target `i` keeps its own definition points and arc sector, and only its
//! `arc_point` moves to `vertex + direction · (base_radius + i · spacing)` (or to
//! `base_radius` when aligning). Concentricity is checked before anything is
//! staged.
//!
//! ## Refusals (all before any write, all named)
//!
//! | code | meaning |
//! | --- | --- |
//! | `dimspace.payload` | a payload that is not `None`/`DimSpace(Option<f64>)` |
//! | `dimspace.selection` | fewer than two selected objects |
//! | `dimspace.not_addressable` | another document's ref, a block-instance member or a sub-element |
//! | `dimspace.target_missing` | the referenced entity does not exist |
//! | `dimspace.space` | an entity is not in model space (paper-space layout is not addressable) |
//! | `dimspace.not_dimension` | a selected object is not a `DIMENSION` entity |
//! | `dimspace.kind` | a radial/ordinate dimension, mixed linear/angular families, or a degenerate/parallel angular base |
//! | `dimspace.style_height` | Auto cannot resolve a finite positive base style text height |
//! | `dimspace.not_concentric` | an angular target's vertex differs from the base's |
//! | `dimspace.bad_spacing` | the explicit spacing is non-finite/negative |
//! | `dimspace.undecidable_normal` | the base dimension line lies on its measured geometry |
//!
//! ## Write and no-op
//!
//! Every changed target is staged with one `update_entity` in **one transaction /
//! one undo step**; a target already sitting on its row is not staged. When no
//! target moves (including an all-rows-already-identity run), the command opens
//! **no** transaction, records no history and reports `dimspace.unchanged`
//! (never a silent empty success). Success reports `dimspace.applied` with the
//! number of moved dimensions. Work-only.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DrawingDatabase};

mod min_dimspace_extent;
mod stacking_normal;
pub(crate) use min_dimspace_extent::{
    invalid, unsupported, DimensionBase, SpaceTarget, MIN_DIMSPACE_EXTENT,
};
pub(crate) use stacking_normal::{
    angular_base, dimension_kind_name, expect_dimension, line_intersection_xy, linear_points,
    points_equal, points_equal_xy, resolve_dimension, stacking_normal,
};
