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
  PENDING_UNAVAILABLE_KEY,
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
  // The one unmodelled shell is flagged; Profiles and Plugins are self-rendered
  // pages, and the real settings pages are neither.
  assert.deepEqual(
    OPTIONS_TABS.filter(tab => tab.pending === true).map(tab => tab.id),
    ['system'],
  );
  assert.deepEqual(
    OPTIONS_TABS.filter(tab => tab.selfRendered === true).map(tab => tab.id),
    ['profiles', 'plugins'],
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

test('the info line shows the real drawing name and reads the profile from the host snapshot', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('t(OPTIONS_KEYS.currentProfile)'));
  assert.ok(dialog.includes('t(OPTIONS_KEYS.currentDrawing)'));
  // The drawing name comes from the shell's real document label, never invented.
  assert.ok(dialog.includes('documentLabel'));
  assert.ok(dialog.includes('OPTIONS_UNSET_VALUE'));
  for (const key of [
    'dialog.options.current_profile',
    'dialog.options.current_drawing',
  ]) {
    assert.ok(en[key].trim().length > 0, `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key}`);
  }
  // The profile value comes from `settings.profiles.current` through the strict
  // parser; a missing/malformed view falls back to the shared unset dash and
  // never to a hardcoded profile name.
  assert.ok(dialog.includes('profilesViewFromSettings(settings)'));
  assert.ok(dialog.includes('profilesView ? profilesView.current : OPTIONS_UNSET_VALUE'));
  assert.equal(dialog.includes('const profileValue = OPTIONS_UNSET_VALUE;'), false);
  assert.equal(dialog.includes('options-info__pending'), false);
  assert.equal(dialog.includes('profileUnavailable'), false);
  assert.equal(en['dialog.options.profile_unavailable'], undefined);
  assert.equal(zh['dialog.options.profile_unavailable'], undefined);
  assert.equal(en['dialog.options.profile_unmodelled'], undefined);
  for (const key of ['dialog.options.help_pending']) {
    assert.equal(/not model|unmodell|in this build|this build|this host|placeholder/i.test(en[key]), false, key);
    assert.equal(/未建模|本构建|本宿主|占位/.test(zh[key]), false, key);
    assert.equal(/autocad|2024/i.test(en[key]), false, key);
    assert.equal(/autocad|2024/i.test(zh[key]), false, key);
  }
  // No fake profile name or unnamed-profile placeholder is hardcoded anywhere
  // in the catalogs; the default name arrives from the host snapshot.
  for (const catalog of [en, zh]) {
    for (const key of Object.keys(catalog)) {
      assert.equal(/unnamed profile|<<Unnamed Profile>>/i.test(catalog[key]), false, key);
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

test('the footer has no status prose and keeps errors and saving state', async () => {
  for (const name of ['components/OptionsDialog.tsx', 'components/OptionsFooter.tsx']) {
    const source = await readModule(name);
    assert.equal(source.includes('OPTIONS_FOOT_NOTE'), false, `${name} keeps no status note`);
    assert.equal(source.includes('dialog.options.no_changes'), false, `${name} keeps no empty status`);
    assert.equal(source.includes('OPTIONS_KEYS.changed'), false, `${name} keeps no change count`);
    assert.equal(source.includes('OPTIONS_KEYS.noChanges'), false, `${name} keeps no empty status`);
    assert.equal(source.includes('plugins.restartShort'), false, `${name} keeps no restart hint`);
    // The failure alert and saving indicator still render in the footer.
    assert.ok(source.includes('failure.text'), `${name} keeps the failure sentence`);
    assert.ok(source.includes('role="alert"'), `${name} keeps the error alert`);
    assert.ok(source.includes('OPTIONS_KEYS.saving'), `${name} keeps the saving state`);
    assert.ok(source.includes('OPTIONS_KEYS.ok'), `${name} keeps OK`);
    assert.ok(source.includes('OPTIONS_KEYS.cancel'), `${name} keeps Cancel`);
    assert.ok(source.includes('OPTIONS_KEYS.apply'), `${name} keeps Apply`);
  }
  for (const catalog of [en, zh]) {
    for (const key of ['dialog.options.no_changes', 'dialog.options.changed']) {
      assert.equal(catalog[key], undefined, `removed status key ${key}`);
    }
  }
  assert.equal(Object.values(OPTIONS_KEYS).includes('dialog.options.no_changes'), false);
  assert.equal(Object.values(OPTIONS_KEYS).includes('dialog.options.changed'), false);
});

test('the unmodelled shell renders official disabled placeholders plus the pending notice', async () => {
  for (const id of ['system']) {
    const tab = tabById(id);
    assert.equal(tab.pending, true, `${id} must be flagged pending`);
    assert.deepEqual(fieldsForTab(id), [], `${id} must not own a settings field`);
    const entry = pendingTab(id);
    assert.ok(entry, `${id} must have a pending page layout`);
    assert.ok(entry.page.groups.length >= 1, `${id} should render its official groups`);
    assert.ok(entry.page.columns.length >= 1, `${id} should render its official columns`);
    assert.equal(entry.page.noticeKey, undefined, `${id} keeps no dev-note banner`);
    for (const group of entry.page.groups) {
      assert.ok(tEn(group.labelKey).trim().length > 0, `${id}/${group.id} en group label`);
      assert.ok(tZh(group.labelKey).trim().length > 0, `${id}/${group.id} zh group label`);
      for (const field of group.fields) {
        assert.ok(tEn(field.labelKey).trim().length > 0, `${id}/${field.id} en field label`);
        assert.ok(tZh(field.labelKey).trim().length > 0, `${id}/${field.id} zh field label`);
        assert.equal(field.referenceKey, PENDING_UNAVAILABLE_KEY, `${id}/${field.id} reason key`);
        assert.equal(tEn(field.referenceKey), 'Unavailable', `${id}/${field.id} en reason`);
        assert.equal(tZh(field.referenceKey), '当前不可用', `${id}/${field.id} zh reason`);
      }
    }
  }
  // Files is a mixed page: the real Support File Search Path tree (its own
  // component) plus the product font rows in an Additional Settings group.
  assert.deepEqual(fieldsForTab('files').map(field => field.id), ['fontsDir', 'fontsDirEffective']);
  const filesEntry = pendingTab('files');
  assert.ok(filesEntry, 'files keeps its layout entry');
  assert.equal(filesEntry.page.layout, 'tree');
  assert.equal(filesEntry.page.noticeKey, undefined);
  assert.equal(filesEntry.page.groups.length, 28);
  assert.equal(filesEntry.page.actionsPlacement, 'right');

  // Both catalogs carry the shared reason and the Additional Settings label.
  const noticeKeys = [PENDING_UNAVAILABLE_KEY, 'options.pending.files.group.additional'];
  for (const key of [...noticeKeys, ...Object.values(OPTIONS_KEYS)]) {
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
  }
  assert.equal(en['options.pending.title'], undefined);
  assert.equal(zh['options.pending.title'], undefined);
  assert.equal(en['options.pending.body'], undefined);
  assert.equal(zh['options.pending.body'], undefined);

  // The dialog renders the pending layout for a shell tab without waiting for
  // cad_settings, and the pending components render disabled controls only (no
  // write handler anywhere in the pending slice).
  const dialog = await readModule('components/OptionsDialog.tsx');
  const pendingView = await readModule('components/OptionsPendingView.tsx');
  assert.ok(dialog.includes('const shellTab = tabEntry?.pending === true;'));
  assert.ok(dialog.includes('shellTab ? ('));
  assert.ok(dialog.includes('pendingTab(tab)'));
  assert.ok(dialog.includes('<PendingPageView'));
  assert.ok(dialog.includes('page={pendingEntry.page}'));
  assert.ok(dialog.includes('tabLabel={tabEntry ? t(tabEntry.labelKey) : \'\'}'));
  const start = pendingView.indexOf('const PENDING_ID_PREFIX');
  const end = pendingView.length;
  assert.ok(start >= 0 && end > start, 'the pending placeholder components are present');
  const pendingSource = pendingView.slice(start, end);
  assert.ok(pendingSource.includes('disabled'), 'pending placeholders are disabled');
  assert.ok(pendingSource.includes('aria-disabled="true"'));
  assert.ok(pendingSource.includes('data-pending="true"'));
  assert.ok(pendingSource.includes('title={reference}'), 'disabled controls carry the short reason');
  assert.ok(pendingSource.includes('className="sr-only"'), 'screen-reader reason is preserved');
  assert.ok(pendingSource.includes('aria-describedby={reasonId}'));
  assert.equal(pendingSource.includes('PendingReference'), false, 'no reference badge');
  assert.equal(pendingSource.includes('PENDING_TITLE_KEY'), false, 'no pending title banner');
  assert.equal(pendingSource.includes('PENDING_BODY_KEY'), false, 'no pending body banner');
  assert.equal(pendingSource.includes('Official reference default'), false);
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

test('the pending layouts render official columns and a right-hand action column', async () => {
  const pendingView = await readModule('components/OptionsPendingView.tsx');
  const css = await readModule('components/options.css');
  // Group boxes per column, left to right, and a per-column container.
  assert.ok(pendingView.includes('page.columns.map((groups, index)'));
  assert.ok(pendingView.includes('data-pending-columns={page.columns.length}'));
  assert.ok(pendingView.includes('data-pending-column={index}'));
  assert.ok(pendingView.includes('data-pending-actions={placement}'));
  assert.ok(pendingView.includes('options-pending__layout'));
  assert.ok(pendingView.includes('className="options-pending__column"'));
  assert.ok(pendingView.includes('<fieldset'));
  assert.ok(pendingView.includes('<legend'));
  assert.ok(pendingView.includes('options-pending__field--stack'));
  // Profiles/System shapes: list page, stacked label above the control.
  assert.ok(pendingView.includes("case 'list':"));
  assert.ok(pendingView.includes('aria-label={tabLabel}'));
  // The two-column form and the right-hand action column are real CSS rules.
  assert.match(css, /\.options-pending__columns\s*\{[^}]*display:\s*flex/);
  assert.match(css, /\.options-pending__column\s*\{[^}]*flex-direction:\s*column/);
  assert.match(css, /\.options-pending__actions--right\s*\{[^}]*flex-direction:\s*column/);
  assert.match(css, /:root\[data-layout="mobile"\] \.options-pending__columns\s*\{[^}]*flex-direction:\s*column/);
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
    'components/OptionsPendingView.tsx',
    'options/options-pending.ts',
    'options/options-pending-fields.ts',
    'options/options-pending-modeling3d.ts',
    'options/options-tables.ts',
    'options/options-draft.ts',
    'options/options.ts',
    'options/options-files.ts',
    'options/profiles.ts',
    'components/OptionsFilesView.tsx',
    'components/ProfilesPage.tsx',
  ]) {
    const source = await readModule(file);
    assert.equal(CJK.test(source), false, `${file} carries hardcoded CJK`);
  }
});
