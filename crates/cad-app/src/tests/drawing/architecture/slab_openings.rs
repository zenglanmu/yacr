//! `OPENING FLOOR|ROOF <x> <y> <width> <depth>`: rectangular openings hosted in
//! a selected floor/roof slab.
//!
//! These contracts pin the slab host read (stored thickness/area + exact
//! extents), the vertical prism cutter through the full thickness, the real
//! `Subtract`, the horizontal closed boundary marker on the top face, the
//! `Opening Data` / `Identity Data` / copied `Level` psets, one revision/undo
//! step, snapshot reopen, and every named refusal with zero writes.

#![allow(unused_imports, unused_macros)]
use super::slab_opening_support::*;
use super::*;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use cad_domain::Registration;
include!("floor_opening.rs");
include!("floor_opening_refuses.rs");
