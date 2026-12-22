//! Authoritative storage; import builder and transactions are the only write paths.
//!
//! Spec v2.0 §4.3, §4.6: the drawing database is read-only after a controlled
//! import. A transaction is either fully committed or leaves no partial state,
//! and every commit raises the database revision and publishes an ordered
//! [`ChangeSet`].

#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::field_reassign_with_default,
    clippy::large_enum_variant,
    clippy::if_same_then_else
)]

mod bim;
mod bounds;
mod builder;
mod builder_domain;
mod change;
mod dim_style;
mod drawing;
mod entity;
mod feature;
mod identity;
mod math;
mod measurement;
mod mesh_validation;
mod mleader_style;
mod relation;
mod scope;
mod snapshot;
pub mod store;
mod tables;
mod transform;
mod validate;
mod xref;
mod xref_bind;
mod xref_override;
mod xref_replace;
mod xref_visretain_mode;

pub use bim::*;
pub use bounds::*;
pub use builder::*;
pub use change::*;
pub use dim_style::*;
pub use drawing::*;
pub use entity::*;
pub use feature::*;
pub use measurement::*;
pub use mesh_validation::validate_texture_references;
pub use mleader_style::*;
pub use relation::*;
pub use scope::*;
pub use snapshot::*;
pub use store::*;
pub use tables::*;
pub use transform::*;
pub use validate::*;
pub use xref::*;
pub use xref_bind::*;
pub use xref_override::*;
pub use xref_replace::*;
pub use xref_visretain_mode::*;

#[cfg(test)]
mod tests;
