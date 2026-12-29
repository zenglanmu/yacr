//! `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth>]` command contracts. A fake modeler records the exact `ExtrudeProfile` + `Boolean Subtract` requests and answers the subtract with a distinguishable shell id, so the command layer (centre/radius/direction/depth mapping, in-place replacement, one undo) is pinned independently of the kernel; the real kernel is not linked into `cad-app` (bounded fake-modeler contract, not a real solidkernel result).

use super::*;
use cad_domain::{BodyExact, BrepCurve, SemanticGeometry};
use cad_kernel_adapter::{BooleanOp, PrimitiveSpec};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use super::extrude_profile::{exact_target, line, refusal_text};
use super::solids::{p, unit_box};
include!("hole_cuts.rs");
include!("hole_refuses.rs");
