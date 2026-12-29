//! `SECTIONVIEW ... PATTERN ANSI31|ANSI32|ANSI37`: the hatch pattern extension.
//!
//! Omitted `pattern` and explicit `ANSI31` keep the historical single-family
//! hatch geometry, row order and diagnostics bit-for-bit. `ANSI32` draws two
//! parallel dashed families in the hatch direction (normal spacing `3 * step`,
//! the second family shifted along the normal by `sqrt(2) * step`; each
//! candidate line splits into dashes of `step` with gaps of `step / 2`);
//! `ANSI37` draws the historical family 1 first and the crossing family at
//! `angle + 90°` second. Both extra patterns share the 40-candidate-line cap
//! and truncate family 2 first; the outline, label, cut marker, viewports,
//! revision and single-step undo stay unchanged.

use super::*;
use crate::tests::inquiry::app_from_builder;
use crate::SectionPattern;
include!("omitted_explicit.rs");
include!("ansi37_caps.rs");
