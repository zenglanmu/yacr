//! Round 110: the drawing view region follows the sheet format.
//!
//! A3/A2/A1/A0 sheets use `(30, 60)-(width - 20, height - 20)` for their
//! viewports, projected views, sections and details; A4 keeps
//! `(30, 60)-(277, 190)` value for value. A layout without both drawn borders
//! falls back to A4.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layer, Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};
include!("makedrawing_a3.rs");
include!("detailview_a3.rs");
