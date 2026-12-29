//! Perpendicular/angle mates between a cylindrical/conical face axis and a
//! linear mesh edge in either order: the second component rotates about the
//! second anchor to the closest 90-degree direction (or its opposite when
//! flipped) or to the requested angle on its current side (mirrored once when
//! flipped). Only rotation, so the anchor, the offset and the first component
//! stay put; steady states write nothing, 0/180-degree angle flips are refused,
//! rows survive reopen, and planar/sphere/three-reference pairs stay refused.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
include!("assembly_angle_perpendicular_axis_edge_chunks/body_placement.rs");
include!("assembly_angle_perpendicular_axis_edge_chunks/axis_edge.rs");
include!("assembly_angle_perpendicular_axis_edge_chunks/axis_edge_angle.rs");
