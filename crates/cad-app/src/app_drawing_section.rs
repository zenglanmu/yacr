//! `SECTIONVIEW`: one planar section of a single body, drawn as paper geometry.
//!
//! A `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>]
//! [PATTERN ANSI31|ANSI32|ANSI37]`
//! cut line (model XY, axis-aligned) is the cutting plane of a section view. The bounded slice
//! sections **one axis-aligned body's display bounds**: the plane must cross
//! the body, and the view is the resulting rectangle (horizontal span of the
//! body perpendicular to the cut, vertical = Z) with a bounded parallel hatch.
//! The optional `ANGLE <deg>` sets the hatch direction in degrees; the angle is
//! normalized to `[0, 180)` (a direction and the same direction + 180° are the
//! same line family). The optional `SCALE <factor>` multiplies the hatch
//! spacing (`None` = 1.0, and only 1.0 keeps the historical 45° hatch
//! coordinates exactly). Omitting the angle or giving 45 with scale 1 keeps
//! the historical 45° hatch coordinates bit-for-bit. The optional
//! `VIEWSCALE <factor>` enlarges the section view on paper by `factor` about
//! the paper centre of its viewport clip: the stored paper->model linear part
//! is divided by `factor` and the paper centre maps to the same model anchor
//! (`None` or 1.0 keeps the automatic fit transform bit-for-bit). It changes
//! only the section viewport's `model_to_paper` transform, never the section
//! rectangle, hatch, label or parent cut marker. The optional
//! `PATTERN ANSI31|ANSI32|ANSI37` selects the hatch pattern: omitted or
//! `ANSI31` is the historical single family at the hatch angle, `ANSI32` is two
//! parallel dashed families at `3 * step` spacing (family 2 shifted by
//! `sqrt(2) * step` along the normal; dash = `step`, gap = `step / 2` aligned
//! to the global `t = p · direction` phase), and `ANSI37` adds the crossing
//! family at angle + 90°; the families share the 40-candidate-line cap and are
//! emitted family 1 first. The
//! rectangle and hatch
//! are ordinary model entities on a `SECTION_<n>` layer plus a second paper
//! viewport, so they persist and undo like any drawing geometry. The parent
//! view gets the static cut marker on a separate `CUTMARK_<n>` layer: the
//! extended cut line, two V arrowheads that point in the viewing direction,
//! and two paper labels projected from the cut ends. Both the `SECTION <L>-<L>`
//! label and the two cut-end labels use the next free section letter: every
//! `SECTION_<n>` copy layer a section viewport owns in the document (all
//! sheets) counts as one existing section, so the first section is
//! `SECTION A-A` and a later sheet does not restart the sequence (`SECTION
//! B-B`). User-created layers that merely share the `SECTION_` prefix never
//! count (see `app_drawing_view_letter_scope`). A document whose 26 letters
//! A-Z are already used is refused with `drawing.section_letter`. The marker is
//! plain geometry and never moves with the model.
//!
//! Explicit boundaries: stepped/offset and partial sections, hollow-cavity
//! sections, and associative updates are not implemented; the hatch is a fixed
//! line pattern capped at `HATCH_CAP` candidate lines (each ANSI32 candidate
//! line counts once regardless of its dash segments), not a hatch object. When
//! more candidate lines remain than the cap allows, the first `HATCH_CAP`
//! candidate lines are drawn and the command adds a
//! `drawing.section_hatch_truncated` diagnostic
//! after the `drawing.section_created` one.
//!
//! On a sheet that already carries one projected view (top + side), the
//! section joins the right column as a third viewport: the existing second
//! viewport keeps the right-top band, re-fitted from its own visible layers,
//! and the section takes the right-bottom band. A sheet with three or more
//! existing viewports is refused with `drawing.section_limit`; the historical
//! single-viewport layout (top + the full right band) is unchanged.

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_section_hatch::{section_hatch, HATCH_CAP};
use crate::app_drawing_sheet::{detail_band_split, layout_view_region, two_band_split};
use crate::app_drawing_view::{clip, fit_transform};
use crate::app_drawing_view_letter_scope::{is_section_view_copy, next_section_letter};
use crate::*;

use cad_db::{
    DbEntity, DrawingDatabase, Layer, LayerAttributes, LayerRow, Layout, LayoutRow, PaperViewport,
};
use cad_domain::{
    EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TextAlignH, TextAlignV,
    TextLineSpacing, DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_history::{drawing_patch, layer_patch, layout_patch, DrawingPatch, DrawingUndoRecord};
include!("section_hatch.rs");
include!("section_view.rs");
