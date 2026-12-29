//! `SHEETFORMAT <format> ALL`: migrate every drawing layout in one transaction.
//!
//! Each layout is recognised from its own drawn frame (`current_sheet_format`),
//! cleaned by the r162 rule and migrated to the target format; a layout already
//! clean at the target is skipped. A layout without any recognisable standard
//! frame refuses the whole command before any write. All migrated layouts share
//! one revision and one undo step, and the active space is left unchanged.

use super::*;
use crate::app_drawing_sheet::sheet_size;
use crate::drawing_title::{paper_text, DrawingTitleField};
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
include!("seg_border.rs");
include!("migrates_layouts.rs");
