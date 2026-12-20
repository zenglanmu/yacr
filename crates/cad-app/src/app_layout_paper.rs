//! The 2026-11-11 paper-space write batch: `VPLAYER`, `MVSETUP`, `PSBSCALE`,
//! `PSTSCALE`.
//!
//! These four names used to be Wave 2 **named refusals** in
//! [`crate::app_extended_refusals`]. They are now real 2D paper-space features,
//! built only from APIs that already existed:
//!
//! * `VPLAYER FREEZE|THAW|RESET <layer,...> [<index>]` writes one viewport's
//!   [`cad_db::PaperViewport::layer_overrides`] (the same field `LAYVPI` writes,
//!   whose handler lives in `app_layout_layvpi`). `FREEZE` stores `true`,
//!   `THAW` and `RESET` remove the entry, and the global layer table is never
//!   touched. `VPLAYER REMOVEOVERRIDES [ALL|[<index>]]` clears every stored
//!   override of the active viewport, one explicit viewport, or all viewports
//!   of the active layout. The bare form is the read-only report. The index may
//!   also be written `[n]`, which is always the index (see
//!   [`split_viewport_index`]).
//! * `MVSETUP <rows> <cols> <scale>` builds a rows × cols viewport grid on the
//!   **active paper layout** with [`grid_viewports`] and writes it through
//!   [`cad_db::DrawingDatabase::set_layout_viewports`] — one validated layout
//!   patch, one revision and one undo step. The requested scale (a `VPSCALE`
//!   name, ratio or number, resolved by [`resolve_viewport_scale`]) is applied
//!   to every cell by setting the stored model-per-paper diagonal and keeping
//!   the cell centre as the view centre. This is the same **declared simple
//!   layout** `VPORTS` produces, now with a scale; it is not an AutoCAD Standard
//!   viewport configuration and the title-block/align/options prompts of the
//!   AutoCAD wizard are NOT IMPLEMENTED.
//! * `PSBSCALE` / `PSTSCALE` scale the **selection** by the active layout
//!   viewport's paper-space factor: block references get their placement
//!   transform post-multiplied by a uniform scale about their insertion point,
//!   and **every** text-bearing kind this build stores gets its text scaled —
//!   standalone `TEXT`/`MTEXT` (glyph height and MTEXT wrap width),
//!   `MULTILEADER` annotation text (height, width boundary and the style
//!   snapshot's height) and `TABLE` cell text (every cell height and the style
//!   snapshot's height). `PSBSCALE` owns block references plus the two compound
//!   annotation objects (`MULTILEADER`/`TABLE`); `PSTSCALE` owns the text kinds
//!   (`TEXT`/`MTEXT` plus the same two compound objects), so a standalone text
//!   entity is refused by `PSBSCALE` (`psbscale.not_block`) and a block
//!   reference by `PSTSCALE` (`pstscale.not_text`) — the two domains never
//!   overlap and neither silently ignores a selected kind. Both are one
//!   transaction / one undo step and write nothing else. The factor is **paper
//!   units per model unit** of that viewport (`0.01` at `1:100`, read from the
//!   same [`cad_representation::viewport_transform`] the display uses), so a
//!   model-sized object placed on the sheet becomes its paper-space size. A
//!   viewport that cannot be resolved exactly is refused by name rather than
//!   scaled by a guessed ratio.
//!
//! ## The "active viewport" of a paper layout
//!
//! This build has no viewport selection model. The active viewport of a layout
//! is therefore, in order: an explicit index when the command carries one, the
//! session's `VPMAX`-maximized viewport when it names this layout, else viewport
//! `0`. One rule, [`target_viewport_index`], shared by every command here, so
//! the four can never disagree about which window they act on.
//!
//! ## Typed arguments without a payload variant
//!
//! [`CommandPayload`] is closed outside this lane, so the typed argument forms
//! of `VPLAYER`/`MVSETUP` travel in [`CommandPayload::LayerWalk`] — the existing
//! `Vec<String>` token carrier — and each command parses and validates its own
//! grammar. A malformed shape is that command's `*.invalid_argument` refusal,
//! never a silent default.
//!
//! The command-line parser in `cad-ui-core` does not build those token lists
//! yet (it maps both selectors to a bare request), so a typed `VPLAYER FREEZE …`
//! line currently reaches the report form. That is a documented residual of the
//! out-of-scope parser lane, not a behaviour of this one.
//!
//! ## Work mode
//!
//! Every command here writes the drawing, so each write form refuses a Viewer
//! session with [`CadError::PermissionDenied`] (the bare `VPLAYER` report stays
//! Viewer-legal). `MVSETUP`/`PSBSCALE`/`PSTSCALE` are also declared Work-only in
//! the extended capability registry
//! ([`cad_app::ExtendedCommandId::requires_work_mode`]); the in-handler gate is
//! kept as the authority for the walk-in case (a payload that reaches the write
//! form through another route).

#![allow(unused_imports, unused_macros)]
use super::*;

#[path = "app_layout_annotation_scale.rs"]
mod annotation_scale;

use annotation_scale::scaled_annotation_text;

use cad_db::{DbEntity, DrawingDatabase};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_representation::{viewport_transform, ViewportState};

use crate::app_drawing::class_name;
use crate::app_layout::{layout_viewports, require_paper_space};
use crate::app_layout_geometry::{clip_center, grid_viewports, resolve_viewport_scale};
use crate::app_utility::require_none_payload;

mod app_layout_paper_mvsetup_max_viewports;
mod app_layout_paper_name_is_a_layer;
mod app_layout_paper_paper_selection;
pub(crate) use app_layout_paper_mvsetup_max_viewports::{
    argument_tokens, paper_factor, parse_grid_count, require_work, target_viewport_index,
    MVSETUP_MAX_VIEWPORTS,
};
pub(crate) use app_layout_paper_name_is_a_layer::{name_is_a_layer, resolve_vplayer_layer};
pub(crate) use app_layout_paper_paper_selection::{
    commit_entity_updates, error_detail, paper_selection, split_viewport_index, unchanged_outcome,
    VPlayerAction,
};
