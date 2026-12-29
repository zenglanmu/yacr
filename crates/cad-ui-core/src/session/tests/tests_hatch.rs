//! HATCH selector, routing and `CadTool.params` projection contracts
//! (ADR 0018 decision D, P6b).
//!
//! Split out of `tests_tools.rs` to keep that file under the code-size limit.

use super::super::*;
use super::test_support::*;
include!("tests_hatch_chunks/hatch_selector.rs");
include!("tests_hatch_chunks/hatchpick_boundary.rs");
