// Mechanical selection context toolbar Quick Configurations control.
//
// The pure model, the host wire parser and the existing command builder are
// imported and executed; the component, its stylesheet and the mount in the
// selection toolbar are read as text, like the existing toolbar contracts
// (there is no JSX loader in the Node test runner).
//
// The control itself adds no command, IPC channel or storage key: it reads the
// existing `cad_param_list` answer and dispatches the existing
// `-PARAMETERS CONFIG <name>` line through the shared shell. Its show/hide
// preference comes from the shared persisted `context-toolbar-store`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createTranslator } from '../src/i18n.ts';
import { readCatalog, readModule } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  PARAM_LIST_COMMAND,
  configActivationCommand,
  parseParamListAnswer,
} from '../src/params/params.ts';
import {
  QUICK_CONFIGURATIONS_LABEL_KEY,
  quickConfigurationCommandFor,
  quickConfigurationItemId,
  quickConfigurationItems,
  quickConfigurationsAvailable,
} from '../src/domains/mechanical/selection-quick-configurations.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tZh = createTranslator({ en, 'zh-CN': zh }, 'zh-CN');
const tEn = createTranslator({ en, 'zh-CN': zh }, 'en');

const MODEL = 'domains/mechanical/selection-quick-configurations.ts';
const COMPONENT = 'domains/mechanical/SelectionQuickConfigurations.tsx';
const CSS = 'domains/mechanical/mechanical-selection-quick-configurations.css';
const TOOLBAR = 'domains/mechanical/SelectionContextToolbar.tsx';
const SYNC = 'domains/mechanical/ContextToolbarStorageSync.tsx';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/[^\n]*/g, '');
}

function selectorsOf(css) {
  return css
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);
}

function answer(overrides = {}) {
  return {
    active: 'Small',
    configurations: [
      { name: 'Small', parent: null, active: true, overrides: 2, suppressed: 1 },
      { name: 'Large Size', parent: 'Small', active: false, overrides: 0, suppressed: 0 },
      { name: 'Default', parent: null, active: false, overrides: 1, suppressed: 0 },
    ],
    rows: [],
    total: 0,
    ...overrides,
  };
}

test('the existing cad_param_list answer is parsed into the real configuration rows', () => {
  assert.equal(PARAM_LIST_COMMAND, 'cad_param_list');
  const parsed = parseParamListAnswer(answer());
  assert.equal(parsed.active, 'Small');
  assert.deepEqual(parsed.configurations.map(row => row.name), ['Small', 'Large Size', 'Default']);
  assert.deepEqual(parsed.configurations.map(row => row.active), [true, false, false]);
  assert.deepEqual(parsed.configurations.map(row => row.parent), [null, 'Small', null]);
  assert.equal(parsed.configurations[0].overrides, 2);
  assert.equal(parsed.configurations[0].suppressed, 1);
  // Unusable rows are dropped rather than invented: no name or a duplicate name.
  const filtered = parseParamListAnswer(answer({
    configurations: [
      { name: '', active: true },
      { name: 'Small', active: true },
      { name: 'Small', active: false },
      { name: 'Large Size', parent: '', active: false },
    ],
  }));
  assert.deepEqual(filtered.configurations.map(row => row.name), ['Small', 'Large Size']);
  assert.equal(filtered.configurations[1].parent, null);
  // A non-array or missing list is empty, never a fabricated base configuration.
  assert.deepEqual(parseParamListAnswer({}).configurations, []);
  assert.deepEqual(parseParamListAnswer(null).configurations, []);
});

test('activation uses the existing -PARAMETERS CONFIG command builder', () => {
  assert.equal(configActivationCommand('Small'), '-PARAMETERS CONFIG Small');
  assert.equal(configActivationCommand('Large Size'), '-PARAMETERS CONFIG "Large Size"');
  assert.equal(configActivationCommand(null), '-PARAMETERS CONFIG');
  // The base selector is the existing catalog/vocabulary entry, not a new command.
  assert.ok(COMMAND_CATALOG.some(command => command.id === '-PARAMETERS'));
});

test('the model exposes real names, host active flags and existing activation lines', () => {
  const parsed = parseParamListAnswer(answer());
  const items = quickConfigurationItems(parsed.configurations, parsed.active);
  assert.deepEqual(items.map(item => item.name), ['Small', 'Large Size', 'Default']);
  assert.deepEqual(items.map(item => item.active), [true, false, false]);
  assert.deepEqual(items.map(item => item.command), [
    '-PARAMETERS CONFIG Small',
    '-PARAMETERS CONFIG "Large Size"',
    '-PARAMETERS CONFIG Default',
  ]);
  assert.deepEqual(items.map(item => item.id), [
    quickConfigurationItemId('Small'),
    quickConfigurationItemId('Large Size'),
    quickConfigurationItemId('Default'),
  ]);
  // With no active name (base table in force) no row is checked.
  assert.deepEqual(
    quickConfigurationItems(parsed.configurations, null).map(item => item.active),
    [false, false, false],
  );
  // Real item ids resolve to their real activation line; unknown/empty never do.
  assert.equal(
    quickConfigurationCommandFor(quickConfigurationItemId('Large Size'), parsed.configurations, 'Small'),
    '-PARAMETERS CONFIG "Large Size"',
  );
  assert.equal(quickConfigurationCommandFor('quick-configuration:missing', parsed.configurations, 'Small'), null);
  assert.equal(quickConfigurationCommandFor('', parsed.configurations, 'Small'), null);
  // No configurations produces no menu rows, never a fabricated base row.
  assert.deepEqual(quickConfigurationItems([], 'Small'), []);
});

test('availability requires an open document, a clean read and at least one configuration', () => {
  const parsed = parseParamListAnswer(answer());
  assert.equal(quickConfigurationsAvailable(parsed.configurations, 'doc.dwg', ''), true);
  assert.equal(quickConfigurationsAvailable([], 'doc.dwg', ''), false, 'no configurations disables');
  assert.equal(quickConfigurationsAvailable(parsed.configurations, null, ''), false, 'no document disables');
  assert.equal(
    quickConfigurationsAvailable(parsed.configurations, 'doc.dwg', 'cad_param_list: refused'),
    false,
    'a failed read keeps the control unavailable',
  );
});

test('the component reads the sanctioned host read on open, document and command-log changes only', async () => {
  const component = stripComments(await readModule(COMPONENT));
  assert.ok(component.includes("import { invoke } from '../../host/invoke.ts';"));
  assert.ok(component.includes('PARAM_LIST_COMMAND, parseParamListAnswer'));
  assert.ok(component.includes('invoke(PARAM_LIST_COMMAND)'));
  assert.equal(component.split('invoke(').length - 1, 1, 'one host read');
  assert.equal(component.includes('cad_param_list'), false, 'the read name comes from the shared constant');
  assert.equal(component.includes('@tauri-apps'), false);
  // The effect depends on the live document label, command log length and the
  // quick-configurations preference — no interval, timeout, animation loop or
  // polling read.
  assert.ok(component.includes('}, [documentLabel, commandCount, showQuickConfigurations]);'));
  assert.ok(component.includes('const commandCount = shell.status?.commandLog?.length ?? 0;'));
  assert.equal(/\bsetInterval\b|\bsetTimeout\b|requestAnimationFrame/.test(component), false);
  // Late answers from an older document are discarded.
  assert.ok(component.includes('let live = true;'));
  assert.ok(component.includes('if (!live) return;'));
  assert.ok(component.includes('return () => { live = false; };'));
  // No document clears the rows, active flag and error reason.
  assert.ok(component.includes('if (documentLabel === null) {'));
  assert.ok(component.includes('setConfigs([]);'));
  assert.ok(component.includes('setActive(null);'));
  assert.ok(component.includes("setError('');"));
  // A real host read feeds the state; failure clears the list and reports the
  // reason instead of keeping a stale or fabricated success.
  assert.ok(component.includes('const parsed = parseParamListAnswer(answer);'));
  assert.ok(component.includes('setConfigs(parsed.configurations);'));
  assert.ok(component.includes('setActive(parsed.active);'));
  assert.ok(component.includes('.catch((reason: unknown) => {'));
  assert.ok(component.includes("setError(reason instanceof Error ? reason.message : String(reason));"));
  // No local active mirror is ever written optimistically: the only writes are
  // the host read, the hidden clear, the no-document clear and the failed-read
  // clear.
  assert.equal(component.split('setActive(').length - 1, 4);
});

test('showQuickConfigurations=false hides the control and skips the host read, keeping hooks unconditional', async () => {
  const component = stripComments(await readModule(COMPONENT));
  assert.ok(component.includes("contextToolbarSnapshot,"));
  assert.ok(component.includes("subscribeContextToolbar,"));
  assert.ok(component.includes("from './context-toolbar-store.ts';"));
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeContextToolbar,\s*contextToolbarSnapshot,\s*contextToolbarSnapshot,?\s*\)/,
    'subscribes to the shared preference store with a stable default snapshot',
  );
  assert.ok(
    component.includes('const { showQuickConfigurations } = useSyncExternalStore('),
    'the control reads the real preference',
  );
  // Hidden branch comes before the invoke call and returns without reading.
  const hiddenAt = component.indexOf('if (!showQuickConfigurations) {');
  const invokeAt = component.indexOf('invoke(PARAM_LIST_COMMAND)');
  assert.ok(hiddenAt > 0 && invokeAt > hiddenAt, 'the hidden branch precedes the host read');
  assert.ok(
    component.includes('if (!showQuickConfigurations) return null;'),
    'hidden renders no button, error or menu',
  );
  // The bailout follows every hook so toggling the preference never changes
  // hook order.
  const gateAt = component.indexOf('if (!showQuickConfigurations) return null;');
  assert.ok(gateAt > component.indexOf('useEffect('), 'the data effect runs before the bailout');
  assert.ok(gateAt > component.lastIndexOf('useLayoutEffect('), 'the layout effect runs before the bailout');
  assert.ok(gateAt > component.lastIndexOf('useEffect('), 'every effect hook runs before the bailout');
  assert.ok(
    component.includes('}, [documentLabel, commandCount, showQuickConfigurations]);'),
    'restoring the preference re-runs the gated read',
  );
  // The hidden branch clears the old list/active/error/menu state instead of
  // rendering stale or fabricated rows.
  const hiddenBranch = component.slice(
    hiddenAt,
    component.indexOf('if (documentLabel === null) {', hiddenAt),
  );
  for (const marker of ['setConfigs([]);', 'setActive(null);', "setError('');", 'setAnchor(null);', 'setPlaced(null);', 'return undefined;']) {
    assert.ok(hiddenBranch.includes(marker), `the hidden branch clears ${marker}`);
  }
  assert.equal(hiddenBranch.includes('invoke('), false, 'the hidden branch issues no host read');
  // Default true behavior stays: the host read, the existing menu and the
  // existing activation path are untouched.
  assert.ok(component.includes('invoke(PARAM_LIST_COMMAND)'));
  assert.ok(component.includes('quickConfigurationItems(configs, active)'));
  assert.ok(component.includes('if (command !== null) shell.runCommand(command);'));
});

test('the button opens a menu of real names, checks the host active row and runs the shared command', async () => {
  const component = stripComments(await readModule(COMPONENT));
  assert.ok(component.includes("import { createPortal } from 'react-dom';"));
  assert.ok(component.includes("import { placeContextMenu } from '../../commands/context-menu.ts';"));
  assert.ok(component.includes('role="menu"'));
  assert.ok(component.includes('role="menuitemcheckbox"'));
  assert.ok(component.includes('aria-checked={item.active}'));
  assert.ok(component.includes('context-menu__label">{item.name}'));
  assert.ok(component.includes('data-quick-configuration={item.name}'));
  assert.ok(component.includes('quickConfigurationItems(configs, active)'));
  assert.ok(component.includes('const items = quickConfigurationItems(configs, active);'));
  assert.ok(component.includes('quickConfigurationCommandFor(item.id, configs, active)'));
  // Per-row admission uses the shared shell on the real activation line.
  assert.ok(component.includes('const enabled = shell.canCommand(item.command);'));
  assert.ok(component.includes('aria-disabled={enabled ? undefined : \'true\'}'));
  assert.ok(component.includes('if (!enabled) return;'));
  // Picking runs the existing shell path and closes the menu; it never flips
  // the checked row or clears anything locally.
  assert.ok(component.includes('if (command !== null) shell.runCommand(command);'));
  assert.ok(component.includes('closeMenu();'));
  assert.ok(component.includes('setAnchor({ x: rect.left, y: rect.bottom });'));
  // A menu open while the document changes is closed by the document effect.
  assert.ok(component.includes('}, [documentLabel]);'));
  // Escape and an outside press dismiss, like the shared context menu.
  assert.ok(component.includes("document.addEventListener('pointerdown', dismissOutside, true);"));
  assert.ok(component.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(component.includes("document.removeEventListener('pointerdown', dismissOutside, true);"));
  assert.ok(component.includes("window.removeEventListener('keydown', onKeyDown, true);"));
});

test('no configurations, no document and a read failure leave an honest disabled control', async () => {
  const component = stripComments(await readModule(COMPONENT));
  assert.ok(component.includes('quickConfigurationsAvailable(configs, documentLabel, error)'));
  assert.ok(component.includes('disabled={!available}'));
  assert.ok(component.includes("title={error !== '' ? error : label}"));
  assert.ok(component.includes("aria-label={error !== '' ? error : label}"));
  assert.ok(component.includes('aria-haspopup="menu"'));
  assert.ok(component.includes('aria-expanded={anchor !== null}'));
  assert.ok(component.includes("error !== '' ? ("));
  assert.ok(component.includes('role="alert"'));
  // The menu list is only the parsed host rows; no base row is conjured.
  assert.equal(component.includes('configurations.base'), false);
  assert.equal(component.includes('Base'), false);
  // Opening is guarded by the same availability rule, so a disabled press can
  // never open a stale menu.
  assert.ok(component.includes('if (!available) return;'));
});

test('the control adds no command, IPC, storage or network path and reuses existing glyph/label keys', async () => {
  const component = stripComments(await readModule(COMPONENT));
  const model = stripComments(await readModule(MODEL));
  const sync = stripComments(await readModule(SYNC));
  for (const [name, source] of [['component', component], ['model', model], ['sync', sync]]) {
    for (const banned of [
      '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest',
    ]) {
      assert.equal(source.includes(banned), false, `${name} must not add ${banned}`);
    }
    assert.doesNotMatch(source, /'cad_[a-z_]+'/);
    assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/, `${name} has no hardcoded CJK`);
  }
  assert.equal(model.includes('invoke'), false, 'the model performs no IPC');
  assert.equal(model.includes('runCommand'), false, 'the model dispatches nothing');
  // The model names no command literal of its own; the line comes from the
  // existing shared builder.
  assert.equal(model.includes("'-PARAMETERS"), false);
  assert.ok(model.includes('configActivationCommand'));
  assert.equal(component.includes("'-PARAMETERS"), false, 'the component does not spell a command');
  assert.equal(component.includes('cad_command'), false, 'no second write path');
  // Icons and labels come from the established shared sets/catalog.
  assert.ok(component.includes('<Icon name="settings" size={16} />'));
  assert.ok(component.includes("t(QUICK_CONFIGURATIONS_LABEL_KEY)"));
  assert.equal(QUICK_CONFIGURATIONS_LABEL_KEY, 'mechanical.context_toolbar.quick_configurations');
  const keys = [...component.matchAll(/\bt\('([^']+)'/g)].map(match => match[1]);
  assert.deepEqual(keys, [], 'the component reads its label through the model key constant');
  // The cross-window sync re-hydrates the shared store but never writes the
  // quick configurations preference itself.
  assert.equal(sync.includes('showQuickConfigurations'), false);
  assert.equal(sync.includes('setShowQuickConfigurations'), false);
  assert.equal(sync.includes('localStorage'), false, 'the sync reads storage only through the store');
  assert.ok(sync.includes("window.addEventListener('storage', onStorage);"));
  assert.ok(sync.includes("window.removeEventListener('storage', onStorage)"));
  // No new key enters the Help Center/localStorage/command-domain tables here.
  const toolbar = await readModule(TOOLBAR);
  assert.ok(toolbar.includes('<SelectionQuickConfigurations />'));
});

test('the new label exists in both catalogs with the requested copy', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh[QUICK_CONFIGURATIONS_LABEL_KEY], '快速配置');
  assert.equal(en[QUICK_CONFIGURATIONS_LABEL_KEY], 'Quick Configurations');
  assert.equal(zh['mechanical.context_toolbar.show_quick_configurations'], '显示快速配置');
  assert.equal(en['mechanical.context_toolbar.show_quick_configurations'], 'Show quick configurations');
  for (const t of [tZh, tEn]) {
    assert.notEqual(t(QUICK_CONFIGURATIONS_LABEL_KEY), QUICK_CONFIGURATIONS_LABEL_KEY);
  }
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(name => name.startsWith('mechanical.context_toolbar.')).sort(),
      [
        'mechanical.context_toolbar.flip_alignment',
        'mechanical.context_toolbar.lock_rotation',
        'mechanical.context_toolbar.more',
        'mechanical.context_toolbar.quick_configurations',
        'mechanical.context_toolbar.quick_mates',
        'mechanical.context_toolbar.section',
        'mechanical.context_toolbar.show_flip_alignment_lock_rotation',
        'mechanical.context_toolbar.show_in_shortcut_menu',
        'mechanical.context_toolbar.show_on_selection',
        'mechanical.context_toolbar.show_quick_configurations',
        'mechanical.context_toolbar.show_quick_mates',
      ],
    );
  }
});

test('the stylesheet is mechanical-scoped, self-contained and keeps the toolbar pointer-transparent', async () => {
  const css = await readModule(CSS);
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import './mechanical-selection-quick-configurations.css';"));
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length >= 3);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  assert.ok(selectors.some(selector => selector.includes('.sw-breadcrumbs__quick-configurations')));
  assert.ok(clean.includes('pointer-events: none;'));
  assert.ok(clean.includes('pointer-events: auto;'));
  assert.ok(clean.includes('text-overflow: ellipsis;'));
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(clean, /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|addEventListener|onclick)\b/);
});

test('the new files and this suite stay within the code-file size gate', async () => {
  for (const [name, text] of [
    ['selection-quick-configurations.ts', await readModule(MODEL)],
    ['SelectionQuickConfigurations.tsx', await readModule(COMPONENT)],
    ['ContextToolbarStorageSync.tsx', await readModule(SYNC)],
    ['mechanical-selection-quick-configurations.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ]) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} has ${lines} lines`);
  }
});
