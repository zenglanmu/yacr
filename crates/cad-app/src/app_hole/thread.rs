//! `THREAD <nominal>`: the cosmetic thread decoration appended to a hole.
//!
//! The machining cut is unchanged. `THREAD <nominal>` appends one
//! **construction `CIRCLE`** in model space on the hole's top plane: the centre
//! is the hole centre at the hole's top `z` (the top display bound for the
//! explicit form, for `POINT` the point's `z` when strictly inside the body and
//! the body top otherwise, and the selected face centroid for the `FACE` form),
//! the radius is `nominal / 2` and the normal is world `+Z` (the circle lies
//! in the world XY plane). It is display/sketch metadata only: the existing feature
//! profile builders skip `render_attributes.construction` rows, so the circle
//! never contributes to a sketch profile, extrude, sweep or loft. The `.ymodel`
//! format already carries `render_attributes.construction` (minor 81), so no
//! schema or `FORMAT_MINOR` change is needed.
//!
//! Validation runs before selection or any kernel work. When `thread_standard`
//! names a standard thread — one of the 26 ISO metric coarse or fine
//! designations in [`METRIC_THREADS`] (`M3`..`M36x3`), one of the 23
//! unified inch UNC/UNF designations in [`INCH_THREADS`] (`#4-40`..`1-1/4-12`),
//! one of the 9 BSPP (ISO 228) parallel pipe designations in
//! [`PIPE_THREADS`] (`G1/8`..`G2`), one of the 9 BSPT (ISO 7-1 / BS 21)
//! taper pipe designations in [`BSPT_THREADS`] (`R1/8`..`R2`), or one of the
//! 9 NPT (ASME B1.20.1) taper pipe designations in [`NPT_THREADS`]
//! (`NPT1/8`..`NPT2`) — the name is resolved case-insensitively by
//! [`thread_standard`] (unknown or damaged strings are `hole.thread`) and the
//! main hole `diameter` must equal that standard's tap-drill diameter within
//! `1e-6` (`hole.thread_standard`). The BSPP `G`, BSPT `R` and NPT tables stay
//! separate: `G1/2` needs `19.0`, `R1/2` needs `18.5` and `NPT1/2` needs
//! `18.259`. Only the canonical slash/hyphen spelling is accepted, and
//! `R`/`r` and `NPT`/`npt` match case-insensitively.
//! Only then does the existing nominal validation run: a non-finite or
//! non-positive nominal (or one above [`HOLE_MAX_THREAD_NOMINAL`]) is
//! `hole.thread`; a nominal not larger than the main hole diameter is
//! `hole.thread_diameter`. The counterbore/countersink mouth diameter is not
//! the main hole diameter and does not enter that comparison: only
//! `thread_nominal > hole diameter` is required. A numeric `THREAD <nominal>`
//! has `thread_standard == None` and keeps the old checks (no tap-drill
//! validation).
//!
//! A designation absent from the standard tables is also resolved as a custom metric
//! thread `M<major>x<pitch>` (case-insensitive `M`/`m` and `x`/`X`) or a
//! custom metric trapezoidal thread `Tr<major>x<pitch>` (case-insensitive
//! `Tr`/`TR`/`tr` and `x`/`X`): both numbers are finite positive plain
//! decimals, the pitch is smaller than the major diameter and neither exceeds
//! [`HOLE_MAX_THREAD_NOMINAL`]. Its tap-drill diameter is `major - pitch`
//! (same `1e-6` tolerance and `hole.thread_standard` refusal), the main hole
//! must match it, and the payload's `thread_nominal` must be the
//! designation's major diameter within `1e-6` (`hole.thread` otherwise). The
//! canonical designation is `M<major>x<pitch>` / `Tr<major>x<pitch>` (prefix
//! `M` or `Tr`, separator `x` lowercase, trailing zeros dropped). The table
//! lookup runs first, so a listed standard keeps its own nominal and tap
//! drill.

use super::*;
use cad_db::{DbEntity, DbObject, EntityRenderAttributes};
use cad_domain::Revision;
include!("hole_max.rs");
include!("npt_threads.rs");
