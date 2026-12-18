//! TEXT creation contract tests (ADR 0019 decision F.1, P7a).
//!
//! Pins the single-entity / one-transaction / one-undo shape, the stored
//! `AcDbText` identity, the style/font resolution, the documented height channel,
//! the named refusal surface (nothing written), and the first **export round trip
//! of a created TEXT**.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};

mod create_text_converts_the_session_degrees_once_in;
mod current_text_style;
mod text_app;
pub(crate) use create_text_converts_the_session_degrees_once_in::{
    create_text_converts_the_session_degrees_once_into_stored_radians,
    create_text_refuses_a_forced_non_finite_rotation_and_writes_nothing,
    create_text_stores_a_negative_rotation_verbatim_without_wrapping,
    the_text_creation_parameter_channel_refuses_by_name_and_writes_nothing,
};
pub(crate) use current_text_style::{
    attdef_follows_the_session_textstyle_token,
    created_text_and_mtext_follow_the_session_textstyle_token,
    tolerance_and_shape_follow_the_session_textstyle_token,
    unresolved_textstyle_keeps_the_documented_style_id_zero_fallback,
};
pub(crate) use text_app::{
    a_created_text_exports_as_text_and_reimports, create_text,
    create_text_defaults_to_the_zero_rotation_of_the_session_channel,
    create_text_inserts_one_acdbt_text_in_one_transaction_and_one_undo_step,
    create_text_on_a_missing_layer_is_refused_by_the_shared_funnel,
    create_text_refuses_empty_over_long_and_invalid_numbers_without_writing,
    create_text_resolves_the_standard_style_identity_and_font, style, text_app, the_text,
    the_text_height_parameter_default_is_the_documented_constant,
};
