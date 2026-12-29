//! `DRAWVIEW` copies only top model geometry: model-space entities on the
//! drawing-copy layers written by earlier `DRAWVIEW` (`VIEW_*`), `SECTIONVIEW`
//! (`SECTION_*`, `CUTMARK_*`) and `DETAILVIEW` (`DETAIL_*`, `DETAILMARK_*`)
//! runs are excluded (ASCII case-insensitive prefix), so view/section/detail
//! copies are never projected again into a new view. Ordinary user layers
//! (`0`, custom names, `SKETCH`, `DATUM_*`) stay eligible.
//!
//! A `SECTIONVIEW` or `DETAILVIEW` adds a second viewport to its sheet, so the
//! follow-up `DRAWVIEW` runs on a `NEWSHEET` sheet of the same document: the
//! copy-layer filter is document-wide, not per sheet.

use super::view_curves_helpers::*;
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId};
include!("drawview_after.rs");
include!("drawview_display.rs");
