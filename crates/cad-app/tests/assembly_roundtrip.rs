//! Assembly slice contract: component INSERTs, component-origin mates
//! (coincident / distance / parallel), and the mate graph surviving a snapshot
//! save/install (with re-application).

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandPayload, PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    BlockId, DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId, Transform3,
};

#[path = "assembly_roundtrip/assembly_roundtrip_a_parallel_mate_copies_the_first_components_x.rs"]
mod assembly_roundtrip_a_parallel_mate_copies_the_first_components_x;
#[path = "assembly_roundtrip/assembly_roundtrip_an_angle_mate_rotates_the_second_component.rs"]
mod assembly_roundtrip_an_angle_mate_rotates_the_second_component;
#[path = "assembly_roundtrip/assembly_roundtrip_insert_component.rs"]
mod assembly_roundtrip_insert_component;
#[path = "assembly_roundtrip/assembly_roundtrip_mate_flip_and_lock_rotation.rs"]
mod assembly_roundtrip_mate_flip_and_lock_rotation;
#[path = "assembly_roundtrip/assembly_roundtrip_member.rs"]
mod assembly_roundtrip_member;
#[path = "assembly_roundtrip/assembly_roundtrip_perpendicular_and_lock_mates.rs"]
mod assembly_roundtrip_perpendicular_and_lock_mates;
pub(crate) use assembly_roundtrip_a_parallel_mate_copies_the_first_components_x::{
    a_parallel_mate_copies_the_first_components_x_axis_and_persists,
    distance_payload_validation_and_duplicate_dedupe,
};
pub(crate) use assembly_roundtrip_an_angle_mate_rotates_the_second_component::{
    an_angle_mate_rotates_the_second_component_and_persists,
    angle_payload_validation_bounds_the_value_to_zero_and_one_hundred_eighty,
};
pub(crate) use assembly_roundtrip_insert_component::{
    insert_component_places_the_base_point_at_the_xyz_insertion_and_rotation,
    insert_component_refuses_non_finite_placements_and_unknown_blocks_without_writing,
    insert_component_z_only_and_legacy_forms_match_the_block_transform,
};
pub(crate) use assembly_roundtrip_mate_flip_and_lock_rotation::{
    a_flipped_parallel_mate_survives_snapshot_reopen,
    flipping_an_origin_parallel_mate_turns_the_component_half_a_turn,
    lock_rotation_pulls_the_component_back_after_an_angle_mate,
    lock_rotation_records_the_signed_relative_angle_and_reopen_is_a_no_op,
    lock_rotation_refuses_a_scalar_payload,
    mateflip_refuses_an_unresolvable_tangent_mate_without_writing,
    mateflip_refuses_every_kind_without_a_flipped_alignment_by_token,
    mateflip_refuses_without_mates_after_delmate_and_in_viewer_mode,
    mateflip_undo_restores_the_geometry_but_keeps_the_session_flag,
};
pub(crate) use assembly_roundtrip_member::{
    a_coincident_mate_moves_the_second_component_and_survives_install,
    a_distance_mate_keeps_the_direction_at_the_requested_separation_and_persists,
    a_mate_chain_re_solves_every_component_and_delmate_persists_the_removal,
    a_repeated_mate_is_not_duplicated_and_delmate_refuses_without_a_selection, database,
    database_with, insert, insert_component_resolves_a_named_block_or_the_first_block, insertion,
    mate, mate_spec, member, rotated_insert, selection, x_axis,
};
pub(crate) use assembly_roundtrip_perpendicular_and_lock_mates::{
    a_lock_mate_records_the_row_without_moving_the_component,
    a_perpendicular_mate_rotates_the_second_component_ninety_degrees_and_persists,
    perpendicular_and_lock_refuse_a_value,
};
