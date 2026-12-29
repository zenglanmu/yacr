//! The typed `-XREF DETACH|UNLOAD|BIND|INSERT|RELOAD|PATH|ATTACH` line, at the grammar/router
//! boundary.
//!
//! `-XREF` stays the canonical selector: a bare `-XREF` keeps its read-only
//! report, and only the typed argument forms reach the dispatch. The grammar is
//! quote-aware; an argument outside it is refused before any IPC with the
//! stable `xref.detach_invalid_argument` reason.

use super::super::*;
use crate::session::xref_arguments::DashXrefArgument;
include!("tests_xref_arguments_chunks/parses_detach.rs");
include!("tests_xref_arguments_chunks/typed_line.rs");
