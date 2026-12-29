//! The status `view` / `theme` / `navigation` projections.
//!
//! `view` is host truth from the authoritative viewport camera: a 2D plan view
//! reports its real orthographic basis, a 3D orbit view its perspective basis, and
//! a session with no document reports `null` — never a fabricated orientation.

use super::super::super::*;
use super::super::test_support::*;
include!("2d_plan.rs");
include!("saved_perspective.rs");
