//! `MLEADER` creation contract tests (ADR 0019 decision F.2, P7c).
//!
//! Pins the style-table resolution, the exact two-point geometry (one root, one
//! line, two straight vertices, a derived dogleg start), the single-entity /
//! one-transaction / one-undo-step shape, the stored `AcDbMultiLeader` identity,
//! the named refusal surface (nothing written), the transform refusals the
//! variant already owns, and the **first export round trip of a created
//! leader**.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};
use cad_db::MLeaderStyle;
use cad_domain::MLeaderStyleId;

mod a_created_multileader_refuses_scale_mirror_and_n;
mod create_mleader_honours_a_spline_style_as_the_lea;
mod mleader_app;
mod multi_vertex_creation;
pub(crate) use a_created_multileader_refuses_scale_mirror_and_n::{
    a_created_multileader_exports_as_a_real_multileader_and_reimports,
    a_created_multileader_refuses_scale_mirror_and_non_uniform_transforms,
};
pub(crate) use create_mleader_honours_a_spline_style_as_the_lea::{
    a_block_or_tolerance_style_row_is_no_longer_a_refusal,
    a_content_less_command_stores_an_empty_text_and_renders_arrow_and_dogleg,
    a_content_less_style_row_creates_text_and_sets_the_content_override_bit,
    create_mleader_honours_a_spline_style_as_the_leader_line_type,
    create_mleader_pathtype_invisible_is_refused_by_name,
    create_mleader_pathtype_line_overrides_a_spline_style,
    create_mleader_pathtype_spline_stores_and_displays_a_spline_path,
    create_mleader_refuses_a_missing_layer_and_viewer_mode_without_writing,
    create_mleader_refuses_an_arrowhead_off_style_without_writing,
    create_mleader_without_pathtype_keeps_the_straight_default,
    leader_option_plan_names_the_point_limit_and_the_vertex_carrier,
    qleader_and_leader_inherit_the_shared_option_plan,
    the_interactive_capture_still_requires_the_text,
};
pub(crate) use mleader_app::{
    approx, approx_point, create_mleader_honours_a_custom_standard_row,
    create_mleader_inserts_one_acdbmultileader_in_one_transaction_and_one_undo_step,
    create_mleader_refuses_bad_text_points_and_payloads_without_writing, mleader_app,
    mleader_app_rows, payload, style, the_created_snapshot_is_the_resolved_style_table_row,
    the_leader,
};
