//! Constraint graph persistence contract: the session relations are written to
//! `tables/constraints.json` in the snapshot and restored into `SessionState` by
//! `install_snapshot`, with the loaded graph re-solved against the saved lines.

#![allow(unused_imports, unused_macros)]
use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, PersistenceState, SelectionSet,
    SketchConstraint, SketchDimensionKind,
};
use cad_domain::{EntityId, InstancePath, Point3, SelectionRef};

#[path = "constraint_roundtrip/constraint_roundtrip_axis_and_coordinate_dimensions_survive_snap.rs"]
mod constraint_roundtrip_axis_and_coordinate_dimensions_survive_snap;
#[path = "constraint_roundtrip/constraint_roundtrip_controller.rs"]
mod constraint_roundtrip_controller;
pub(crate) use constraint_roundtrip_axis_and_coordinate_dimensions_survive_snap::{
    axis_and_coordinate_dimensions_survive_snapshot_install,
    end_point_coordinates_survive_snapshot_install, point_coordinates_survive_snapshot_install,
};
pub(crate) use constraint_roundtrip_controller::{
    a_constraint_graph_survives_snapshot_install, a_driving_dimension_survives_snapshot_install,
    a_radial_dimension_survives_snapshot_install, an_angular_dimension_survives_snapshot_install,
    constrain, controller, deleting_the_dimension_persists_an_empty_table,
    erasing_a_constrained_line_drops_the_relation_before_save, execute, line, select,
};
