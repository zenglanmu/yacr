//! The typed `DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] <text>` line:
//! admission, grammar and the plain-text/leader ambiguity boundary.
//!
//! These pin only the session-side parse; the host owns whether a paper sheet
//! is active, the leader geometry and its finite/distinct checks. A parse
//! refusal is a stable `drawing.note_*` code; an accepted line reaches the
//! host, whose own refusal (`drawing.no_sheet` in a blank session) is a
//! different code.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::drawing_arguments::parse_drawnote_argument;
include!("drawnote_admitted.rs");
include!("drawnote_angle.rs");
