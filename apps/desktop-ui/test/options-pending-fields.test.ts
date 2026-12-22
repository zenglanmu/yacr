// Pure-model contract for the unmodelled official Options pages: the official
// column/group/control order (System two columns, Profiles list plus action
// column), the disabled-control descriptor shape, the short neutral reason,
// and the bilingual catalog coverage of every pending key.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  PENDING_PAGES,
  PENDING_PAGE_ORDER,
  PENDING_TABS,
  PENDING_UNAVAILABLE_KEY,
  pendingPageKeys,
  pendingReferenceKey,
  pendingTab,
} from '../src/options/options-pending.ts';
import { OPTIONS_FIELDS } from '../src/options/options.ts';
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

const SYSTEM_LEFT = [
  'hardware_acceleration', 'current_pointing_device', 'layout_regen_options',
];
const SYSTEM_RIGHT = [
  'general_options', 'help', 'infocenter', 'security', 'dbconnect_options',
];
const SYSTEM_GROUPS = [...SYSTEM_LEFT, ...SYSTEM_RIGHT];

const SYSTEM_GROUP_LABELS = [
  'Hardware Acceleration', 'Current Pointing Device', 'Layout Regen Options',
  'General Options', 'Help', 'InfoCenter', 'Security', 'dbConnect Options',
];

const SYSTEM_FIELD_ORDER = [
  'graphics_performance',
  'automatically_check_for_certification_update',
  'current_system_pointing_device',
  'accept_input_from',
  'regen_when_switching_layouts',
  'cache_model_tab_and_last_layout',
  'cache_model_tab_and_all_layouts',
  'hidden_messages_settings',
  'display_ole_text_size_dialog',
  'beep_on_error_in_user_input',
  'allow_long_symbol_names',
  'access_online_content_when_available',
  'balloon_notifications',
  'security_options',
  'store_links_index_in_drawing_file',
  'open_tables_in_read_only_mode',
];

const SYSTEM_FIELD_LABELS = [
  'Graphics Performance',
  'Automatically check for certification update',
  'Current System Pointing Device',
  'Accept input from:',
  'Regen when switching layouts',
  'Cache model tab and last layout',
  'Cache model tab and all layouts',
  'Hidden Messages Settings',
  'Display OLE Text Size Dialog',
  'Beep on error in user input',
  'Allow long symbol names',
  'Access online content when available',
  'Balloon Notifications',
  'Security Options',
  'Store Links index in drawing file',
  'Open tables in read-only mode',
];

const SYSTEM_FIELD_KINDS = {
  graphics_performance: 'button',
  automatically_check_for_certification_update: 'checkbox',
  current_system_pointing_device: 'select',
  accept_input_from: 'radio_group',
  regen_when_switching_layouts: 'radio',
  cache_model_tab_and_last_layout: 'radio',
  cache_model_tab_and_all_layouts: 'radio',
  hidden_messages_settings: 'button',
  display_ole_text_size_dialog: 'checkbox',
  beep_on_error_in_user_input: 'checkbox',
  allow_long_symbol_names: 'checkbox',
  access_online_content_when_available: 'checkbox',
  balloon_notifications: 'button',
  security_options: 'button',
  store_links_index_in_drawing_file: 'checkbox',
  open_tables_in_read_only_mode: 'checkbox',
};

const FILES_ACTIONS = ['Browse', 'Add', 'Remove', 'Move Up', 'Move Down', 'Set Current'];
const PROFILES_ACTIONS = [
  'Set Current', 'Add to List...', 'Rename...', 'Delete', 'Export...', 'Import...', 'Reset',
];

const ALLOWED_FIELD_KEYS = new Set([
  'id', 'kind', 'labelKey', 'referenceKey', 'choices', 'hideLabel', 'nested',
]);
const ALLOWED_REAL_KEYS = new Set(['id', 'kind', 'fieldId']);
const ALLOWED_GROUP_KEYS = new Set(['id', 'labelKey', 'fields']);
const ALLOWED_PAGE_KEYS = new Set([
  'tab', 'layout', 'columns', 'groups', 'additionalGroups', 'noticeKey', 'actions', 'actionsPlacement',
]);
const ALLOWED_ACTION_KEYS = new Set(['id', 'labelKey']);
const WRITE_KEYS = new Set([
  'wire', 'key', 'value', 'onChange', 'onClick', 'onInput', 'setter', 'set', 'write',
]);

// User-facing copy must not mention development notes, reference placeholders
// or the reference product/year. (Official English option names may contain
// the ordinary words "Reference" as in "External References".)
const DEV_EN = /\b(not model(?:l)?ed|unmodell?ed|in this build|this build|this host|placeholder|official)\b|reference (?:placeholder|default|only)|autocad|2024/i;
const DEV_ZH = /未建模|本构建|本宿主|占位|官方|开发|AutoCAD|2024/;

function allFields(page) {
  return page.groups.flatMap(group => group.fields);
}

test('pending pages cover every official layout entry in tab order', () => {
  assert.deepEqual(PENDING_PAGE_ORDER, [
    'files', 'display', 'openSave', 'plot', 'system', 'user', 'drafting', 'modeling3d',
    'selection', 'profiles',
  ]);
  assert.deepEqual(Object.keys(PENDING_TABS).sort(), [...PENDING_PAGE_ORDER].sort());
  for (const tab of PENDING_PAGE_ORDER) {
    assert.ok(PENDING_PAGES[tab], `${tab} page exists`);
    assert.ok(pendingTab(tab), `${tab} has a pending entry`);
    assert.equal(PENDING_TABS[tab].page.tab, tab);
  }
  assert.ok(pendingTab('modeling3d'), '3D Modeling has a grouped layout');
  assert.equal(pendingTab('modeling3d').page.tab, 'modeling3d');
  assert.equal(pendingTab('plugins'), null);
  assert.equal(pendingTab(null), null);
  assert.equal(pendingTab(''), null);
});

test('files keeps the official group and field order with a right-hand action column', () => {
  const page = PENDING_PAGES.files;
  assert.equal(page.layout, 'form');
  assert.equal(page.columns.length, 1);
  assert.deepEqual(page.columns[0].map(group => group.id), FILES_GROUPS);
  assert.deepEqual(page.groups.map(group => group.id), FILES_GROUPS);
  assert.equal(page.groups.length, 28);
  assert.equal(allFields(page).length, 45);
  assert.equal(page.noticeKey, 'options.pending.files.note');
  assert.equal(page.actionsPlacement, 'right');
  assert.equal('leadingActions' in page, false, 'no duplicate leading Browse action');
  assert.deepEqual(page.actions?.map(entry => entry.id), [
    'browse', 'add', 'remove', 'move_up', 'move_down', 'set_current',
  ]);
  assert.deepEqual(page.actions?.map(entry => en[entry.labelKey]), FILES_ACTIONS);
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
  // Spot-check labels in both catalogs.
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
});

test('system is two official columns with drop-down, radio group and button shapes', () => {
  const page = PENDING_PAGES.system;
  assert.equal(page.layout, 'form');
  assert.equal(page.noticeKey, undefined, 'no development notice on the page');
  assert.equal(page.actions, undefined);
  assert.equal(page.columns.length, 2);
  assert.deepEqual(page.columns[0].map(group => group.id), SYSTEM_LEFT);
  assert.deepEqual(page.columns[1].map(group => group.id), SYSTEM_RIGHT);
  assert.deepEqual(page.groups.map(group => group.id), SYSTEM_GROUPS);
  assert.deepEqual(page.groups.map(group => en[group.labelKey]), SYSTEM_GROUP_LABELS);
  // User Name and Touch Experience are not part of the two-column official
  // layout shown by the dialog; they are not kept as extra visible groups.
  for (const absent of ['user_name', 'touch_experience']) {
    assert.equal(page.groups.some(group => group.id === absent), false, absent);
  }
  const fields = allFields(page);
  assert.equal(fields.length, 16);
  assert.deepEqual(fields.map(field => field.id), SYSTEM_FIELD_ORDER);
  assert.deepEqual(fields.map(field => en[field.labelKey]), SYSTEM_FIELD_LABELS);
  for (const field of fields) {
    assert.equal(field.kind, SYSTEM_FIELD_KINDS[field.id], field.id);
  }
  const byId = Object.fromEntries(fields.map(field => [field.id, field]));
  // Current System Pointing Device is a drop-down (not a radio).
  assert.equal(byId.current_system_pointing_device.kind, 'select');
  assert.deepEqual(byId.current_system_pointing_device.choices?.map(choice => choice.id), [
    'current_system_pointing_device', 'wintab_compatible_digitizer',
  ]);
  assert.deepEqual(
    byId.current_system_pointing_device.choices?.map(choice => en[choice.labelKey]),
    ['Current System Pointing Device', 'Wintab Compatible Digitizer'],
  );
  // Wintab is a choice of that drop-down, never a separate radio field.
  assert.equal('wintab_compatible_digitizer' in byId, false);
  // Accept input from: is a radio group with the two official choices.
  assert.equal(byId.accept_input_from.kind, 'radio_group');
  assert.deepEqual(byId.accept_input_from.choices?.map(choice => choice.id), [
    'digitizer_only', 'digitizer_and_mouse',
  ]);
  assert.deepEqual(
    byId.accept_input_from.choices?.map(choice => en[choice.labelKey]),
    ['Digitizer only', 'Digitizer and mouse'],
  );
  assert.deepEqual(
    byId.accept_input_from.choices?.map(choice => zh[choice.labelKey]),
    ['仅数字化仪', '数字化仪和鼠标'],
  );
  // Balloon Notifications is a button, not a select.
  assert.equal(byId.balloon_notifications.kind, 'button');
  assert.equal(en['options.pending.system.field.balloon_notifications'], 'Balloon Notifications');
  // Spot-check zh labels.
  assert.equal(zh['options.pending.system.group.hardware_acceleration'], '硬件加速');
  assert.equal(zh['options.pending.system.field.beep_on_error_in_user_input'], '用户输入时出错发出提示音');
  assert.equal(zh['options.pending.system.field.accept_input_from'], '接受输入自：');
});

test('profiles is a list with no in-page current profile and a right-hand button column', () => {
  const page = PENDING_PAGES.profiles;
  assert.equal(page.layout, 'list');
  assert.equal(page.noticeKey, undefined, 'no development notice on the page');
  assert.deepEqual(page.columns.map(column => column.map(group => group.id)), [
    ['available_profiles'],
  ]);
  assert.deepEqual(page.groups.map(group => group.id), ['available_profiles']);
  assert.equal(en[page.groups[0].labelKey], 'Available profiles:');
  assert.equal(zh[page.groups[0].labelKey], '可用配置：');
  assert.deepEqual(page.groups[0].fields.map(field => field.id), ['available_profiles']);
  assert.equal(page.groups[0].fields[0].kind, 'list');
  // The current profile lives in the dialog header, never as a page field.
  assert.equal(allFields(page).some(field => field.id === 'current_profile'), false);
  assert.equal(en['options.pending.profiles.field.current_profile'], undefined);
  assert.equal(page.actionsPlacement, 'right');
  assert.deepEqual(page.actions?.map(entry => entry.id), [
    'set_current', 'add_to_list', 'rename', 'delete', 'export', 'import', 'reset',
  ]);
  assert.deepEqual(page.actions?.map(entry => en[entry.labelKey]), PROFILES_ACTIONS);
  assert.equal(zh['options.pending.profiles.action.set_current'], '置为当前');
  assert.equal(zh['options.pending.profiles.action.reset'], '重置');
});

test('pending descriptors are pure data with no write path or handler', () => {
  const kinds = new Set(['checkbox', 'radio', 'radio_group', 'select', 'list', 'text', 'path', 'button']);
  const realFieldIds = new Set(OPTIONS_FIELDS.map(field => field.id));
  for (const tab of PENDING_PAGE_ORDER) {
    const page = PENDING_PAGES[tab];
    const serialized = JSON.parse(JSON.stringify(page));
    assert.deepEqual(serialized, page, `${tab} round-trips as plain data`);
    for (const key of Object.keys(page)) {
      assert.ok(ALLOWED_PAGE_KEYS.has(key), `${tab} page has unexpected key ${key}`);
    }
    assert.equal(page.columns.flat().length, page.groups.length, `${tab} columns cover groups`);
    assert.equal(page.groups.includes(page.additionalGroups?.[0]), false,
      `${tab} additional groups stay out of the official group list`);
    for (const group of page.groups) {
      for (const key of Object.keys(group)) {
        assert.ok(ALLOWED_GROUP_KEYS.has(key), `${tab}/${group.id} has unexpected key ${key}`);
      }
      assert.ok(group.id.length > 0);
      assert.ok(group.labelKey.startsWith(`options.pending.${tab}.`), group.labelKey);
      assert.ok(group.fields.length > 0, `${tab}/${group.id} has fields`);
      for (const entry of group.fields) {
        if (entry.kind === 'real') {
          // A real slot only points at an existing settings field on this page.
          assert.deepEqual(Object.keys(entry).sort(), ['fieldId', 'id', 'kind'], entry.id);
          for (const key of Object.keys(entry)) {
            assert.ok(ALLOWED_REAL_KEYS.has(key), `${tab}/${entry.id} has unexpected key ${key}`);
            assert.equal(WRITE_KEYS.has(key), false, `${tab}/${entry.id} carries ${key}`);
          }
          assert.equal(entry.id, entry.fieldId, entry.id);
          assert.ok(realFieldIds.has(entry.fieldId), `${tab}/${entry.fieldId} is not a real field`);
          const real = OPTIONS_FIELDS.find(field => field.id === entry.fieldId);
          assert.equal(real.tab, tab, `${tab}/${entry.fieldId} is placed on its own page`);
          continue;
        }
        assert.ok(kinds.has(entry.kind), `${tab}/${entry.id} kind ${entry.kind}`);
        assert.ok(entry.labelKey.startsWith(`options.pending.${tab}.`), entry.labelKey);
        assert.equal(entry.referenceKey, PENDING_UNAVAILABLE_KEY, entry.id);
        assert.equal(pendingReferenceKey(entry.kind), PENDING_UNAVAILABLE_KEY, entry.id);
        for (const key of Object.keys(entry)) {
          assert.ok(ALLOWED_FIELD_KEYS.has(key), `${tab}/${entry.id} has unexpected key ${key}`);
          assert.equal(WRITE_KEYS.has(key), false, `${tab}/${entry.id} carries ${key}`);
        }
        if (entry.kind === 'radio_group' || entry.kind === 'select') {
          assert.ok(entry.choices && entry.choices.length > 0, entry.id);
        }
        for (const choice of entry.choices ?? []) {
          assert.deepEqual(Object.keys(choice).sort(), ['id', 'labelKey'], choice.id);
          assert.ok(choice.labelKey.startsWith(`options.pending.${tab}.choice.`), choice.labelKey);
        }
      }
    }
    for (const group of page.additionalGroups ?? []) {
      for (const key of Object.keys(group)) {
        assert.ok(ALLOWED_GROUP_KEYS.has(key), `${tab}/${group.id} has unexpected key ${key}`);
      }
      assert.ok(group.id.length > 0);
      assert.ok(group.labelKey.startsWith(`options.pending.${tab}.`), group.labelKey);
      assert.ok(group.fields.length > 0, `${tab}/${group.id} has fields`);
      assert.equal(page.columns.flat().includes(group), false,
        `${tab}/${group.id} is not an official column group`);
      for (const entry of group.fields) {
        assert.equal(entry.kind, 'real', `${tab}/${group.id} additional rows are real settings`);
        assert.deepEqual(Object.keys(entry).sort(), ['fieldId', 'id', 'kind'], entry.id);
        assert.equal(entry.id, entry.fieldId, entry.id);
        assert.ok(realFieldIds.has(entry.fieldId), `${tab}/${entry.fieldId} is not a real field`);
        const real = OPTIONS_FIELDS.find(field => field.id === entry.fieldId);
        assert.equal(real.tab, tab, `${tab}/${entry.fieldId} is placed on its own page`);
      }
    }
    for (const action of page.actions ?? []) {
      assert.deepEqual(Object.keys(action).sort(), ['id', 'labelKey'], action.id);
      assert.ok(action.labelKey.startsWith(`options.pending.${tab}.action.`), action.labelKey);
    }
  }
});

test('every pending key exists in both catalogs, stays short and carries no dev tone', () => {
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  const keys = new Set([PENDING_UNAVAILABLE_KEY]);
  for (const tab of PENDING_PAGE_ORDER) {
    for (const key of pendingPageKeys(tab)) keys.add(key);
  }
  assert.ok(keys.size > 250, `expected many pending keys, saw ${keys.size}`);
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(DEV_EN.test(en[key]), false, `en dev tone in ${key}: ${en[key]}`);
    assert.equal(DEV_ZH.test(zh[key]), false, `zh-CN dev tone in ${key}: ${zh[key]}`);
    const a = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
  }
  // The shared reason is a short neutral user sentence.
  assert.equal(en[PENDING_UNAVAILABLE_KEY], 'Unavailable');
  assert.equal(zh[PENDING_UNAVAILABLE_KEY], '当前不可用');
  assert.ok(en[PENDING_UNAVAILABLE_KEY].length <= 24);
  assert.ok(zh[PENDING_UNAVAILABLE_KEY].length <= 12);
  // The Files page hint names the real fonts rows and the unavailable rest.
  const noteEn = en['options.pending.files.note'];
  const noteZh = zh['options.pending.files.note'];
  assert.match(noteEn, /fonts directory/i);
  assert.match(noteEn, /unavailable/i);
  assert.match(noteZh, /字体目录/);
  assert.match(noteZh, /不可用/);
  // Labels stay unique inside each page (real slots take their copy from the
  // settings field table and are checked by the parity suite).
  for (const tab of PENDING_PAGE_ORDER) {
    const labels = allFields(PENDING_PAGES[tab])
      .filter(field => field.kind !== 'real')
      .map(field => field.labelKey);
    assert.equal(new Set(labels).size, labels.length, `${tab} placeholder labels are unique`);
  }
});

test('all pending display text resolves through the catalogs', () => {
  for (const tab of PENDING_PAGE_ORDER) {
    for (const key of pendingPageKeys(tab)) {
      assert.notEqual(en[key], key, `en falls back to key ${key}`);
      assert.notEqual(zh[key], key, `zh-CN falls back to key ${key}`);
    }
  }
  assert.equal(FILES_GROUP_LABELS.length, 28);
});
