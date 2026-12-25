// The mechanical DisplayManager contracts (round 24, extended in round 42): one
// left-strip manager with Appearances, Scenes, Shadows and Fog pages that reuse
// the shipped MaterialsBody, ScenesBody and DisplayBody. These tests import the
// pure tab model and read the shipped source and catalogs; they do not render
// React or touch a host.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_MANAGER_TABS } from '../src/domains/mechanical/manager-tabs.ts';
import {
  DISPLAY_MANAGER_DEFAULT_TAB,
  DISPLAY_MANAGER_TABS,
  nextDisplayManagerTab,
} from '../src/domains/mechanical/display-manager.ts';
import {
  displayManagerTabSnapshot,
  resetDisplayManagerTab,
  setDisplayManagerTab,
  subscribeDisplayManagerTab,
} from '../src/domains/mechanical/display-manager-store.ts';
import { MECHANICAL_TASKPANE_ENTRIES } from '../src/domains/mechanical/taskpane.ts';
import {
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
} from '../src/domains/ui/registry.ts';
import {
  commandAllowedInDomain,
  commandOwnerDomains,
} from '../src/commands/command-domains.ts';

const COMPONENT = 'domains/mechanical/MechanicalDisplayManager.tsx';
const MODEL = 'domains/mechanical/display-manager.ts';
const STORE = 'domains/mechanical/display-manager-store.ts';
const CSS = 'domains/mechanical/mechanical-display.css';
const TRAY = 'domains/mechanical/tray.ts';
const SLOTS = 'domains/ui/slots.ts';
const TRAY_BODY = 'domains/ui/tray-body.tsx';
const DOMAIN_TRAY = 'domains/ui/DomainTray.tsx';
const TASKPANE = 'domains/mechanical/taskpane.ts';
const TASKPANE_VIEW = 'domains/mechanical/MechanicalTaskPane.tsx';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function withoutComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

test('the DisplayManager registers one left-strip manager with four ordered pages', () => {
  assert.equal(DISPLAY_MANAGER_DEFAULT_TAB, 'appearance');
  assert.deepEqual(
    DISPLAY_MANAGER_TABS.map(tab => [tab.id, tab.labelKey]),
    [
      ['appearance', 'mechanical.manager.appearance'],
      ['scenes', 'concept.panel.scenes'],
      ['shadows', 'concept.panel.shadows'],
      ['fog', 'concept.panel.fog'],
    ],
    'the pages reuse the existing appearance, scenes, shadows and fog labels',
  );
});

test('the tab strip keyboard model wraps and ignores unrelated keys', () => {
  assert.equal(nextDisplayManagerTab('appearance', 'ArrowRight'), 'scenes');
  assert.equal(nextDisplayManagerTab('scenes', 'ArrowRight'), 'shadows');
  assert.equal(nextDisplayManagerTab('shadows', 'ArrowRight'), 'fog');
  assert.equal(nextDisplayManagerTab('fog', 'ArrowRight'), 'appearance');
  assert.equal(nextDisplayManagerTab('appearance', 'ArrowLeft'), 'fog');
  assert.equal(nextDisplayManagerTab('fog', 'ArrowLeft'), 'shadows');
  assert.equal(nextDisplayManagerTab('shadows', 'ArrowLeft'), 'scenes');
  assert.equal(nextDisplayManagerTab('scenes', 'ArrowLeft'), 'appearance');
  assert.equal(nextDisplayManagerTab('fog', 'Home'), 'appearance');
  assert.equal(nextDisplayManagerTab('appearance', 'End'), 'fog');
  for (const key of ['Enter', ' ', 'Tab', 'a', 'Escape']) {
    assert.equal(nextDisplayManagerTab('appearance', key), null, `${key} leaves the selection alone`);
  }
});

test('the page selection is a session store that defaults to Appearances and survives remounts', () => {
  resetDisplayManagerTab();
  const initial = displayManagerTabSnapshot();
  assert.deepEqual(initial, { tab: 'appearance' });
  assert.equal(initial.tab, DISPLAY_MANAGER_DEFAULT_TAB);
  assert.equal(Object.isFrozen(initial), true);

  let calls = 0;
  const unsubscribe = subscribeDisplayManagerTab(() => { calls += 1; });
  setDisplayManagerTab('scenes');
  assert.equal(calls, 1, 'a real page change notifies once');
  const scenes = displayManagerTabSnapshot();
  assert.equal(scenes.tab, 'scenes');
  assert.notEqual(scenes, initial, 'a fresh snapshot is published');
  assert.equal(initial.tab, 'appearance', 'the previous snapshot is not mutated');
  assert.equal(Object.isFrozen(scenes), true);

  setDisplayManagerTab('scenes');
  assert.equal(calls, 1, 'selecting the same page does not notify');

  setDisplayManagerTab('shadows');
  assert.equal(calls, 2);
  assert.equal(displayManagerTabSnapshot().tab, 'shadows');
  setDisplayManagerTab('fog');
  assert.equal(calls, 3);
  assert.equal(displayManagerTabSnapshot().tab, 'fog');
  setDisplayManagerTab('shadows');
  assert.equal(calls, 4);

  // A remounted DisplayManager reads the same store instead of reseeding local
  // state, so the page chosen before unmounting is still selected.
  assert.equal(displayManagerTabSnapshot().tab, 'shadows');

  setDisplayManagerTab('appearance');
  assert.equal(calls, 5);
  setDisplayManagerTab('not-a-page');
  assert.equal(displayManagerTabSnapshot().tab, 'appearance', 'unknown page ids are ignored');
  assert.equal(calls, 5);

  unsubscribe();
  setDisplayManagerTab('scenes');
  assert.equal(calls, 5, 'unsubscribe stops notifications');

  resetDisplayManagerTab();
  assert.equal(displayManagerTabSnapshot().tab, 'appearance');
  resetDisplayManagerTab();
  assert.equal(calls, 5, 'reset on the default is a no-op');
});

test('the store carries no storage, DOM, IPC, command or React dependency', async () => {
  const store = withoutComments(await readModule(STORE));
  for (const banned of [
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    "'cad_command'",
    '"cad_command"',
    "from 'react'",
    'document.',
    'window.',
  ]) {
    assert.equal(store.includes(banned), false, `the store must not add ${banned}`);
  }
  assert.doesNotMatch(store, /[\u4e00-\u9fff]/, 'the store carries no hard-coded Chinese copy');
});

test('the mechanical tray replaces the raw appearance panel with the DisplayManager', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'mechanical.display');
  assert.ok(panel, 'mechanical.display is in the mechanical tray');
  assert.equal(panel.titleKey, 'mechanical.manager.display');
  assert.equal(panel.kind, 'mechanicalDisplay');
  assert.equal(
    MECHANICAL_TRAY.some(entry => entry.id === 'mechanical.appearance'),
    false,
    'the old appearance manager id is gone',
  );
  assert.equal(
    MECHANICAL_TRAY.some(entry => entry.kind === 'materials'),
    false,
    'the raw materials panel is no longer a standalone mechanical tray entry',
  );
  const ids = MECHANICAL_TRAY.map(entry => entry.id);
  assert.equal(ids[ids.indexOf('mechanical.display') + 1], 'mechanical.instructor',
    'the DisplayManager keeps the appearance slot before Instructor');
});

test('the manager strip, slot union and tray dispatcher route mechanicalDisplay', async () => {
  const [tray, slots, body, domainTray] = await Promise.all([
    readModule(TRAY),
    readModule(SLOTS),
    readModule(TRAY_BODY),
    readModule(DOMAIN_TRAY),
  ]);

  assert.match(tray, /\{ id: 'mechanical\.display', titleKey: 'mechanical\.manager\.display', kind: 'mechanicalDisplay' \}/);
  assert.match(slots, /\| 'mechanicalDisplay'/);
  assert.match(body, /import \{ MechanicalDisplayManager \} from '\.\.\/mechanical\/MechanicalDisplayManager\.tsx';/);
  assert.match(body, /case 'mechanicalDisplay': return <MechanicalDisplayManager \/>;/);
  const displayTab = MECHANICAL_MANAGER_TABS.find(tab => tab.id === 'mechanical.display');
  assert.ok(displayTab, 'the DisplayManager is one of the real primary manager tabs');
  assert.equal(displayTab.labelKey, 'mechanical.manager.display');
  assert.equal(displayTab.icon, 'palette');
  assert.match(
    domainTray,
    /visibleManagerTabs\(hiddenManagerTabs\)/,
    'the strip renders the primary managers from the shared tab data',
  );
  assert.doesNotMatch(domainTray, /id: 'mechanical\.appearance'/, 'the old manager tab id is gone');
  assert.equal(
    MECHANICAL_MANAGER_TABS.some(tab => tab.id === 'mechanical.appearance'),
    false,
    'the old appearance manager id is gone from the tab data too',
  );
  assert.match(domainTray, /const activeId = managerEntries\.some\(entry => entry\.id === manager\) \? manager : primaryManagers\[0\]\?\.id;/);
});

test('the UI registry accepts the mechanicalDisplay tray kind and still rejects unknown kinds', () => {
  resetDomainUi();
  try {
    registerDomainUi('mechanical', { tray: MECHANICAL_TRAY });
    const panel = uiLayoutFor('mechanical').tray?.find(entry => entry.id === 'mechanical.display');
    assert.ok(panel, 'the registered mechanical tray keeps the DisplayManager');
    assert.equal(panel.kind, 'mechanicalDisplay');
    assert.throws(
      () => registerPluginUi({
        id: 'test.unknown-display-kind',
        domain: 'mechanical',
        tray: [{ id: 'test.bad', titleKey: 'mechanical.manager.display', kind: 'not-a-kind' }],
      }),
      /domain\.ui: patch test\.unknown-display-kind/,
      'the allowlist stays strict for unknown kinds',
    );
  } finally {
    resetDomainUi();
  }
});

test('the DisplayManager reads the session store and reuses every shipped body', async () => {
  const component = await readModule(COMPONENT);

  assert.match(component, /import \{ MaterialsBody \} from '\.\.\/concept\/MaterialsPanel\.tsx';/);
  assert.match(component, /import \{ ScenesBody \} from '\.\.\/concept\/ConceptScenesPanel\.tsx';/);
  assert.match(component, /import \{ DisplayBody \} from '\.\.\/ui\/tray-display-bodies\.tsx';/);
  assert.match(
    component,
    /import\s+(?:[A-Za-z_$][\w$]*\s*,\s*)?\{[^}]*\buseSyncExternalStore\b[^}]*\}\s*from 'react';/,
  );
  assert.match(component, /import\s*\{[^}]*\bdisplayManagerTabSnapshot\b[^}]*\}\s*from '\.\/display-manager-store\.ts';/);
  assert.match(component, /import\s*\{[^}]*\bsetDisplayManagerTab\b[^}]*\}\s*from '\.\/display-manager-store\.ts';/);
  assert.match(component, /import\s*\{[^}]*\bsubscribeDisplayManagerTab\b[^}]*\}\s*from '\.\/display-manager-store\.ts';/);
  assert.match(component, /useSyncExternalStore\(\s*subscribeDisplayManagerTab,/);
  assert.match(component, /displayManagerTabSnapshot\(\)\.tab/);
  assert.match(component, /setDisplayManagerTab\(next\)/);
  assert.match(component, /onClick=\{\(\) => setDisplayManagerTab\(entry\.id\)\}/);
  assert.equal(component.includes('useState'), false, 'the DisplayManager has no local tab state to reset on remount');
  assert.match(component, /role="tablist"/);
  assert.match(component, /role="tab"/);
  assert.match(component, /role="tabpanel"/);
  assert.match(component, /aria-selected=\{tab === entry\.id\}/);
  assert.match(component, /aria-controls=\{`sw-display-manager-panel-\$\{entry\.id\}`\}/);
  assert.match(component, /aria-labelledby=\{`sw-display-manager-tab-\$\{tab\}`\}/);
  assert.match(component, /tabIndex=\{tab === entry\.id \? 0 : -1\}/);
  assert.match(component, /tab === 'appearance' \? \(/);
  assert.match(component, /tab === 'scenes' \? \(/);
  assert.match(component, /<MaterialsBody \/>/);
  assert.match(component, /<ScenesBody \/>/);
  assert.match(component, /<DisplayBody part="shadows" \/>/);
  assert.match(component, /<DisplayBody part="fog" \/>/);
  assert.match(
    component,
    /<div className="concept-tray--default sw-display-manager__display">\s*<div className="concept-tray__body">\s*\{tab === 'shadows' \? <DisplayBody part="shadows" \/> : <DisplayBody part="fog" \/>\}\s*<\/div>\s*<\/div>/,
    'Shadows/Fog keep the concept tray style ancestors without changing global CSS',
  );
  assert.equal(
    component.includes('export function DisplayBody'),
    false,
    'Shadows/Fog are the shipped DisplayBody, not a copied implementation',
  );
  assert.doesNotMatch(component, /invoke\(|cad_command|runCommand\(|submitCommand\(/,
    'the DisplayManager adds no command or IPC call');
  assert.doesNotMatch(component, /localStorage|sessionStorage|indexedDB|fetch\(/,
    'the page selection is never stored or fetched');
  assert.doesNotMatch(component, /runAction\(|dispatchMessage|window\./,
    'the DisplayManager only switches local pages');
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/, 'the component carries no hard-coded Chinese copy');
});

test('the page model adds no command, IPC or persistence', async () => {
  const model = await readModule(MODEL);
  assert.doesNotMatch(model, /invoke\(|cad_[a-z_]+|localStorage|sessionStorage|indexedDB|fetch\(|runCommand/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/, 'the model carries no hard-coded Chinese copy');
});

test('the Task Pane appearance entry and its Materials body stay unchanged', async () => {
  const entry = MECHANICAL_TASKPANE_ENTRIES.find(candidate => candidate.id === 'appearance');
  assert.ok(entry, 'the Task Pane still has its appearance entry');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'appearance');
  assert.equal(entry.labelKey, 'mechanical.manager.appearance');
  const [taskpane, view] = await Promise.all([
    readModule(TASKPANE),
    readModule(TASKPANE_VIEW),
  ]);
  assert.match(taskpane, /labelKey: 'mechanical\.manager\.appearance'/);
  assert.match(view, /openContent === 'appearance' \?/);
  assert.match(view, /<MaterialsBody \/>/);
});

test('SCENE, SHADOWS and FOG are admitted in both concept and mechanical and refused elsewhere', () => {
  assert.deepEqual(commandOwnerDomains('SCENE'), ['concept', 'mechanical']);
  assert.equal(commandAllowedInDomain('SCENE', 'concept'), true);
  assert.equal(commandAllowedInDomain('SCENE', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('SCENE', 'cad2d'), false);
  assert.equal(commandAllowedInDomain('SCENE', 'bim'), false);
  assert.deepEqual(commandOwnerDomains('scene rename demo'), ['concept', 'mechanical']);
  for (const command of ['SHADOWS', 'FOG']) {
    assert.deepEqual(commandOwnerDomains(command), ['concept', 'mechanical'], command);
    assert.equal(commandAllowedInDomain(command, 'concept'), true, command);
    assert.equal(commandAllowedInDomain(command, 'mechanical'), true, command);
    assert.equal(commandAllowedInDomain(command, 'cad2d'), false, `${command} must not run in cad2d`);
    assert.equal(commandAllowedInDomain(command, 'bim'), false, `${command} must not run in bim`);
  }
  assert.deepEqual(commandOwnerDomains('shadows sun 90 45'), ['concept', 'mechanical']);
  assert.deepEqual(commandOwnerDomains('fog range 100 1000'), ['concept', 'mechanical']);
});

test('both catalogs carry the DisplayManager label and the reused page labels', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.manager.display'], '显示管理器');
  assert.equal(en['mechanical.manager.display'], 'DisplayManager');
  for (const key of [
    'mechanical.manager.appearance',
    'concept.panel.scenes',
    'concept.panel.shadows',
    'concept.panel.fog',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
  for (const value of [zh['mechanical.manager.display'], en['mechanical.manager.display']]) {
    assert.ok(value.length > 0);
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
  }
});

test('the DisplayManager stylesheet stays mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);

  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  for (const token of [
    '.sw-display-manager',
    '.sw-display-manager__tabs',
    '.sw-display-manager__tab',
    '.sw-display-manager__tab[aria-selected="true"]',
    '.sw-display-manager__tab:focus-visible',
    '.sw-display-manager__panel',
    '.sw-display-manager__appearance',
    '.sw-display-manager__display',
    '.concept-tray__body',
    '.concept-scenespanel',
    '.concept-materialsPanel',
    '.concept-displaypanels',
  ]) {
    assert.ok(stripped.includes(token), `${token} is styled`);
  }
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the DisplayManager files stay under the code-file ceiling', async () => {
  const files = [
    ['MechanicalDisplayManager.tsx', await readModule(COMPONENT)],
    ['display-manager.ts', await readModule(MODEL)],
    ['display-manager-store.ts', await readModule(STORE)],
    ['mechanical-display.css', await readModule(CSS)],
    ['domains/mechanical/tray.ts', await readModule(TRAY)],
    ['domains/ui/DomainTray.tsx', await readModule(DOMAIN_TRAY)],
    ['domains/ui/tray-body.tsx', await readModule(TRAY_BODY)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
