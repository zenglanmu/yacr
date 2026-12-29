//! `MATEFLIP` on angle, perpendicular and distance mates: the flipped solve
//! mirrors the second reference to the other side of the first (same angle,
//! same perpendicularity, same distance), toggles the session `flipped` flag
//! and commits one transaction / one undo step; a second flip mirrors back;
//! the flipped side survives snapshot reopen and steady-state re-solve; and a
//! mate with no flipped solution (0°/180° angle, zero distance, unresolvable
//! references, a sub-element distance) or a lock/symmetric/whole-component
//! coincident mate is refused before any write.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMate, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_mate_flip_more_chunks/flipping_face.rs");
include!("assembly_mate_flip_more_chunks/mateflip_undo.rs");
