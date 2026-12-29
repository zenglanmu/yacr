//! `SHEETFORMAT <A4|A3|A2|A1|A0>`: migrate the active drawing sheet's paper
//! format.
//!
//! The drawn frame is the format source of truth: the command recognises the
//! active sheet from the four border LINE rows `create_sheet` wrote, replaces
//! every template line (border, view-region frame and title block) with the
//! target format's template in the same `draw_order` bands, and moves the
//! anchored title-block TEXT rows to the target anchors while preserving their
//! text. Existing views and paper viewports keep their coordinates; only the
//! drawn template lines migrate.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::LayerAttributes;
include!("sheetformat_a4.rs");
include!("sheetformat_refuses.rs");
