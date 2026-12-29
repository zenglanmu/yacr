// Selection context toolbar: the compact action row beside the mechanical
// selection breadcrumbs. The pure row data and the admission helper are
// imported and executed; the component, its breadcrumb mount point and the
// shared stylesheet are read as text, like the breadcrumb contract test.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  SELECTION_CONTEXT_TOOLBAR_ENTRIES,
  selectionContextToolbarEnabled,
} from '../src/domains/mechanical/selection-context-toolbar.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { BREADCRUMBS, DOC_WITHOUT_SELECTION, DOC_WITH_ONE_SELECTED, MODEL, NO_DOCUMENT, STYLES, TOOLBAR, en, physicalLines, scopedRules, tEn, tZh, zh } from "./seven-rows.ts";

test('the toolbar adds no command, IPC, storage or execution state', async () => {
  for (const name of [MODEL, TOOLBAR]) {
    const raw = await readModule(name);
    const source = raw.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');
    for (const banned of [
      '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest', 'invoke(',
    ]) {
      assert.equal(source.includes(banned), false, `${name} must not add ${banned}`);
    }
    assert.doesNotMatch(source, /'cad_[a-z_]+'/);
  }
  const model = await readModule(MODEL);
  assert.deepEqual(
    [...model.matchAll(/command:\s*'([^']+)'/g)].map(match => match[1]).sort(),
    ['ERASE', 'HIDEOBJECTS', 'ISOLATEOBJECTS', 'MATERIALS', 'UNISOLATEOBJECTS', 'ZOOM OBJECT'],
    'the model names only the six existing commands',
  );
  assert.ok(model.includes("command: 'ERASE'"), 'delete names the existing ERASE command');
  assert.ok(model.includes("command: 'ISOLATEOBJECTS'"), 'isolate names the existing command');
  assert.ok(model.includes("command: 'UNISOLATEOBJECTS'"), 'unisolate names the existing command');
  assert.ok(model.includes('action: SHELL_ACTIONS.properties'));
  assert.ok(!model.includes("action: 'properties'"), 'the action comes from the shared table');
  assert.ok(!model.includes('quick_configuration'), 'the seven-row model keeps no quick configuration row');
  // Pure data/helper: no React, DOM or global access.
  const cleanModel = model.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');
  assert.doesNotMatch(cleanModel, /\b(window|document|localStorage|sessionStorage|indexedDB)\b/);
  assert.doesNotMatch(cleanModel, /\b(React|useState|useEffect)\b/);
  assert.doesNotMatch(cleanModel, /\b(setSelection|clearSelection|removeEntity|setDeleted)\b/);
});

test('the stylesheet scopes the toolbar, keeps it compact and passes presses through', async () => {
  const css = await readModule(STYLES);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const rules = scopedRules(css);
  assert.ok(rules.length >= 14);
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
      assert.ok(part.includes('.sw-breadcrumbs'), `not a breadcrumb selector: ${part.trim()}`);
    }
  }
  const toolbar = rules.find(
    rule => rule.selector === ':root[data-domain="mechanical"] .sw-breadcrumbs__toolbar',
  );
  assert.ok(toolbar, 'the toolbar container rule exists');
  assert.match(toolbar.body, /display:\s*inline-flex/);
  assert.match(toolbar.body, /flex:\s*none/);
  assert.match(toolbar.body, /pointer-events:\s*none/);
  assert.match(toolbar.body, /gap:\s*1px/);
  const tool = rules.find(
    rule => rule.selector === ':root[data-domain="mechanical"] .sw-breadcrumbs__tool',
  );
  assert.ok(tool, 'the toolbar button rule exists');
  const width = Number(/width:\s*(\d+)px/.exec(tool.body)?.[1]);
  const height = Number(/height:\s*(\d+)px/.exec(tool.body)?.[1]);
  assert.ok(width >= 24 && width <= 28, `button width ${width}px stays compact`);
  assert.ok(height >= 24 && height <= 28, `button height ${height}px stays compact`);
  assert.match(tool.body, /pointer-events:\s*auto/);
  assert.ok(tool.body.includes('pointer-events: auto;'), 'only the buttons take input');
  assert.ok(clean.includes('.sw-breadcrumbs__tool:hover:not(:disabled)'));
  assert.ok(clean.includes('.sw-breadcrumbs__tool:focus-visible'));
  assert.ok(clean.includes('.sw-breadcrumbs__tool:disabled'));
  assert.ok(clean.includes('[data-layout="mobile"]'));
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(clean, /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|addEventListener|onclick)\b/);
});

test('the aria label is bilingual and the delete row reuses the existing ERASE key', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const key = 'mechanical.selection_toolbar.label';
  assert.equal(typeof zh[key], 'string');
  assert.equal(typeof en[key], 'string');
  assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0);
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(name => name.startsWith('mechanical.selection_toolbar.')).sort(),
      [key],
      'the toolbar adds only its own aria label key',
    );
  }
  for (const entry of SELECTION_CONTEXT_TOOLBAR_ENTRIES) {
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[entry.labelKey], 'string', `${entry.id} label key exists`);
      assert.ok(catalog[entry.labelKey].trim().length > 0);
    }
  }
  // This round introduces no key: delete reuses the established ERASE label.
  const erase = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.delete',
  );
  assert.ok(erase, 'the delete row exists');
  assert.equal(erase.labelKey, 'draw.kind.erase');
  for (const catalog of [zh, en]) {
    assert.equal(typeof catalog['draw.kind.erase'], 'string');
    assert.ok(catalog['draw.kind.erase'].trim().length > 0);
  }
  // The isolation rows reuse the established `draw.kind.*` labels; no new
  // selection-toolbar string was introduced.
  const isolate = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.isolate',
  );
  assert.ok(isolate, 'the isolate row exists');
  assert.equal(isolate.labelKey, 'draw.kind.isolateobjects');
  const unisolate = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.unisolate',
  );
  assert.ok(unisolate, 'the unisolate row exists');
  assert.equal(unisolate.labelKey, 'draw.kind.unisolateobjects');
  for (const catalog of [zh, en]) {
    for (const key of ['draw.kind.isolateobjects', 'draw.kind.unisolateobjects']) {
      assert.equal(typeof catalog[key], 'string', `missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${key} is not empty`);
    }
  }
  // The breadcrumb key family is unchanged.
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(name => name.startsWith('mechanical.breadcrumbs.')).sort(),
      ['mechanical.breadcrumbs.label'],
    );
  }
});

test('the new files stay within the code-file size gate', async () => {
  for (const name of [
    MODEL,
    TOOLBAR,
    BREADCRUMBS,
    STYLES,
    'domains/mechanical/SelectionQuickConfigurations.tsx',
    'domains/mechanical/selection-quick-configurations.ts',
    'domains/mechanical/mechanical-selection-quick-configurations.css',
    'domains/mechanical/SelectionQuickMates.tsx',
    'domains/mechanical/selection-quick-mates.ts',
    'domains/mechanical/mechanical-selection-quick-mates.css',
  ]) {
    const source = await readModule(name);
    assert.ok(physicalLines(source) <= 1000, `${name} exceeds 1000 lines`);
  }
});
