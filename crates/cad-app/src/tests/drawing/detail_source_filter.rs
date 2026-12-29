//! `DETAILVIEW` copies only top model geometry: model-space entities on the
//! drawing-copy layers written by earlier `DRAWVIEW` (`VIEW_*`), `SECTIONVIEW`
//! (`SECTION_*`, `CUTMARK_*`) and `DETAILVIEW` (`DETAIL_*`, `DETAILMARK_*`)
//! runs are excluded (ASCII case-insensitive prefix), so view/section/detail
//! copies are never re-copied into a later detail view. Ordinary user layers
//! (`0`, custom names, `DATUM_*`) stay eligible.

use super::view_curves_helpers::*;
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId};
include!("detail_after.rs");
include!("copy_layer.rs");
