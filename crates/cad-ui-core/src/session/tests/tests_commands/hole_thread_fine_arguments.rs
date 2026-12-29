//! Typed-argument contracts for the standard metric fine `HOLE ... THREAD`
//! designations (`M6x0.75`..`M20x1.5` plus the r134 `M3x0.35`, `M4x0.5`,
//! `M5x0.5`, `M14x1.5`, `M18x1.5`; all three forms, case-insensitive
//! canonicalisation) and the r163 unified inch UNC/UNF names
//! (`1/4-20`..`5/8-11`, extended by r184 to `1-1/4-12`; the name carries the
//! nominal diameter, the host owns the tap-drill check), the r184 metric
//! names `M24`, `M24x2`, `M30`, `M30x2`, `M36`, `M36x3`, the r201 numbered
//! unified inch sizes `#4-40`, `#6-32`, `#8-32`, `#10-24`, `#10-32`, the
//! r266 BSPP `G1/8`..`G2`, r267 BSPT `R1/8`..`R2` and r268 NPT
//! `NPT1/8`..`NPT2` pipe names.

use super::super::super::*;
use cad_app::{HoleCounterbore, HoleCountersink, HoleInput};

use crate::session::commands::parse_hole_argument;
include!("hole_thread.rs");
include!("hole_thread_sharp.rs");
