//! `OPENING`: the leaf-less rectangular hosted opening.
//!
//! `DOOR`/`WINDOW` already pin the shared hosted-opening path; these contracts
//! add the leaf-less kind: the same wall read + cutter + `Subtract` transaction
//! but **no leaf body**, replaced by a closed `AcDbPolyline` boundary marker on
//! the wall's near face, with `Opening Data` / `Identity Data` / `Level` psets,
//! one revision/undo step, and the reopen snapshot carrying both rows.

#![allow(unused_imports, unused_macros)]
use super::*;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cad_domain::{CadError, Registration};
include!("opening_subtracts.rs");
include!("opening_refuses.rs");
