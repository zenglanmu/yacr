//! Typed `UCS`, `UCSMAN`, `PLAN` and `UCSICON` lines, plus the status
//! projection and UCS-aware typed tool input.
//!
//! These pin the textual grammars, the selector admission, the end-to-end
//! dispatch through a fresh session, the malformed-line refusals (before any
//! dispatch, changing nothing) and the additive `cad_status.ucs` block.

use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ExtendedCommandId, PlanCommand, UcsCommand, UcsIconCommand};
use cad_domain::{Point3, WorldAxis};
include!("ucs_grammar.rs");
include!("typed_tool.rs");
