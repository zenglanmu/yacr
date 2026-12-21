// The honest "not modeled, not shown" notices on the seven real Options pages:
// which official groups/fields each page omits, that no existing real row is
// mislabelled as omitted, that the shell pages stay whole-page pending with a
// stated reason, and that the notice renders text only (no fake controls).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  OMITTED_BODY_KEY,
  OMITTED_PAGES,
  OMITTED_PAGE_ORDER,
  OMITTED_TITLE_KEY,
  omittedPage,
  omittedPageKeys,
} from '../src/options/options-omitted.ts';
import { PENDING_PAGES, PENDING_TABS } from '../src/options/options-pending.ts';
import { OPTIONS_FIELDS, fieldsForTab, tabById } from '../src/options/options.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PLOT_GROUP_IDS = [
  'default_plot_settings', 'plot_to_file', 'background_processing', 'plot_publish_log',
  'auto_publish', 'general_plot_options', 'plot_offset', 'plot_stamp_settings',
  'plot_style_table_settings',
];

const PLOT_GROUP_LABELS = [
  'Default Plot Settings For New Drawings', 'Plot To File', 'Background Processing Options',
  'Plot and Publish Log File', 'Auto Publish', 'General Plot Options',
  'Specify Plot Offset Relative To', 'Plot Stamp Settings', 'Plot Style Table Settings',
];

const OMITTED_GROUP_IDS = {
  display: [
    'window_elements', 'layout_elements', 'display_resolution', 'display_performance',
    'fade_control',
  ],
  openSave: [
    'file_save', 'file_safety_precautions', 'file_open', 'application_menu',
    'external_references', 'objectarx_applications',
  ],
  plot: PLOT_GROUP_IDS,
  user: [
    'windows_standard_behavior', 'insertion_scale', 'fields', 'coordinate_data_entry_priority',
    'associative_dimensioning', 'hyperlink', 'undo_redo', 'page_buttons',
  ],
  drafting: [
    'autosnap_settings', 'autosnap_marker_size', 'object_snap_options', 'autotrack_settings',
    'alignment_point_acquisition', 'drafting_tooltip_appearance', 'lights_glyph_settings',
    'cameras_glyph_settings',
  ],
  modeling3d: [
    'crosshairs_3d', 'display_tools_in_viewport', 'objects_3d', 'navigation_3d', 'dynamic_input',
  ],
  selection: ['selection_modes', 'preview', 'grips', 'ribbon_options'],
};

// Official rows that are already modelled somewhere (including relocated rows)
// and therefore must never appear as an omitted field item.
const MODELLED_OFFICIAL_ROWS = {
  display: ['Color theme', 'Crosshair Size'],
  openSave: ['ACIS payload version', 'DXF version', 'Recovery save interval'],
  plot: ['Default plot format'],
  user: ['Drawing units', 'Display units', 'Unit precision', 'Interface language', 'WGPU backend'],
  drafting: ['Aperture Size'],
  modeling3d: ['Reverse Mouse Wheel Zoom'],
  selection: ['Pickbox Size', 'Grip Size', 'Object Selection Limit for Display of Grips'],
};

/** Split a localized comma-separated fields line into trimmed items. */
function fieldItems(text) {
  return text.split(/[,，、]/).map(item => item.trim()).filter(Boolean);
}

test('omitted notices cover the seven real pages in tab order and stay pure data', () => {
  assert.deepEqual(OMITTED_PAGE_ORDER, [
    'display', 'openSave', 'plot', 'user', 'drafting', 'modeling3d', 'selection',
  ]);
  assert.deepEqual(Object.keys(OMITTED_PAGES).sort(), [...OMITTED_PAGE_ORDER].sort());
  for (const tab of OMITTED_PAGE_ORDER) {
    const page = OMITTED_PAGES[tab];
    assert.equal(page.tab, tab);
    assert.equal(page.noteKey, `options.omitted.${tab}.note`);
    assert.ok(page.groups.length > 0, `${tab} lists its omitted official groups`);
    assert.ok(tabById(tab), `${tab} is a declared tab`);
    assert.equal(tabById(tab).pending, undefined, `${tab} is a real page, not a shell`);
    assert.ok(fieldsForTab(tab).length > 0, `${tab} keeps its real rows`);
    assert.equal(omittedPage(tab), page);
    for (const group of page.groups) {
      assert.equal(group.labelKey, `options.omitted.${tab}.group.${group.id}`);
      assert.equal(group.fieldsKey, `options.omitted.${tab}.fields.${group.id}`);
      assert.deepEqual(Object.keys(group).sort(), ['fieldsKey', 'id', 'labelKey']);
      assert.deepEqual(JSON.parse(JSON.stringify(group)), group, 'plain data round-trip');
    }
    assert.deepEqual(JSON.parse(JSON.stringify(page)), page, 'plain data round-trip');
  }
  // Pages that never carry this notice: the mixed Files page, the two shell
  // pages, the Plugins extension, and unknown/empty ids.
  for (const tab of ['files', 'system', 'profiles', 'plugins', 'nope', '']) {
    assert.equal(omittedPage(tab), null, tab);
  }
  assert.equal(omittedPage(null), null);
  assert.equal(omittedPage(undefined), null);
  assert.deepEqual(omittedPageKeys('files'), []);
  assert.ok(omittedPageKeys('plot').includes(OMITTED_TITLE_KEY));
  assert.ok(omittedPageKeys('plot').includes(OMITTED_BODY_KEY));
  assert.ok(omittedPageKeys('plot').includes('options.omitted.plot.note'));
});

test('each page lists exactly its official omitted groups', () => {
  for (const tab of OMITTED_PAGE_ORDER) {
    assert.deepEqual(
      OMITTED_PAGES[tab].groups.map(group => group.id),
      OMITTED_GROUP_IDS[tab],
      tab,
    );
  }
  // Display still has the real Color theme row; the omitted Window Elements
  // line excludes it and Crosshair Size (a real row).
  const windowFields = en[OMITTED_PAGES.display.groups[0].fieldsKey];
  assert.equal(/color theme/i.test(windowFields), false);
  assert.equal(/crosshair size/i.test(windowFields), false);
  assert.ok(windowFields.includes('Display Scroll Bars in Drawing Window'));
  assert.ok(windowFields.includes('Colors...'));
  // The official Drafting Aperture Size row is real on Selection: it is not
  // repeated as an omitted Drafting field.
  const draftFields = OMITTED_PAGES.drafting.groups
    .map(group => en[group.fieldsKey])
    .join(' ');
  assert.equal(/aperture size/i.test(draftFields), false);
  // 3D Modeling's real ZOOMWHEEL row is not repeated in the omitted 3D
  // Navigation field list, while its remaining official rows are listed.
  const modelFields = OMITTED_PAGES.modeling3d.groups
    .map(group => en[group.fieldsKey])
    .join(' ');
  assert.equal(/reverse mouse wheel zoom/i.test(modelFields), false);
  assert.ok(modelFields.includes('Walk and Fly'));
  assert.ok(modelFields.includes('Animation'));
  assert.ok(modelFields.includes('ViewCube'));
  assert.ok(modelFields.includes('SteeringWheel'));
  assert.ok(OMITTED_PAGES.modeling3d.groups.some(group => group.id === 'crosshairs_3d'));
  assert.ok(en[OMITTED_PAGES.modeling3d.noteKey].includes('Reverse Mouse Wheel Zoom'));
  assert.ok(zh[OMITTED_PAGES.modeling3d.noteKey].includes('反转鼠标滚轮缩放'));
});

test('Plot and Publish names every official group and its official fields', () => {
  const page = OMITTED_PAGES.plot;
  assert.deepEqual(page.groups.map(group => group.id), PLOT_GROUP_IDS);
  assert.deepEqual(page.groups.map(group => en[group.labelKey]), PLOT_GROUP_LABELS);
  const fields = page.groups.map(group => en[group.fieldsKey]);
  for (const phrase of [
    'Use As Default Output Device', 'Add or Configure Plotters',
    'Enable Background Plotting When', 'Automatically Save Plot and Publish Log',
    'Automatic Publish Settings', 'Keep the Layout Paper Size If Possible',
    'Printable Area', 'Edge of Paper',
  ]) {
    assert.ok(fields.some(text => text.includes(phrase)), `plot fields missing ${phrase}`);
  }
  for (const group of page.groups) {
    assert.ok(en[group.labelKey].trim().length > 0, group.labelKey);
    assert.ok(zh[group.labelKey].trim().length > 0, group.labelKey);
    assert.ok(en[group.fieldsKey].trim().length > 0, group.fieldsKey);
    assert.ok(zh[group.fieldsKey].trim().length > 0, group.fieldsKey);
  }
  // The page note names the one real row and the omitted official groups; the
  // omitted groups themselves never claim Default plot format is unmodelled.
  assert.ok(en[page.noteKey].includes('Default plot format'));
  assert.ok(zh[page.noteKey].includes('默认打印格式'));
  const omittedText = page.groups
    .map(group => `${en[group.labelKey]} ${en[group.fieldsKey]}`)
    .join(' ');
  assert.equal(/default plot format/i.test(omittedText), false);
});

test('no real field on the seven pages is mislabelled as omitted', () => {
  for (const tab of OMITTED_PAGE_ORDER) {
    const page = OMITTED_PAGES[tab];
    const enItems = new Set(
      page.groups.flatMap(group => [
        ...fieldItems(en[group.labelKey]),
        ...fieldItems(en[group.fieldsKey]),
      ]).map(item => item.toLowerCase()),
    );
    const zhItems = new Set(
      page.groups.flatMap(group => [
        ...fieldItems(zh[group.labelKey]),
        ...fieldItems(zh[group.fieldsKey]),
      ]).map(item => item.toLowerCase()),
    );
    // Every real row on the page stays a real row and is not listed as omitted.
    const realFields = OPTIONS_FIELDS.filter(field => field.tab === tab);
    assert.ok(realFields.length > 0, `${tab} has real rows`);
    for (const field of realFields) {
      assert.equal(enItems.has(en[field.labelKey].toLowerCase()), false,
        `${tab}: real field ${field.id} (${en[field.labelKey]}) is listed as omitted`);
      assert.equal(zhItems.has(zh[field.labelKey].toLowerCase()), false,
        `${tab}: real field ${field.id} (${zh[field.labelKey]}) is listed as omitted`);
    }
    // Official rows modelled elsewhere (relocated or named differently) are not
    // listed either.
    for (const official of MODELLED_OFFICIAL_ROWS[tab]) {
      assert.equal(enItems.has(official.toLowerCase()), false,
        `${tab}: modelled official row "${official}" is listed as omitted`);
    }
  }
});

test('every omitted-notice key exists in both catalogs and carries neutral user copy', () => {
  const keys = new Set([OMITTED_TITLE_KEY, OMITTED_BODY_KEY]);
  for (const tab of OMITTED_PAGE_ORDER) {
    for (const key of omittedPageKeys(tab)) keys.add(key);
  }
  assert.ok(keys.size > 80, `expected many omitted keys, saw ${keys.size}`);
  const DEV_EN = /not model(?:l)?ed|unmodell?ed|in this build|this build|this host|placeholder|official reference|reference (?:placeholder|default|only)/i;
  const DEV_ZH = /未建模|本构建|本宿主|占位|官方参考/;
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(/autocad|2024/i.test(en[key]), false, `en ${key} names a product`);
    assert.equal(/autocad|2024/i.test(zh[key]), false, `zh-CN ${key} names a product`);
    assert.equal(DEV_EN.test(en[key]), false, `en dev tone in ${key}: ${en[key]}`);
    assert.equal(DEV_ZH.test(zh[key]), false, `zh-CN dev tone in ${key}: ${zh[key]}`);
  }
  assert.match(en[OMITTED_BODY_KEY], /unavailable/i);
  assert.match(zh[OMITTED_BODY_KEY], /不可用/);
  assert.equal(DEV_EN.test(en[OMITTED_TITLE_KEY]), false);
  assert.equal(DEV_ZH.test(zh[OMITTED_TITLE_KEY]), false);
  for (const tab of OMITTED_PAGE_ORDER) {
    const note = OMITTED_PAGES[tab].noteKey;
    assert.ok(en[note].trim().length > 20, `en ${note}`);
    assert.ok(zh[note].trim().length > 10, `zh-CN ${note}`);
  }
});

test('System and Profiles stay whole-page disabled layouts; 3D Modeling is a real page with an omitted notice', () => {
  for (const tab of ['system', 'profiles']) {
    assert.equal(tabById(tab).pending, true, `${tab} stays a pending shell`);
    assert.deepEqual(fieldsForTab(tab), [], `${tab} owns no settings field`);
    const page = PENDING_PAGES[tab];
    assert.equal(page.noticeKey, undefined, `${tab} carries no page-level dev note`);
    assert.equal(page.layout === 'form' || page.layout === 'list', true, `${tab} has a layout`);
    assert.equal(page.columns.length > 0, true, `${tab} keeps its official columns`);
    assert.equal(page.groups.length > 0, true, `${tab} keeps its official groups`);
    // The old development-note keys are gone from both catalogs.
    assert.equal(en[`options.pending.${tab}.note`], undefined);
    assert.equal(zh[`options.pending.${tab}.note`], undefined);
    assert.equal(en['options.pending.title'], undefined);
    assert.equal(zh['options.pending.title'], undefined);
    assert.equal(en['options.pending.body'], undefined);
    assert.equal(zh['options.pending.body'], undefined);
    // The shell is not also duplicated as an omitted-content page.
    assert.equal(omittedPage(tab), null);
  }
  // 3D Modeling is no longer a pending shell: its real ZOOMWHEEL row plus the
  // text-only omitted notice replace the disabled placeholder layout.
  assert.equal(tabById('modeling3d').pending, undefined);
  assert.deepEqual(fieldsForTab('modeling3d').map(field => field.id), ['zoomWheel']);
  assert.equal(PENDING_TABS.modeling3d, undefined);
  assert.ok(omittedPage('modeling3d'), '3D Modeling carries the omitted-content notice');
  assert.equal(omittedPage('modeling3d').noteKey, 'options.omitted.modeling3d.note');
  // Files remains the mixed pending page: real fonts rows plus placeholders.
  assert.equal(PENDING_PAGES.files.noticeKey, 'options.pending.files.note');
  assert.equal(omittedPage('files'), null);
});

test('the dialog renders the omitted notice as text only, after the real rows', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  const pendingView = await readModule('components/OptionsPendingView.tsx');
  assert.ok(dialog.includes("from '../options/options-omitted.ts'"));
  assert.ok(dialog.includes('const omittedEntry = omittedPage(tab);'));
  assert.ok(dialog.includes('<OmittedNotice page={omittedEntry} t={t} />'));
  assert.ok(pendingView.includes('data-omitted="true"'));
  assert.ok(pendingView.includes('data-omitted-page={page.tab}'));
  assert.ok(pendingView.includes('data-omitted-group={group.id}'));
  assert.ok(pendingView.includes('className="options-pending options-omitted"'));
  // Real rows first, then pending placeholders (files), then the notice.
  const fieldsAt = dialog.indexOf('{fields.map(');
  const pendingAt = dialog.indexOf('{pending}', fieldsAt);
  const omittedAt = dialog.indexOf('{omitted}', pendingAt);
  assert.ok(fieldsAt > 0 && pendingAt > fieldsAt && omittedAt > pendingAt);
  // The omitted notice renders text only: no fake controls, no handlers.
  const start = pendingView.indexOf('export function OmittedNotice');
  assert.ok(start > 0, 'the omitted notice component is present');
  const notice = pendingView.slice(start);
  assert.equal(/<(?:input|select|button)\b/.test(notice), false, 'no fake controls');
  for (const handler of ['onClick', 'onChange', 'onInput', 'onSubmit', 'onBlur', 'onFocus']) {
    assert.equal(notice.includes(handler), false, `omitted notice carries ${handler}`);
  }
  // The omitted data model carries no write path or handler either.
  const model = await readModule('options/options-omitted.ts');
  for (const write of ['cad_set_setting', 'writeAll', 'applyPayload', 'onChange', 'onClick']) {
    assert.equal(model.includes(write), false, `omitted model mentions ${write}`);
  }
});
