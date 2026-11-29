//! `MLEDIT` / `-MLEDIT`: the **two-LINE subset** of multiline editing.
//!
//! ## Why a subset
//!
//! This build has no stored `AcDbMline` vertex/join model: `MLINE` creation
//! writes **two independent `LINE`s** at the style spacing
//! ([`super::draw2_batch::Application::mline`]), and an imported `AcDbMline` arrives as
//! one `Compound` entity whose per-element polylines carry no editable vertex
//! list. Everything AutoCAD's MLEDIT dialog expresses with caps, miters, joins,
//! fill and vertex add/remove therefore has no representation here.
//!
//! What *is* representable is the geometric clean-up of two lines at their
//! intersection, plus opening and breaking them. The current selection is the
//! object input (exactly two `LINE`s, in model space); the typed payload only
//! names the option and the pick point(s).
//!
//! ## The four clean-up spellings
//!
//! `MERGE`, `CLOSED`, `CROSS` and `TEE` all run the one representable clean-up:
//! each selected line's endpoint **nearest** the computed intersection is moved
//! onto it. A line that stops short is extended; a line that crosses the
//! intersection is trimmed back to it (the shorter overhang is removed). The
//! requested spelling is echoed in the report, and `mledit.residual` states what
//! the model cannot draw. Parallel (or coincident) lines have no single
//! intersection and are refused (`mledit.parallel`).
//!
//! ## OPEN
//!
//! `OPEN` splits **both** crossing lines at the intersection, so each line
//! becomes two `LINE`s. The two-LINE model carries no multiline width, so the
//! opened gap is zero-width; that is the declared residual (AutoCAD leaves a
//! gap the width of the multiline). The intersection must lie strictly inside
//! both segments (`mledit.open_range`).
//!
//! ## BREAK
//!
//! `BREAK <x1> <y1> <x2> <y2>` removes the band between the two picked points
//! from **two parallel lines**: each line is replaced by the two open segments
//! on either side of the band. Non-parallel lines are refused
//! (`mledit.break_parallel`) and so is a band that does not cut both lines
//! strictly inside their extents (`mledit.break_range`). The band is applied
//! through the picked points' projections onto each line, so it is perpendicular
//! to the pair's common direction, exactly like a multiline break.
//!
//! ## Write discipline
//!
//! Clean-up and OPEN/BREAK each stage **one transaction / one undo step**.
//! A clean-up that moves nothing opens no transaction and reports
//! `mledit.unchanged` (never a silent empty success). Refusals are named
//! (`mledit.<reason>`) and happen before anything is staged.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_extended_w9_reports::text_explode::{replace_entities, ProducedEntity};
use crate::command_payload::MlEditMode;
use cad_db::DbEntity;
use cad_geometry::{cross, dot, scale, sub};

mod mledit_eps;
mod resolve_line;
pub(crate) use mledit_eps::{invalid, residual, unsupported, SelectedLine, MLEDIT_EPS};
pub(crate) use resolve_line::{line_intersection, resolve_line, strictly_inside, trim_or_extend};
