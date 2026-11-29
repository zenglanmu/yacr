#![allow(unused_imports, unused_macros)]
use super::*;

/// How many walked source entities pass between entity-batch progress ticks.
///
/// A bounded batch keeps a million-entity drawing from emitting a million
/// events while still advancing a progress bar several times per second. The
/// value is a real work quantum, not a timer.
pub(crate) const ENTITY_PROGRESS_BATCH: usize = 512;
