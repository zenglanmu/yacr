//! Associative HATCH rebuild / degradation on boundary edits (S5 P0).
//!
//! [`append_hatch_updates`] is called by the single validated new-write path
//! (`apply_drawing_changes_combined` with `EntityGeometryCheck::NewWrite`)
//! **before** validation, so every
//! command that edits, moves, trims, deletes or explodes a boundary entity
//! through the shared transaction/write path gets the same dependent update —
//! no command carries its own hatch logic. The two parametric write paths that
//! rewrite bound element geometry directly (not through
//! `apply_drawing_changes_combined`), `apply_parametric_update` and
//! `set_active_configuration`, stage their derived geometry updates and call
//! this same hook before mutating, so a parameter/binding/config-driven
//! boundary change rebuilds or degrades an associated hatch in that same
//! revision and `ChangeSet`.
//!
//! The rules implemented here:
//!
//! * a hatch whose stored [`HatchAssociativity`] names a boundary entity whose
//!   geometry changed (or which disappeared) in this batch is rebuilt from the
//!   **post-batch** boundary entities. The rebuilt loops, plane, display and
//!   associativity are written as an ordinary `Update` of the same hatch entity
//!   in the **same transaction / revision / ChangeSet**;
//! * a boundary that is missing, no longer closed, or a rebuilt loop set the
//!   domain constructor rejects degrades the hatch: only the association record
//!   is cleared (`HatchAssociativity` = `None`) and the previously stored loops,
//!   plane, fill and display are kept verbatim — never a partial loop set;
//! * a hatch on a **locked or frozen** layer is skipped entirely and keeps its
//!   association; a boundary on an `off`/`frozen` layer is still rebuilt (the
//!   boundary layer's visibility does not break associativity);
//! * a hatch that is itself part of the batch (HATCHEDIT / ADDBOUNDARIES /
//!   ASSOCIATE / DISASSOCIATE / creation / deletion) is skipped: those paths
//!   already own the hatch row, so there is no duplicate write or recursion;
//! * a non-associative hatch (`assoc == None`) is never touched.
//!
//! Entity-row history replay uses `EntityGeometryCheck::RestoreStored` and is
//! therefore **not** run through the combined-write hook: undo/redo restore the
//! exact stored hatch before/after rows (the app layer records them in the same
//! undo step). Parametric replay swaps the parameter/binding patches and
//! replays through `apply_parametric_update`, whose derived geometry calls the
//! hook again; the rebuilt hatch is therefore derived from the restored rows
//! in the same undo step.
//!
//! Geometry conversion / stitching mirrors the HATCH creation path
//! (`cad-app::app_drawing::hatch_boundary`): a closed `Polyline`/`Circle`/full
//! `Ellipse` is one loop; `LINE`/`ARC` edges are stitched into one closed loop
//! within their association path by the same absolute `1e-6` world-unit
//! endpoint tolerance, with exact arc bulges `tan(sweep/4)`. A two-edge loop
//! that contains an arc splits one arc exactly in half (`tan(sweep/8)`
//! sub-bulges), matching the creation path's three-vertex minimum.
//!
//! # `HPGAPTOL` gap bridging (R61)
//!
//! The app layer mirrors the session `HPGAPTOL` onto the
//! [`DrawingDatabase::set_hatch_gap_tolerance`] field for the duration of the
//! command (default `0.0`; never serialized). [`append_hatch_updates`] takes
//! that value as an explicit argument and hands it to the stitcher, which
//! applies the **same** rule as HATCH creation: free endpoints (degree-one
//! nodes) of an associated `LINE`/`ARC` chain within `HPGAPTOL` are paired
//! greedily from the smallest gap up (ties by node index), each endpoint used
//! at most once, and every accepted pair becomes a straight bridge segment
//! (bulge `0`) with no source entity — a bridge is never an association source
//! and never becomes a drawing entity. A gap larger than `HPGAPTOL`, a bridged
//! loop the domain constructor rejects (self-intersecting/degenerate), or the
//! default `0.0` keeps the existing degradation: only the association record is
//! cleared, the stored hatch geometry is kept verbatim and the command outcome
//! reports `hatch.association_lost`. A successful rebuild still reports
//! `hatch.rebuilt`.

use std::collections::{BTreeMap, BTreeSet};

use cad_domain::*;

use super::DrawingDatabase;
use crate::entity::DbEntity;
use crate::math::{add, arbitrary_axis, cross, dot, length, scale, sub};
include!("stitch_tolerance.rs");
include!("stitch_edges.rs");

impl DrawingDatabase {
    /// Mirror the session `HPGAPTOL` value for the dependent HATCH rebuild hook.
    ///
    /// The value is transient command input, not persisted document state. A
    /// non-finite or non-positive value stores `0.0` (no bridging), matching the
    /// stitcher's own guard.
    pub fn set_hatch_gap_tolerance(&mut self, tolerance: f64) {
        self.hatch_gap_tolerance = if tolerance.is_finite() && tolerance > 0.0 {
            tolerance
        } else {
            0.0
        };
    }

    /// The transient `HPGAPTOL` gap tolerance used by the HATCH rebuild hook
    /// (`0.0` when the app layer never mirrored a positive session value).
    pub fn hatch_gap_tolerance(&self) -> f64 {
        self.hatch_gap_tolerance
    }
}
