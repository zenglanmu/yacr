// The remaining honest omitted-content notice on the real Options pages:
// 3D Modeling keeps its real ZOOMWHEEL row and states the rest of its official
// groups as a short text notice. The six other setting pages no longer carry
// this notice: their official groups render as grouped layouts with disabled
// controls (`options-pending-fields.test.ts` / `options-parity-pages.test.ts`).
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
import { fieldsForTab, tabById } from '../src/options/options.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PARITY_TABS = ['display', 'openSave', 'plot', 'user', 'drafting', 'selection'];

test('only 3D Modeling carries the text-only omitted notice', () => {
  assert.deepEqual(OMITTED_PAGE_ORDER, ['modeling3d']);
  assert.deepEqual(Object.keys(OMITTED_PAGES), ['modeling3d']);
  const page = OMITTED_PAGES.modeling3d;
  assert.equal(page.tab, 'modeling3d');
  assert.equal(page.noteKey, 'options.omitted.modeling3d.note');
  assert.ok(page.groups.length > 0, 'it lists its omitted official groups');
  assert.ok(tabById('modeling3d'), '3D Modeling is a declared tab');
  assert.equal(tabById('modeling3d').pending, undefined, 'it is a real page, not a shell');
  assert.ok(fieldsForTab('modeling3d').length > 0, 'it keeps its real row');
  assert.equal(omittedPage('modeling3d'), page);
  for (const group of page.groups) {
    assert.equal(group.labelKey, `options.omitted.modeling3d.group.${group.id}`);
    assert.equal(group.fieldsKey, `options.omitted.modeling3d.fields.${group.id}`);
    assert.deepEqual(Object.keys(group).sort(), ['fieldsKey', 'id', 'labelKey']);
    assert.deepEqual(JSON.parse(JSON.stringify(group)), group, 'plain data round-trip');
  }
  assert.deepEqual(JSON.parse(JSON.stringify(page)), page, 'plain data round-trip');
  // Pages that never carry this notice: the six grouped parity pages, the
  // mixed Files page, the two shell pages, the Plugins extension and unknown ids.
  for (const tab of [...PARITY_TABS, 'files', 'system', 'profiles', 'plugins', 'nope', '']) {
    assert.equal(omittedPage(tab), null, tab);
  }
  assert.equal(omittedPage(null), null);
  assert.equal(omittedPage(undefined), null);
  assert.deepEqual(omittedPageKeys('files'), []);
  assert.ok(omittedPageKeys('modeling3d').includes(OMITTED_TITLE_KEY));
  assert.ok(omittedPageKeys('modeling3d').includes(OMITTED_BODY_KEY));
  assert.ok(omittedPageKeys('modeling3d').includes('options.omitted.modeling3d.note'));
});

test('3D Modeling names its official omitted groups and keeps ZOOMWHEEL out of them', () => {
  const page = OMITTED_PAGES.modeling3d;
  assert.deepEqual(page.groups.map(group => group.id), [
    'crosshairs_3d', 'display_tools_in_viewport', 'objects_3d', 'navigation_3d', 'dynamic_input',
  ]);
  const eLabels = page.groups.map(group => en[group.labelKey]);
  assert.deepEqual(eLabels, [
    '3D Crosshairs', 'Display Tools in Viewport', '3D Objects', '3D Navigation', 'Dynamic Input',
  ]);
  const zLabels = page.groups.map(group => zh[group.labelKey]);
  assert.deepEqual(zLabels, ['三维十字光标', '视口中显示工具', '三维对象', '三维导航', '动态输入']);
  const modelFields = page.groups.map(group => en[group.fieldsKey]).join(' ');
  assert.equal(/reverse mouse wheel zoom/i.test(modelFields), false);
  assert.ok(modelFields.includes('Walk and Fly'));
  assert.ok(modelFields.includes('Animation'));
  assert.ok(modelFields.includes('ViewCube'));
  assert.ok(modelFields.includes('SteeringWheel'));
  assert.ok(en[page.noteKey].includes('Reverse Mouse Wheel Zoom'));
  assert.ok(zh[page.noteKey].includes('反转鼠标滚轮缩放'));
  // Every key exists in both catalogs, stays neutral and names no product/year.
  const keys = new Set(omittedPageKeys('modeling3d'));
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
});

test('the six grouped pages keep no old omitted note, title or field list keys', () => {
  for (const tab of PARITY_TABS) {
    for (const suffix of ['.note', '.group.window_elements', '.fields.file_save']) {
      assert.equal(en[`options.omitted.${tab}${suffix}`], undefined, `en ${tab}${suffix}`);
      assert.equal(zh[`options.omitted.${tab}${suffix}`], undefined, `zh ${tab}${suffix}`);
    }
    assert.equal(Object.keys(en).some(key => key.startsWith(`options.omitted.${tab}.`)), false, tab);
    assert.equal(Object.keys(zh).some(key => key.startsWith(`options.omitted.${tab}.`)), false, tab);
  }
  // 3D Modeling's notice keys survive.
  assert.ok(en['options.omitted.modeling3d.note']);
  assert.ok(zh['options.omitted.modeling3d.note']);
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
