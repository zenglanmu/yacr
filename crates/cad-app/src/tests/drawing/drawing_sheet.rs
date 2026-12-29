//! `MAKEDRAWING`: one sheet with a title block and one projected model view.
//!
//! The view is a real paper viewport (the representation layer clips/projects
//! model geometry into it), the title block is ordinary paper-space LINE rows, and
//! the layout + rows + id counters commit as one revision and one undo step.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("makedrawing_creates.rs");
include!("makedrawing_explicit.rs");
