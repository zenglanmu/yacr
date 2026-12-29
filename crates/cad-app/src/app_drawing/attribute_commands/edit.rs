//! `ATTEDIT` / `-ATTEDIT` / `EATTEDIT` / `ATTIPEDIT` / `GATTE`: value edits.
//!
//! One shared core resolves the block's definitions and then writes the named
//! tags on the requested references. The selectors differ only in **which**
//! references they reach and whether a text-placement override is admitted:
//!
//! | selector | references | placement |
//! | --- | --- | --- |
//! | `ATTEDIT` | exactly one selected direct `INSERT` | value only |
//! | `ATTIPEDIT` | exactly one selected direct `INSERT` | value only |
//! | `EATTEDIT` | one or more selected direct `INSERT`s | value + text options + properties |
//! | `-ATTEDIT` | every `INSERT` of the block (`AllInstances`) | value only |
//! | `GATTE` | every `INSERT` of the block (`AllInstances`) | value only |
//!
//! Tag identity is ASCII case-insensitive. A tag absent from the definition is
//! `attribute.unknown_tag`; a `constant` definition is `attribute.constant`; a
//! **position** override on a `locked_position` definition is
//! `attribute.locked_position` (the value and the other text options stay
//! editable). An unknown text style is `attribute.unknown_style`; a value on a
//! locked layer (or moved onto one) is `attribute.layer_locked`. Every refusal
//! happens before any row is written.

use super::*;
use crate::property_value::{parse as parse_property, LinetypeTarget, PropertyValue};
use cad_domain::EntityLineType;
include!("edit_targets.rs");
include!("selected_references.rs");
