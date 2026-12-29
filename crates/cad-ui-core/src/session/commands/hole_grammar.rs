//! The typed `HOLE <x> <y> <diameter> <depth|THROUGH>
//! [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal>]`
//! grammar, its `HOLE POINT <diameter> <depth|THROUGH> [...]
//! [THREAD <nominal>]` selected-sketch-point form and its `HOLE FACE <diameter>
//! <depth|THROUGH> [...] [THREAD <nominal>]` selected-planar-face form.
//! `THREAD` takes a positive numeric nominal diameter, one standard metric
//! coarse or fine thread name (`M3`, `M3x0.35`, `M4`, `M4x0.5`, `M5`,
//! `M5x0.5`, `M6`, `M6x0.75`, `M8`, `M8x1`, `M10`, `M10x1.25`, `M12`,
//! `M12x1.25`, `M14x1.5`, `M16`, `M16x1.5`, `M18x1.5`, `M20`, `M20x1.5`,
//! `M24`, `M24x2`, `M30`, `M30x2`, `M36`, `M36x3`), one unified inch
//! UNC/UNF thread name (`#4-40`, `#6-32`, `#8-32`, `#10-24`, `#10-32`,
//! `1/4-20`, `1/4-28`, `5/16-18`, `5/16-24`, `3/8-16`, `3/8-24`, `7/16-14`,
//! `1/2-13`, `1/2-20`, `5/8-11`, `3/4-10`, `3/4-16`, `7/8-9`, `7/8-14`, `1-8`,
//! `1-12`, `1-1/4-7`, `1-1/4-12`), one BSPP parallel pipe thread name
//! (`G1/8`, `G1/4`, `G3/8`, `G1/2`, `G3/4`, `G1`, `G1-1/4`, `G1-1/2`, `G2`),
//! one BSPT taper pipe thread name (`R1/8`, `R1/4`, `R3/8`, `R1/2`,
//! `R3/4`, `R1`, `R1-1/4`, `R1-1/2`, `R2`) or one NPT taper pipe thread name
//! (`NPT1/8`, `NPT1/4`, `NPT3/8`, `NPT1/2`, `NPT3/4`, `NPT1`, `NPT1-1/4`,
//! `NPT1-1/2`, `NPT2`). The BSPP `G`, BSPT `R` and NPT tables stay separate;
//! only the canonical slash/hyphen spelling is accepted (`R`/`r` and
//! `NPT`/`npt` case-insensitive), and none enters custom M/Tr parsing.
//! A custom metric thread `M<major>x<pitch>` (case-insensitive `M`/`m` and
//! `x`/`X`) or a custom metric trapezoidal thread `Tr<major>x<pitch>`
//! (case-insensitive `Tr`/`TR`/`tr` and `x`/`X`) is accepted when both numbers
//! are finite and positive, the pitch is smaller than the major diameter and
//! neither exceeds `HOLE_MAX_DEPTH`; its canonical name (`M7x1`,
//! `M7.5x1.25`, `Tr10x2`) is stored in `thread_standard` and the major
//! diameter in `thread_nominal`. The table check runs first, so a listed
//! standard keeps its table nominal. The host derives the custom tap-drill
//! diameter as `major - pitch`.
//! Standard names are matched case-insensitively; the canonical metric name
//! (uppercase `M`, lowercase `x`), the canonical inch name (number sign,
//! slash and hyphen kept), the canonical BSPP pipe name (uppercase `G`,
//! slash and hyphen kept), the canonical BSPT pipe name (uppercase `R`,
//! slash and hyphen kept) or the canonical NPT pipe name (uppercase `NPT`,
//! slash and hyphen kept) is stored in `thread_standard` and its nominal
//! diameter in `thread_nominal`.
//!
//! This module only checks the token shape and the numeric bounds the seam can
//! carry. The selection, the body's display bounds, whether the centre is
//! inside the body, the cross-value counterbore/countersink rules (wider than
//! the main hole, shallower than a blind hole), the `(0, 180)` degree cone
//! angle and the thread-nominal-must-exceed-the-main-diameter rule stay
//! command-level named refusals in `cad-app`. The `FACE` form takes the same
//! optional trailing options as `POINT`: at most one `CBORE`/`CSINK` pair
//! followed by an optional `THREAD <nominal>` pair, so a lone payload can never
//! carry both counterbore/countersink options (a directly built payload with
//! both stays `hole.counterbore_csink` at the host).

use cad_app::{HoleCounterbore, HoleCountersink, HoleInput};

use super::parse_signed_decimal;
include!("hole_selector.rs");
include!("parse_hole.rs");
