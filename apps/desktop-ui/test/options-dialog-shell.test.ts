// Options dialog shell contract: the official 2024 frame (ten horizontal tabs
// + this build's Plugins extension, profile/drawing info line, OK/Cancel/Apply/
// Help footer) and the pending boundary for the pages this build does not model.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import {
  OPTIONS_FIELDS,
  OPTIONS_KEYS,
  OPTIONS_TAB_ALIASES,
  OPTIONS_TABS,
  fieldsForTab,
  optionsTabs,
  requestOptionsTab,
  resetOptionsTabForTests,
  resolveOptionsTabId,
  tabById,
  takeOptionsTab,
} from '../src/options/options.ts';
import {
  PENDING_BODY_KEY,
  PENDING_TITLE_KEY,
  pendingTab,
} from '../src/options/options-pending.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');
const tZh = createTranslator({ 'zh-CN': zh, en }, 'zh-CN');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

test('the tab bar is the official 2024 order plus the Plugins extension', () => {
  assert.deepEqual(OPTIONS_TABS.map(tab => tab.id), [
    'files', 'display', 'openSave', 'plot', 'system', 'user', 'drafting', 'modeling3d',
    'selection', 'profiles', 'plugins',
  ]);
  assert.deepEqual(OPTIONS_TABS.map(tab => tab.labelKey), [
    'options.tab.files',
    'options.tab.display',
    'options.tab.openSave',
    'options.tab.plot',
    'options.tab.system',
    'options.tab.user',
    'options.tab.drafting',
    'options.tab.modeling3d',
    'options.tab.selection',
    'options.tab.profiles',
    'options.tab.plugins',
  ]);
  // The labels use the official wording in both catalogs.
  const official = {
    files: ['Files', '文件'],
    display: ['Display', '显示'],
    openSave: ['Open and Save', '打开和保存'],
    plot: ['Plot and Publish', '打印和发布'],
    system: ['System', '系统'],
    user: ['User Preferences', '用户系统配置'],
    drafting: ['Drafting', '绘图'],
    modeling3d: ['3D Modeling', '三维建模'],
    selection: ['Selection', '选择集'],
    profiles: ['Profiles', '配置'],
    plugins: ['Plugins', '插件'],
  };
  for (const [id, labels] of Object.entries(official)) {
    assert.equal(en[`options.tab.${id}`], labels[0], `en ${id}`);
    assert.equal(zh[`options.tab.${id}`], labels[1], `zh-CN ${id}`);
  }
  // The two unmodelled shells are flagged; Files, 3D Modeling and the real
  // pages are not.
  assert.deepEqual(
    OPTIONS_TABS.filter(tab => tab.pending === true).map(tab => tab.id),
    ['system', 'profiles'],
  );
  // No tab disappears from the rendered list: pending shells are kept for their
  // statement, Plugins for its self-rendered content.
  assert.deepEqual(optionsTabs().map(tab => tab.id), OPTIONS_TABS.map(tab => tab.id));
});

test('the tab bar is horizontal with a roving Left/Right/Home/End keyboard', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('role="tablist"'));
  assert.ok(dialog.includes('aria-orientation="horizontal"'));
  assert.equal(dialog.includes('aria-orientation="vertical"'), false, 'the old vertical rail is gone');
  for (const key of ['ArrowLeft', 'ArrowRight', 'Home', 'End']) {
    assert.ok(dialog.includes(`event.key === '${key}'`), `missing ${key} roving support`);
  }
  assert.equal(dialog.includes('ArrowUp'), false, 'a horizontal tab list does not use Up/Down');
  assert.equal(dialog.includes('ArrowDown'), false, 'a horizontal tab list does not use Up/Down');
  assert.ok(dialog.includes('tabIndex={selected ? 0 : -1}'), 'roving tabindex keeps one stop');
  // The tab strip is a row in CSS, and it keeps the `.options-rail` class so
  // the compact layout's chip-row rules still apply.
  const css = await readModule('components/options.css');
  assert.match(css, /\.options-tabs\s*\{[^}]*flex-direction:\s*row/);
  // The eleven labels need more than the 718px card in the English catalog
  // (measured 765px on the host, which clipped the Plugins tab), so the strip
  // wraps onto a second row instead of hiding tabs behind a horizontal scroll.
  assert.match(css, /\.options-tabs\s*\{[^}]*flex-wrap:\s*wrap/);
  assert.ok(dialog.includes('className="options-rail options-tabs"'));
  assert.ok(dialog.includes("import './options.css';"));
});

test('the info line shows the real drawing name and marks the profile unmodelled', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('t(OPTIONS_KEYS.currentProfile)'));
  assert.ok(dialog.includes('t(OPTIONS_KEYS.currentDrawing)'));
  assert.ok(dialog.includes('t(OPTIONS_KEYS.profileUnmodelled)'));
  // The drawing name comes from the shell's real document label, never invented.
  assert.ok(dialog.includes('documentLabel'));
  assert.ok(dialog.includes('OPTIONS_UNSET_VALUE'));
  for (const key of [
    'dialog.options.current_profile',
    'dialog.options.current_drawing',
    'dialog.options.profile_unmodelled',
  ]) {
    assert.ok(en[key].trim().length > 0, `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key}`);
  }
  // No fake profile name or unnamed-profile placeholder is shown.
  for (const catalog of [en, zh]) {
    for (const key of Object.keys(catalog)) {
      if (!key.startsWith('dialog.options.')) continue;
      assert.equal(/unnamed profile/i.test(catalog[key]), false, key);
    }
  }
});

test('the footer is OK / Cancel / Apply / Help, with Help disabled and pending', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  const index = marker => dialog.indexOf(marker);
  const ok = index('{t(OPTIONS_KEYS.ok)}');
  const cancel = index('{t(OPTIONS_KEYS.cancel)}');
  const apply = index('{t(OPTIONS_KEYS.apply)}');
  const help = index('{t(OPTIONS_KEYS.help)}');
  assert.ok(ok > 0 && cancel > 0 && apply > 0 && help > 0, 'all four buttons are rendered');
  assert.ok(ok < cancel && cancel < apply && apply < help, 'official button order');
  assert.match(
    dialog,
    /<Button disabled title=\{t\(OPTIONS_KEYS\.helpPending\)\}>\{t\(OPTIONS_KEYS\.help\)\}<\/Button>/,
  );
  assert.ok(dialog.includes('t(OPTIONS_KEYS.helpPending)'));
  assert.equal(en['dialog.options.help'], 'Help');
  assert.ok(zh['dialog.options.help'].trim().length > 0);
  assert.ok(en['dialog.options.help_pending'].trim().length > 0);
  assert.ok(zh['dialog.options.help_pending'].trim().length > 0);
  // The existing OK / Cancel / Apply behaviour is preserved.
  assert.ok(dialog.includes('onClick={onClose}>{t(OPTIONS_KEYS.cancel)}'));
  assert.ok(dialog.includes("commit('apply')"));
  assert.ok(dialog.includes("onCommit('close')"));
  assert.ok(dialog.includes('if (pluginsTab && !ready)'));
  assert.match(dialog, /disabled=\{!ready \|\| busy \|\| dirtyCount === 0 \|\| hasLocalErrors\}/);
  assert.match(dialog, /disabled=\{busy \|\| \(!pluginsTab && !ready\)\}/);
});

test('the unmodelled shells render official disabled placeholders plus the pending notice', async () => {
  for (const id of ['system', 'profiles']) {
    const tab = tabById(id);
    assert.equal(tab.pending, true, `${id} must be flagged pending`);
    assert.deepEqual(fieldsForTab(id), [], `${id} must not own a settings field`);
    const entry = pendingTab(id);
    assert.ok(entry, `${id} must have a pending page layout`);
    assert.ok(entry.page.groups.length >= 1, `${id} should render its official groups`);
    for (const group of entry.page.groups) {
      assert.ok(tEn(group.labelKey).trim().length > 0, `${id}/${group.id} en group label`);
      assert.ok(tZh(group.labelKey).trim().length > 0, `${id}/${group.id} zh group label`);
      for (const field of group.fields) {
        assert.ok(tEn(field.labelKey).trim().length > 0, `${id}/${field.id} en field label`);
        assert.ok(tZh(field.labelKey).trim().length > 0, `${id}/${field.id} zh field label`);
        assert.ok(tEn(field.referenceKey).trim().length > 0, `${id}/${field.id} en reference`);
        assert.ok(tZh(field.referenceKey).trim().length > 0, `${id}/${field.id} zh reference`);
      }
    }
  }
  // Files is a mixed page: the real fonts rows plus the pending statement for
  // the rest of its official groups (it is not a pure shell).
  assert.deepEqual(fieldsForTab('files').map(field => field.id), ['fontsDir', 'fontsDirEffective']);
  const filesEntry = pendingTab('files');
  assert.ok(filesEntry, 'files keeps its pending layout');
  assert.equal(filesEntry.page.noticeKey, 'options.pending.files.note');
  assert.ok(filesEntry.page.groups.length >= 10);

  // Both catalogs carry the notice and the Files-specific note.
  const noticeKeys = [PENDING_TITLE_KEY, PENDING_BODY_KEY, 'options.pending.files.note'];
  for (const key of [...noticeKeys, ...Object.values(OPTIONS_KEYS)]) {
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
  }
  assert.match(en[PENDING_BODY_KEY], /\{tab\}/);
  assert.match(zh[PENDING_BODY_KEY], /\{tab\}/);

  // The dialog renders the pending statement for a shell tab without waiting
  // for cad_settings, and the pending components render disabled placeholders
  // only (no write handler anywhere in the pending slice).
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('const shellTab = tabEntry?.pending === true;'));
  assert.ok(dialog.includes('shellTab ? ('));
  assert.ok(dialog.includes('pendingTab(tab)'));
  assert.ok(dialog.includes('<PendingPageView'));
  assert.ok(dialog.includes('page={pendingEntry.page}'));
  assert.ok(dialog.includes('tabLabel={tabEntry ? t(tabEntry.labelKey) : \'\'}'));
  assert.ok(dialog.includes('t(PENDING_BODY_KEY, { tab: tabLabel })'));
  const start = dialog.indexOf('function PendingReference');
  const end = dialog.indexOf('export function OptionsDialog');
  assert.ok(start > 0 && end > start, 'the pending placeholder components are present');
  const pendingSource = dialog.slice(start, end);
  assert.ok(pendingSource.includes('disabled'), 'pending placeholders are disabled');
  assert.ok(pendingSource.includes('aria-disabled="true"'));
  assert.ok(pendingSource.includes('data-pending="true"'));
  for (const handler of ['onClick', 'onChange', 'onInput', 'onSubmit', 'onBlur', 'onFocus']) {
    assert.equal(pendingSource.includes(handler), false, `pending components carry ${handler}`);
  }
  const controls = [...pendingSource.matchAll(/<(?:input|select|button)\b[\s\S]*?>/g)].map(match => match[0]);
  assert.ok(controls.length >= 4, 'pending placeholders render native controls');
  for (const control of controls) {
    assert.ok(control.includes('disabled'), `pending control is not disabled: ${control}`);
    assert.ok(control.includes('aria-disabled="true"'), `pending control lacks aria-disabled: ${control}`);
    assert.ok(control.includes('data-pending="true"'), `pending control lacks data-pending: ${control}`);
    assert.equal(/\bon[A-Z][A-Za-z]*\s*=/.test(control), false, `pending control has a handler: ${control}`);
  }
  // The pure model mentions no settings write helper or handler either.
  const model = await readModule('options/options-pending-fields.ts');
  for (const write of ['cad_set_setting', 'writeAll', 'applyPayload', 'onChange', 'onClick']) {
    assert.equal(model.includes(write), false, `pending model mentions ${write}`);
  }
});

test('every pre-2024 field is still editable on an official page', () => {
  // The full set is retained; the split only relocates rows.
  const retained = [
    'theme',
    'backgroundModel', 'backgroundPaper', 'crosshairSize', 'grid', 'axes', 'selectionHighlight',
    'snapHints', 'gpuStorageDisabled', 'gpuBudgetPercent', 'msaaMode',
    'snapEnabled', 'hoverPreview', 'snapSpacing', 'pickboxSize', 'apertureSize', 'gripObjLimit',
    'gripSize', 'leftDragPans',
    'orbitSensitivity', 'orbitPoleMode', 'pinchPanDeadzone', 'pinchZoomDeadzone', 'pinchSwitchChannel',
    'plotFormat', 'dxfVersion', 'acisVersion', 'importMaxMeshEdges', 'drawingUnit', 'displayUnit',
    'unitPrecision', 'recoveryInterval', 'fontsDir', 'fontsDirEffective', 'language', 'wgpuBackend',
    'formatNoticeEnabled', 'zoomWheel',
  ];
  assert.deepEqual(OPTIONS_FIELDS.map(field => field.id).sort(), [...retained].sort());
  for (const field of OPTIONS_FIELDS) {
    assert.ok(tabById(field.tab), `${field.id} points at an undeclared tab`);
    assert.notEqual(field.tab, 'plugins', `${field.id} must not sit on the extension tab`);
  }
  assert.deepEqual(fieldsForTab('drafting').map(field => field.id), [
    'snapEnabled', 'snapSpacing', 'orbitSensitivity', 'orbitPoleMode',
    'pinchPanDeadzone', 'pinchZoomDeadzone', 'pinchSwitchChannel',
  ]);
  assert.deepEqual(fieldsForTab('selection').map(field => field.id), [
    'hoverPreview', 'pickboxSize', 'apertureSize', 'gripObjLimit', 'gripSize', 'leftDragPans',
  ]);
  assert.deepEqual(fieldsForTab('openSave').map(field => field.id), [
    'dxfVersion', 'acisVersion', 'importMaxMeshEdges', 'recoveryInterval',
  ]);
  assert.deepEqual(fieldsForTab('user').map(field => field.id), [
    'drawingUnit', 'displayUnit', 'unitPrecision', 'language', 'wgpuBackend', 'formatNoticeEnabled',
  ]);
  assert.deepEqual(fieldsForTab('plot').map(field => field.id), ['plotFormat']);
  assert.deepEqual(fieldsForTab('modeling3d').map(field => field.id), ['zoomWheel']);
  assert.deepEqual(fieldsForTab('files').map(field => field.id), ['fontsDir', 'fontsDirEffective']);
});

test('requestOptionsTab keeps landing on a rendered page (old ids included)', async () => {
  resetOptionsTabForTests();
  // Plain ids that still exist keep working as before.
  requestOptionsTab('drafting');
  assert.equal(takeOptionsTab(), 'drafting');
  requestOptionsTab('files');
  assert.equal(takeOptionsTab(), 'files');
  requestOptionsTab('plugins');
  assert.equal(takeOptionsTab(), 'plugins');
  assert.equal(resolveOptionsTabId('drafting'), 'drafting');
  assert.equal(resolveOptionsTabId('files'), 'files');
  assert.equal(resolveOptionsTabId('plugins'), 'plugins');
  // Legacy semantic ids resolve to the reasonable official page.
  assert.equal(resolveOptionsTabId('draftingSelection'), 'drafting');
  assert.equal(resolveOptionsTabId('drafting-selection'), 'drafting');
  assert.equal(resolveOptionsTabId('openAndSave'), 'openSave');
  assert.equal(resolveOptionsTabId('unitsFiles'), 'user');
  assert.equal(resolveOptionsTabId('units'), 'user');
  assert.equal(resolveOptionsTabId('modeling'), 'modeling3d');
  // Unknown ids resolve to nothing, so the dialog falls back to the first tab.
  assert.equal(resolveOptionsTabId('nope'), null);
  assert.equal(resolveOptionsTabId(null), null);
  assert.equal(resolveOptionsTabId(''), null);
  for (const target of Object.values(OPTIONS_TAB_ALIASES)) {
    assert.ok(tabById(target), `alias target ${target} is not a declared tab`);
    assert.ok(optionsTabs().some(tab => tab.id === target), `alias target ${target} is not rendered`);
  }
  resetOptionsTabForTests();

  // The dialog resolves the handoff through the alias helper, then falls back.
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('resolveOptionsTabId(takeOptionsTab())'));
  assert.ok(dialog.includes('tabs.some(entry => entry.id === requested)'));
});

test('the dialog and its new model modules carry no hardcoded CJK', async () => {
  for (const file of [
    'components/OptionsDialog.tsx',
    'options/options-omitted.ts',
    'options/options-pending.ts',
    'options/options-pending-fields.ts',
    'options/options-tables.ts',
    'options/options-draft.ts',
    'options/options.ts',
  ]) {
    const source = await readModule(file);
    assert.equal(CJK.test(source), false, `${file} carries hardcoded CJK`);
  }
});
