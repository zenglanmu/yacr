//! Paper-space `CENTERMARK` / `CENTERLINE`: static paper LINE annotations on
//! the active sheet (`layer 0`, `draw_order = 805`, z = 0) with the model
//! commands' geometry rules, options, error codes and diagnostics. A selection
//! that crosses spaces is refused by name; the model-space branch is unchanged.

#![allow(unused_imports, unused_macros)]

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("paper_centermark.rs");
include!("paper_centerline.rs");
