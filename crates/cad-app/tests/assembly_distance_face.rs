//! Distance mates between two planar B-rep faces: the second face's normal is
//! aligned opposite the first face's normal and the second component is moved
//! along the first normal so the signed face-to-face separation is the value on
//! the side it currently is. `MATEFLIP` moves the second component to the
//! other side once and keeps the row's toggled flag; the steady-state solver
//! keeps the current side on reopen and on later solves. A zero distance has
//! no side and refuses `MATEFLIP`; a planar face with a parallel linear edge
//! has its own coverage in `assembly_distance_face_edge`, the edge/edge pair
//! in `assembly_distance_edge`, and an axis with a linear edge in
//! `assembly_distance_axis_edge`; a non-parallel face/edge or face/axis pair,
//! a third sub-element and a negative value are refused by name without
//! writing.
//! Whole-component `MATE DISTANCE` is unchanged.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_distance_face_chunks/face_distance.rs");
include!("assembly_distance_face_chunks/mateflip_moves.rs");
