//! HATCHEDIT in **paper layouts** (AutoCAD 2026).
//!
//! The edit path treats a paper-layout hatch like a model-space one: the target
//! and every boundary source must live in one space (model space or one
//! `LayoutId`), each run is one transaction / one undo step, and a mixed
//! model/paper selection is the named `hatchedit.space_mismatch` refusal that
//! writes nothing. A block-definition row is `hatchedit.block_space`.

#![allow(unused_imports, unused_macros)]
use super::hatch::{circle, run, square, undo_depth, user_defined};
use super::*;

use crate::HatchEditOption;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
include!("hatchedit_paper.rs");
