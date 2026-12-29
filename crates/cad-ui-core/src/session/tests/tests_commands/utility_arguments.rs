//! The typed utility/named-object lines (`PURGE`, `RENAME`, `SETVAR`, `MREDO`,
//! `MULTIPLE`) at the router boundary.
//!
//! The `cad-app` tests pin the command layer; these pin the command-line grammar
//! and, most importantly, that `SETVAR` writes reuse the existing variable
//! handlers instead of introducing a second write path.

use super::super::super::*;
use super::super::test_support::*;
include!("setvar_reads.rs");
include!("current_properties.rs");
