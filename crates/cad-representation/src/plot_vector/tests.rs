#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    LinetypePattern, PlotMargins, PlotPaperUnits, PlotProvenance, PlotRotation, PlotSettingsRecord,
    PlotType,
};
use cad_domain::{
    Completeness, DocumentId, EntityId, GeometrySource, InstancePath, LayoutId, Point3, Precision,
    SelectionRef,
};
use std::sync::Arc;

use crate::{
    DisplayFragment, DisplayPrimitive, DisplayRepresentation, Mesh, PlotPage, PlotScale,
    PlotTarget, MM_PER_INCH,
};

mod filled_rings;
mod paper;
mod paper_space_plot_of_an_inverted_wipeout_floods_t;
mod pdf_layers;
mod pdf_pages;
mod plot_layer_visibility;
mod viewport_plot_rule;
pub(crate) use filled_rings::{
    assert_unclipped_mask_is_named, degenerate_mask_boundary_is_reported_not_dropped,
    degenerate_polyline_is_reported, filled_rings, fully_opaque_pdf_has_no_transparency_objects,
    inverted_mask_floods_the_page_and_leaves_its_boundary_clear,
    mesh_triangles_become_filled_polygons, mesh_without_triangles_is_reported,
    non_finite_polyline_is_reported, one_to_one_layout, opacity_below_one_is_carried_to_svg,
    paper_plot_with_mask, paper_space_plot_floods_a_model_wipeout_after_the_geometry_it_hides,
    pdf_opacity_becomes_an_extgstate_resource, unexpanded_instance_is_reported_not_dropped,
};
pub(crate) use paper::{
    a4, empty_page_is_a_valid_document_with_no_paths, even_odd_contains, fragment,
    image_is_reported_not_dropped, lines,
    mask_fill_follows_display_order_and_a_later_mask_still_paints_last,
    mask_fill_is_the_page_background_emitted_after_every_other_path,
    mask_with_frame_plots_the_fill_then_the_closed_boundary,
    packed_segment_export_keeps_gaps_and_reports_unmatched_endpoint, paper,
    pdf_document_has_header_xref_and_eof, pdf_media_box_matches_the_physical_page,
    pdf_writes_path_operators_and_length, physical_size_is_dpi_independent,
    points_are_reported_not_dropped, representation,
    rotation_180_and_270_keep_their_physical_page_size_in_pdf, rotation_90_swaps_the_document_size,
    rotation_quarter_turns_map_svg_and_pdf_content_direction, simple_page,
    svg_document_has_xml_header_and_svg_root, svg_flips_y_and_writes_points_in_millimetres,
    svg_is_self_contained, unshaped_text_is_reported_not_dropped, vector_page_is_y_up_millimetres,
};
pub(crate) use paper_space_plot_of_an_inverted_wipeout_floods_t::paper_space_plot_of_an_inverted_wipeout_floods_the_page_minus_the_boundary;
pub(crate) use plot_layer_visibility::{
    plot_hides_off_and_frozen_layers_and_block_members_but_display_does_not_change,
    viewport_freeze_override_keeps_its_existing_rule_under_global_visibility,
};
pub(crate) use viewport_plot_rule::plot_applies_layer_plot_and_hide_plot_only_inside_viewport_frames;
