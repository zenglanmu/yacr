#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const EPS: f64 = 1e-9;
/// The character bound for one `ARCTEXT` line.
///
/// Every character becomes its own entity, so an unbounded string would mean an
/// unbounded write. Well above any hand-authored annotation, this only catches a
/// hostile value.
pub(crate) const MAX_ARCTEXT_CHARS: usize = 512;
