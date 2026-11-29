//! The session-bound object reads (`database.getObjectId`,
//! `transaction.getObject`): the client shape they answer, and every refusal.

#![allow(unused_imports, unused_macros)]
use super::super::*;
use super::test_support::*;

use cad_db::{
    DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, EntityColor as DbEntityColor,
    EntityLineType, EntityRenderAttributes, Layer, LinetypePattern,
};
use cad_domain::{DatabaseId, LayerId, ObjectId, Revision, SpaceId};

mod a_created_entity_reads_back_as_the_client_object;
mod fresh_session;
pub(crate) use a_created_entity_reads_back_as_the_client_object::{
    a_created_entity_reads_back_as_the_client_object,
    the_object_reads_without_a_document_are_named,
    the_synchronous_read_lane_still_refuses_both_operations,
};
pub(crate) use fresh_session::{
    a_blank_explicit_linetype_name_is_refused_rather_than_guessed,
    a_geometry_without_a_client_shape_is_refused_by_name,
    a_handle_lookup_is_case_insensitive_and_answers_null_when_absent,
    a_handle_that_names_no_entity_is_null, a_line_reports_exactly_the_client_fields,
    an_entity_without_an_imported_handle_reports_null, drawing_with, entity, entity_json,
    explicit_color_and_linetype_are_the_client_forms, fresh_session, identifiers, point, refusal,
    submit, the_get_object_arguments_and_targets_are_validated_by_name,
    the_get_object_id_arguments_are_validated_by_name,
    the_other_decodable_shapes_report_their_own_fields,
};
