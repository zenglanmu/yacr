//! Document parameters, element slot bindings and their merged write path
//! (ADR-0043 D4/D5/D6/D7/D8).
//!
//! The authoritative state is two pieces of document data, both optional:
//!
//! * [`ParamTable`] — the named, typed expressions (`tables/parameters.json`),
//!   keyed by the table-local [`ParamSeq`] (never a `PersistentId`, D4/D12);
//! * one [`ParamBindings`] map per element, stored **beside** the entity row
//!   exactly like render attributes and BIM data, and written as the optional
//!   `params` block of that element's shard row.
//!
//! Nothing here stores a derived value (D7): [`DrawingDatabase::param_values`]
//! evaluates the table every time, and the element's `geometry` is simply the
//! last successful evaluation. A failure to construct geometry is therefore
//! naturally "keep last good" (D6): the parameters commit, the element does not
//! receive a new geometry, and a [`ParamDiagnostic`] records why.
//!
//! The module owns three surfaces:
//!
//! * the builder side ([`crate::DrawingDatabaseBuilder::set_parameters`],
//!   [`crate::DrawingDatabaseBuilder::set_param_bindings`]) with the
//!   `finish()` gate in [`validate_all`];
//! * the read side ([`DrawingDatabase::parameters`],
//!   [`DrawingDatabase::param_bindings`], [`DrawingDatabase::param_values`]);
//! * the single merged write path
//!   ([`DrawingDatabase::apply_parametric_update`]) and the before/after record
//!   types `cad-history` carries verbatim.
//!
//! Every refusal is explicit and carries a stable `param.*` marker from
//! [`cad_domain::param`]; there is no partial commit and no "evaluate what we
//! can" mode.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_domain::param::{
    self, ParamBindings, ParamError, ParamRow, ParamSeq, ParamTable, ParamValues,
};
use cad_domain::{
    CadError, CadResult, EntityId, ObjectId, Revision, SemanticGeometry, TransactionId,
};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeMask, ChangeScope, ChangeSet, ObjectChange};

mod apply_config_table;
mod apply_parametric_update;
mod param_max_table_bytes;
mod set_active_configuration;
pub use param_max_table_bytes::{
    ParamBindingPatch, ParamDiagnostic, ParamPatch, ParametricOutcome, PARAM_MAX_CONFIGS,
    PARAM_MAX_CONFIG_BYTES, PARAM_MAX_TABLE_BYTES,
};
pub(crate) use set_active_configuration::{
    blocked, reconcile_loaded_parameters, references_suppressed, suppressed, to_cad,
};
