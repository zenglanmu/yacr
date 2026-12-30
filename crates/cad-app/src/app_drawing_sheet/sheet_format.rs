//! `SHEETFORMAT <A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E> [ALL]`:
//! change the paper format of the active drawing sheet, or with `ALL` migrate
//! every drawing layout in the document.
//!
//! A sheet's paper format is not a stored layout field: the drawn frame is the
//! source of truth (`sheet_size`/`view_region`). This command recognises the
//! active sheet's format from the border LINE rows `create_sheet` wrote on
//! layer 0 in paper space: all four when the frame is complete, otherwise
//! whichever border template edges remain (see `current_sheet_format`). It
//! clears every standard template line of every sheet format (border, view-frame
//! and title block of the ISO A4 through A0 and ANSI_A through ANSI_E formats)
//! and writes the target format's template, so an overlapping or residual
//! standard frame never duplicates or survives the migration; non-template paper
//! lines are kept. For the eight anchored title-block TEXT rows (title, sheet,
//! scale, project, author, project number, client, issue date), the first row
//! at the old format's anchor (else the first row already at the target anchor,
//! else the first row at any standard anchor) becomes the field's one row at the
//! target anchor, and every other row at a standard format's anchor for that
//! field is deleted as stale.
//!
//! Every format's template geometry is generated from its exact paper width and
//! height: the 10 mm sheet border, the view-region frame at `(30, 60)` to
//! `(width - 20, height - 20)`, and a deterministic title block anchored to the
//! lower-right corner with its left edge at `width - 130`, right edge
//! `width - 10`, horizontal divisions at `y = 29` and `y = 48`, and vertical
//! division at `x = width - 130 + 63`. The title block therefore stays 120 mm
//! wide and 38 mm high on every format, including the ANSI formats. The ISO
//! A4-A0 coordinates and diagnostics are unchanged; ANSI_A is 279.4 x 215.9 mm
//! (distinct from A4's 297 x 210 mm), ANSI_B is 431.8 x 279.4 mm, ANSI_C is
//! 558.8 x 431.8 mm, ANSI_D is 863.6 x 558.8 mm and ANSI_E is 1117.6 x 863.6 mm.
//!
//! Text content is preserved verbatim (a custom title, the maintained
//! `SHEET n/N` page number, a custom scale). A field TEXT that no longer sits
//! at its old anchor (the user moved it) is not found and is left alone; a field
//! with no standard-anchor text at all is not moved and no new text is
//! fabricated. Existing model views, paper viewports and every other paper
//! entity keep their original coordinates: only the drawn standard template
//! lines migrate. `view_region` for the new format only affects views created
//! after the switch, and the migrated view-region frame lines bound the new
//! region.
//!
//! `SHEETFORMAT <current format>` is a zero-write no-op only when the sheet is
//! already clean: the layer-0 paper template lines are exactly the target's 14
//! segments (each once, no other standard format's line, no duplicate or
//! partial frame) and every title field has at most one TEXT on a standard
//! anchor and, when present, it sits at the target anchor. An overlapping,
//! duplicated, partial or stale-title sheet of the same recognised format is
//! cleaned by the same migration.
//!
//! One validated transaction, one revision and one undo step.
//!
//! `SHEETFORMAT <format> ALL` applies the same migration to every paper layout
//! in the document (layouts ordered by id). Each layout is recognised and
//! cleaned from its own `current_sheet_format`; a layout already clean at the
//! target is skipped. Any layout without a recognisable standard frame refuses
//! the whole command before any write. All layouts share one transaction, one
//! revision and one undo step; the active space is never changed, and the
//! command does not require an active paper sheet. A document with no layout
//! refuses with `drawing.no_sheet`.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::drawing_title::{anchor_matches, DrawingTitleField};
use crate::SheetFormat;
use cad_domain::{EntityId, LayoutId, ObjectId, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};
include!("paper_segment.rs");
include!("sheet_format_sheet.rs");
