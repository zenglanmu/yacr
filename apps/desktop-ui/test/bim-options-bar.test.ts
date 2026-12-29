// BIM options bar: contextual title/actions, dock placement, slot registration
// and layout wiring.
//
// The React renderer is not loaded here (the Node test runner has no JSX
// loader): the pure model, the registry and the session placement store are
// imported directly, and the renderer's structural facts (ribbon-then-bar
// order, bottom mount above the status bar, shared ContextMenu reuse) are
// pinned as source assertions.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  BIM_OPTIONS_BAR,
  OPTIONS_BAR_PIN_KEY,
  OPTIONS_BAR_PIN_MENU_ID,
  nextOptionsBarPlacement,
  optionsBarContent,
  optionsBarContextMenu,
  optionsBarPinnedBottom,
  optionsBarTitle,
  optionsBarTool,
} from '../src/domains/bim/options-bar-model.ts';
import {
  optionsBarPlacement,
  resetOptionsBarPlacement,
  setOptionsBarPlacement,
  subscribeOptionsBarPlacement,
  toggleOptionsBarPlacement,
} from '../src/domains/bim/options-bar-placement.ts';
import { toolParameterViews } from '../src/tools/tool-parameters.ts';
import {
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
  unregisterPluginUi,
} from '../src/domains/ui/registry.ts';

function selection(rows, count = 1) {
  return { count, empty: count === 0, rows };
}

test('the context title is Modify | real type/category, and empty with no selection', () => {
  assert.equal(optionsBarTitle(null), null);
  assert.equal(optionsBarTitle(undefined), null);
  assert.equal(optionsBarTitle(selection([], 0)), null);
  assert.equal(optionsBarTitle({ count: 2, empty: true, rows: [] }), null);

  const category = optionsBarTitle(selection([{ key: 'bim_category', value: '墙', mixed: false }]));
  assert.deepEqual(category, {
    prefixKey: 'bim.optionsbar.modify',
    labelKey: null,
    labelText: '墙',
  });

  const bimType = optionsBarTitle(selection([
    { key: 'bim_category', value: null, mixed: true },
    { key: 'bim_type', value: '基本墙: 200mm', mixed: false },
  ]));
  assert.equal(bimType?.labelText, '基本墙: 200mm');

  const knownType = optionsBarTitle(selection([{ key: 'type', value: 'AcDbLine', mixed: false }]));
  assert.deepEqual(knownType, {
    prefixKey: 'bim.optionsbar.modify',
    labelKey: 'quick_properties.type.line',
    labelText: null,
  });

  const unknownType = optionsBarTitle(selection([{ key: 'type', value: 'AcDbFutureThing', mixed: false }]));
  assert.deepEqual(unknownType, {
    prefixKey: 'bim.optionsbar.modify',
    labelKey: null,
    labelText: 'AcDbFutureThing',
  });

  const blankSource = optionsBarTitle(selection([
    { key: 'bim_category', value: '   ', mixed: false },
    { key: 'type', value: 'AcDbCircle', mixed: false },
  ]));
  assert.equal(blankSource?.labelKey, 'quick_properties.type.circle', 'a blank source row is skipped, never displayed');
});

test('multi-selection shows a shared category or the honest multiple-selection label', () => {
  const sameCategory = optionsBarTitle(selection([
    { key: 'bim_category', value: '窗', mixed: false },
    { key: 'type', value: null, mixed: true },
  ], 3));
  assert.equal(sameCategory?.labelText, '窗');

  const mixed = optionsBarTitle(selection([
    { key: 'bim_category', value: null, mixed: true },
    { key: 'type', value: null, mixed: true },
  ], 2));
  assert.deepEqual(mixed, {
    prefixKey: 'bim.optionsbar.modify',
    labelKey: 'bim.optionsbar.multiple',
    labelText: null,
  });

  const bare = optionsBarTitle({ count: 2, empty: false });
  assert.equal(bare?.labelKey, 'bim.optionsbar.multiple', 'no rows still names the real multi-selection state');
});

test('an active tool shows its real catalog key; no tool shows nothing', () => {
  assert.equal(optionsBarTool(null), null);
  assert.equal(optionsBarTool({}), null);
  assert.equal(optionsBarTool({ key: '  ' }), null);
  assert.equal(optionsBarTool({ key: 42 }), null);
  assert.deepEqual(optionsBarTool({ key: 'draw.line', points: 1, ready: false }), { nameKey: 'tool.draw.line' });

  const empty = optionsBarContent({ selection: null, tool: null });
  assert.deepEqual(empty, { title: null, tool: null, properties: false, cancel: false });

  const toolOnly = optionsBarContent({
    selection: selection([], 0),
    tool: { key: 'draw.circle', points: 0, ready: false },
  });
  assert.equal(toolOnly.title, null);
  assert.equal(toolOnly.properties, false);
  assert.equal(toolOnly.cancel, true);
  assert.equal(toolOnly.tool?.nameKey, 'tool.draw.circle');

  const both = optionsBarContent({
    selection: selection([{ key: 'bim_category', value: '墙', mixed: false }]),
    tool: { key: 'draw.line', points: 1, ready: true },
  });
  assert.equal(both.properties, true);
  assert.equal(both.cancel, true);
  assert.equal(both.title?.labelText, '墙');
  assert.equal(both.tool?.nameKey, 'tool.draw.line');
});

test('the dock placement machine and the checkable row agree', () => {
  assert.equal(OPTIONS_BAR_PIN_MENU_ID, 'bim.optionsbar.pin-bottom');
  assert.equal(OPTIONS_BAR_PIN_KEY, 'bim.optionsbar.pin_bottom');
  assert.equal(optionsBarPinnedBottom('belowRibbon'), false);
  assert.equal(optionsBarPinnedBottom('bottom'), true);
  assert.equal(nextOptionsBarPlacement('belowRibbon'), 'bottom');
  assert.equal(nextOptionsBarPlacement('bottom'), 'belowRibbon');

  const top = optionsBarContextMenu('belowRibbon');
  assert.equal(top.sections.length, 1);
  assert.equal(top.sections[0].items.length, 1);
  const topItem = top.sections[0].items[0];
  assert.equal(topItem.id, OPTIONS_BAR_PIN_MENU_ID);
  assert.equal(topItem.key, OPTIONS_BAR_PIN_KEY);
  assert.equal(topItem.command, null);
  assert.equal(topItem.enabled, true);
  assert.equal(topItem.checked, false);
  assert.equal(topItem.checked, optionsBarPinnedBottom('belowRibbon'));

  const bottomItem = optionsBarContextMenu('bottom').sections[0].items[0];
  assert.equal(bottomItem.checked, true);
  assert.equal(bottomItem.checked, optionsBarPinnedBottom('bottom'));
});

test('the dock preference is session memory and flips between the two mounts', () => {
  resetOptionsBarPlacement();
  assert.equal(optionsBarPlacement(), 'belowRibbon');
  let calls = 0;
  const unsubscribe = subscribeOptionsBarPlacement(() => { calls += 1; });
  assert.equal(toggleOptionsBarPlacement(), 'bottom');
  assert.equal(optionsBarPlacement(), 'bottom');
  assert.equal(calls, 1);
  setOptionsBarPlacement('bottom');
  assert.equal(calls, 1, 'setting the same placement is a no-op');
  assert.equal(toggleOptionsBarPlacement(), 'belowRibbon');
  assert.equal(calls, 2);
  unsubscribe();
  setOptionsBarPlacement('bottom');
  assert.equal(calls, 2, 'an unsubscribed listener is removed');
  resetOptionsBarPlacement();
  assert.equal(optionsBarPlacement(), 'belowRibbon');
});

test('the dock preference is never persisted or sent to the host', async () => {
  const store = await readModule('domains/bim/options-bar-placement.ts');
  for (const token of ['localStorage', 'sessionStorage', 'indexedDB', 'invoke(', 'cad_set_setting', 'writeSetting']) {
    assert.equal(store.includes(token), false, `placement store must not reference ${token}`);
  }
});

test('BIM registers the optionsBar slot and other domains register none', () => {
  resetDomainUi();
  assert.equal(BIM_OPTIONS_BAR.id, 'bim.optionsbar');
  assert.equal(BIM_OPTIONS_BAR.kind, 'bimContext');
  assert.equal(BIM_OPTIONS_BAR.ariaLabelKey, 'bim.optionsbar.label');
  registerDomainUi('bim', { optionsBar: BIM_OPTIONS_BAR });
  const bim = uiLayoutFor('bim');
  assert.equal(bim.optionsBar?.id, 'bim.optionsbar');
  assert.equal(Object.isFrozen(bim.optionsBar), true);
  for (const domain of ['cad2d', 'concept', 'mechanical']) {
    assert.equal(uiLayoutFor(domain).optionsBar, undefined, `${domain} must not render an options bar`);
  }
  // A plugin patch can replace the strip wholesale (the later registration wins).
  registerPluginUi({
    id: 'test.optionsbar-rewrite',
    domain: 'bim',
    optionsBar: { id: 'plugin.optionsbar', kind: 'bimContext', ariaLabelKey: 'bim.optionsbar.label' },
  });
  assert.equal(uiLayoutFor('bim').optionsBar?.id, 'plugin.optionsbar');
  assert.equal(unregisterPluginUi('test.optionsbar-rewrite'), true);
  assert.equal(uiLayoutFor('bim').optionsBar?.id, 'bim.optionsbar');
  resetDomainUi();
});

test('a plugin patch may contribute only the optionsBar slot', () => {
  resetDomainUi();
  registerDomainUi('bim', { optionsBar: BIM_OPTIONS_BAR });
  registerPluginUi({
    id: 'test.optionsbar-only',
    domain: 'bim',
    optionsBar: { id: 'plugin.bar', kind: 'bimContext', ariaLabelKey: 'bim.optionsbar.label' },
  });
  assert.equal(uiLayoutFor('bim').optionsBar?.id, 'plugin.bar');
  assert.equal(unregisterPluginUi('test.optionsbar-only'), true);
  resetDomainUi();
});

test('the registry refuses a malformed optionsBar spec', () => {
  resetDomainUi();
  const bad = [
    { id: '', kind: 'bimContext', ariaLabelKey: 'bim.optionsbar.label' },
    { id: 'x', kind: 'bimContext', ariaLabelKey: '' },
    { id: 'x', kind: 'unknownBody', ariaLabelKey: 'bim.optionsbar.label' },
    { id: 'x', kind: 'bimContext' },
  ];
  for (const optionsBar of bad) {
    assert.throws(() => registerDomainUi('bim', { optionsBar }), /bim\.optionsBar/);
  }
  assert.throws(() => registerPluginUi({
    id: 'test.bad-optionsbar',
    domain: 'bim',
    optionsBar: { id: 'x', kind: 'nope', ariaLabelKey: 'bim.optionsbar.label' },
  }), /patch test\.bad-optionsbar\.optionsBar/);
  resetDomainUi();
});

test('the options bar renders after the ribbon and the bottom mount sits above the status bar', async () => {
  const chrome = await readModule('domains/chrome.tsx');
  assert.ok(chrome.includes('export function DomainOptionsBar'));
  assert.ok(chrome.includes("import { BimOptionsBar } from './bim/BimOptionsBar.tsx';"));
  assert.ok(chrome.includes('const optionsBar = layout.optionsBar ? <DomainOptionsBar mount="belowRibbon" /> : null;'));
  assert.ok(chrome.includes('if (!menu) return optionsBar ? <>{band}{optionsBar}</> : band;'));
  assert.ok(chrome.includes('return <>{menu}{band}{optionsBar}</>;'));
  assert.ok(chrome.includes('if (shell.viewerMode || shell.mobile || spec === undefined) return null;'));
  assert.ok(chrome.includes("if (spec.kind !== 'bimContext') return null;"));
  assert.ok(chrome.includes('useRenderedDomain(shell.status)'), 'the bar follows the rendered domain');

  const shell = await readModule('shell/ShellChrome.tsx');
  assert.ok(shell.includes("import { DomainCommandLine, DomainMobileCommandSurface, DomainOptionsBar, DomainRibbon } from '../domains/chrome.tsx';"));
  assert.ok(shell.includes('{mobile || cleanScreen || !chromeVisibility.ribbon ? null : <DomainOptionsBar mount="bottom" />}'));
  const workspace = shell.indexOf('<Workspace />');
  const bottomBar = shell.indexOf('<DomainOptionsBar mount="bottom" />');
  const statusBar = shell.indexOf('<StatusBarRegion />');
  assert.ok(workspace > 0 && bottomBar > workspace && bottomBar < statusBar, 'bottom mount sits between the drawing area and the status bar');
  assert.ok(shell.includes('{mobile ? null : <StatusBarRegion />}'), 'the status bar keeps its layout-only gate');
});

test('the strip paints only real content, reuses the shared ContextMenu and carries no product name', async () => {
  const source = await readModule('domains/bim/BimOptionsBar.tsx');
  assert.ok(source.includes('role="region"'));
  assert.ok(source.includes('aria-label={t(spec.ariaLabelKey)}'));
  assert.ok(source.includes('onContextMenu={event => {'));
  assert.ok(source.includes('event.preventDefault();'));
  assert.ok(source.includes('setMenu({ x: event.clientX, y: event.clientY });'));
  assert.ok(source.includes('<ContextMenu'));
  assert.ok(source.includes('menu={optionsBarContextMenu(placement)}'));
  assert.ok(source.includes('onDismiss={() => setMenu(null)}'));
  assert.ok(source.includes('setMenu(null);'));
  assert.ok(source.includes('if (item.id === OPTIONS_BAR_PIN_MENU_ID) {'));
  assert.ok(source.includes('setOptionsBarPlacement(nextOptionsBarPlacement(placement));'));
  assert.ok(source.includes('shell.runAction(SHELL_ACTIONS.properties)'));
  assert.ok(source.includes("shell.runCommand('CANCEL')"));
  assert.ok(source.includes('disabled={!cancelEnabled}'));
  assert.ok(source.includes("if (spec.kind !== 'bimContext') return null;"));
  assert.ok(source.includes('if (placement !== mount) return null;'));
  assert.equal(/Revit/i.test(source), false, 'no reference product name in the component');
  assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hardcoded CJK copy in the component');
  assert.equal(
    (source.match(/<button/g) ?? []).length,
    2,
    'the strip\'s own literal buttons are the real Properties and Cancel actions; parameter controls come from the shared ParameterControls',
  );
  // Empty content still paints the row (fixed height) and no fabricated option rows.
  assert.ok(source.includes('<span className="bim-optionsbar__spacer" />'));
});

test('the strip renders real active-tool parameters through the shared projection and shell channel', async () => {
  const source = await readModule('domains/bim/BimOptionsBar.tsx');
  // Reuses the existing projection + controls: no second parameter state machine.
  assert.ok(source.includes("import { toolParameterViews } from '../../tools/tool-parameters.ts';"));
  assert.ok(source.includes("import type { ToolParameterPending, ToolParameterView } from '../../tools/tool-parameters.ts';"));
  assert.ok(source.includes("from '../../components/ParameterControls.tsx';"));
  for (const control of ['ParameterStepper', 'ParameterChoices', 'ParameterGridChoices', 'ParameterSwatch', 'ParameterFlag']) {
    assert.ok(source.includes(control), `${control} must be the shared control`);
  }
  assert.match(
    source,
    /toolParameterViews\(\s*shell\.status,\s*shell\.canCommand,\s*shell\.toolParameterPending as ToolParameterPending \| null,\s*\)/,
    'views come from the host status through the shared projection',
  );
  assert.ok(source.includes('shell.stepToolParameter'), 'numeric steps use the real shell channel');
  assert.ok(source.includes('shell.toggleToolParameter'), 'flag toggles use the real shell channel');
  assert.ok(source.includes("if (view.kind === 'flag')"));
  assert.ok(source.includes("if (view.choiceLayout === 'grid')"));
  assert.ok(source.includes('if (view.choices)'));
  assert.ok(source.includes('if (view.swatch)'));
  assert.ok(source.includes("aria-label={t('tool.options.title')}"));
  // Only real projected parameters render: no params => no parameter controls.
  assert.ok(source.includes('params.length > 0 ?'));
  // Order: context title/tool name, then the real parameters, then Properties/Cancel.
  const title = source.indexOf('bim-optionsbar__title');
  const tool = source.indexOf('bim-optionsbar__tool');
  const params = source.indexOf('bim-optionsbar__params');
  const properties = source.indexOf('shell.runAction(SHELL_ACTIONS.properties)');
  const cancel = source.indexOf("shell.runCommand('CANCEL')");
  assert.ok(
    title > 0 && tool > title && params > tool && properties > params && cancel > properties,
    'parameter controls sit after the context title/tool name and before Properties/Cancel',
  );
  // The real projection is empty when the host projects no parameter.
  const admitted = () => true;
  assert.deepEqual(toolParameterViews({ tool: { key: 'draw.line', params: {} } }, admitted, null), []);
  assert.deepEqual(toolParameterViews({ tool: { key: 'draw.line' } }, admitted, null), []);
  assert.deepEqual(toolParameterViews({ tool: { key: 'draw.select', params: { anything: 1 } } }, admitted, null), []);
  const line = toolParameterViews(
    { tool: { key: 'draw.line', params: { lineLength: 12, lineAngle: 30 } } },
    admitted,
    null,
  );
  assert.deepEqual(line.map(view => view.key), ['lineLength', 'lineAngle']);
});

test('Cancel stays gated and the parameter area scrolls inside the fixed single line', async () => {
  const source = await readModule('domains/bim/BimOptionsBar.tsx');
  assert.ok(source.includes('const cancelEnabled = content.cancel && shell.canCommand(\'CANCEL\');'));
  assert.ok(source.includes('disabled={!cancelEnabled}'));
  assert.ok(source.includes('onWheel={scrollParams}'));
  const css = await readModule('domains/bim/options-bar.css');
  assert.ok(css.includes('.bim-optionsbar__params {'));
  assert.ok(css.includes('flex: 1 1 0;'));
  assert.ok(css.includes('overflow-x: auto;'));
  assert.ok(css.includes('overflow-y: hidden;'));
  assert.ok(css.includes('scrollbar-width: none;'));
  assert.ok(css.includes('.bim-optionsbar__params::-webkit-scrollbar'));
  assert.ok(css.includes('.bim-optionsbar__params > * {'));
  assert.equal(/Revit/i.test(css), false, 'the stylesheet carries no reference product name');
});

test('the shared ContextMenu provides the checkbox semantics and Escape/outside dismissal', async () => {
  const menu = await readModule('components/ContextMenu.tsx');
  assert.ok(menu.includes("role={item.checked === undefined ? 'menuitem' : 'menuitemcheckbox'}"));
  assert.ok(menu.includes('aria-checked={item.checked === undefined ? undefined : item.checked}'));
  assert.ok(menu.includes("if (key === 'Escape' || key === 'Tab') {"));
  assert.ok(menu.includes('const onPointerDown = (event: PointerEvent) => { if (!contains(event.target)) dismiss(); };'));
});

test('the BIM registration module contributes the optionsBar slot', async () => {
  const register = await readModule('domains/bim/register.ts');
  assert.ok(register.includes("import { BIM_OPTIONS_BAR } from './options-bar-model.ts';"));
  assert.ok(register.includes('  optionsBar: BIM_OPTIONS_BAR,'));
});

test('the slot contract and the slot document list optionsBar', async () => {
  const slots = await readModule('domains/ui/slots.ts');
  assert.ok(slots.includes("'optionsBar'"));
  assert.ok(slots.includes('readonly optionsBar?: OptionsBarSpec;'));
  assert.ok(slots.includes("export type OptionsBarKind = 'bimContext';"));
  const doc = await readFile(new URL('../../../docs/domain-ui-slots.md', import.meta.url), 'utf8');
  assert.ok(doc.includes('| `optionsBar` |'));
  assert.ok(doc.includes('固定在底部'));
  assert.ok(doc.includes('optionsBar: BIM_OPTIONS_BAR,'));
});

test('the strip stylesheet carries both dock placements and the fixed compact height', async () => {
  const css = await readModule('domains/bim/options-bar.css');
  assert.ok(css.includes('--bim-optionsbar-h: 26px;'));
  assert.ok(css.includes('height: var(--bim-optionsbar-h, 26px);'));
  assert.ok(css.includes('.bim-optionsbar--bottom'));
  assert.ok(css.includes('border-top: 1px solid var(--bim-edge, var(--line));'));
  assert.ok(css.includes('border-bottom: 1px solid var(--bim-edge, var(--line));'));
  assert.equal(/Revit/i.test(css), false, 'the stylesheet carries no reference product name');
  const component = await readModule('domains/bim/BimOptionsBar.tsx');
  assert.ok(component.includes("import './options-bar.css';"));
});

test('the new i18n keys are pair-complete in the merged catalogs with matching placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const placeholders = value => [...value.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(match => match[1]).sort();
  const keys = [
    'bim.optionsbar.label',
    'bim.optionsbar.modify',
    'bim.optionsbar.multiple',
    'bim.optionsbar.pin_bottom',
    BIM_OPTIONS_BAR.ariaLabelKey,
    OPTIONS_BAR_PIN_KEY,
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} empty`);
    assert.doesNotMatch(`${zh[key]} ${en[key]}`, /AutoCAD|2024|SolidWorks|SketchUp|Revit/i, `${key} names a reference product`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders differ`);
  }
  assert.equal(zh['bim.optionsbar.modify'], '修改');
  assert.equal(zh['bim.optionsbar.pin_bottom'], '固定在底部');

  // The existing catalog keys this feature reuses must stay present in both catalogs.
  const catalogZh = await readCatalog('zh-CN');
  const catalogEn = await readCatalog('en');
  for (const key of ['properties.panel', 'tool.cancel', 'quick_properties.type.line', 'tool.options.title']) {
    assert.ok(catalogZh[key], `zh-CN missing reused key ${key}`);
    assert.ok(catalogEn[key], `en missing reused key ${key}`);
  }
});
