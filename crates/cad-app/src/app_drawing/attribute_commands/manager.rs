//! `BATTMAN EDIT`, `BATTMAN REMOVE` and `BATTMAN APPLY`: the Block Attribute
//! Manager's definition-level writes and its Apply action.
//!
//! Both commands write **one** transaction / **one** revision / **one** undo
//! step through the database's combined block+entity path:
//!
//! * `BATTMAN EDIT` rewrites the definition's `tag`/`prompt`/`default_value`/
//!   `flags` (only the fields the payload names; `None` keeps the stored value).
//!   A **tag rename** additionally migrates every referencing `INSERT`'s stored
//!   `AttributeValue::tag` in the same batch — the stored value, placement,
//!   flags and layer are preserved. Values whose tag matches no current
//!   definition stay untouched and are reported (`battman.edit.unmatched_value`).
//!   `prompt`/`default_value`/flag changes live on the definition only; the
//!   references receive them through the real `ATTSYNC`, or through `BATTMAN
//!   APPLY` while the session's "Apply changes to existing references" switch
//!   is on.
//! * `BATTMAN REMOVE` deletes the definition member, updates the block row's
//!   member list and drops every referencing `INSERT`'s stored value for that tag
//!   in the same batch. The last attribute definition of a block is refused
//!   (`attribute.last_attribute`); a block with no attributes left would make the
//!   manager meaningless.
//! * `BATTMAN APPLY` propagates the block's current definitions to every
//!   referencing `INSERT` in one transaction / one undo step. Stored values are
//!   preserved (a tag rename already migrated them in `BATTMAN EDIT`), missing
//!   tags are materialized from the definition, constants take the definition's
//!   default, a `locked_position` placement is kept and a stale value with no
//!   current definition is dropped and reported. `ATTSYNC` deliberately ignores
//!   the session switch.
//!
//! A `constant` definition refuses a tag or mode change (`attribute.constant_tag`
//! / `attribute.constant_mode`) before any write, matching the reference
//! manager's disabled Tag/Mode controls. Every refusal happens before the
//! combined write, so the block table, references, allocators and revision are
//! left untouched.

use super::*;
use cad_db::BlockDefinition;
use cad_domain::AttributeDefinition;
include!("block_row.rs");
include!("apply.rs");
