//! `DRAWSMARTDIM` and the shared drawing-item projection helpers; the bounded
//! `DRAWMODELITEMS` import lives in `app_drawing_items_model`.
//!
//! Each smart dimension is an ordinary paper-space annotation written in one
//! transaction / one undo step; it is **not associative** and does not update
//! when the model changes. A single selected model LINE/CIRCLE/ARC/ELLIPSE is
//! projected through the first supported view; a full model ELLIPSE whose
//! plane does not face that view uses the same projected SVD major axis as
//! `DRAWMODELITEMS` while keeping the true model diameter (an edge-on plane
//! keeps the old `drawsmartdim.not_in_view` refusal). A single selected copy row on
//! the viewport's displayed `VIEW_*`/`SECTION_*`/`DETAIL_*` layer is projected
//! through that copy layer's viewport and measured as the displayed copy. A
//! `DRAWVIEW ... HIDDEN` viewport's paired `VIEW_<dir>` + `VIEW_HIDDEN_<dir>`
//! layers count as that one view, so either layer maps through the same
//! viewport. Two selected LINEs are either two model lines (first supported
//! view) or two copies owned by one viewport (the same layer, or the two layers
//! of one HIDDEN pair); mixed model/copy pairs and copies from different views
//! are refused.

use crate::app_drawing::next_transaction_id;
use crate::app_drawing_sheet::{
    diameter_dimension_entities, ellipse_major_dimension_entities, invalid,
    linear_dimension_entities, plan_ellipse_major_dimension, plan_parallel_line_dimension,
    radius_dimension_entities, EllipseMajorPlanned, ParallelLinesPlanned,
};
use crate::*;
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{CadError, EntityId, ObjectId, Point3, SelectionRef, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};
include!("normal_faces.rs");

impl Application {}
include!("draw_smart.rs");
include!("draw_smart_angle.rs");
