//! `DRAWNOTE ... PADDING <mm>`: the border padding follows the input (default
//! 1.0 mm; `PADDING 0` puts the border tight on the estimated text box), and
//! omitting it / `PADDING 1` keeps the legacy border geometry verbatim.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_domain::TextAlignH;
include!("padding_uses.rs");
