//! `STRUCTURALMEMBER`: selected vertical lines become square weldment members.

#![allow(unused_imports, unused_macros)]
use super::solids::unit_box;
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};

mod fake_member_modeler;
mod structuralmember_welds_axis_aligned_x_and_y_line;
pub(crate) use fake_member_modeler::{
    endcap, endcap_closes_selected_members_with_plates_and_refuses_non_members, gusset,
    gusset_links_two_members_and_refuses_bad_selections_or_heights, member, member_app, select,
    structuralmember_refuses_flat_lines_missing_selection_bad_sizes_and_no_modeler,
    structuralmember_welds_vertical_lines_and_undoes_in_one_step, vertical, weldbead,
    weldbead_runs_between_two_members_and_refuses_bad_lengths, FakeMemberModeler,
};
pub(crate) use structuralmember_welds_axis_aligned_x_and_y_line::{
    cut_list_groups_members_by_section_and_sums_their_lengths, endtrim,
    endtrim_cuts_square_members_at_a_fixed_angle, profile, profile_member,
    structuralmember_accepts_a_skewed_line_with_a_perpendicular_section,
    structuralmember_welds_axis_aligned_x_and_y_lines, symbol,
    weldprofile_catalog_drives_tube_members_and_rename,
    weldsymbol_records_the_typed_symbol_and_prints_a_paper_annotation,
};
