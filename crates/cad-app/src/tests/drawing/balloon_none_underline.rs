//! `BALLOON ... SHAPE NONE|UNDERLINE`: the borderless centred item text, the
//! text with one horizontal underline, and the invisible text-box leader rim.
//! Both shapes share `half_w = max(1.0, digits·3.0·0.7/2 + 1.0)` and
//! `half_h = 3.0/2 + 1.0 = 2.5`.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("none_balloon.rs");
include!("none_underline.rs");
