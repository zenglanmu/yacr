//! Block attribute import/export contracts (ADR-0055 M2).
//!
//! The fixture is a synthetic document written by acadrust's own DXF writer, not
//! a vendored sample: it carries one `ATTDEF` block member and one `INSERT`
//! whose `ATTRIB` child fills it. Our importer must keep the definition as an
//! `AttributeDefinition` (never a flattened `TEXT`), store the value block-local
//! on the reference, and the exporter must write both back so a re-import is
//! equal.
//!
//! These are writer/reader agreement tests (internal consistency), not a claim
//! that AutoCAD or ODA opens the output.

use super::*;
include!("attributes_chunks/attdef_insert.rs");
include!("attributes_chunks/lock_position.rs");
