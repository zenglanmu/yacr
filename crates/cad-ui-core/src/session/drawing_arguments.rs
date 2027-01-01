//! Typed `DRAWTITLE` and `DRAWDIM` command lines.
//!
//! `DRAWTITLE <FIELD> <text>` rewrites one title-block field (`title`, `sheet`,
//! `scale`). The text is the whole remainder (spaces preserved), limited to the
//! same 256 bytes the host accepts.
//!
//! `DRAWDIM <x1> <y1> <x2> <y2>` places one linear dimension annotation between
//! two **paper** points on the active projected view; `cad-app` maps them back
//! through the viewport and measures the model distance.

#![allow(unused_imports, unused_macros)]
use cad_app::{CommandId, CommandPayload, DrawingTitleInput};
use cad_domain::Point3;

mod bim_extra_arguments;
mod bim_r10_arguments;
mod bim_r11_arguments;
mod bim_r12_arguments;
mod bim_r13_arguments;
mod bim_r14_arguments;
mod bim_r15_arguments;
mod bim_r16_arguments;
mod bim_r17_arguments;
mod bim_r18_arguments;
mod bim_r19_arguments;
mod bim_r20_arguments;
mod bim_r21_arguments;
mod bim_r22_arguments;
mod bim_r23_arguments;
mod bim_r24_arguments;
mod bim_r25_arguments;
mod bim_r26_arguments;
mod bim_r2_arguments;
mod bim_r3_arguments;
mod bim_r52_arguments;
mod bim_r5_arguments;
mod bim_r6_arguments;
mod bim_r7_arguments;
mod bim_r8_arguments;
mod bim_r9_arguments;
mod bim_region_argument;
mod ceiling_argument;
pub(crate) use bim_extra_arguments::{
    parse_duct_fitting_argument, parse_equipment_argument, parse_pile_foundation_argument,
    parse_pipe_fitting_argument, parse_railing_argument, parse_rebar_argument,
    parse_rebar_set_argument, parse_symbol_argument, parse_tag_argument, parse_truss_argument,
    parse_wall_foundation_argument,
};
pub(crate) use bim_r10_arguments::{
    parse_family_type_edit_argument, parse_opening_free_argument, parse_opening_profile_argument,
};
pub(crate) use bim_r11_arguments::{
    parse_legend_argument, parse_opening_profile_slab_argument, parse_schedule_argument,
};
pub(crate) use bim_r12_arguments::parse_view_template_argument;
pub(crate) use bim_r13_arguments::{
    parse_design_options_argument, parse_project_base_point_argument, parse_scope_box_argument,
    parse_survey_point_argument,
};
pub(crate) use bim_r14_arguments::{
    parse_area_boundary_argument, parse_keynote_argument, parse_property_line_argument,
    parse_room_separator_argument, parse_view_filter_argument,
};
pub(crate) use bim_r15_arguments::{
    parse_global_param_argument, parse_room_tag_argument, parse_scope_crop_argument,
    parse_section_box_argument,
};
pub(crate) use bim_r16_arguments::{parse_keynote_leader_argument, parse_spot_elevation_argument};
pub(crate) use bim_r17_arguments::{
    parse_keynote_key_argument, parse_set_type_argument, parse_spot_coordinate_argument,
};
pub(crate) use bim_r18_arguments::{parse_area_tag_argument, parse_space_tag_argument};
pub(crate) use bim_r19_arguments::parse_schedule_refresh_argument;
pub(crate) use bim_r20_arguments::parse_legend_refresh_argument;
pub(crate) use bim_r21_arguments::parse_family_type_argument;
pub(crate) use bim_r22_arguments::parse_project_info_argument;
pub(crate) use bim_r23_arguments::parse_assembly_argument;
pub(crate) use bim_r24_arguments::{parse_assembly_delete_argument, parse_assembly_list_argument};
pub(crate) use bim_r25_arguments::parse_assembly_rename_argument;
pub(crate) use bim_r26_arguments::parse_curtaingrid_argument;
pub(crate) use bim_r26_arguments::parse_mullion_argument;
pub(crate) use bim_r26_arguments::parse_mullion_h_argument;
pub(crate) use bim_r2_arguments::{
    parse_bim_zone_argument, parse_building_pad_argument, parse_callout_argument,
    parse_color_fill_legend_argument, parse_duplicate_view_argument, parse_hvac_zone_argument,
    parse_mass_argument, parse_material_tag_argument, parse_toposurface_argument,
};
pub(crate) use bim_r3_arguments::{
    parse_bolts_argument, parse_plate_argument, parse_welds_argument,
};
pub(crate) use bim_r52_arguments::parse_assemblyview_argument;
pub(crate) use bim_r5_arguments::{
    parse_precast_connection_argument, parse_precast_element_argument,
    parse_precast_rebar_argument, parse_precast_segment_argument, parse_site_split_argument,
};
pub(crate) use bim_r6_arguments::{
    parse_rebar_cover_argument, parse_roof_by_face_argument, parse_wall_by_face_argument,
    parse_work_plane_set_argument, parse_work_plane_show_argument,
};
pub(crate) use bim_r7_arguments::{
    parse_curtain_by_face_argument, parse_miter_argument, parse_phasing_argument,
    parse_shorten_argument,
};
pub(crate) use bim_r8_arguments::{
    parse_color_scheme_argument, parse_connection_argument, parse_coordination_review_argument,
    parse_cope_argument, parse_copy_monitor_argument, parse_corner_cut_argument,
    parse_modify_connection_argument, parse_steel_automation_argument,
    parse_structural_connection_argument,
};
pub(crate) use bim_r9_arguments::{
    parse_reload_latest_argument, parse_sync_argument, parse_worksets_argument,
};
pub(crate) use bim_region_argument::parse_bim_region_argument;
pub(crate) use ceiling_argument::parse_ceiling_argument;
mod datumaxis_argument;
mod datumplane_argument;
mod detail_ellipse_argument;
mod detail_poly_argument;
mod door_argument;
mod draftcheck_argument;
mod drawnote_argument;
mod drawtitle_argument;
pub(crate) use drawnote_argument::parse_drawnote_argument;
pub(crate) use drawtitle_argument::parse_bomset_argument;
pub(crate) use drawtitle_argument::parse_detailview_argument;
pub(crate) use drawtitle_argument::parse_sectionview_argument;
mod duct_argument;
mod elevation_argument;
mod extrude_cut_argument;
mod feature_history_argument;
mod flatshot_argument;
mod footing_argument;
mod framing_argument;
mod gridline_argument;
mod hole_argument;
mod interference_argument;
mod level_argument;
mod level_edit_argument;
mod make2d_argument;
mod opening_argument;
mod paper_table_argument;
mod pipe_argument;
mod ramp_argument;
mod revision_argument;
mod rollback_argument;
mod room_argument;
mod sheet_format_argument;
mod slab_argument;
mod stair_argument;
mod symbols_argument;
mod thicken_argument;
mod wall_argument;
mod window_argument;
pub(crate) use duct_argument::parse_duct_argument;
pub(crate) use footing_argument::parse_footing_argument;
pub(crate) use interference_argument::parse_interference_hidden_argument;
pub(crate) use opening_argument::parse_opening_argument;
pub(crate) use pipe_argument::parse_pipe_argument;
pub(crate) use ramp_argument::parse_ramp_argument;
pub(crate) use sheet_format_argument::{
    parse_required_sheet_format_argument, parse_sheet_format_argument,
};
pub(crate) use stair_argument::parse_stair_argument;
pub(crate) use symbols_argument::parse_balloonstack_argument;
