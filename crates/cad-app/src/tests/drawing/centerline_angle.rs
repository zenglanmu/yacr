//! `CENTERLINE` on two non-parallel LINEs: deterministic angle bisector on the
//! model, paper and view-copy paths. Parallel (including anti-parallel and
//! collinear) pairs keep the historical `midway_parallel_line` geometry/errors;
//! non-parallel pairs intersect in the XY plane and span the four endpoint
//! projections onto `normalize(u1 + u2)`. The `EXTENSION`/`GAP` option semantics,
//! layer/draw-order rules, one-transaction undo and `centerline.applied` message
//! stay on the old shared paths.

#![allow(unused_imports, unused_macros)]

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout};
include!("non_parallel.rs");
include!("paper_non.rs");
