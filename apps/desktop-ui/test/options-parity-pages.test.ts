// Official grouped parity for the seven Options pages: Display, Open and Save,
// Plot and Publish, User Preferences, Drafting, 3D Modeling, Selection.
//
// Each page is two official group-box columns. Its existing real settings rows
// keep their read/write/validation path: the rows with an official home are
// placed back inside their official group through `real(...)` slots, and the
// product-specific rows sit in one Additional Settings group below the official
// layout. The remaining official rows are disabled controls with the shared
// short reason. No long development notice survives.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  PENDING_PAGES,
  PENDING_UNAVAILABLE_KEY,
  pageHasRealFields,
  pendingPageKeys,
  pendingTab,
} from '../src/options/options-pending.ts';
import { OPTIONS_FIELDS, fieldsForTab } from '../src/options/options.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PARITY_TABS = ['display', 'openSave', 'plot', 'user', 'drafting', 'modeling3d', 'selection'];

const COLUMNS = {
  display: [
    ['window_elements', 'layout_elements'],
    ['display_resolution', 'display_performance', 'crosshair_size', 'fade_control'],
  ],
  openSave: [
    ['file_save', 'file_safety_precautions'],
    ['file_open', 'application_menu', 'external_references', 'objectarx_applications'],
  ],
  plot: [
    ['default_plot_settings', 'plot_to_file', 'background_processing', 'plot_publish_log', 'auto_publish'],
    ['general_plot_options', 'plot_offset', 'plot_stamp_settings', 'plot_style_table_settings'],
  ],
  user: [
    ['windows_standard_behavior', 'insertion_scale', 'hyperlink', 'fields'],
    [
      'coordinate_data_entry_priority', 'associative_dimensioning', 'undo_redo',
      'block_editor_settings', 'lineweight_settings', 'default_scale_list',
    ],
  ],
  drafting: [
    ['autosnap_settings', 'autosnap_marker_size', 'object_snap_options'],
    [
      'autotrack_settings', 'alignment_point_acquisition', 'aperture_size',
      'drafting_tooltip_appearance', 'lights_glyph_settings', 'cameras_glyph_settings',
    ],
  ],
  modeling3d: [
    ['crosshairs_3d', 'display_tools_in_viewport'],
    ['objects_3d', 'navigation_3d', 'dynamic_input'],
  ],
  selection: [
    ['pickbox_size', 'selection_modes', 'ribbon_options'],
    ['grip_size', 'grips', 'preview'],
  ],
};

const GROUP_LABELS = {
  display: [
    'Window Elements', 'Layout elements', 'Display resolution', 'Display performance',
    'Crosshair size', 'Fade control',
  ],
  openSave: [
    'File Save', 'File Safety Precautions', 'File Open', 'Application Menu',
    'External References (Xrefs)', 'ObjectARX Applications',
  ],
  plot: [
    'Default Plot Settings For New Drawings', 'Plot To File', 'Background Processing Options',
    'Plot and Publish Log File', 'Auto Publish', 'General Plot Options',
    'Specify Plot Offset Relative To', 'Plot Stamp Settings...', 'Plot Style Table Settings...',
  ],
  user: [
    'Windows Standard Behavior', 'Insertion Scale', 'Hyperlink', 'Fields',
    'Priority for Coordinate Data Entry', 'Associative Dimensioning', 'Undo/Redo',
    'Block Editor Settings...', 'Lineweight Settings...', 'Default Scale List...',
  ],
  drafting: [
    'AutoSnap Settings', 'AutoSnap Marker Size', 'Object Snap Options',
    'AutoTrack Settings', 'Alignment Point Acquisition', 'Aperture Size',
    'Drafting Tooltip Settings...', 'Lights Glyph Settings...', 'Cameras Glyph Settings...',
  ],
  modeling3d: [
    '3D Crosshairs', 'Display Tools in Viewport', '3D Objects', '3D Navigation', 'Dynamic Input',
  ],
  selection: [
    'Pickbox size', 'Selection modes', 'Ribbon options',
    'Grip size', 'Grips', 'Preview',
  ],
};

const REAL_SLOTS = {
  display: [
    'theme', 'backgroundModel', 'backgroundPaper', 'grid', 'axes', 'selectionHighlight',
    'snapHints', 'gpuStorageDisabled', 'gpuBudgetPercent', 'msaaMode', 'crosshairSize',
  ],
  openSave: ['dxfVersion', 'acisVersion', 'recoveryInterval', 'importMaxMeshEdges'],
  plot: ['plotFormat'],
  user: [
    'drawingUnit', 'displayUnit', 'unitPrecision', 'language', 'wgpuBackend', 'formatNoticeEnabled',
  ],
  drafting: [
    'snapEnabled', 'snapSpacing', 'orbitSensitivity', 'orbitPoleMode',
    'pinchPanDeadzone', 'pinchZoomDeadzone', 'pinchSwitchChannel',
  ],
  modeling3d: ['zoomWheel'],
  selection: ['pickboxSize', 'gripSize', 'gripObjLimit', 'hoverPreview', 'apertureSize', 'leftDragPans'],
};

// Real rows with no official group of their own sit in the single Additional
// Settings group below each page's official layout. 3D Modeling has none: its
// one real row is the official Reverse Mouse Wheel Zoom row.
const ADDITIONAL_SLOTS = {
  display: [
    'backgroundModel', 'backgroundPaper', 'grid', 'axes', 'selectionHighlight', 'snapHints',
    'gpuStorageDisabled', 'gpuBudgetPercent', 'msaaMode',
  ],
  openSave: ['dxfVersion', 'acisVersion', 'recoveryInterval', 'importMaxMeshEdges'],
  plot: ['plotFormat'],
  user: ['language', 'wgpuBackend', 'formatNoticeEnabled'],
  drafting: [
    'snapEnabled', 'snapSpacing', 'orbitSensitivity', 'orbitPoleMode',
    'pinchPanDeadzone', 'pinchZoomDeadzone', 'pinchSwitchChannel',
  ],
  selection: ['apertureSize', 'leftDragPans'],
};

const PLACEHOLDER_ORDER = {
  display: [
    'display_scroll_bars', 'use_large_buttons', 'resize_ribbon_icons', 'show_tooltips',
    'tooltip_seconds_before_display', 'show_shortcut_keys', 'show_extended_tooltips',
    'extended_tooltip_delay', 'show_rollover_tooltips', 'display_file_tabs', 'colors', 'fonts',
    'display_layout_model_tabs', 'display_printable_area', 'display_paper_background',
    'display_paper_shadow', 'show_page_setup_manager', 'create_viewport',
    'arc_circle_smoothness', 'segments_in_polyline_curve', 'rendered_object_smoothness',
    'contour_lines_per_surface',
    'pan_zoom_raster_ole', 'highlight_raster_frame', 'apply_solid_fill',
    'show_text_boundary_frame', 'draw_true_silhouettes',
    'xref_display', 'in_place_edit_annotative',
  ],
  openSave: [
    'save_as', 'maintain_visual_fidelity', 'maintain_drawing_size_compatibility',
    'thumbnail_preview_settings', 'incremental_save_percentage',
    'automatic_save', 'minutes_between_saves', 'create_backup_copy', 'full_time_crc_validation',
    'maintain_log_file', 'temporary_file_extension', 'digital_signatures',
    'display_digital_signature_information',
    'recent_files_count', 'display_full_path_in_title', 'recent_files_count_app_menu',
    'demand_load_xrefs', 'allow_other_users_refedit',
    'demand_load_objectarx_apps', 'proxy_images_for_custom_objects', 'show_proxy_info_dialog',
  ],
  plot: [
    'use_default_output_device', 'default_output_device', 'use_last_successful_plot_settings',
    'add_or_configure_plotters', 'default_location', 'browse_default_location',
    'plotting', 'publishing', 'automatically_save_log', 'save_one_continuous_plot_log',
    'save_one_log_file_per_plot', 'automatic_publish', 'automatic_publish_settings',
    'when_changing_plot_device', 'system_printer_spool_alert', 'ole_plot_quality',
    'use_ole_application', 'hide_system_printers', 'printable_area', 'edge_of_paper',
    'plot_stamp_settings', 'plot_style_table_settings',
  ],
  user: [
    'double_click_editing', 'shortcut_menus', 'right_click_customization',
    'source_content_units', 'target_drawing_units', 'display_hyperlink_cursor',
    'display_background', 'field_update_settings',
    'running_object_snap', 'keyboard_entry', 'keyboard_entry_except_scripts',
    'make_new_dimensions_associative', 'combine_zoom_pan', 'combine_layer_property_changes',
    'block_editor_settings', 'lineweight_settings', 'default_scale_list',
  ],
  drafting: [
    'marker', 'magnet', 'display_autosnap_tooltip', 'display_autosnap_aperture_box', 'colors',
    'marker_size', 'ignore_hatch_objects', 'ignore_dimension_extension_lines',
    'ignore_negative_z', 'replace_z_value',
    'display_polar_tracking_vector', 'display_full_screen_tracking_vector',
    'display_autotrack_tooltip', 'automatic', 'shift_to_acquire', 'aperture_size',
    'drafting_tooltip_appearance', 'lights_glyph_settings', 'cameras_glyph_settings',
  ],
  modeling3d: [
    'show_z_axis_in_crosshairs', 'label_axes_in_standard_crosshairs',
    'show_labels_for_dynamic_ucs', 'crosshair_labels',
    'custom_label_x', 'custom_label_y', 'custom_label_z',
    'display_the_viewcube',
    'viewcube_2d_wireframe', 'viewcube_all_other_visual_styles',
    'display_the_ucs_icon',
    'ucs_icon_2d_wireframe', 'ucs_icon_all_other_visual_styles',
    'display_the_viewport_controls',
    'visual_style_while_creating_3d_objects',
    'deletion_control_while_creating_3d_objects',
    'u_isolines', 'v_isolines', 'maximum_point_cloud_points_per_drawing_legacy',
    'tessellation', 'mesh_primitives', 'surface_analysis',
    'walk_and_fly', 'animation', 'viewcube', 'steering_wheel',
    'show_z_field_for_pointer_input',
  ],
  selection: [
    'noun_verb_selection', 'shift_to_add', 'object_grouping', 'associative_hatch',
    'implied_windowing', 'press_and_drag_object', 'press_and_drag_lasso',
    'window_selection_method', 'object_limit_properties_palette', 'selection_effect_color',
    'contextual_tab_states',
    'grip_colors', 'show_grips', 'show_grips_within_blocks', 'show_grip_tips',
    'show_dynamic_grip_menu', 'allow_ctrl_cycling', 'show_single_grip_on_groups',
    'show_bounding_box_on_groups',
    'when_command_active', 'when_no_command_active', 'visual_effect_settings',
    'command_preview', 'property_preview',
  ],
};

const DEV_EN = /\b(not model(?:l)?ed|unmodell?ed|in this build|this build|this host|placeholder|official|autocad|2024)\b|reference (?:placeholder|default|only)/i;
const DEV_ZH = /未建模|本构建|本宿主|占位|官方|开发|AutoCAD|2024/;

function effectiveFields(page) {
  return page.groups.flatMap(group => group.fields);
}

function realSlots(page) {
  return pageGroups(page).flatMap(group => group.fields)
    .filter(entry => entry.kind === 'real')
    .map(entry => entry.fieldId);
}

function pageGroups(page) {
  return [...page.groups, ...(page.additionalGroups ?? [])];
}

function officialRealSlots(page) {
  return effectiveFields(page)
    .filter(entry => entry.kind === 'real')
    .map(entry => entry.fieldId);
}

function placeholders(page) {
  return effectiveFields(page).filter(entry => entry.kind !== 'real');
}

test('the seven parity pages are two-column official layouts with no omitted notice', () => {
  for (const tab of PARITY_TABS) {
    const entry = pendingTab(tab);
    assert.ok(entry, `${tab} has a grouped layout`);
    const page = entry.page;
    assert.equal(page.tab, tab);
    assert.equal(page.layout, 'form');
    assert.equal(page.noticeKey, undefined, `${tab} has no page-level notice`);
    assert.equal(page.actions, undefined, `${tab} has no action column`);
    assert.equal(pageHasRealFields(page), true, `${tab} carries real slots`);
    assert.equal(PENDING_PAGES[tab], page);
    assert.equal(page.columns.length, 2, `${tab} has two columns`);
    assert.deepEqual(
      page.columns.map(column => column.map(group => group.id)),
      COLUMNS[tab],
      `${tab} official group columns`,
    );
    assert.deepEqual(
      page.groups.map(group => group.id),
      COLUMNS[tab].flat(),
      `${tab} flattened groups follow reading order`,
    );
    assert.deepEqual(
      page.groups.map(group => en[group.labelKey]),
      GROUP_LABELS[tab],
      `${tab} official group labels`,
    );
    for (const group of page.groups) {
      assert.ok(zh[group.labelKey].trim().length > 0, `${tab}/${group.id} zh group label`);
      assert.ok(group.fields.length > 0, `${tab}/${group.id} has fields`);
    }
  }
});

test('no page keeps the old omitted-content notice or its catalog keys', async () => {
  for (const catalog of [en, zh]) {
    assert.equal(
      Object.keys(catalog).some(key => key.startsWith('options.omitted.')),
      false,
      'the omitted-notice catalog keys are gone',
    );
  }
  const dialog = await readModule('components/OptionsDialog.tsx');
  const pendingView = await readModule('components/OptionsPendingView.tsx');
  const css = await readModule('components/options.css');
  for (const source of [dialog, pendingView]) {
    assert.equal(source.includes('OmittedNotice'), false, 'the text-only notice component is gone');
    assert.equal(source.includes('options-omitted'), false, 'the omitted-notice module is gone');
  }
  assert.equal(pendingView.includes('data-omitted'), false, 'no omitted-notice markup remains');
  assert.equal(css.includes('options-omitted'), false, 'the omitted-notice CSS is gone');
});

test('every existing real row is placed exactly once on its page', () => {
  for (const tab of PARITY_TABS) {
    const page = pendingTab(tab).page;
    const realFields = fieldsForTab(tab).map(field => field.id);
    assert.deepEqual([...realFields].sort(), [...REAL_SLOTS[tab]].sort(), `${tab} real field baseline`);
    const placed = realSlots(page);
    assert.deepEqual(placed.sort(), [...realFields].sort(), `${tab} real slots cover every real row`);
    assert.equal(new Set(placed).size, placed.length, `${tab} real slots are unique`);
    for (const fieldId of placed) {
      const field = OPTIONS_FIELDS.find(entry => entry.id === fieldId);
      assert.ok(field, `${tab}/${fieldId} exists`);
      assert.equal(field.tab, tab, `${tab}/${fieldId} sits on its own tab`);
      assert.ok(
        pageGroups(page).some(group => group.fields.some(
          entry => entry.kind === 'real' && entry.fieldId === fieldId,
        )),
        `${tab}/${fieldId} is inside a group box`,
      );
    }
  }
});

test('product-specific rows sit in one Additional Settings group at the page end', () => {
  for (const tab of PARITY_TABS) {
    const page = pendingTab(tab).page;
    const extras = page.additionalGroups ?? [];
    const expected = ADDITIONAL_SLOTS[tab] ?? [];
    if (expected.length === 0) {
      assert.equal(extras.length, 0, `${tab} has no additional group`);
      continue;
    }
    assert.equal(extras.length, 1, `${tab} has one additional group`);
    const group = extras[0];
    assert.equal(group.id, 'additional');
    assert.equal(en[group.labelKey], 'Additional Settings', `${tab} additional group label`);
    assert.equal(zh[group.labelKey], '附加设置', `${tab} additional group label`);
    assert.deepEqual(
      group.fields.map(entry => entry.kind),
      expected.map(() => 'real'),
      `${tab} additional group only holds real rows`,
    );
    assert.deepEqual(
      group.fields.map(entry => entry.fieldId),
      expected,
      `${tab} additional rows`,
    );
    for (const fieldId of expected) {
      assert.equal(officialRealSlots(page).includes(fieldId), false,
        `${tab}/${fieldId} is not mixed into an official group`);
      assert.equal(page.groups.includes(group), false, `${tab} additional group is not official`);
      assert.equal(page.columns.flat().includes(group), false,
        `${tab} additional group is not in the official columns`);
    }
    assert.equal(group.fields.some(entry => entry.kind !== 'real'), false);
  }
});

test('real rows sit in their matching official groups', () => {
  const groupOf = (tab, fieldId) => {
    const page = pendingTab(tab).page;
    const group = page.groups.find(item => item.fields.some(
      entry => entry.kind === 'real' && entry.fieldId === fieldId,
    ));
    return group ? group.id : null;
  };
  // Display: theme in Window Elements, crosshair size in its own group, GPU
  // rows in Additional Settings.
  assert.equal(groupOf('display', 'theme'), 'window_elements');
  assert.equal(groupOf('display', 'crosshairSize'), 'crosshair_size');
  // User Preferences: units in Insertion Scale.
  assert.equal(groupOf('user', 'drawingUnit'), 'insertion_scale');
  assert.equal(groupOf('user', 'displayUnit'), 'insertion_scale');
  assert.equal(groupOf('user', 'unitPrecision'), 'insertion_scale');
  // 3D Modeling: the one real setting is Reverse Mouse Wheel Zoom in 3D
  // Navigation, at its official position before Walk and Fly.
  assert.equal(groupOf('modeling3d', 'zoomWheel'), 'navigation_3d');
  const navigation = pendingTab('modeling3d').page.groups.find(
    group => group.id === 'navigation_3d',
  );
  assert.deepEqual(navigation.fields[0], { id: 'zoomWheel', kind: 'real', fieldId: 'zoomWheel' });
  // Selection: pickbox, grip size, grip limit and hover preview in their
  // official groups.
  assert.equal(groupOf('selection', 'pickboxSize'), 'pickbox_size');
  assert.equal(groupOf('selection', 'gripSize'), 'grip_size');
  assert.equal(groupOf('selection', 'gripObjLimit'), 'grips');
  assert.equal(groupOf('selection', 'hoverPreview'), 'preview');
  // Every product-specific row stays out of the official group boxes.
  for (const [tab, fieldIds] of Object.entries(ADDITIONAL_SLOTS)) {
    for (const fieldId of fieldIds) {
      assert.equal(groupOf(tab, fieldId), null, `${tab}/${fieldId} is not in an official group`);
    }
  }
});

test('each page preserves the official placeholder order without duplicating real rows', () => {
  for (const tab of PARITY_TABS) {
    const page = pendingTab(tab).page;
    assert.deepEqual(
      placeholders(page).map(entry => entry.id),
      PLACEHOLDER_ORDER[tab],
      `${tab} official placeholder order`,
    );
    // Each real row is not also described by a placeholder carrying its label.
    const realLabelsEn = new Set(
      OPTIONS_FIELDS.filter(field => field.tab === tab).map(field => en[field.labelKey].toLowerCase()),
    );
    const realLabelsZh = new Set(
      OPTIONS_FIELDS.filter(field => field.tab === tab).map(field => zh[field.labelKey].toLowerCase()),
    );
    for (const entry of placeholders(page)) {
      assert.equal(realLabelsEn.has(en[entry.labelKey].toLowerCase()), false,
        `${tab}/${entry.id} duplicates a real row label in en`);
      assert.equal(realLabelsZh.has(zh[entry.labelKey].toLowerCase()), false,
        `${tab}/${entry.id} duplicates a real row label in zh`);
    }
    // The shared reason stays the short neutral phrase.
    for (const entry of placeholders(page)) {
      assert.equal(entry.referenceKey, PENDING_UNAVAILABLE_KEY, `${tab}/${entry.id}`);
    }
    assert.equal(en[PENDING_UNAVAILABLE_KEY], 'Unavailable');
    assert.equal(zh[PENDING_UNAVAILABLE_KEY], '当前不可用');
  }
});

test('official control shapes and select choices match the reference page', () => {
  const byId = (tab, id) => placeholders(pendingTab(tab).page)
    .find(entry => entry.id === id);
  // Display.
  assert.equal(byId('display', 'display_scroll_bars').kind, 'checkbox');
  assert.equal(byId('display', 'colors').kind, 'button');
  assert.equal(byId('display', 'arc_circle_smoothness').kind, 'text');
  assert.equal(byId('display', 'xref_display').kind, 'text');
  // Open and Save.
  assert.equal(byId('openSave', 'save_as').kind, 'select');
  assert.deepEqual(
    byId('openSave', 'save_as').choices.map(choice => en[choice.labelKey]),
    ['Drawing (*.dwg)', 'DXF (*.dxf)', 'Drawing Template (*.dwt)'],
  );
  assert.equal(byId('openSave', 'automatic_save').kind, 'checkbox');
  assert.equal(byId('openSave', 'minutes_between_saves').kind, 'text');
  assert.equal(byId('openSave', 'digital_signatures').kind, 'button');
  assert.equal(byId('openSave', 'demand_load_xrefs').kind, 'select');
  assert.deepEqual(
    byId('openSave', 'demand_load_xrefs').choices.map(choice => en[choice.labelKey]),
    ['Enabled with copy', 'Enabled', 'Disabled'],
  );
  assert.deepEqual(
    byId('openSave', 'proxy_images_for_custom_objects').choices.map(choice => en[choice.labelKey]),
    ['Show proxy graphics', 'Show proxy bounding boxes', 'Do not show proxy graphics'],
  );
  // Plot and Publish.
  assert.equal(byId('plot', 'use_default_output_device').kind, 'radio');
  assert.equal(byId('plot', 'default_output_device').kind, 'select');
  assert.equal(byId('plot', 'default_output_device').hideLabel, true);
  assert.equal(byId('plot', 'plotting').kind, 'checkbox');
  assert.equal(byId('plot', 'save_one_continuous_plot_log').kind, 'radio');
  assert.equal(byId('plot', 'add_or_configure_plotters').kind, 'button');
  assert.equal(byId('plot', 'when_changing_plot_device').kind, 'radio_group');
  assert.deepEqual(
    byId('plot', 'when_changing_plot_device').choices.map(choice => en[choice.labelKey]),
    ['Keep the layout paper size if possible', 'Use the plot device paper size'],
  );
  assert.equal(byId('plot', 'system_printer_spool_alert').kind, 'select');
  assert.equal(byId('plot', 'printable_area').kind, 'radio');
  assert.equal(byId('plot', 'plot_stamp_settings').kind, 'button');
  // User Preferences.
  assert.equal(byId('user', 'double_click_editing').kind, 'checkbox');
  assert.equal(byId('user', 'source_content_units').kind, 'select');
  assert.equal(byId('user', 'target_drawing_units').kind, 'select');
  assert.equal(byId('user', 'running_object_snap').kind, 'radio');
  assert.equal(byId('user', 'make_new_dimensions_associative').kind, 'checkbox');
  assert.equal(byId('user', 'default_scale_list').kind, 'button');
  // Drafting.
  assert.equal(byId('drafting', 'marker').kind, 'checkbox');
  assert.equal(byId('drafting', 'marker_size').kind, 'text');
  assert.equal(byId('drafting', 'automatic').kind, 'radio');
  assert.equal(byId('drafting', 'aperture_size').kind, 'text');
  assert.equal(byId('drafting', 'drafting_tooltip_appearance').kind, 'button');
  // 3D Modeling.
  assert.equal(byId('modeling3d', 'show_z_axis_in_crosshairs').kind, 'checkbox');
  assert.equal(byId('modeling3d', 'crosshair_labels').kind, 'radio_group');
  assert.deepEqual(
    byId('modeling3d', 'crosshair_labels').choices.map(choice => en[choice.labelKey]),
    ['Use X, Y, Z', 'Use N, E, z', 'Use Custom Labels'],
  );
  assert.equal(byId('modeling3d', 'custom_label_x').kind, 'text');
  assert.equal(byId('modeling3d', 'display_the_viewcube').kind, 'checkbox');
  assert.equal(byId('modeling3d', 'viewcube_2d_wireframe').kind, 'checkbox');
  assert.equal(byId('modeling3d', 'viewcube_2d_wireframe').nested, true);
  assert.equal(byId('modeling3d', 'ucs_icon_all_other_visual_styles').nested, true);
  assert.equal(byId('modeling3d', 'visual_style_while_creating_3d_objects').kind, 'select');
  assert.equal(byId('modeling3d', 'deletion_control_while_creating_3d_objects').kind, 'select');
  assert.equal(byId('modeling3d', 'u_isolines').kind, 'text');
  assert.equal(byId('modeling3d', 'maximum_point_cloud_points_per_drawing_legacy').kind, 'text');
  assert.equal(byId('modeling3d', 'tessellation').kind, 'button');
  assert.equal(byId('modeling3d', 'walk_and_fly').kind, 'button');
  assert.equal(byId('modeling3d', 'steering_wheel').kind, 'button');
  assert.equal(byId('modeling3d', 'show_z_field_for_pointer_input').kind, 'checkbox');
  // Selection.
  assert.equal(byId('selection', 'noun_verb_selection').kind, 'checkbox');
  assert.equal(byId('selection', 'window_selection_method').kind, 'select');
  assert.equal(byId('selection', 'selection_effect_color').kind, 'select');
  assert.equal(byId('selection', 'contextual_tab_states').kind, 'button');
  assert.equal(byId('selection', 'grip_colors').kind, 'button');
  assert.equal(byId('selection', 'command_preview').kind, 'checkbox');
});

test('every parity layout key exists in both catalogs, with neutral bilingual copy', () => {
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  const keys = new Set([PENDING_UNAVAILABLE_KEY]);
  for (const tab of PARITY_TABS) {
    for (const key of pendingPageKeys(tab)) keys.add(key);
  }
  assert.ok(keys.size > 210, `expected many parity keys, saw ${keys.size}`);
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(DEV_EN.test(en[key]), false, `en dev tone in ${key}: ${en[key]}`);
    assert.equal(DEV_ZH.test(zh[key]), false, `zh-CN dev tone in ${key}: ${zh[key]}`);
    assert.equal(/autocad|2024/i.test(en[key]), false, `en product in ${key}`);
    assert.equal(/autocad|2024/i.test(zh[key]), false, `zh product in ${key}`);
    assert.deepEqual(
      [...en[key].matchAll(placeholder)].map(match => match[1]).sort(),
      [...zh[key].matchAll(placeholder)].map(match => match[1]).sort(),
      `placeholders differ for ${key}`,
    );
  }
  // Spot-check official wording in both languages.
  assert.equal(en['options.pending.display.group.window_elements'], 'Window Elements');
  assert.equal(zh['options.pending.display.group.window_elements'], '窗口元素');
  assert.equal(en['options.pending.openSave.group.file_safety_precautions'], 'File Safety Precautions');
  assert.equal(zh['options.pending.openSave.group.file_safety_precautions'], '文件安全措施');
  assert.equal(en['options.pending.plot.group.plot_offset'], 'Specify Plot Offset Relative To');
  assert.equal(en['options.pending.user.group.insertion_scale'], 'Insertion Scale');
  assert.equal(en['options.pending.drafting.group.object_snap_options'], 'Object Snap Options');
  assert.equal(en['options.pending.modeling3d.group.navigation_3d'], '3D Navigation');
  assert.equal(zh['options.pending.modeling3d.group.navigation_3d'], '三维导航');
  assert.equal(en['options.pending.modeling3d.field.show_z_field_for_pointer_input'], 'Show Z Field for Pointer Input');
  assert.equal(en['options.pending.selection.group.selection_modes'], 'Selection modes');
  assert.equal(en['options.pending.selection.field.grip_colors'], 'Grip Colors...');
});

test('the dialog puts real rows inside grouped layouts through the shared controls', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  const pendingView = await readModule('components/OptionsPendingView.tsx');
  const model = await readModule('options/options-pending.ts');
  const primary = await readModule('options/options-pending-display-plot.ts');
  const modeling3d = await readModule('options/options-pending-modeling3d.ts');
  const secondary = await readModule('options/options-pending-preferences.ts');
  const css = await readModule('components/options.css');
  assert.ok(model.includes('pageHasRealFields'));
  assert.ok(model.includes('additionalGroups'));
  for (const source of [model, primary, modeling3d, secondary]) {
    for (const write of ['cad_set_setting', 'writeAll', 'applyPayload', 'onChange', 'onClick']) {
      assert.equal(source.includes(write), false, `parity model mentions ${write}`);
    }
  }
  assert.ok(model.includes("entry.kind === 'real'"));
  assert.ok(dialog.includes("from '../options/options-pending.ts'"));
  assert.ok(dialog.includes('pageHasRealFields'));
  assert.ok(dialog.includes('const renderRealField = (fieldId: string)'));
  assert.ok(dialog.includes('fieldById(fieldId)'));
  assert.ok(dialog.includes('!field || !draft || !fieldVisible(field, draft)'));
  assert.ok(dialog.includes('renderReal={pageHasRealFields(pendingEntry.page) ? renderRealField : undefined}'));
  assert.ok(dialog.includes('const groupedPage = pendingEntry ? pageHasRealFields(pendingEntry.page) : false;'));
  assert.ok(dialog.includes(') : groupedPage ? ('));
  // Real rows reuse the same row/control primitives as flat rows.
  assert.ok(dialog.includes('<OptionsRow field={field} error={error} first={false} t={t} helpKey={helpKey}>'));
  assert.ok(dialog.includes('<OptionControl'));
  assert.ok(dialog.includes('onUpdate={update}'));
  assert.ok(dialog.includes('onBrowse={browse}'));
  // The pending view handles real slots with a callback; it still never carries
  // a handler itself.
  assert.ok(pendingView.includes("export type RealFieldRenderer"));
  assert.ok(pendingView.includes("if (field.kind === 'real')"));
  assert.ok(pendingView.includes('data-real-field={field.fieldId}'));
  assert.ok(pendingView.includes('options-pending__field--real'));
  assert.ok(pendingView.includes('renderReal={renderReal}'));
  assert.ok(pendingView.includes('data-additional-groups'));
  assert.ok(pendingView.includes('data-additional-group={group.id}'));
  const start = pendingView.indexOf('const PENDING_ID_PREFIX');
  const end = pendingView.length;
  const pendingSource = pendingView.slice(start, end);
  for (const handler of ['onClick', 'onChange', 'onInput', 'onSubmit', 'onBlur', 'onFocus']) {
    assert.equal(pendingSource.includes(handler), false, `pending view carries ${handler}`);
  }
  // Real rows inside groups fill the group width; the mobile layout still
  // stacks the columns.
  assert.match(css, /\.options-pending__field--real\s*\{[^}]*display:\s*block/);
  assert.match(css, /\.options-pending__field--real \.options-row\s*\{[^}]*padding:/);
  assert.match(css, /\.options-pending__field--nested\s*\{[^}]*margin-left:/);
  assert.match(css, /:root\[data-layout="mobile"\] \.options-pending__columns\s*\{[^}]*flex-direction:\s*column/);
});
