//! `BALLOON`, `DATUMFEATURE`, `GEOMTOL`, `SURFACEFINISH`, `HOLECALLOUT`: five
//! paper annotations on layer 0 (paper mm) at `draw_order = 810` (notes 800,
//! BOM >= 1000). Optional leaders add a paper LINE and two V arrowhead legs:
//! BALLOON 811..=813, DATUMFEATURE 821..=823, GEOMTOL 831..=833,
//! SURFACEFINISH 841..=843, HOLECALLOUT 851..=853 (SURFACEFINISH starts at the
//! underline left anchor `(x, y - 1.2)`; GEOMTOL at the frame edge, far edge
//! for an interior target; HOLECALLOUT starts at the text origin and has no
//! fixed 12 x 8 tail when a leader target is given). Shared leader geometry
//! lives in `app_drawing_symbols_leader`. They are ordinary `SemanticGeometry`
//! rows (persist/render/select/undo); no second model, associative link,
//! compound frame or symbol library.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_domain::{
    EntityId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TextAlignH,
    TextAlignV, TextLineSpacing, TransactionId, DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_history::{drawing_patch, DrawingUndoRecord};

use crate::app_drawing_symbols_balloon::{
    balloon_leader_rim, balloon_message, balloon_radius, write_balloon_shape,
};
use crate::app_drawing_symbols_leader::{paper_line_at, push_leader, SYMBOL_LEADER_MIN_DISTANCE};
include!("symbol_order.rs");

impl Application {}
include!("draw_balloon.rs");
include!("draw_surface.rs");
include!("annotation_text.rs");
