//! `DRAWNOTE BORDER <style>`: the optional border outline style
//! (`BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON`) writes the matching paper
//! geometry from the same estimated text box, shares the text rotation about
//! `(x, y)`, and keeps the legacy `BOX`/no-shape four-LINE border verbatim.

use super::*;
use crate::tests::inquiry::app_from_builder;
use crate::BorderShape;
use cad_domain::TextAlignH;
include!("drawnote_border.rs");
include!("drawnote_border_shapes.rs");
