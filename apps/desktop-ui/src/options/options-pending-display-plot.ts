// Official group layouts for Display, Open and Save, and Plot and Publish.
//
// Each page mirrors the two-column group box order of the reference Options
// dialog. Real settings rows are placed back in their official group through
// `real(...)` slots; the remaining official rows are disabled placeholders
// carrying the shared short "Unavailable" reason. Real rows without an
// official group of their own sit in one Additional Settings group below the
// official layout. Pure data: no write path, wire name or event handler lives
// here.
import { choice, field, group, leaf, real } from './options-pending-fields.ts';
import type {
  PendingFieldKind,
  PendingGroup,
  PendingGroupField,
  PendingPage,
  PendingTabId,
} from './options-pending-fields.ts';

function helpers(tab: PendingTabId) {
  const ch = (id: string) => choice(tab, id);
  const choices = (ids: readonly string[]) => ids.map(ch);
  return {
    checkbox: (id: string) => field(tab, id, 'checkbox'),
    radio: (id: string) => field(tab, id, 'radio'),
    radioGroup: (id: string, ids: readonly string[]) =>
      field(tab, id, 'radio_group', { choices: choices(ids) }),
    select: (id: string, ids: readonly string[], hideLabel = false) =>
      field(tab, id, 'select', { choices: choices(ids), hideLabel }),
    text: (id: string) => field(tab, id, 'text'),
    path: (id: string) => field(tab, id, 'path'),
    button: (id: string) => field(tab, id, 'button'),
    group: (id: string, fields: readonly PendingGroupField[]) => group(tab, id, fields),
    leaf: (id: string, kind: PendingFieldKind, ids?: readonly string[]) =>
      leaf(tab, id, kind, ids ? { choices: choices(ids) } : {}),
  };
}

// --- Display --------------------------------------------------------------

const display = helpers('display');

const DISPLAY_LEFT: readonly PendingGroup[] = Object.freeze([
  display.group('window_elements', [
    // Color theme is the real `theme` row at its official position.
    real('theme'),
    display.checkbox('display_scroll_bars'),
    display.checkbox('use_large_buttons'),
    display.checkbox('resize_ribbon_icons'),
    display.checkbox('show_tooltips'),
    display.text('tooltip_seconds_before_display'),
    display.checkbox('show_shortcut_keys'),
    display.checkbox('show_extended_tooltips'),
    display.text('extended_tooltip_delay'),
    display.checkbox('show_rollover_tooltips'),
    display.checkbox('display_file_tabs'),
    display.button('colors'),
    display.button('fonts'),
  ]),
  display.group('layout_elements', [
    display.checkbox('display_layout_model_tabs'),
    display.checkbox('display_printable_area'),
    display.checkbox('display_paper_background'),
    display.checkbox('display_paper_shadow'),
    display.checkbox('show_page_setup_manager'),
    display.checkbox('create_viewport'),
  ]),
]);

const DISPLAY_RIGHT: readonly PendingGroup[] = Object.freeze([
  display.group('display_resolution', [
    display.text('arc_circle_smoothness'),
    display.text('segments_in_polyline_curve'),
    display.text('rendered_object_smoothness'),
    display.text('contour_lines_per_surface'),
  ]),
  display.group('display_performance', [
    display.checkbox('pan_zoom_raster_ole'),
    display.checkbox('highlight_raster_frame'),
    display.checkbox('apply_solid_fill'),
    display.checkbox('show_text_boundary_frame'),
    display.checkbox('draw_true_silhouettes'),
  ]),
  display.group('crosshair_size', [real('crosshairSize')]),
  display.group('fade_control', [
    display.text('xref_display'),
    display.text('in_place_edit_annotative'),
  ]),
]);

const DISPLAY_ADDITIONAL: readonly PendingGroup[] = Object.freeze([
  display.group('additional', [
    real('backgroundModel'),
    real('backgroundPaper'),
    real('grid'),
    real('axes'),
    real('selectionHighlight'),
    real('snapHints'),
    real('gpuStorageDisabled'),
    real('gpuBudgetPercent'),
    real('msaaMode'),
  ]),
]);

const DISPLAY_PAGE: PendingPage = Object.freeze({
  tab: 'display',
  layout: 'form',
  columns: Object.freeze([DISPLAY_LEFT, DISPLAY_RIGHT]),
  groups: Object.freeze([...DISPLAY_LEFT, ...DISPLAY_RIGHT]),
  additionalGroups: DISPLAY_ADDITIONAL,
});

// --- Open and Save --------------------------------------------------------

const openSave = helpers('openSave');

const OPEN_SAVE_LEFT: readonly PendingGroup[] = Object.freeze([
  openSave.group('file_save', [
    openSave.select('save_as', ['save_as_dwg', 'save_as_dxf', 'save_as_dwt']),
    openSave.checkbox('maintain_visual_fidelity'),
    openSave.checkbox('maintain_drawing_size_compatibility'),
    openSave.button('thumbnail_preview_settings'),
    openSave.text('incremental_save_percentage'),
  ]),
  openSave.group('file_safety_precautions', [
    openSave.checkbox('automatic_save'),
    openSave.text('minutes_between_saves'),
    openSave.checkbox('create_backup_copy'),
    openSave.checkbox('full_time_crc_validation'),
    openSave.checkbox('maintain_log_file'),
    openSave.text('temporary_file_extension'),
    openSave.button('digital_signatures'),
    openSave.checkbox('display_digital_signature_information'),
  ]),
]);

const OPEN_SAVE_RIGHT: readonly PendingGroup[] = Object.freeze([
  openSave.group('file_open', [
    openSave.text('recent_files_count'),
    openSave.checkbox('display_full_path_in_title'),
  ]),
  openSave.group('application_menu', [openSave.text('recent_files_count_app_menu')]),
  openSave.group('external_references', [
    openSave.select('demand_load_xrefs', [
      'xrefs_enabled_with_copy', 'xrefs_enabled', 'xrefs_disabled',
    ]),
    openSave.checkbox('allow_other_users_refedit'),
  ]),
  openSave.group('objectarx_applications', [
    openSave.select('demand_load_objectarx_apps', [
      'arx_object_detect_and_command_invoke', 'arx_object_detect', 'arx_disabled',
    ]),
    openSave.select('proxy_images_for_custom_objects', [
      'proxy_show_graphics', 'proxy_show_bounding_boxes', 'proxy_do_not_show',
    ]),
    openSave.checkbox('show_proxy_info_dialog'),
  ]),
]);

const OPEN_SAVE_ADDITIONAL: readonly PendingGroup[] = Object.freeze([
  openSave.group('additional', [
    real('dxfVersion'),
    real('acisVersion'),
    real('recoveryInterval'),
    real('importMaxMeshEdges'),
  ]),
]);

const OPEN_SAVE_PAGE: PendingPage = Object.freeze({
  tab: 'openSave',
  layout: 'form',
  columns: Object.freeze([OPEN_SAVE_LEFT, OPEN_SAVE_RIGHT]),
  groups: Object.freeze([...OPEN_SAVE_LEFT, ...OPEN_SAVE_RIGHT]),
  additionalGroups: OPEN_SAVE_ADDITIONAL,
});

// --- Plot and Publish -----------------------------------------------------

const plot = helpers('plot');

const PLOT_LEFT: readonly PendingGroup[] = Object.freeze([
  plot.group('default_plot_settings', [
    plot.radio('use_default_output_device'),
    plot.select('default_output_device', ['default_plot_device'], true),
    plot.radio('use_last_successful_plot_settings'),
    plot.button('add_or_configure_plotters'),
  ]),
  plot.group('plot_to_file', [
    plot.path('default_location'),
    plot.button('browse_default_location'),
  ]),
  plot.group('background_processing', [
    plot.checkbox('plotting'),
    plot.checkbox('publishing'),
  ]),
  plot.group('plot_publish_log', [
    plot.checkbox('automatically_save_log'),
    plot.radio('save_one_continuous_plot_log'),
    plot.radio('save_one_log_file_per_plot'),
  ]),
  plot.group('auto_publish', [
    plot.checkbox('automatic_publish'),
    plot.button('automatic_publish_settings'),
  ]),
]);

const PLOT_RIGHT: readonly PendingGroup[] = Object.freeze([
  plot.group('general_plot_options', [
    plot.radioGroup('when_changing_plot_device', [
      'keep_layout_paper_size', 'use_device_paper_size',
    ]),
    plot.select('system_printer_spool_alert', [
      'spool_always_alert', 'spool_alert_first', 'spool_never_alert',
      'spool_never_alert_no_log',
    ]),
    plot.select('ole_plot_quality', [
      'ole_auto', 'ole_line_art', 'ole_text', 'ole_graphics', 'ole_image',
      'ole_high_quality_photograph',
    ]),
    plot.checkbox('use_ole_application'),
    plot.checkbox('hide_system_printers'),
  ]),
  plot.group('plot_offset', [
    plot.radio('printable_area'),
    plot.radio('edge_of_paper'),
  ]),
  plot.leaf('plot_stamp_settings', 'button'),
  plot.leaf('plot_style_table_settings', 'button'),
]);

const PLOT_ADDITIONAL: readonly PendingGroup[] = Object.freeze([
  plot.group('additional', [real('plotFormat')]),
]);

const PLOT_PAGE: PendingPage = Object.freeze({
  tab: 'plot',
  layout: 'form',
  columns: Object.freeze([PLOT_LEFT, PLOT_RIGHT]),
  groups: Object.freeze([...PLOT_LEFT, ...PLOT_RIGHT]),
  additionalGroups: PLOT_ADDITIONAL,
});

export const PRIMARY_PARITY_PAGES = Object.freeze({
  display: DISPLAY_PAGE,
  openSave: OPEN_SAVE_PAGE,
  plot: PLOT_PAGE,
});
