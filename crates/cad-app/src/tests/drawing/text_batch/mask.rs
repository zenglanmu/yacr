//! `TEXTMASK` / `TEXTUNMASK` contract tests: the offset factor, the one modelled
//! mask kind, the per-text `*TEXTMASK-*` session group, re-run replacement and
//! the deletion rules (group first, estimated-bounds heuristic second).
//!
//! The mask entity is `SemanticGeometry::Mask { inverted: false }`
//! (`AcDbWipeout`). AutoCAD's `3dface` and `solid` mask types have **no entity
//! model** in this build (there is no 3DFACE / 2D SOLID entity), so they stay
//! named `Unsupported` refusals (`textmask.mask_type`) and are never aliased to a
//! wipeout.

use super::*;
include!("textmask_zero.rs");
include!("textunmask_drops.rs");
