//! `VISRETAINMODE` contracts for the open-time splice and the runtime merge
//! plan.
//!
//! With `VISRETAIN = 1`, each set bit of the `VISRETAINMODE` bitcode reloads
//! that one xref-dependent layer property from the referenced drawing while
//! every unset bit keeps the host value; `0` keeps every override. With
//! `VISRETAIN = 0` the mask is ignored and the whole row takes the referenced
//! values. The host `LayerId` and name always stay, non-xref host layers are
//! untouched, new source layers are still added, and locked/stale behavior is
//! unchanged. Bit `1024` (Description) is accepted in the mask but this
//! database has no layer description field, so it changes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::{plan_xref_attach, plan_xref_merge, XrefAttachJob, XrefMergeJob};
include!("runtime_merge_visretain.rs");
include!("runtime_merge_visretain_mode.rs");
