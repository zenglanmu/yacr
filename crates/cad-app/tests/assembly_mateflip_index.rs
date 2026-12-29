//! `MATEFLIP <index>`: flip one 1-based session mate by position (bare
//! `MATEFLIP` keeps flipping the last mate). The index is resolved against the
//! session mate order; the existing kind whitelist, pre-validation (an angle
//! with no other side, an equal-radius tangent), one-shot side moves, one
//! transaction / one undo step and the `flipped` flag semantics are unchanged.
//! An unknown index (`mateflip.unknown_mate`), a bad payload
//! (`mateflip.invalid_payload`) or a refused pre-check writes nothing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMate, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_mateflip_index_chunks/mateflip_index.rs");
