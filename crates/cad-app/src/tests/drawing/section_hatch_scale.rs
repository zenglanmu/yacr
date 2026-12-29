//! `SECTIONVIEW ... SCALE <factor>`: the hatch spacing is multiplied by the
//! scale factor through `SectionViewInput::hatch_scale`; omitting it (or
//! giving 1.0) keeps the historical section geometry bit-for-bit, and every
//! other scale only changes the hatch lines (outline, label, viewports and the
//! parent cut marker stay identical).

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("omitted_scale.rs");
include!("invalid_hatch.rs");
