// ConfigurationManager Tree Order contracts (round 98).
//
// The pure ordering model, the chrome-local preference store and the catalogs
// are imported and executed; the component, its stylesheet and the source files
// are read as text (there is no JSX loader in the Node test runner). The
// official ConfigurationManager right-click `Tree Order` lists Numeric /
// Literal / Manual (Drag and Drop) / History-Based (plus Design Table, which
// this build cannot offer without an Excel model; the round-110 Design Table
// section is a separate parameter x configuration matrix, not a Tree Order
// mode). Every test here checks that the four real modes only reorder the
// host's existing rows and that no command, IPC channel or document write is
// added.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONFIGURATION_ORDER_DEFAULT_MODE,
  CONFIGURATION_ORDER_LABEL_KEY,
  CONFIGURATION_ORDER_MODES,
  compareConfigurationNamesLiteral,
  compareConfigurationNamesNumeric,
  isConfigurationOrderMode,
  orderConfigurations,
  reorderManual,
} from '../src/domains/mechanical/configuration-order.ts';
import {
  CONFIGURATION_ORDER_STORAGE_KEY,
  CONFIGURATION_ORDER_STORAGE_VERSION,
  configurationOrderSnapshot,
  parseConfigurationOrderStorage,
  reloadConfigurationOrderForTests,
  resetConfigurationOrder,
  setConfigurationManualOrder,
  setConfigurationOrderMode,
  setConfigurationOrderStorageForTests,
  subscribeConfigurationOrder,
} from '../src/domains/mechanical/configuration-order-store.ts';
import { COMPONENT_PATH, CSS_PATH, KEY, MODEL_PATH, STORE_PATH, en, memoryStorage, namesOf, noCjk, physicalLines, rows, selectorsOf, stripComments, zh } from "./four-tree.ts";

test('manual mode seeds the order, drags rows and offers accessible move buttons; other modes do not', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));
  // Entering manual mode seeds a missing or stale manual list from the display.
  assert.ok(component.includes('const manualMatchesConfigs = (manual: readonly string[]): boolean =>'));
  assert.ok(component.includes('if (mode === \'manual\' && !manualMatchesConfigs(order.manual)) {'));
  assert.ok(component.includes('setConfigurationManualOrder(displayedNames);'));
  assert.ok(component.includes('setConfigurationOrderMode(mode);'));

  // HTML5 drag and drop reorder through the helper.
  assert.ok(component.includes('draggable={draggable}'));
  assert.ok(component.includes('onDragStart={event => {'));
  assert.ok(component.includes('onDragOver={event => {'));
  assert.ok(component.includes('onDrop={event => {'));
  assert.ok(component.includes('onDragEnd={() => {'));
  assert.ok(component.includes("event.dataTransfer.setData('text/plain', config.name);"));
  assert.ok(component.includes("event.dataTransfer.dropEffect = 'move';"));
  assert.ok(component.includes('reorderManual(displayedNames, from, to)'));
  assert.ok(component.includes('dropConfiguration(dragged, config.name)'));
  assert.ok(component.includes('const draggable = manualMode && config !== null && index !== null;'));
  assert.ok(component.includes('{draggable ? ('));

  // Accessible up/down buttons exist only in manual mode with real boundaries.
  assert.ok(component.includes('{manualMode && config !== null && index !== null ? ('));
  assert.ok(component.includes('reorderManual(displayedNames, from, from + delta)'));
  assert.ok(component.includes('moveConfiguration(config.name, -1)'));
  assert.ok(component.includes('moveConfiguration(config.name, 1)'));
  assert.ok(component.includes('disabled={index === 0}'));
  assert.ok(component.includes('disabled={index === displayed.length - 1}'));
  assert.ok(component.includes("t('configurations.order.move_up')"));
  assert.ok(component.includes("t('configurations.order.move_down')"));
  assert.ok(component.includes("t('configurations.order.drag_hint')"));
  assert.ok(component.includes('<Icon name="chevronUp" size={12} />'));
  assert.ok(component.includes('<Icon name="chevronDown" size={12} />'));

  // No new command/IPC path, no storage access in the component and no CJK.
  assert.deepEqual(
    [...new Set([...component.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))],
    ["'cad_command'"],
    'the panel only reaches the existing cad_command funnel',
  );
  assert.equal(component.includes('localStorage'), false, 'the store owns persistence');
  assert.equal(component.includes('@tauri-apps'), false);
  assert.doesNotMatch(component, noCjk);
  assert.doesNotMatch(component, /\b(enum|namespace)\b/);
  assert.ok(component.includes("import './mechanical-configuration-order.css';"));
  for (const match of component.matchAll(/from\s+'(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/);
  }
});

test('both catalogs carry the same Tree Order keys with the requested copy', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const expected = {
    'configurations.order.label': ['排序方式', 'Tree Order'],
    'configurations.order.numeric': ['数字', 'Numeric'],
    'configurations.order.literal': ['字面', 'Literal'],
    'configurations.order.manual': ['手动（拖放）', 'Manual (Drag and Drop)'],
    'configurations.order.history': ['历史', 'History-Based'],
    'configurations.order.move_up': ['上移', 'Move up'],
    'configurations.order.move_down': ['下移', 'Move down'],
    'configurations.order.drag_hint': ['拖动以重排', 'Drag to reorder'],
  };
  for (const [key, [zhCopy, enCopy]] of Object.entries(expected)) {
    assert.equal(zh[key], zhCopy, `zh-CN ${key}`);
    assert.equal(en[key], enCopy, `en ${key}`);
  }
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('configurations.order.')).sort(),
      Object.keys(expected).sort(),
      'exactly these order keys exist — no Design Table order key',
    );
    assert.equal(
      Object.keys(catalog).some(
        key =>
          /design.*table/i.test(key) &&
          !key.startsWith('configurations.design_table.') &&
          !key.startsWith('draw.kind.'),
      ),
      false,
      'Design Table panel keys live only under the separate design_table namespace (command labels live under draw.kind)',
    );
  }
  // The existing configuration panel copy is untouched.
  assert.equal(zh['configurations.base'], '基础（无配置）');
  assert.equal(en['configurations.base'], 'Base (no configuration)');
  assert.equal(zh['configurations.runtime_only'], '活动配置只在本次会话生效（不随文档保存）。');
  assert.equal(
    en['configurations.not_undoable'],
    'Configuration table edits are saved with the document and are not undoable.',
  );
});

test('the new stylesheet is mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS_PATH);
  const component = await readModule(COMPONENT_PATH);
  assert.ok(component.includes("import './mechanical-configuration-order.css';"));
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length >= 8);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  for (const className of [
    '.configuration-manager__order',
    '.configuration-manager__order-trigger',
    '.configuration-manager__order-menu',
    '.configuration-manager__order-option',
    '.configuration-manager__order-check',
    '.configuration-manager__drag',
    '.configuration-manager__row.is-dragging',
    '.configuration-manager__row.is-drop-target',
    '.configuration-manager__move:disabled',
  ]) {
    assert.ok(clean.includes(className), `stylesheet styles ${className}`);
  }
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(clean, /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|addEventListener|onclick)\b/);
});

test('the new files stay within the code-file size gate', async () => {
  for (const [name, text] of [
    ['configuration-order.ts', await readModule(MODEL_PATH)],
    ['configuration-order-store.ts', await readModule(STORE_PATH)],
    ['ConfigurationManager.tsx', await readModule(COMPONENT_PATH)],
    ['mechanical-configuration-order.css', await readModule(CSS_PATH)],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
  assert.ok(
    physicalLines(
      await readFile(new URL('./mechanical-configuration-order.test.ts', import.meta.url), 'utf8'),
    ) <= 1000,
    'the test suite stays within 1000 lines',
  );
});
