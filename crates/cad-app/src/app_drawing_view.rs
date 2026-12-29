//! `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|ISO|DIMETRIC|TRIMETRIC|STANDARD`: one
//! projected orthographic/axonometric view on the drawing sheet (`STANDARD`
//! writes three).
//!
//! A paper viewport's stored transform is an axis-aligned paper→model map; the
//! representation layer explicitly refuses rotation/shear. A front/right view
//! therefore cannot be a rotated camera. This bounded command instead writes
//! **projected copies** of the model geometry onto a dedicated layer (rotating
//! model space about X or Y so the requested plane is the paper plane) and adds
//! a second paper viewport that shows only that layer. The original sheet
//! viewport freezes the new layer, so the two views do not overlap.
//!
//! The copies are ordinary model entities on a `VIEW_FRONT`/`VIEW_RIGHT` layer
//! and persist in the `.ymodel`; they do **not** update when the source model
//! changes (no associative drawing views). An exact `Body3d` is not copied as a
//! 3D body: `app_drawing_view_body` expands the deduplicated exact B-rep edges
//! (`Line`/`Circle`/`Arc`) into temporary model rows, which are then projected
//! like any other source curve (no hidden-line removal, no `Unsupported` edges,
//! no display-edge fallback for `Unavailable` bodies). The source scan only
//! takes top-model entities: model-space rows on the application-owned drawing-copy layers
//! (`VIEW_*`, `SECTION_*`, `DETAIL_*`, `DETAILMARK_*`, `CUTMARK_*`, ASCII
//! case-insensitive prefix) are excluded, so an earlier `DRAWVIEW`,
//! `SECTIONVIEW` or `DETAILVIEW` copy is never projected again into a new
//! view. Section/detail views and annotation editing remain explicit pending
//! rows.

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_sheet::{layout_view_region, standard_view_clips, two_band_split};
use crate::app_drawing_view_body::{
    push_source_expansion_diagnostics, view_source_entities_with_stats,
};
use crate::app_drawing_view_curves::{copy_type_key, project_geometry};
use crate::*;

use cad_db::{
    DbEntity, DrawingDatabase, Layer, LayerAttributes, LayerRow, Layout, LayoutRow, PaperViewport,
};
use cad_domain::{EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, Transform3};
use cad_history::{drawing_patch, layer_patch, layout_patch, DrawingPatch, DrawingUndoRecord};
include!("view_scale.rs");

impl Application {}
include!("draw_view.rs");
include!("draw_standard.rs");
