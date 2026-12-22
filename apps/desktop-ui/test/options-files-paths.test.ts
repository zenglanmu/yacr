// Options > Files: the official 28-category tree order, the real Support File
// Search Path list model (whole-list add/remove/move/validation/serialization,
// action-button rules, read-back confirmation) and the bilingual copy.
//
// Only Support File Search Path is editable and its rows come from the host
// snapshot (`supportFileSearchPaths`); the default is empty and no product
// default folders are invented. The other 27 categories are neutral
// unavailable selections with no fake paths.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import {
  FILES_ACTIONS,
  FILES_CATEGORIES,
  FILES_INVALID_PATH,
  FILES_NOT_VISIBLE,
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  SUPPORT_FILE_SEARCH_PATH_CATEGORY,
  addSupportPath,
  filesActionState,
  isSupportPathCategory,
  moveSupportPathDown,
  moveSupportPathUp,
  normalizeSupportPath,
  removeSupportPath,
  replaceSupportPath,
  sameSupportPaths,
  settleSupportPaths,
  supportPathsErrorText,
  supportPathsFromSettings,
  supportPathsPayload,
  validateSupportPath,
} from '../src/options/options-files.ts';
import { PENDING_UNAVAILABLE_KEY } from '../src/options/options-pending.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');

const OFFICIAL_ORDER = [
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

const OFFICIAL_LABELS = [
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

const ACTION_LABELS = ['Browse', 'Add', 'Remove', 'Move Up', 'Move Down', 'Set Current'];

test('the tree carries the official 28 categories in official order', () => {
  assert.equal(FILES_CATEGORIES.length, 28);
  assert.deepEqual(FILES_CATEGORIES.map(category => category.id), OFFICIAL_ORDER);
  assert.deepEqual(
    FILES_CATEGORIES.map(category => en[category.labelKey]),
    OFFICIAL_LABELS,
  );
  for (const category of FILES_CATEGORIES) {
    assert.ok(zh[category.labelKey].trim().length > 0, category.labelKey);
  }
  // Only Support File Search Path is editable; every other category is
  // selectable and shows the neutral unavailable state.
  assert.deepEqual(
    FILES_CATEGORIES.filter(category => isSupportPathCategory(category.id)).map(category => category.id),
    [SUPPORT_FILE_SEARCH_PATH_CATEGORY],
  );
  assert.equal(en[PENDING_UNAVAILABLE_KEY], 'Unavailable');
  assert.equal(zh[PENDING_UNAVAILABLE_KEY], '当前不可用');
});

test('the six right-hand actions keep the official order and labels', () => {
  assert.deepEqual(FILES_ACTIONS.map(action => action.id), [
    'browse', 'add', 'remove', 'move_up', 'move_down', 'set_current',
  ]);
  assert.deepEqual(FILES_ACTIONS.map(action => en[action.labelKey]), ACTION_LABELS);
  for (const action of FILES_ACTIONS) {
    assert.ok(zh[action.labelKey].trim().length > 0, action.labelKey);
  }
});

// --- the path list model ----------------------------------------------------

test('reads only the host list: absent or malformed values are the empty list', () => {
  assert.equal(SUPPORT_FILE_SEARCH_PATHS_KEY, 'supportFileSearchPaths');
  // No host value: the documented empty default, never a fabricated path.
  assert.deepEqual(supportPathsFromSettings({}), []);
  assert.deepEqual(supportPathsFromSettings(null), []);
  assert.deepEqual(supportPathsFromSettings(undefined), []);
  // A value from an older/incompatible host never crashes and never invents a
  // path: non-arrays and malformed arrays become the empty list.
  for (const value of ['/opt/support', 1, true, {}, ['/ok', 2], [''], ['  '], ['/bad\nline']]) {
    assert.deepEqual(
      supportPathsFromSettings({ supportFileSearchPaths: value }),
      [],
      JSON.stringify(value),
    );
  }
  // Valid entries keep their exact order and are trimmed.
  assert.deepEqual(
    supportPathsFromSettings({ supportFileSearchPaths: [' /opt/a ', '/opt/b'] }),
    ['/opt/a', '/opt/b'],
  );
  assert.deepEqual(supportPathsFromSettings({ supportFileSearchPaths: [] }), []);
});

test('a path is trimmed, non-empty and free of control characters', () => {
  assert.equal(normalizeSupportPath(' /opt/support '), '/opt/support');
  assert.equal(normalizeSupportPath('C:\\Support'), 'C:\\Support');
  for (const raw of ['', '   ', '/a\nb', '/a\tb', '/a\u0000b', '/a\u007fb', '/a\u0085b', 7, null]) {
    assert.equal(normalizeSupportPath(raw), null, JSON.stringify(raw));
    assert.equal(validateSupportPath(raw), FILES_INVALID_PATH, JSON.stringify(raw));
  }
  assert.equal(validateSupportPath('/opt/support'), null);
});

test('add, replace, remove and move keep the list ordered and immutable', () => {
  const start = ['/opt/a', '/opt/b', '/opt/c'];
  const added = addSupportPath(start, ' /opt/d ');
  assert.deepEqual(added, { ok: true, paths: ['/opt/a', '/opt/b', '/opt/c', '/opt/d'] });
  assert.deepEqual(start, ['/opt/a', '/opt/b', '/opt/c'], 'the input list is not mutated');
  assert.deepEqual(addSupportPath(start, ' '), { ok: false, code: FILES_INVALID_PATH });
  assert.deepEqual(addSupportPath(start, '/bad\nline'), { ok: false, code: FILES_INVALID_PATH });

  // Duplicates and order are preserved exactly (search order is significant).
  const duplicate = addSupportPath(start, '/opt/a');
  assert.deepEqual(duplicate.paths, ['/opt/a', '/opt/b', '/opt/c', '/opt/a']);

  assert.deepEqual(replaceSupportPath(start, 1, ' /opt/x ').paths, ['/opt/a', '/opt/x', '/opt/c']);
  assert.equal(replaceSupportPath(start, 9, '/opt/x').ok, false);
  assert.equal(replaceSupportPath(start, 1, '').ok, false);

  assert.deepEqual(removeSupportPath(start, 1), ['/opt/a', '/opt/c']);
  assert.deepEqual(removeSupportPath(start, 9), start);

  assert.deepEqual(moveSupportPathUp(start, 1), ['/opt/b', '/opt/a', '/opt/c']);
  assert.deepEqual(moveSupportPathUp(start, 0), start, 'the first entry cannot move up');
  assert.deepEqual(moveSupportPathUp(start, 9), start);
  assert.deepEqual(moveSupportPathDown(start, 1), ['/opt/a', '/opt/c', '/opt/b']);
  assert.deepEqual(moveSupportPathDown(start, 2), start, 'the last entry cannot move down');
  assert.deepEqual(moveSupportPathDown(start, 9), start);
});

test('the whole list is serialized in order and compared order-sensitively', () => {
  const paths = [' /opt/a ', '/opt/b'];
  assert.deepEqual(supportPathsPayload(paths), ['/opt/a', '/opt/b']);
  assert.equal(JSON.stringify(supportPathsPayload(paths)), '["/opt/a","/opt/b"]');
  assert.equal(sameSupportPaths(['/opt/a', '/opt/b'], ['/opt/a', '/opt/b']), true);
  assert.equal(sameSupportPaths(['/opt/a', '/opt/b'], ['/opt/b', '/opt/a']), false);
  assert.equal(sameSupportPaths(['/opt/a'], ['/opt/a', '/opt/b']), false);
});

// --- action enablement ------------------------------------------------------

test('the six buttons are enabled only where the selection and capability support them', () => {
  const support = (index) => ({ categoryId: SUPPORT_FILE_SEARCH_PATH_CATEGORY, pathIndex: index });
  const two = ['/opt/a', '/opt/b'];

  // Support File Search Path category (no path row selected): only Add applies.
  assert.deepEqual(filesActionState(support(null), 2, true), {
    browse: false, add: true, remove: false, moveUp: false, moveDown: false, setCurrent: false,
  });

  // First of two: Add, Remove, Move Down and Browse (with a picker) apply;
  // Move Up cannot and Set Current never applies to paths.
  assert.deepEqual(filesActionState(support(0), 2, true), {
    browse: true, add: true, remove: true, moveUp: false, moveDown: true, setCurrent: false,
  });
  // Last of two: Move Down cannot, Move Up can.
  assert.deepEqual(filesActionState(support(1), 2, true), {
    browse: true, add: true, remove: true, moveUp: true, moveDown: false, setCurrent: false,
  });
  // A carrier without a directory picker disables Browse only.
  assert.deepEqual(filesActionState(support(0), 2, false), {
    browse: false, add: true, remove: true, moveUp: false, moveDown: true, setCurrent: false,
  });
  // A single path cannot move; an empty list has no path actions.
  assert.deepEqual(filesActionState(support(0), 1, true), {
    browse: true, add: true, remove: true, moveUp: false, moveDown: false, setCurrent: false,
  });
  assert.deepEqual(filesActionState(support(null), 0, true), {
    browse: false, add: true, remove: false, moveUp: false, moveDown: false, setCurrent: false,
  });
  for (const selectedIndex of [null, 0, 1]) {
    assert.deepEqual(
      filesActionState({ categoryId: 'working_support_file_search_path', pathIndex: selectedIndex }, 2, true),
      { browse: false, add: false, remove: false, moveUp: false, moveDown: false, setCurrent: false },
      'every other category disables all six buttons',
    );
  }
  assert.deepEqual(filesActionState(support(0), two.length, true), {
    browse: true, add: true, remove: true, moveUp: false, moveDown: true, setCurrent: false,
  });
});

// --- errors and read-back confirmation --------------------------------------

test('error copy maps known codes and shows an unknown host refusal verbatim', () => {
  assert.equal(
    supportPathsErrorText(FILES_INVALID_PATH, tEn),
    en['options.files.error.invalid_path'],
  );
  assert.equal(
    supportPathsErrorText(FILES_NOT_VISIBLE, tEn),
    en['options.files.error.not_visible'],
  );
  assert.equal(
    supportPathsErrorText('settings.invalid_value', tEn),
    en['options.error.settings.invalid_value'],
  );
  assert.equal(
    supportPathsErrorText('settings.unknown_key', tEn),
    en['options.error.settings.unknown_key'],
  );
  assert.equal(
    supportPathsErrorText('unsupported-runtime: cad_pick_directory', tEn),
    'unsupported-runtime: cad_pick_directory',
  );
});

test('the read-back waits for the exact ordered list and reports staleness', async () => {
  function invokeWith(reads) {
    let index = 0;
    const calls = [];
    const invoke = async (command) => {
      calls.push(command);
      const next = reads[Math.min(index, reads.length - 1)];
      index += 1;
      if (next instanceof Error) throw next;
      return next;
    };
    return { invoke, calls };
  }

  const old = { supportFileSearchPaths: ['/old'] };
  const fresh = { supportFileSearchPaths: ['/opt/b', '/opt/a'] };
  const ok = invokeWith([old, fresh]);
  const settled = await settleSupportPaths(ok.invoke, ['/opt/b', '/opt/a'], {
    attempts: 3, delayMs: 0, sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.deepEqual(supportPathsFromSettings(settled.settings), ['/opt/b', '/opt/a']);
  assert.deepEqual(ok.calls, ['cad_settings', 'cad_settings']);

  // Reversed order is not the written list: it must not read as success.
  const reversed = invokeWith([{ supportFileSearchPaths: ['/opt/a', '/opt/b'] }]);
  const stale = await settleSupportPaths(reversed.invoke, ['/opt/b', '/opt/a'], {
    attempts: 2, delayMs: 0, sleep: async () => {},
  });
  assert.equal(stale.kind, 'stale');

  // A host with no list (older host) is not the expected non-empty list either.
  const missing = invokeWith([{}]);
  const missingResult = await settleSupportPaths(missing.invoke, ['/opt/a'], {
    attempts: 1, delayMs: 0, sleep: async () => {},
  });
  assert.equal(missingResult.kind, 'stale');

  // A failed read is reported as a read failure, never success.
  const failed = invokeWith([new Error('cad_settings failed')]);
  const failedResult = await settleSupportPaths(failed.invoke, ['/opt/a'], {
    attempts: 1, delayMs: 0, sleep: async () => {},
  });
  assert.equal(failedResult.kind, 'failed');
  assert.equal(failedResult.error, 'Error: cad_settings failed');
});

// --- page shape, wiring and copy --------------------------------------------

test('the page renders a role=tree with real path rows and official action order', async () => {
  const view = await readModule('components/OptionsFilesView.tsx');
  const dialog = await readModule('components/OptionsDialog.tsx');
  const model = await readModule('options/options-files.ts');
  const pending = await readModule('options/options-pending-fields.ts');
  const css = await readModule('components/options.css');

  assert.ok(view.includes('role="tree"'));
  assert.ok(view.includes('role="treeitem"'));
  assert.ok(view.includes('aria-expanded={editable ? true : undefined}'));
  assert.ok(view.includes('FILES_CATEGORIES.map'));
  assert.ok(view.includes('paths.map((path, index)'));
  assert.ok(view.includes('filesActionState(selection, paths.length, canPick)'));
  assert.ok(view.includes('FILES_ACTIONS.map'));
  // Whole-list write, read-back confirm and rollback-by-keeping-the-old-list.
  assert.ok(view.includes('writeSetting(invoke, SUPPORT_FILE_SEARCH_PATHS_KEY, expected)'));
  assert.ok(view.includes('settleSupportPaths(invoke, expected)'));
  assert.ok(view.includes('setPaths(previous)'));
  assert.ok(view.includes('onSettingsAdopted(settled.settings)'));
  // Real fonts controls stay in their own Additional Settings group.
  assert.ok(view.includes("renderReal('fontsDir')"));
  assert.ok(view.includes("renderReal('fontsDirEffective')"));
  assert.ok(view.includes("options.pending.files.group.additional"));
  // Disabled actions keep the short neutral reason.
  assert.ok(view.includes('t(PENDING_UNAVAILABLE_KEY)'));
  assert.ok(view.includes("t('options.files.picker_unavailable')"));
  // The dialog mounts the tree for the Files tab.
  assert.ok(dialog.includes("import { OptionsFilesView } from './OptionsFilesView.tsx';"));
  assert.ok(dialog.includes("const filesTab = tab === 'files';"));
  assert.ok(dialog.includes('<OptionsFilesView'));
  assert.ok(dialog.includes('onSettingsAdopted={adoptSettings}'));
  // The pending Files layout is the tree metadata, with real font slots.
  assert.ok(pending.includes('FILES_CATEGORIES.map(filesCategoryGroup)'));
  assert.ok(pending.includes("group('files', 'additional', [real('fontsDir'), real('fontsDirEffective')])"));
  assert.ok(css.includes('.options-files__tree'));
  assert.ok(css.includes('.options-files__actions'));
  // No fake paths and no old long note in the source.
  for (const source of [view, model, pending]) {
    assert.equal(source.includes('options.pending.files.note'), false);
    assert.equal(source.includes('Program Files'), false);
    assert.equal(/autocad|2024/i.test(source), false);
  }
  assert.equal(dialog.includes('options.pending.files.note'), false);
});

test('the Files copy exists in both catalogs, is short and carries no dev tone', () => {
  const keys = [
    'options.files.empty',
    'options.files.error.invalid_path',
    'options.files.error.not_visible',
    'options.files.path_label',
    'options.files.path_placeholder',
    'options.files.picker_unavailable',
    'options.files.tree_label',
    'options.files.unavailable',
    'options.pending.files.group.additional',
  ];
  const DEV_EN = /\b(not model(?:l)?ed|unmodell?ed|in this build|this build|this host|placeholder|official)\b|reference (?:placeholder|default|only)|autocad|2024/i;
  const DEV_ZH = /未建模|本构建|本宿主|占位|官方|开发|AutoCAD|2024/;
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(DEV_EN.test(en[key]), false, `en dev tone in ${key}: ${en[key]}`);
    assert.equal(DEV_ZH.test(zh[key]), false, `zh dev tone in ${key}: ${zh[key]}`);
    assert.equal(/autocad|2024/i.test(en[key]), false, key);
    assert.equal(/autocad|2024/i.test(zh[key]), false, key);
  }
  assert.equal(en['options.files.tree_label'], 'Search paths, file names, and file locations');
  assert.equal(zh['options.files.tree_label'], '搜索路径、文件名和文件位置');
  assert.equal(en['options.files.empty'], 'No folders added.');
  assert.equal(en['options.files.unavailable'], 'This setting is unavailable.');
  assert.equal(zh['options.files.unavailable'], '此设置当前不可用。');
  assert.equal(en['options.pending.files.group.additional'], 'Additional Settings');
  assert.equal(zh['options.pending.files.group.additional'], '附加设置');
  // The old long Files note is removed from both catalogs.
  assert.equal(en['options.pending.files.note'], undefined);
  assert.equal(zh['options.pending.files.note'], undefined);
});
