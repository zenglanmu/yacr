//! `DETAILVIEW` projected non-XY body curves (r203): a body CIRCLE/ARC whose
//! normal is not ±Z is sampled in the right-handed `arbitrary_axis(normal)`
//! frame and projected onto the model XY plane; adjacent `(x, y)` samples are
//! clipped by the existing detail boundary into LINE copies and counted once
//! by `drawing.detail_approx` when at least one chord survives. A full circle
//! is the 64-chord closed loop (65 points, last point set exactly to the
//! first); an arc follows its signed sweep with `ceil(|sweep| / 2π * 64)`
//! chords clamped to `2..=256` (`2π` is the 64-chord closed loop). An edge-on
//! circle/arc projects to a line and is still sampled and counted; a projected
//! curve wholly outside contributes nothing (no write, no curve count). XY
//! body circles/arcs (±Z normal, −Z arc re-framed) keep the r200 exact paths;
//! non-finite projected samples and degenerate normals are skipped.

use super::view_body_edges_helpers::*;
use super::view_curves_helpers::*;
use super::*;
use cad_domain::{BrepCurve, SemanticGeometry};
include!("edge_non.rs");
