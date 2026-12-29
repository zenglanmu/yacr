//! Hosted openings: `DOOR` / `WINDOW` / `OPENING` cut one opening into the
//! selected host body.
//!
//! `DOOR`/`WINDOW` are hosted in the **selected** wall: an `AcDb3dSolid`
//! carrying a `bim` block of category `wall`; its stored psets are the
//! command's only source for the baseline, thickness and height, so an opening
//! can never be placed against a guess. One command = one revision: the wall
//! body is replaced (boolean subtract), the leaf panel is inserted, and the
//! inserted entity's BIM identity is attached in the same transaction/undo step.
//!
//! `OPENING` is the leaf-less rectangular hosted opening. On a selected wall it
//! uses `<offset> <width> <height> <sill>` and marks the cut with a closed
//! `AcDbPolyline` rectangle on the wall's near face. On a selected floor/roof
//! slab (`OPENING FLOOR|ROOF <x> <y> <width> <depth>`) it cuts a vertical prism
//! through the slab thickness and marks the cut with a horizontal closed
//! polyline on the top face (in the `opening_slab` module). The bare form picks
//! the host-specific defaults from the selected host's BIM category. The marker
//! is a boundary, never a solid body filled into the hole.
//!
//! Non-rectangular wall openings are cut by the separate `OPENINGPROFILE`
//! command (circle, ellipse and arch profiles) and freestanding openings by
//! `OPENINGFREE`; non-rectangular slab hosts and general anchoring are not
//! modelled and stay pending.
//!
//! Everything is a named refusal before the kernel runs: not exactly one
//! selection, a non-host entity, a payload for another host kind, a missing
//! pset, an offset outside the host, or an opening larger than the host.

use super::*;

use cad_db::BimElement;
use cad_domain::{Body3d, BrepCurve, ObjectId, Point3, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingUndoRecord};
include!("opening_kind.rs");
include!("host_opening.rs");
include!("opening_footprint.rs");
