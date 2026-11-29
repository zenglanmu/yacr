//! `REVCLOUD` contracts: Object, Rectangular, Polygonal, Freehand, Arc Length,
//! Style and Modify.
//!
//! Pinned here: the declared constant-chord arc rule, outward arc sign, the
//! Arc Length precedence (payload value, then the session
//! `REVCLOUDPROPERTIES` token, then the declared 5 %-of-diagonal surrogate), one
//! transaction / one undo step, and every named refusal writing nothing.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{
    RevCloudStyle, RevisionCloudMode, RevisionCloudOptions, UtilityPayload,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_geometry::bulge_arc_geometry;

mod ent;
mod revcloud_rectangular_polygonal_and_freehand_buil;
pub(crate) use ent::{
    app_with_entities, assert_chord, assert_untouched, cloud_payload, ent, execute, object_payload,
    ref_of, refusal, revcloud_default_arc_length_uses_the_session_revcloud_token,
    revcloud_explicit_arc_length_overrides_the_session_token,
    revcloud_object_converts_a_circle_and_accepts_an_open_polyline,
    revcloud_object_uses_the_explicit_chord_and_undo_restores_the_source,
    revcloud_unusable_session_token_falls_back_to_five_percent_of_the_diagonal, revision, select,
    state, stored_polyline, typed_revcloud_properties_set_changes_the_produced_arc_length,
    undo_depth,
};
pub(crate) use revcloud_rectangular_polygonal_and_freehand_buil::{
    find_last_cloud, revcloud_bulge_arcs_really_bulge_outward,
    revcloud_modify_adds_points_and_opens_the_picked_side,
    revcloud_rectangular_polygonal_and_freehand_build_the_documented_rings,
    revcloud_refuses_a_line_and_a_multi_selection_without_writing,
    revcloud_refuses_calligraphy_and_bad_arc_lengths_without_writing,
    revcloud_rejects_a_wrong_payload_without_writing,
};
