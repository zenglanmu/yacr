//! Hidden-line removal for `DRAWVIEW <direction> ... HIDDEN`.
//!
//! This is an explicit partial capability: the five orthographic projected
//! directions (`FRONT`, `RIGHT`, `LEFT`, `BACK`, `BOTTOM`) and the three
//! axonometric directions (`ISO`, `DIMETRIC`, `TRIMETRIC`) accept `HIDDEN`,
//! the source is the stored display tessellation (the same geometry `MAKE2D`
//! classifies), and the result is two static copy layers:
//!
//! * `VIEW_<direction>` carries the visible runs;
//! * `VIEW_HIDDEN_<direction>` carries the occluded runs.
//!
//! Both layers are model-space LINE rows flattened to paper `z = 0`, in the
//! paper coordinates of `ViewAxes::from_direction` (axis-aligned views) or
//! `ViewAxes::from_view_rotation` (axonometric views; the `u`/`v`/depth rows of
//! `projection_rotation`, identical to the `DRAWVIEW` rotation's paper axes).
//! No display mesh fallback or exact B-rep
//! sampling is invented: the collection uses only top-model entities outside
//! the drawing-copy layers, exactly like the other projected-view sources.
//!
//! The command stays synchronous on purpose (the existing `DRAWVIEW` path has
//! no job/progress channel), so the HLR work is bounded by explicit fixed
//! budgets: candidate edges, occlusion triangles, edge x triangle pairs and
//! output segments. Any over-budget input is refused by name
//! (`drawing.view_hlr_budget`) before a layer, viewport or entity is written.
//! The hidden layer always references a `DASHED` linetype row. An existing row
//! whose name matches ASCII case-insensitively is reused unchanged (its actual
//! spelling is stored on the layer); otherwise a deterministic `DASHED` row
//! (dash 0.5, gap 0.25 drawing units) is created in the same transaction and
//! undo step as the hidden view. A plain `DRAWVIEW` never creates a linetype
//! row.
//!
//! `HIDDEN` is not associative. An optional `ROTATE <deg>` spins both the
//! visible and hidden copies about their combined pre-rotation bounds centre
//! and re-fits the view; the first `DRAWVIEW` still writes `VIEW_TOP` through
//! the historical exact projection path (including its body-expansion
//! diagnostics).

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_detail_curves::is_model_source_layer;
use crate::app_drawing_sheet::{
    layout_view_region, model_bounds, projected_view_clips, two_band_split,
};
use crate::app_drawing_view::{
    bounds_of, clip, fit_transform, fit_transform_scaled, freeze_layers_in_other_layouts,
};
use crate::app_drawing_view_body::{
    push_source_expansion_diagnostics, view_source_entities_with_stats, SourceExpansionStats,
};
use crate::app_drawing_view_curves::{copy_type_key, project_geometry};
use crate::app_drawing_view_hlr_rotation::rotate_hidden_copies;
use crate::app_drawing_view_more::{
    is_projected_view_layout, projected_view_layer_ids, refit_existing_viewport,
};
use crate::app_make2d::geom::{self, ViewAxes};
use crate::app_make2d::hlr;
use crate::*;
include!("max_hidden.rs");
include!("draw_view_hidden.rs");
