//! Layout viewport objectification (minor 63): a `PaperViewport` row and its
//! `AcDbViewport` frame entity are one lifecycle unit.
//!
//! `MVIEW`/`VPORTS` create the frame entity in the same combined write as the
//! layout row (one revision, one undo step); replacing or removing a viewport
//! deletes the frame it owned; `LAYOUT COPY` clones linked frames under fresh
//! ids. The `cad-db` write validates the 1:1 link (existing entity, type
//! `AcDbViewport`, same paper space, never shared) on every path.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::app_drawing::{layout_row, next_transaction_id};
use cad_db::{DbEntity, DbObject, DrawingDatabase, Layout, LayoutRow, PaperViewport};
use cad_history::{drawing_patch, layout_patch, DrawingPatch, DrawingUndoRecord};
use std::collections::{BTreeMap, BTreeSet};
include!("viewport_locked.rs");
include!("publish_layout.rs");
