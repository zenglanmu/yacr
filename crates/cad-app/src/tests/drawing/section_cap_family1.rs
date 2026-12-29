//! `SECTIONVIEW` hatch cap when family 1 itself reaches `HATCH_CAP`.
//!
//! `ANSI32` and `ANSI37` append family 1 before family 2 and share one
//! 40-candidate-line cap. When family 1 alone fills the cap while another
//! family-1 candidate line still lies inside the section rectangle, the
//! result reports `truncated = true` and family 2 is never appended. When
//! family 1 ends under the cap, family 2 still runs and reports truncation
//! independently. `ANSI31` stays the historical single family.

use super::*;
use crate::app_drawing_section_hatch::{section_hatch, HatchSegment, HATCH_CAP};
use crate::tests::inquiry::app_from_builder;
use crate::SectionPattern;
include!("ansi32_family1.rs");
