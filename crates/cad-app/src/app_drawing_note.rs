//! `DRAWNOTE`: one free-text annotation on the active paper sheet.
//!
//! The note is an ordinary paper-space TEXT entity on layer 0 (paper
//! millimetres, 3.5 mm text unless a `HEIGHT` is given), so it persists in the
//! `.ymodel`, undoes like any drawing entity and renders without a second model. An optional `ANGLE`
//! rotates the TEXT entity and, when present, the border rectangle about the
//! note insertion point (paper degrees, stored as radians); the border is still
//! sized from the unrotated text box. The leader line/arrowhead stay
//! axis-aligned in paper coordinates. An optional `JUSTIFY` aligns the TEXT
//! horizontally (`LEFT` is the legacy default): `CENTER` centers the border
//! estimate on `x`, `RIGHT` ends the border estimate at `x`; the leader still
//! starts at the note origin. An optional leader adds
//! a paper LINE from the note insertion point to a target point plus a two-leg
//! V arrowhead whose tip sits on that target (all in the same transaction).
//! An optional border adds an outline around the estimated text box (also in
//! the same transaction): the default `BOX` is four paper LINEs, while
//! `CIRCLE`, `TRIANGLE`, `HEXAGON`, `DIAMOND` and `PENTAGON` select the
//! matching paper outline (one ELLIPSE for the circle, closed LINEs for the
//! polygons). Its padding from the estimated text box is 1.0 mm unless
//! `PADDING <mm>` overrides it (`PADDING 0` puts the border tight on the text
//! box). The border shares the text rotation about `(x, y)`. There is no
//! background mask, symbol or associative attachment: those stay explicit
//! pending rows.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_domain::{
    EntityId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TextAlignH,
    TextAlignV, TextLineSpacing, DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_history::{drawing_patch, DrawingUndoRecord};
include!("note_height.rs");
include!("draw_note.rs");
