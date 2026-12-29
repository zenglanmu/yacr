//! `HOLE ... THREAD M3x0.35|M4x0.5|M5x0.5|M6x0.75|M8x1|M10x1.25|M12x1.25|
//! M14x1.5|M16x1.5|M18x1.5|M20x1.5` standard metric fine thread contracts, plus
//! the r163 unified inch UNC/UNF contracts (`1/4-20`..`5/8-11`, the same
//! `METRIC_THREADS`/`INCH_THREADS` host tables, tap-drill check and cosmetic
//! circle path).
//!
//! The host resolves the fine designation against the same `METRIC_THREADS`
//! table in `app_hole/thread.rs` as the coarse names, requires the main hole
//! `diameter` to equal the fine designation's tap-drill diameter within `1e-6`
//! (`hole.thread_standard` otherwise, before the nominal/diameter checks and
//! with zero writes), and keeps the cosmetic-circle path unchanged: radius
//! `nominal / 2`, `hole.thread` diagnostic carrying the nominal, one revision
//! and one undo. The real kernel is not linked here.

use super::*;
use cad_domain::{Point3, SemanticGeometry};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{hole_fixture, hole_fixture_with, run_hole, select, stored_shell_id, BODY};
include!("hole_fine.rs");
include!("hole_inch.rs");
