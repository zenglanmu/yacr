//! Block attribute conversion (`ATTDEF` definitions and `ATTRIB` values).
//!
//! ADR-0055 M2: an `ATTDEF` is a block **member entity** of class
//! [`SemanticGeometry::AttributeDefinition`]; the concrete values a reference
//! carries live on [`SemanticGeometry::Insert::attributes`] in the same
//! block-local frame. This module maps acadrust's typed entities onto that
//! model. It never flattens an `ATTDEF` into a `TEXT` (that was the pre-M2
//! behaviour) and never guesses an owner for a standalone `ATTRIB`.
//!
//! Submodule of [`crate::entity`].

use super::*;
include!("attribute_height.rs");
include!("attribute_completeness.rs");
