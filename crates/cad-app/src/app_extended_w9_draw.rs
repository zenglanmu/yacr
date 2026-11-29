//! Wave 9 **2D draw/modify** handlers for the extended command batch.
//!
//! Two names are real 2D edits that reuse the shared create funnel:
//!
//! * `BLEND` builds one cubic `Spline` between the nearest ends of two open
//!   `LINE`/`LWPOLYLINE`/`ARC` entities. The end tangents come from the source
//!   curves; the two inner control points sit one third of the gap along those
//!   tangents (a declared rule, not an AutoCAD-verified construction).
//! * `BREAKLINE` builds one open `LWPOLYLINE` whose middle carries a zigzag
//!   break symbol between the two picked points (also a declared symbol rule).
//!
//! `ARRAY`, `-ARRAY` and `ARRAYCLASSIC` are **routers**: a typed
//! `ArrayRect`/`ArrayPolar` payload re-dispatches to the existing
//! `ARRAYRECT`/`ARRAYPOLAR` planner. With no payload they report the available
//! planners instead of inventing an array.
//!
//! `ARCTEXT` is a real 2D edit: the current selection supplies exactly one `ARC`
//! and at least one `TEXT`/`MTEXT`, and each character of the text is placed as
//! its own `TEXT` at an equal angular step along the arc, rotated to the local
//! tangent. **Representation divergence** (deliberate, documented): this build has
//! no `ARCTEXT` object, so the result is *one TEXT entity per character* rather
//! than a single arc-attached annotation; the arc itself is kept, the text sources
//! are consumed, and the whole edit is one transaction / one undo step.
//!
//! Everything else is a stable named refusal: this build has no multileader
//! alignment/edit collection, tolerance-object or arc-length dimension model, and
//! `CAL` has no expression evaluator. A refusal writes nothing, bumps no revision
//! and records no history.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::class_name;
use crate::app_extended_w9_reports::text_explode::{replace_entities, ProducedEntity};
use crate::app_reports_ext::{diagnostic, report_outcome};
use crate::app_utility::require_none_payload;
use cad_db::DbEntity;
use cad_domain::{EntityId, TextAlignH, TextAlignV};
use cad_geometry::{add, cross, length, normalize, scale, sub};
use cad_representation::sanitize_text;

mod document_drawing;
mod eps;
mod extended_w9_draw;
pub(crate) use document_drawing::{
    arc_point, arc_tangent, document_drawing, invalid, nearest_ends, normalize_angle,
    open_endpoints, reason, resolve_selected, unsupported, OpenEnds,
};
pub(crate) use eps::{EPS, MAX_ARCTEXT_CHARS};
