//! Concentric mates on two cylindrical B-rep faces: the second axis is made
//! collinear with the first, the axial slide is kept, flip reverses the axis,
//! and the persisted row survives reopen. Non-cylindrical references, whole
//! components, scalars and viewer mode are refused by name.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AppMode, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_concentric_mate_chunks/concentric_mate.rs");
include!("assembly_concentric_mate_chunks/concentric_refuses.rs");
