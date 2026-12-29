//! `VISRETAIN` contracts for the open-time splice and the runtime merge plan.
//!
//! `VISRETAIN=1` keeps the host's overrides on existing xref-dependent layer
//! rows; `VISRETAIN=0` replaces those rows' attributes and visibility with the
//! referenced layer's while keeping the host row id and name. A non-xref host
//! layer with the target name keeps its attributes in both modes, local
//! same-name layers are never touched, and old xref-dependent layers that the
//! source no longer defines are reported (referenced rows retained,
//! unreferenced rows removed).

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::{load_runtime_xref, plan_xref_attach, plan_xref_merge, XrefAttachJob, XrefMergeJob};
include!("open_import.rs");
include!("runtime_merge.rs");
