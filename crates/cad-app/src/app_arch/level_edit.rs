//! `LEVELEDIT`: move, rename or delete one native level datum.
//!
//! A native level is three rows created by [`super::Application::build_level`]:
//! a datum LINE carrying the BIM `level` element, a label TEXT
//! (`"<name> @ <elevation>"`), and the BIM `Level Data` psets. `LEVELEDIT`
//! updates those rows together, or removes all three, in **one revision and one
//! undo step**.
//!
//! # Level association
//!
//! Native architecture elements created at a level elevation carry a `Level`
//! pset (`Id` = the level entity id, `Name`, `BaseOffset`). Moving the level
//! translates every associated entity by the same delta (datum LINE/label, wall
//! bodies, slabs, columns, framing, room boundaries, hosted door/window leaves)
//! and updates the absolute psets that describe their base (`Dimensions.
//! BaseOffset`, `Identity Data.StartZ/EndZ`). Hosted openings are included even
//! when an older opening has no `Level` pset, by its `Opening Data.Host` link to
//! a moved wall.
//!
//! # Honest limits
//!
//! * Imported levels are `BimDefinition::Level` rows, not native datum entities;
//!   they are not `LEVELEDIT` targets and their imported preview geometry has no
//!   per-level transform.
//! * An element created **before** this association existed has no `Level`
//!   pset and does not follow a later level move.
//! * `DELETE` refuses a level with associated components (`leveledit.in_use`),
//!   like Revit refusing to delete a level in use.
//! * The label is resolved by its exact `"<name> @ <elevation>"` text. A label
//!   the user edited by hand is not found (`leveledit.label_missing`).
//! * `NAME` refuses a name already used by another level (case-insensitive).

use super::*;

use cad_db::DrawingDatabase;
use cad_domain::EntityId;
use std::collections::HashSet;
include!("level_pset.rs");
include!("edit_level.rs");
