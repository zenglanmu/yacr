//! `SECTIONVIEW ... PATTERN ANSI32`: dashed parallel hatch families.
//!
//! `ANSI32` keeps the two parallel families at `3 * step` normal spacing with
//! the second shifted by `sqrt(2) * step`, but each candidate line is split
//! into dashes of `step` separated by gaps of `step / 2` (the built-in `.pat`
//! `0.375 / .125 / -.0625` ratio). The dash phase is anchored at the pattern
//! origin via the global line parameter `t = p · direction` (including
//! negative `t`), clipped to the section rectangle, and the `HATCH_CAP` of 40
//! counts candidate lines rather than dash segments.

use super::*;
use crate::app_drawing_section_hatch::{section_hatch, HatchGeometry, HatchSegment, HATCH_CAP};
use crate::tests::inquiry::app_from_builder;
use crate::SectionPattern;
include!("ansi32_zero.rs");
include!("ansi32_command.rs");
