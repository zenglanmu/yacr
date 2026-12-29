//! The `blocks`, `groups` and `images` projections of the frozen wire.
//!
//! Three classic-UI panels read authoritative data only:
//!
//! * `blocks` is one row per drawing block definition (`BlockDefinition`), with
//!   the stored name/base-point metadata when the drawing has it. An unnamed
//!   definition keeps `name`/`basePoint` `None`; no zero base point is invented.
//! * `groups` is one row per persisted [`cad_db::GroupRow`] (`tables/groups.json`),
//!   with its ordered member entity ids. Groups are document data and are
//!   imported/exported as `AcDbGroup`; the wire keeps the historical member shape
//!   with an empty instance path, because a group stores directly addressable
//!   entity handles, not block-instance paths.
//! * `images` is one row per `SemanticGeometry::Image` entity in any space.
//!
//! Nothing here mutates the drawing, the session or a preference; every field is
//! copied from the authoritative record.

use cad_domain::{ImageClip, SpaceId};
use serde::Serialize;
include!("cad_block.rs");
include!("level_row.rs");
