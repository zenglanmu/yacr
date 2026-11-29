//! EXPLODE edit command (ADR 0016 decision G).
//!
//! EXPLODE runs on the **current selection** with no extra prompt (AutoCAD asks
//! nothing else), carries no typed parameter and captures no point, Work-only,
//! and commits **one transaction with one undo step**: the sources are deleted
//! and their decomposed children are inserted. The whole command is
//! **all-or-nothing** — a refusal writes nothing and never partially succeeds.
//!
//! ## Decomposition (one level at a time)
//!
//! * **`Polyline` → straight segments + arcs.** Each segment is a LINE; each
//!   bulge segment is recovered as an ARC through
//!   [`cad_geometry::bulge_arc_geometry`] (the single arc-recovery
//!   implementation), in the polyline's own plane
//!   ([`cad_geometry::polyline_plane_normal`], the same normal the tessellator
//!   uses). Polyline **width is not modelled at all**, so nothing is discarded
//!   here (it was already lost at import).
//! * **`Insert` → its direct block members (exactly one level)**, with the
//!   placement transform **baked in** through the existing [`transform_geometry`]
//!   surface. A member that is itself a block reference (a nested INSERT) **stays
//!   a block reference**: only the placement is composed into its transform, and
//!   its contents are produced only by exploding that reference again —
//!   AutoCAD's "remove one grouping level at a time". Because the walk never
//!   descends into a member's block definition, no cycle stack or depth cap is
//!   needed: a self-referential block exploded once simply yields the
//!   self-reference again. Members keep their **own block-definition layers**
//!   (AutoCAD consistent). A nested block reference keeps its own attribute
//!   value list; the exploded reference's **own** values are not converted —
//!   `BURST` is the command whose contract is to turn them into `TEXT`.
//! * **Non-uniformly scaled INSERT → the deterministic subset.** AutoCAD warns
//!   that the result may be unexpected; instead of refusing the whole reference,
//!   every member with an **exact** image under the composed transform is placed.
//!   A `Circle`/`Arc`/`Ellipse` member whose image is an ellipse/elliptical arc
//!   is converted to the domain's exact `Ellipse` representation (see
//!   [`affine_conic_image`]). Any other member (a sheared `Text`, a polyline with
//!   bulge arcs, a `Shape`/`Opaque`/`Compound`) is a **named refusal that lists
//!   the member id and kind**, and the whole command writes nothing.
//! * **`Dimension` → its derived display children.** The dimension loses
//!   associativity and becomes real entities: extension/dimension lines as
//!   `LINE`, the angular arc as `ARC`, the arrow triangles as `MESH` (the domain
//!   has no 2D-solid variant; AutoCAD's exact arrow kind is **NOT modelled**),
//!   and the measurement text as `TEXT`. Each child keeps the dimension's
//!   **layer, space and draw order**, then the source is deleted. The text is not
//!   decomposed further.
//! * **`MultiLeader` → leader lines + text.** Straight path segments and the
//!   dogleg become `LINE`, a spline path stays the exact `SPLINE` display child,
//!   arrowheads stay their triangle `MESH`, and the annotation text becomes
//!   `MTEXT` (`AcDbMText`). Children keep the source's layer/space/draw order.
//! * **`Compound` → every child (one level).** A hatch imports as a `Compound`
//!   whose children are the boundary loops **plus** the fill mesh and pattern
//!   polylines, so decomposing to loops only would be a **silent loss**; all
//!   children are produced. This is a deliberate divergence from AutoCAD's hatch
//!   explosion (whose product is unverified).
//!
//! ## Refusals (explicit, nothing written)
//!
//! * A selection with nothing decomposable, or any selected entity that is not a
//!   decomposable kind.
//! * `TEXT` / `SPLINE` / `SHAPE` / `OPAQUE` as **members** of an INSERT or
//!   compound (they are atomic display pieces, not decomposable further).
//! * `IMAGE` / `MASK` by **policy**: AutoCAD does not explode raster images
//!   (wording unverified); both **are** transformable, so this is a policy
//!   refusal, not the transform layer.
//! * A `Compound` carrying the legacy `AcDbDimension`/`AcDbTable`/
//!   `AcDbMultiLeader` type key (a real dimension/multileader uses its own
//!   semantic variant). `MTable` has no explosion model.
//! * A **MINSERT** (imports as `Compound(Insert…)`) and an **XREF** block
//!   reference: AutoCAD cannot explode either.
//! * A non-uniform INSERT member with no exact representation (named by member
//!   id and kind).
//!
//! `EXPLMODE` (`EXPMODE` in some Autodesk localizations, also reachable as the
//! typed `EXPLODE MODE 0|1` line and `SETVAR EXPLMODE 0|1`) is **session state**
//! read by this path: `1` (the default) decomposes the representable subset of a
//! non-uniform INSERT described above; `0` refuses every non-uniform INSERT by
//! name (`explode.expmode_off`) before any write. A uniform INSERT is unaffected.
//!
//! NOT IMPLEMENTED: exploding more than one level at once, colour / linetype /
//! lineweight changes, associative-array decomposition, attribute semantics, and
//! a 2D-solid arrow representation (arrows stay `MESH`).

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::EntityRenderAttributes;

mod explode_insert;
mod insert_similarity_tolerance;
mod push_display_child;
pub(crate) use explode_insert::{
    affine_conic_image, explode_compound, explode_dimension, explode_insert, explode_multileader,
};
pub(crate) use insert_similarity_tolerance::{
    explode_polyline, explode_source, next_explode_draw_order, polyline_segments, Produced,
    INSERT_SIMILARITY_TOLERANCE, STRAIGHT_BULGE,
};
pub(crate) use push_display_child::{
    child_refusal, policy_refusal, push_block_member, push_display_child, push_produced,
    refuse_compound_type_key,
};
