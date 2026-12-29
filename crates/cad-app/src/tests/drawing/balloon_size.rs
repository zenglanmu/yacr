//! `BALLOON ... [SIZE TIGHT|<mm>]`: the optional outline radius tail.
//!
//! No `SIZE` (and `SIZE 10`) keeps the legacy 5 mm radius and its exact
//! diagnostics; `SIZE <mm>` uses `mm / 2`; `SIZE TIGHT` fits the item digits
//! with `max(2.5, digits·3.0·0.7/2 + 1.0)`. The borderless `None` and
//! `Underline` shapes accept `SIZE` but keep their text box/underline
//! geometry.

use super::*;
use crate::tests::inquiry::app_from_builder;
use crate::BalloonSize;
include!("fixed_size.rs");
include!("borderless_shapes.rs");
