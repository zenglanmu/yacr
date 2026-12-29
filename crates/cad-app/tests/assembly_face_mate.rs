//! Face and edge mates: sub-element references are persisted with the mate and
//! re-applied on open; whole-body or mixed references are refused.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandPayload, PersistenceState, SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_face_mate_chunks/face_coincident.rs");
include!("assembly_face_mate_chunks/lock_rotation.rs");
