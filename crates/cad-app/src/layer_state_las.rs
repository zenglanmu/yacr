//! Strict, bounded single-state `.las` codec (the 2022+ community-documented
//! `LAYERSTATEDICTIONARY` / `LAYERSTATE` text structure).
//!
//! # Supported shape
//!
//! One state per file, one group-code/value pair per two lines:
//!
//! ```text
//! 0   LAYERSTATEDICTIONARY
//! 0   LAYERSTATE
//! 1   <state name>
//! 91  <restore-property mask (raw 32-bit integer)>
//! 301 <description, may be empty>
//! 290 <raw space value, 0 or 1>
//! 302 <current layer name>
//! 8   <layer name>       \
//! 90  <state flags>       |
//! 62  <ACI colour>        |
//! 370 <lineweight>        | one block per captured layer
//! 6   <linetype name>     |
//! 2   <plot style name>   |
//! 440 <raw transparency>  /
//! ```
//!
//! # Deliberate limits
//!
//! * **Single state only.** A second `0 LAYERSTATE` block, unknown group codes,
//!   missing or reordered fields and trailing junk are refused with a stable
//!   code and the 1-based line number of the offending pair.
//! * **Encoding is UTF-8 text only.** A non-UTF-8 (ANSI/codepage) file is
//!   refused by name instead of being decoded lossily.
//! * **`LASF` content sniff.** A point-cloud LAS file that was renamed to
//!   `.las` starts with the `LASF` signature and is refused before any text
//!   parsing.
//! * **Unconfirmed fields stay raw.** The `290` space value is stored verbatim
//!   (`0`/`1`, never interpreted as a layout). The `440` transparency field is
//!   only accepted as `0` (the observed opaque default); any other value is
//!   refused instead of being guessed as an opacity. Exporting a layer whose
//!   opacity is not `1.0`, whose colour has no ACI index, or which is
//!   xref-dependent is refused for the same reason.
//! * **`90` flags** follow the documented bits: `1` off, `2` frozen, `4`
//!   locked, `8` plottable, `16` frozen in new viewports. Unknown bits are
//!   refused.

use std::fmt;

use cad_db::{LayerAttributes, LayerLineWeight};
include!("las_max.rs");
include!("encode_layer.rs");
