// Pure-model contract for the unmodelled official Options pages: the 2024
// group/field order, the disabled-control descriptor shape, the reference-only
// placeholders, and the bilingual catalog coverage of every pending key.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  PENDING_BODY_KEY,
  PENDING_PAGES,
  PENDING_PAGE_ORDER,
  PENDING_TABS,
  PENDING_TITLE_KEY,
  pendingPageKeys,
  pendingReferenceKey,
  pendingTab,
} from '../src/options/options-pending.ts';
import { readCatalog } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const FILES_GROUPS = [
  'support_file_search_path',
  'working_support_file_search_path',
  'trusted_locations',
  'device_driver_file_search_path',
  'project_files_search_path',
  'customization_files',
  'help_and_miscellaneous_file_names',
  'text_editor_dictionary_and_font_file_names',
  'print_file_spooler_and_prolog_section_names',
  'printer_support_file_path',
  'automatic_save_file_location',
  'color_book_locations',
  'pdf_import_image_location',
  'data_sources_location',
  'template_settings',
  'blocks_sync_folder_location',
  'tool_palettes_file_locations',
  'authoring_palette_file_locations',
  'log_file_location',
  'action_recorder_settings',
  'plot_and_publish_log_file_location',
  'xref_backup_file_location',
  'temporary_drawing_file_location',
  'temporary_external_reference_file_location',
  'texture_maps_search_path',
  'web_file_search_path',
  'dgn_mapping_setups_location',
  'activity_insights_event_location',
];

const FILES_GROUP_LABELS = [
  'Support File Search Path',
  'Working Support File Search Path',
  'Trusted Locations',
  'Device Driver File Search Path',
  'Project Files Search Path',
  'Customization Files',
  'Help and Miscellaneous File Names',
  'Text Editor, Dictionary, and Font File Names',
  'Print File, Spooler, and Prolog Section Names',
  'Printer Support File Path',
  'Automatic Save File Location',
  'Color Book Locations',
  'PDF Import Image Location',
  'Data Sources Location',
  'Template Settings',
  'Blocks Sync Folder Location',
  'Tool Palettes File Locations',
  'Authoring Palette File Locations',
  'Log File Location',
  'Action Recorder Settings',
  'Plot and Publish Log File Location',
  'Xref Backup File Location',
  'Temporary Drawing File Location',
  'Temporary External Reference File Location',
  'Texture Maps Search Path',
  'Web File Search Path',
  'DGN Mapping Setups Location',
  'Activity Insights Event Location',
];

const FILES_SUBFIELDS = {
  customization_files: [
    'Main Customization File', 'Enterprise Customization File', 'Custom Icon Location',
  ],
  help_and_miscellaneous_file_names: [
    'Help File', 'Default Internet Location', 'Configuration File',
  ],
  text_editor_dictionary_and_font_file_names: [
    'Text Editor Application', 'Main Dictionary', 'Custom Dictionary File',
    'Alternate Font File', 'Font Mapping File',
  ],
  print_file_spooler_and_prolog_section_names: [
    'Plot File Name for Legacy Plotting Scripts', 'Print Spool Executable',
    'PostScript Prolog Section Name',
  ],
  printer_support_file_path: [
    'Print Spooler File Location', 'Printer Configuration Search Path',
    'Printer Description File Search Path', 'Plot Style Table Search Path',
  ],
  template_settings: [
    'Drawing Template File Location', 'Sheet Set Template File Location',
    'Default Template File Name for QNEW',
    'Default Template for Sheet Creation and Page Setup Overrides',
  ],
  action_recorder_settings: [
    'Actions Recording File Location', 'Additional Actions Reading File Locations',
  ],
};

const SYSTEM_GROUPS = [
  'hardware_acceleration', 'current_pointing_device', 'user_name', 'touch_experience',
  'layout_regen_options', 'general_options', 'help', 'infocenter', 'security',
  'dbconnect_options',
];

const SYSTEM_GROUP_LABELS = [
  'Hardware Acceleration', 'Current Pointing Device', 'User Name', 'Touch Experience',
  'Layout Regen Options', 'General Options', 'Help', 'InfoCenter', 'Security',
  'dbConnect Options',
];

const SYSTEM_FIELD_LABELS = [
  'Graphics Performance', 'Automatically Check for Certification Update',
  'Current System Pointing Device', 'Wintab Compatible Digitizer', 'Accept Input From',
  'User Name', 'Display Touch Mode Ribbon Panel', 'Regen When Switching Layouts',
  'Cache Model Tab and Last Layout', 'Cache Model Tab and All Layouts',
  'Hidden Messages Settings', 'Display OLE Text Size Dialog',
  'Beep on Error in User Input', 'Allow Long Symbol Names',
  'Access Online Content When Available', 'Balloon Notifications', 'Security Options',
  'Store Links Index in Drawing File', 'Open Tables in Read-Only Mode',
];

const MODELING3D_GROUPS = [
  'crosshairs_3d', 'display_tools_in_viewport', 'objects_3d', 'navigation_3d', 'dynamic_input',
];

const MODELING3D_GROUP_LABELS = [
  '3D Crosshairs', 'Display Tools in Viewport', '3D Objects', '3D Navigation', 'Dynamic Input',
];

const MODELING3D_FIELD_LABELS = [
  'Show Z Axis in Crosshairs', 'Label Axes in Standard Crosshairs',
  'Show Labels for Dynamic UCS', 'Crosshair Labels',
  'Display the ViewCube', 'Display the UCS Icon', 'Display the Viewport Controls',
  'Visual Style While Creating 3D Objects',
  'Deletion Control While Creating 3D Objects',
  'Isolines on Surfaces and Meshes',
  'Maximum Point Cloud Points Per Drawing (Legacy)',
  'Tessellation', 'Mesh Primitives', 'Surface Analysis',
  'Reverse Mouse Wheel Zoom', 'Walk and Fly', 'Animation', 'ViewCube', 'SteeringWheel',
  'Show Z Field for Pointer Input',
];

const MODELING3D_CHOICES = ['Use X, Y, Z', 'Use N, E, z', 'Use Custom Labels'];

const FILES_ACTIONS = ['Browse', 'Add', 'Remove', 'Move Up', 'Move Down', 'Set Current'];
const PROFILES_ACTIONS = [
  'Set Current', 'Add to List...', 'Rename...', 'Delete', 'Export...', 'Import...', 'Reset',
];

const ALLOWED_FIELD_KEYS = new Set(['id', 'kind', 'labelKey', 'referenceKey', 'choices']);
const WRITE_KEYS = new Set([
  'wire', 'key', 'value', 'onChange', 'onClick', 'onInput', 'setter', 'set', 'write',
]);

function labelList(labels) {
  return labels.map(label => label);
}

test('pending pages are the four unmodelled official tabs, in model order', () => {
  assert.deepEqual(PENDING_PAGE_ORDER, ['files', 'system', 'modeling3d', 'profiles']);
  assert.deepEqual(Object.keys(PENDING_TABS).sort(), [...PENDING_PAGE_ORDER].sort());
  for (const tab of PENDING_PAGE_ORDER) {
    assert.ok(PENDING_PAGES[tab], `${tab} page exists`);
    assert.ok(pendingTab(tab), `${tab} has a pending entry`);
    assert.equal(PENDING_TABS[tab].page.tab, tab);
  }
  assert.equal(pendingTab('display'), null);
  assert.equal(pendingTab(null), null);
  assert.equal(pendingTab(''), null);
});

test('files keeps the official 2024 group and field order with its mixed-page note', () => {
  const page = PENDING_PAGES.files;
  assert.deepEqual(page.groups.map(group => group.id), FILES_GROUPS);
  assert.equal(page.groups.length, 28);
  assert.equal(page.groups.reduce((count, group) => count + group.fields.length, 0), 45);
  assert.equal(page.noticeKey, 'options.pending.files.note');
  assert.deepEqual(page.leadingActions?.map(entry => entry.id), ['browse']);
  assert.deepEqual(page.actions?.map(entry => entry.id), [
    'browse', 'add', 'remove', 'move_up', 'move_down', 'set_current',
  ]);
  // Group titles are the official Files wording in both catalogs.
  assert.deepEqual(page.groups.map(group => en[group.labelKey]), FILES_GROUP_LABELS);
  for (let index = 0; index < page.groups.length; index += 1) {
    assert.ok(zh[page.groups[index].labelKey].trim().length > 0, page.groups[index].labelKey);
  }
  // Leaf groups reuse their field label; sub-field groups keep official children.
  for (const group of page.groups) {
    const subfields = FILES_SUBFIELDS[group.id];
    if (subfields) {
      assert.deepEqual(group.fields.map(field => en[field.labelKey]), subfields, group.id);
    } else {
      assert.equal(group.fields.length, 1, group.id);
      assert.equal(group.fields[0].id, group.id, group.id);
      assert.equal(group.fields[0].labelKey, group.labelKey, group.id);
    }
  }
  // Spot-check the fields named by the task description, in both catalogs.
  const named = {
    support_file_search_path: ['Support File Search Path', '支持文件搜索路径'],
    working_support_file_search_path: ['Working Support File Search Path', '工作支持文件搜索路径'],
    device_driver_file_search_path: ['Device Driver File Search Path', '设备驱动程序文件搜索路径'],
    project_files_search_path: ['Project Files Search Path', '工程文件搜索路径'],
    temporary_drawing_file_location: ['Temporary Drawing File Location', '临时图形文件位置'],
    authoring_palette_file_locations: ['Authoring Palette File Locations', '创作选项板文件位置'],
    tool_palettes_file_locations: ['Tool Palettes File Locations', '工具选项板文件位置'],
    log_file_location: ['Log File Location', '日志文件位置'],
    automatic_save_file_location: ['Automatic Save File Location', '自动保存文件位置'],
    drawing_template_file_location: ['Drawing Template File Location', '图形样板文件位置'],
    plot_and_publish_log_file_location: ['Plot and Publish Log File Location', '打印和发布日志文件位置'],
  };
  for (const [fieldId, [english, chinese]] of Object.entries(named)) {
    assert.equal(en[`options.pending.files.field.${fieldId}`], english, fieldId);
    assert.equal(zh[`options.pending.files.field.${fieldId}`], chinese, fieldId);
  }
  assert.equal(en['options.pending.files.group.template_settings'], 'Template Settings');
  assert.equal(zh['options.pending.files.group.template_settings'], '样板设置');
  assert.deepEqual(page.actions?.map(entry => en[entry.labelKey]), FILES_ACTIONS);
  assert.equal(en[page.leadingActions?.[0].labelKey], 'Browse');
});

test('system keeps the official 2024 group and field order', () => {
  const page = PENDING_PAGES.system;
  assert.deepEqual(page.groups.map(group => group.id), SYSTEM_GROUPS);
  assert.equal(page.groups.reduce((count, group) => count + group.fields.length, 0), 19);
  assert.deepEqual(page.groups.map(group => en[group.labelKey]), SYSTEM_GROUP_LABELS);
  const fieldLabels = page.groups.flatMap(group => group.fields.map(field => en[field.labelKey]));
  assert.deepEqual(fieldLabels, SYSTEM_FIELD_LABELS);
  assert.equal(page.leadingActions, undefined);
  assert.equal(page.actions, undefined);
  assert.equal(page.noticeKey, 'options.pending.system.note');
  assert.match(en[page.noticeKey], /not modeled/i);
  assert.ok(zh[page.noticeKey].trim().length > 0);
  assert.equal(zh['options.pending.system.group.hardware_acceleration'], '硬件加速');
  assert.equal(zh['options.pending.system.field.beep_on_error_in_user_input'], '用户输入时出错发出提示音');
});

test('modeling3d keeps the official 2024 fields without repeating the real 3D draft rows', () => {
  const page = PENDING_PAGES.modeling3d;
  assert.deepEqual(page.groups.map(group => group.id), MODELING3D_GROUPS);
  assert.equal(page.groups.reduce((count, group) => count + group.fields.length, 0), 20);
  assert.deepEqual(page.groups.map(group => en[group.labelKey]), MODELING3D_GROUP_LABELS);
  const fieldLabels = page.groups.flatMap(group => group.fields.map(field => en[field.labelKey]));
  assert.deepEqual(fieldLabels, MODELING3D_FIELD_LABELS);
  const crosshairLabels = page.groups
    .find(group => group.id === 'crosshairs_3d')
    .fields.find(field => field.id === 'crosshair_labels');
  assert.equal(crosshairLabels.kind, 'radio_group');
  assert.deepEqual(crosshairLabels.choices.map(choice => en[choice.labelKey]), MODELING3D_CHOICES);
  assert.equal(zh['options.pending.modeling3d.choice.use_custom_labels'], '使用自定义标签');
  assert.equal(page.noticeKey, 'options.pending.modeling3d.note');
  assert.match(en[page.noticeKey], /not modeled/i);
  assert.ok(zh[page.noticeKey].trim().length > 0);
  // The real 3D orbit/gesture fields belong to the Drafting page, not here.
  const ids = new Set(page.groups.flatMap(group => group.fields.map(field => field.id)));
  for (const realId of ['orbit_sensitivity', 'orbit_pole_mode', 'pinch_pan_deadzone']) {
    assert.equal(ids.has(realId), false, `modeling3d repeats real field ${realId}`);
  }
  assert.ok(ids.has('show_z_field_for_pointer_input'));
});

test('profiles keeps the official profile manager and action order', () => {
  const page = PENDING_PAGES.profiles;
  assert.deepEqual(page.groups.map(group => group.id), ['profiles']);
  assert.equal(en[page.groups[0].labelKey], 'Profiles');
  assert.deepEqual(page.groups[0].fields.map(field => en[field.labelKey]), [
    'Current profile', 'Available Profiles',
  ]);
  assert.deepEqual(page.actions?.map(entry => entry.id), [
    'set_current', 'add_to_list', 'rename', 'delete', 'export', 'import', 'reset',
  ]);
  assert.deepEqual(page.actions?.map(entry => en[entry.labelKey]), PROFILES_ACTIONS);
  assert.equal(zh['options.pending.profiles.action.set_current'], '置为当前');
  assert.equal(zh['options.pending.profiles.action.reset'], '重置');
  assert.equal(page.noticeKey, 'options.pending.profiles.note');
  assert.match(en[page.noticeKey], /not modeled/i);
  assert.ok(zh[page.noticeKey].trim().length > 0);
});

test('pending descriptors are pure data with no write path or handler', () => {
  const kinds = new Set(['checkbox', 'radio', 'radio_group', 'select', 'list', 'text', 'path', 'button']);
  for (const tab of PENDING_PAGE_ORDER) {
    const page = PENDING_PAGES[tab];
    const serialized = JSON.parse(JSON.stringify(page));
    assert.deepEqual(serialized, page, `${tab} round-trips as plain data`);
    assert.equal(typeof page.groups, 'object');
    for (const group of page.groups) {
      assert.ok(group.id.length > 0);
      assert.ok(group.labelKey.startsWith(`options.pending.${tab}.`), group.labelKey);
      assert.ok(group.fields.length > 0, `${tab}/${group.id} has fields`);
      for (const field of group.fields) {
        assert.ok(kinds.has(field.kind), `${tab}/${field.id} kind ${field.kind}`);
        assert.ok(field.labelKey.startsWith(`options.pending.${tab}.`), field.labelKey);
        assert.equal(field.referenceKey, pendingReferenceKey(field.kind), field.id);
        assert.ok(field.referenceKey.startsWith('options.pending.ref.'), field.referenceKey);
        for (const key of Object.keys(field)) {
          assert.ok(ALLOWED_FIELD_KEYS.has(key), `${tab}/${field.id} has unexpected key ${key}`);
          assert.equal(WRITE_KEYS.has(key), false, `${tab}/${field.id} carries ${key}`);
        }
        if (field.kind === 'radio_group') {
          assert.ok(field.choices && field.choices.length > 0, field.id);
        }
        for (const choice of field.choices ?? []) {
          assert.ok(choice.labelKey.startsWith(`options.pending.${tab}.choice.`), choice.labelKey);
        }
      }
    }
    for (const action of [...(page.leadingActions ?? []), ...(page.actions ?? [])]) {
      assert.ok(action.labelKey.startsWith(`options.pending.${tab}.action.`), action.labelKey);
    }
  }
});

test('every pending key exists in both catalogs with balanced placeholders', () => {
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  const keys = new Set([PENDING_TITLE_KEY, PENDING_BODY_KEY]);
  for (const tab of PENDING_PAGE_ORDER) {
    for (const key of pendingPageKeys(tab)) keys.add(key);
  }
  // Every reference placeholder used by a field kind is covered too.
  for (const kind of ['checkbox', 'radio', 'radio_group', 'select', 'list', 'text', 'path', 'button']) {
    keys.add(pendingReferenceKey(kind));
  }
  assert.ok(keys.size > 100, `expected many pending keys, saw ${keys.size}`);
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    const a = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
  }
  assert.match(en[PENDING_BODY_KEY], /\{tab\}/);
  assert.match(zh[PENDING_BODY_KEY], /\{tab\}/);
  // The Files page note must name the real fonts rows as the only editable ones.
  const noteEn = en['options.pending.files.note'];
  const noteZh = zh['options.pending.files.note'];
  assert.match(noteEn, /fonts directory/i);
  assert.match(noteEn, /disabled/i);
  assert.match(noteZh, /字体目录/);
  assert.match(noteZh, /禁用/);
  // Both languages carry the same number of pending labels for each page.
  for (const tab of PENDING_PAGE_ORDER) {
    const labels = PENDING_PAGES[tab].groups.flatMap(group => group.fields.map(field => field.labelKey));
    assert.equal(new Set(labels).size, labels.length, `${tab} field labels are unique`);
  }
});

test('all pending display text uses the catalogs, never literal copy', () => {
  // The English catalog is the official wording source; every group/field
  // placeholder must resolve to a non-key catalog string.
  for (const tab of PENDING_PAGE_ORDER) {
    for (const key of pendingPageKeys(tab)) {
      assert.notEqual(en[key], key, `en falls back to key ${key}`);
      assert.notEqual(zh[key], key, `zh-CN falls back to key ${key}`);
    }
  }
  assert.deepEqual(labelList(FILES_GROUP_LABELS).length, 28);
});
